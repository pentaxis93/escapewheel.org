use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::clock::Clock;
use crate::edition::LessonNo;
use crate::store::{Grant, Session, StoreError};

pub const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Version {
    pub generation: i64,
    pub revision: Option<i64>,
}

#[derive(FromRow)]
pub struct Entry {
    pub lesson: i64,
    pub saved_at: DateTime<Utc>,
    pub revision: i64,
    pub body: String,
}

pub struct Editor {
    pub version: Version,
    pub entry: Option<Entry>,
    pub writable: bool,
    pub expires: DateTime<Utc>,
}

pub struct Index {
    pub lessons: Vec<i64>,
    pub expires: DateTime<Utc>,
}

pub enum Save {
    Saved(Editor),
    SignedOut,
    Unavailable,
    InvalidText,
    Conflict { editor: Editor, erased: bool },
}

#[derive(FromRow)]
struct State {
    generation: i64,
    incarnation: Uuid,
}

#[derive(FromRow)]
struct SessionTimes {
    idle_until: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

impl SessionTimes {
    fn expires(self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let expires = self.idle_until.min(self.expires_at);
        (self.revoked_at.is_none() && now < expires).then_some(expires)
    }
}

/// Check the actual role and tables after checking the migration ledger.
pub async fn check_role(pool: &PgPool) -> Result<bool, StoreError> {
    Ok(sqlx::query_scalar(
        "SELECT current_user = 'course_web' AND NOT rolsuper AND NOT rolbypassrls
                AND NOT pg_has_role(current_user, 'course_owner', 'MEMBER')
                AND row_security_active('public.journal_entries')
                AND row_security_active('public.journal_state')
                AND NOT EXISTS (
                    SELECT 1 FROM pg_class WHERE oid IN (
                        'public.journal_entries'::regclass, 'public.journal_state'::regclass
                    ) AND relowner = pg_roles.oid
                )
         FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(pool)
    .await?)
}

pub fn path_lesson(path: &str) -> Option<LessonNo> {
    let number = path.strip_prefix("/journal/")?.strip_suffix('/')?;
    crate::http::lesson_number(number)
}

async fn context(connection: &mut PgConnection, owner: Uuid) -> Result<(), StoreError> {
    sqlx::query("SELECT set_config('course.member', $1, true)")
        .bind(owner.to_string())
        .execute(connection)
        .await?;
    Ok(())
}

async fn times(
    connection: &mut PgConnection,
    session: &Session,
) -> Result<Option<SessionTimes>, StoreError> {
    Ok(sqlx::query_as(
        "SELECT idle_until, expires_at, revoked_at FROM sessions
         WHERE digest = $1 AND member_id = $2 FOR SHARE",
    )
    .bind(&session.digest[..])
    .bind(session.member_id)
    .fetch_optional(connection)
    .await?)
}

async fn member(connection: &mut PgConnection, owner: Uuid) -> Result<Option<Grant>, StoreError> {
    // All journal changes and progress openings take the same member lock.
    Ok(sqlx::query_as(
        "SELECT verified_until, confirmed_lapse, grant_uncertain
         FROM members WHERE id = $1 FOR NO KEY UPDATE",
    )
    .bind(owner)
    .fetch_optional(connection)
    .await?)
}

async fn opened(
    connection: &mut PgConnection,
    owner: Uuid,
    lesson: LessonNo,
) -> Result<bool, StoreError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM places WHERE member_id = $1 AND number >= $2)",
    )
    .bind(owner)
    .bind(i64::from(lesson.0.get()))
    .fetch_one(connection)
    .await?)
}

async fn read_entry(
    connection: &mut PgConnection,
    owner: Uuid,
    lesson: LessonNo,
    lock: bool,
) -> Result<Option<Entry>, StoreError> {
    let sql = if lock {
        "SELECT lesson, saved_at, revision, body FROM journal_entries
         WHERE member_id = $1 AND lesson = $2 FOR UPDATE"
    } else {
        "SELECT lesson, saved_at, revision, body FROM journal_entries
         WHERE member_id = $1 AND lesson = $2"
    };
    Ok(sqlx::query_as(sql)
        .bind(owner)
        .bind(i64::from(lesson.0.get()))
        .fetch_optional(connection)
        .await?)
}

async fn lock_state(connection: &mut PgConnection, owner: Uuid) -> Result<State, StoreError> {
    sqlx::query("INSERT INTO journal_state (member_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(owner)
        .execute(&mut *connection)
        .await?;
    Ok(sqlx::query_as(
        "SELECT generation, incarnation FROM journal_state WHERE member_id = $1 FOR UPDATE",
    )
    .bind(owner)
    .fetch_one(connection)
    .await?)
}

pub async fn index(
    pool: &PgPool,
    session: &Session,
    clock: &impl Clock,
) -> Result<Option<Index>, StoreError> {
    let mut tx = pool.begin().await?;
    let Some(grant) = member(&mut tx, session.member_id).await? else {
        return Ok(None);
    };
    let Some(times) = times(&mut tx, session).await? else {
        return Ok(None);
    };
    if times.revoked_at.is_some() {
        return Ok(None);
    }
    context(&mut tx, session.member_id).await?;
    let lessons = sqlx::query_scalar(
        "SELECT lesson FROM journal_entries WHERE member_id = $1 ORDER BY lesson",
    )
    .bind(session.member_id)
    .fetch_all(&mut *tx)
    .await?;
    let now = clock.now();
    let result = times
        .expires(now)
        .filter(|_| grant.retained(now))
        .map(|expires| Index { lessons, expires });
    tx.commit().await?;
    Ok(result)
}

pub enum Read {
    Editor(Editor),
    SignedOut,
    Unavailable,
}

pub async fn editor(
    pool: &PgPool,
    session: &Session,
    lesson: LessonNo,
    clock: &impl Clock,
) -> Result<Read, StoreError> {
    let mut tx = pool.begin().await?;
    let owner = session.member_id;
    let Some(grant) = member(&mut tx, owner).await? else {
        return Ok(Read::SignedOut);
    };
    let Some(times) = times(&mut tx, session).await? else {
        return Ok(Read::SignedOut);
    };
    if times.revoked_at.is_some() || times.idle_until.min(times.expires_at) <= clock.now() {
        return Ok(Read::SignedOut);
    }
    if !opened(&mut tx, owner, lesson).await? {
        return Ok(Read::Unavailable);
    }
    context(&mut tx, owner).await?;
    let generation =
        sqlx::query_scalar("SELECT generation FROM journal_state WHERE member_id = $1")
            .bind(owner)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(0);
    let entry = read_entry(&mut tx, owner, lesson, false).await?;
    let now = clock.now();
    let Some(expires) = times.expires(now).filter(|_| grant.retained(now)) else {
        return Ok(Read::SignedOut);
    };
    let writable = grant.available(now);
    let version = Version {
        generation,
        revision: entry.as_ref().map(|entry| entry.revision),
    };
    tx.commit().await?;
    Ok(Read::Editor(Editor {
        version,
        entry,
        writable,
        expires,
    }))
}

pub async fn save(
    pool: &PgPool,
    session: &Session,
    lesson: LessonNo,
    expected: Version,
    body: &str,
    clock: &impl Clock,
) -> Result<Save, StoreError> {
    let mut tx = pool.begin().await?;
    let owner = session.member_id;
    let Some(grant) = member(&mut tx, owner).await? else {
        return Ok(Save::SignedOut);
    };
    let Some(times) = times(&mut tx, session).await? else {
        return Ok(Save::SignedOut);
    };
    if times.revoked_at.is_some() || times.idle_until.min(times.expires_at) <= clock.now() {
        return Ok(Save::SignedOut);
    }
    if !opened(&mut tx, owner, lesson).await? {
        return Ok(Save::Unavailable);
    }
    if body.len() > MAX_BODY_BYTES || body.contains('\0') {
        return Ok(Save::InvalidText);
    }
    context(&mut tx, owner).await?;
    let state = lock_state(&mut tx, owner).await?;
    let entry = read_entry(&mut tx, owner, lesson, true).await?;
    let now = clock.now();
    let Some(expires) = times.expires(now).filter(|_| grant.retained(now)) else {
        return Ok(Save::SignedOut);
    };
    if !grant.available(now) {
        return Ok(Save::Unavailable);
    }

    let version = Version {
        generation: state.generation,
        revision: entry.as_ref().map(|entry| entry.revision),
    };
    if version != expected {
        return Ok(Save::Conflict {
            editor: Editor {
                version,
                entry,
                writable: true,
                expires,
            },
            erased: version.generation != expected.generation,
        });
    }
    let revision = version
        .revision
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(StoreError::JournalVersionExhausted)?;
    durable(&mut tx).await?;
    sqlx::query(
        "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, generation, body)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (member_id, lesson) DO UPDATE SET
            saved_at = EXCLUDED.saved_at, revision = EXCLUDED.revision,
            generation = EXCLUDED.generation, body = EXCLUDED.body",
    )
    .bind(owner)
    .bind(i64::from(lesson.0.get()))
    .bind(now)
    .bind(revision)
    .bind(version.generation)
    .bind(body)
    .execute(&mut *tx)
    .await?;
    // A session which expired while the database was writing cannot save.
    let finished = clock.now();
    if finished >= expires || !grant.retained(finished) {
        return Ok(Save::SignedOut);
    }
    if !grant.available(finished) {
        return Ok(Save::Unavailable);
    }
    tx.commit().await?;
    Ok(Save::Saved(Editor {
        version: Version {
            generation: state.generation,
            revision: Some(revision),
        },
        entry: Some(Entry {
            lesson: i64::from(lesson.0.get()),
            saved_at: now,
            revision,
            body: body.to_owned(),
        }),
        writable: true,
        expires,
    }))
}

async fn durable(connection: &mut PgConnection) -> Result<(), StoreError> {
    sqlx::query("SET LOCAL synchronous_commit = 'on'")
        .execute(connection)
        .await?;
    Ok(())
}

/// Call inside the purpose-bound proof transaction, whose owner lock is held.
pub(crate) async fn erase(
    connection: &mut PgConnection,
    owner: Uuid,
    lesson: Option<LessonNo>,
) -> Result<(), StoreError> {
    context(connection, owner).await?;
    let state = lock_state(connection, owner).await?;
    let next = state
        .generation
        .checked_add(1)
        .ok_or(StoreError::JournalVersionExhausted)?;
    let lesson = lesson.map(|lesson| i64::from(lesson.0.get()));
    durable(connection).await?;
    sqlx::query(
        "DELETE FROM journal_entries WHERE member_id = $1 AND ($2::bigint IS NULL OR lesson = $2)",
    )
    .bind(owner)
    .bind(lesson)
    .execute(&mut *connection)
    .await?;
    sqlx::query("UPDATE journal_state SET generation = $2 WHERE member_id = $1")
        .bind(owner)
        .bind(next)
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "INSERT INTO course_removals (incarnation, scope, lesson, generation_cutoff)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(state.incarnation)
    .bind(if lesson.is_some() { "entry" } else { "journal" })
    .bind(lesson)
    .bind(state.generation)
    .execute(connection)
    .await?;
    Ok(())
}

/// Call inside the purpose-bound proof transaction for this owner.
pub(crate) async fn entries(
    connection: &mut PgConnection,
    owner: Uuid,
) -> Result<Vec<Entry>, StoreError> {
    context(connection, owner).await?;
    Ok(sqlx::query_as(
        "SELECT lesson, saved_at, revision, body FROM journal_entries
         WHERE member_id = $1 ORDER BY lesson",
    )
    .bind(owner)
    .fetch_all(connection)
    .await?)
}
