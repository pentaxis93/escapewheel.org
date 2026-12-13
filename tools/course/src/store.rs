use std::fmt;
use std::num::NonZeroU32;

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::postgres::PgPool;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::clock::Clock;
use crate::edition::LessonNo;
use crate::place::{Action, Command, Opening, Place};

static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

pub async fn migrate(owner: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATIONS.run(owner).await
}

/// Check the shipped migration versions and checksums without applying any change.
pub async fn check_schema(pool: &PgPool) -> Result<bool, StoreError> {
    let applied = sqlx::query_as::<_, (i64, bool, Vec<u8>)>(
        "SELECT version, success, checksum FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await?;
    Ok(applied.len() == MIGRATIONS.migrations.len()
        && applied
            .iter()
            .zip(MIGRATIONS.iter())
            .all(|(row, expected)| {
                row.0 == expected.version && row.1 && row.2 == expected.checksum.as_ref()
            }))
}

pub async fn active_digest(pool: &PgPool) -> Result<Option<String>, StoreError> {
    Ok(
        sqlx::query_scalar("SELECT digest FROM active_edition WHERE singleton")
            .fetch_one(pool)
            .await?,
    )
}

pub struct Session {
    pub member_id: Uuid,
    pub digest: [u8; 32],
}

/// Use the inventory's verified digest and released lesson prefix.
pub struct Release<'a> {
    digest: &'a str,
    numbers: &'a [LessonNo],
}

impl<'a> Release<'a> {
    pub fn new(digest: &'a str, numbers: &'a [LessonNo]) -> Option<Self> {
        let valid_digest = digest.len() == 64
            && digest
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        let is_prefix = !numbers.is_empty()
            && numbers
                .iter()
                .enumerate()
                .all(|(index, number)| number.0.get() as usize == index + 1);
        (valid_digest && is_prefix).then_some(Self { digest, numbers })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Denied,
    Unchanged(Place),
    Changed(Place),
    EditionUnavailable(Place),
}

#[derive(Debug)]
pub enum StoreError {
    Database(Option<String>),
    InvalidPlace,
    RevisionExhausted,
    JournalVersionExhausted,
    InvalidRemoval,
    RandomUnavailable,
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(
            error
                .as_database_error()
                .and_then(|error| error.code())
                .map(|code| code.into_owned()),
        )
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(Some(code)) => write!(out, "course database error ({code})"),
            Self::InvalidRemoval => out.write_str("invalid course removal marker"),
            Self::Database(None) => out.write_str("course database error"),
            Self::InvalidPlace => out.write_str("course database holds an invalid place"),
            Self::RevisionExhausted => out.write_str("course place revision is exhausted"),
            Self::JournalVersionExhausted => out.write_str("course journal version is exhausted"),
            Self::RandomUnavailable => out.write_str("course secure randomness is unavailable"),
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(FromRow)]
struct PlaceRow {
    revision: i64,
    zone: Option<String>,
    number: Option<i64>,
    opened: Option<NaiveDate>,
    complete: bool,
}

impl TryFrom<PlaceRow> for Place {
    type Error = StoreError;

    fn try_from(row: PlaceRow) -> Result<Self, Self::Error> {
        let current = match (row.zone, row.number, row.opened) {
            (None, None, None) if !row.complete => None,
            (Some(zone), Some(number), Some(opened)) => {
                let number = u32::try_from(number)
                    .ok()
                    .and_then(NonZeroU32::new)
                    .ok_or(StoreError::InvalidPlace)?;
                Some(Opening {
                    zone: zone.parse().map_err(|_| StoreError::InvalidPlace)?,
                    number: LessonNo(number),
                    opened,
                    complete: row.complete,
                })
            }
            _ => return Err(StoreError::InvalidPlace),
        };
        Ok(Self {
            revision: row.revision,
            current,
        })
    }
}

#[derive(FromRow)]
pub(crate) struct Grant {
    verified_until: Option<DateTime<Utc>>,
    confirmed_lapse: Option<DateTime<Utc>>,
    grant_uncertain: bool,
}

impl Grant {
    pub(crate) fn retained(&self, now: DateTime<Utc>) -> bool {
        self.confirmed_lapse.is_none_or(|lapse| {
            crate::account::retention_deadline(lapse).is_some_and(|deadline| now < deadline)
        })
    }

    pub(crate) fn available(&self, now: DateTime<Utc>) -> bool {
        !self.grant_uncertain
            && self.confirmed_lapse.is_none()
            && self.verified_until.is_some_and(|until| now < until)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    Available(Place),
    Retry,
    Lapsed,
    SignedOut,
}

#[derive(FromRow)]
struct PlaceAccess {
    #[sqlx(flatten)]
    place: PlaceRow,
    #[sqlx(flatten)]
    grant: Grant,
}

#[derive(FromRow)]
struct SessionTimes {
    idle_until: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

/// Read progress without moving it or renewing the session.
pub async fn read_place(
    pool: &PgPool,
    session: &Session,
    clock: &impl Clock,
) -> Result<Option<Place>, StoreError> {
    Ok(match read_access(pool, session, clock).await? {
        Access::Available(place) => Some(place),
        Access::Retry | Access::Lapsed | Access::SignedOut => None,
    })
}

/// Distinguish a confirmed lapse from a pending check for a signed-in reader.
pub async fn read_access(
    pool: &PgPool,
    session: &Session,
    clock: &impl Clock,
) -> Result<Access, StoreError> {
    let mut connection = pool.acquire().await?;
    let now = clock.now();
    let row = sqlx::query_as::<_, PlaceAccess>(
        "SELECT p.revision, p.zone, p.number, p.opened, p.complete,
                m.verified_until, m.confirmed_lapse, m.grant_uncertain
         FROM members m JOIN places p ON p.member_id = m.id
         JOIN sessions s ON s.member_id = m.id
         WHERE m.id = $1 AND s.digest = $2 AND s.revoked_at IS NULL
           AND s.idle_until > $3 AND s.expires_at > $3",
    )
    .bind(session.member_id)
    .bind(&session.digest[..])
    .bind(now)
    .fetch_optional(&mut *connection)
    .await?;
    match row {
        None => Ok(Access::SignedOut),
        Some(row) if !row.grant.retained(now) => Ok(Access::SignedOut),
        Some(row) if row.grant.available(now) => Ok(Access::Available(row.place.try_into()?)),
        Some(row) if row.grant.confirmed_lapse.is_some() => Ok(Access::Lapsed),
        Some(_) => Ok(Access::Retry),
    }
}

/// Grant changes acquire the member lock before changing the access boundary.
/// Edition activation takes the exclusive edition lock through its update.
pub async fn apply(
    pool: &PgPool,
    session: &Session,
    command: Command,
    release: Option<&Release<'_>>,
    clock: &impl Clock,
) -> Result<Outcome, StoreError> {
    let mut tx = pool.begin().await?;
    let Some(grant) = sqlx::query_as::<_, Grant>(
        "SELECT verified_until, confirmed_lapse, grant_uncertain
         FROM members WHERE id = $1 FOR NO KEY UPDATE",
    )
    .bind(session.member_id)
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(Outcome::Denied);
    };

    let place: Place = sqlx::query_as::<_, PlaceRow>(
        "SELECT revision, zone, number, opened, complete FROM places WHERE member_id = $1 FOR UPDATE",
    )
    .bind(session.member_id)
    .fetch_one(&mut *tx)
    .await?
    .try_into()?;

    let active = sqlx::query_scalar::<_, Option<String>>(
        "SELECT digest FROM active_edition WHERE singleton FOR SHARE",
    )
    .fetch_optional(&mut *tx)
    .await?
    .flatten();

    let times = sqlx::query_as::<_, SessionTimes>(
        "SELECT idle_until, expires_at, revoked_at FROM sessions
         WHERE digest = $1 AND member_id = $2 FOR SHARE",
    )
    .bind(&session.digest[..])
    .bind(session.member_id)
    .fetch_optional(&mut *tx)
    .await?;

    let now = clock.now();
    let access = grant.available(now)
        && times.is_some_and(|times| {
            times.revoked_at.is_none() && now < times.idle_until && now < times.expires_at
        });
    if !access {
        return Ok(Outcome::Denied);
    }
    let Some(release) = release.filter(|release| Some(release.digest) == active.as_deref()) else {
        tracing::warn!("course edition could not be matched to the verified inventory");
        return Ok(Outcome::EditionUnavailable(place));
    };

    let next = place
        .transition(command, release.numbers, now)
        .map_err(|_| StoreError::RevisionExhausted)?;
    let outcome = match next {
        Some(next) => {
            write_place(&mut tx, session.member_id, next, command).await?;
            Outcome::Changed(next)
        }
        None => Outcome::Unchanged(place),
    };
    tx.commit().await?;
    Ok(outcome)
}

async fn write_place(
    connection: &mut PgConnection,
    member: Uuid,
    place: Place,
    command: Command,
) -> Result<(), StoreError> {
    let current = place.current.ok_or(StoreError::InvalidPlace)?;
    if command.action == Action::Complete {
        sqlx::query("UPDATE places SET revision = $2, complete = true WHERE member_id = $1")
            .bind(member)
            .bind(place.revision)
            .execute(connection)
            .await?;
    } else {
        sqlx::query(
            "UPDATE places SET revision = $2, zone = $3, number = $4, opened = $5, complete = false
             WHERE member_id = $1",
        )
        .bind(member)
        .bind(place.revision)
        .bind(current.zone.name())
        .bind(i64::from(current.number.0.get()))
        .bind(current.opened)
        .execute(&mut *connection)
        .await?;
        sqlx::query(
            "UPDATE course_opening_watermark SET number = GREATEST(number, $1) WHERE singleton",
        )
        .bind(i64::from(current.number.0.get()))
        .execute(connection)
        .await?;
    }
    Ok(())
}
