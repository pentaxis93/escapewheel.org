use std::error::Error;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use chrono::{DateTime, Utc};
use course::edition::LessonNo;
use course::place::{Action, Command, Place};
use course::store::{self, Outcome, Release, Session};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::{Connection, PgConnection, PgPool};
use tokio::sync::Barrier;
use uuid::Uuid;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const DATABASE: &str = "course_db_test";
const EDITION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const UNKNOWN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [directory] = args.as_slice() else {
        eprintln!("usage: course-db-test SOCKET-DIRECTORY");
        return ExitCode::from(2);
    };
    let result = (|| -> TestResult {
        let directory = private_cluster(Path::new(directory))?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async {
            tokio::time::timeout(Duration::from_secs(60), run(&directory)).await?
        })
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("course-db-test: {error}");
            ExitCode::FAILURE
        }
    }
}

fn private_cluster(directory: &Path) -> TestResult<PathBuf> {
    let canonical = directory.canonicalize()?;
    let named_for_runner = canonical
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("course-db.") && name.len() == 20);
    if canonical != directory
        || canonical.parent() != Some(Path::new("/tmp"))
        || !named_for_runner
        || canonical.metadata()?.permissions().mode() & 0o777 != 0o700
        || !canonical.join("data/PG_VERSION").is_file()
    {
        return Err("expected the private cluster created by tools/test/course-db.sh".into());
    }
    Ok(canonical)
}

fn options(directory: &Path, user: &str, database: &str) -> PgConnectOptions {
    PgConnectOptions::new()
        .socket(directory)
        .port(5432)
        .username(user)
        .database(database)
        .ssl_mode(PgSslMode::Disable)
}

async fn pool(directory: &Path, user: &str) -> TestResult<PgPool> {
    Ok(PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options(directory, user, DATABASE))
        .await?)
}

async fn run(directory: &Path) -> TestResult {
    let mut admin =
        PgConnection::connect_with(&options(directory, "course_db_test_admin", "postgres")).await?;
    let data: String = sqlx::query_scalar("SHOW data_directory")
        .fetch_one(&mut admin)
        .await?;
    let listen: String = sqlx::query_scalar("SHOW listen_addresses")
        .fetch_one(&mut admin)
        .await?;
    if Path::new(&data) != directory.join("data") || !listen.is_empty() {
        return Err("the server must be the private socket-only test cluster".into());
    }

    sqlx::raw_sql("CREATE ROLE course_owner LOGIN; CREATE ROLE course_web LOGIN; CREATE ROLE course_jobs LOGIN;")
        .execute(&mut admin)
        .await?;
    sqlx::query("CREATE DATABASE course_db_test OWNER course_owner")
        .execute(&mut admin)
        .await?;
    let owner = pool(directory, "course_owner").await?;
    store::migrate(&owner).await?;
    let web = pool(directory, "course_web").await?;
    let jobs = pool(directory, "course_jobs").await?;

    let ids = [lesson(1), lesson(2), lesson(3)];
    let release = Release::new(EDITION, &ids).unwrap();
    let unknown = Release::new(UNKNOWN, &ids).unwrap();
    let opened = || utc("2026-12-14T20:00:00Z");
    let later = || utc("2026-12-18T20:00:00Z");

    set_edition(&owner, Some(EDITION)).await?;
    let competing = member(&owner, 1).await?;
    let completed = prepare(&web, &competing, &release).await?;
    assert_eq!(
        store::read_place(&web, &competing, &later).await?,
        Some(completed)
    );

    // Hold the member row until both real connections are waiting on it.
    let mut gate = owner.begin().await?;
    sqlx::query("SELECT id FROM members WHERE id = $1 FOR NO KEY UPDATE")
        .bind(competing.member_id)
        .execute(&mut *gate)
        .await?;
    let barrier = Barrier::new(3);
    let request = command(completed.revision, 2, Action::OpenNext);
    let open = || async {
        barrier.wait().await;
        store::apply(&web, &competing, request, Some(&release), &later).await
    };
    let release_gate = async {
        barrier.wait().await;
        wait_for_web_locks(&mut admin, 2).await?;
        gate.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (a, b, gate_result) = tokio::join!(open(), open(), release_gate);
    gate_result?;
    let next = match (a?, b?) {
        (Outcome::Changed(next), Outcome::Unchanged(current))
        | (Outcome::Unchanged(current), Outcome::Changed(next)) => {
            assert_eq!(current, next);
            next
        }
        pair => panic!("expected exactly one opening, got {pair:?}"),
    };
    assert_eq!(next.revision, completed.revision + 1);
    assert_eq!(next.current.unwrap().number, lesson(2));
    assert_eq!(
        store::apply(&web, &competing, request, Some(&release), &later).await?,
        Outcome::Unchanged(next),
        "retry after a lost reply must return the already committed place",
    );
    println!("competing openings and a lost reply preserved one opening");

    let revoked = member(&owner, 2).await?;
    let completed = prepare(&web, &revoked, &release).await?;
    let mut revoke = jobs.begin().await?;
    sqlx::query("UPDATE members SET verified_until = NULL, confirmed_lapse = $2 WHERE id = $1")
        .bind(revoked.member_id)
        .bind(later())
        .execute(&mut *revoke)
        .await?;
    let wait_and_revoke = async {
        wait_for_web_locks(&mut admin, 1).await?;
        revoke.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let request = command(completed.revision, 2, Action::OpenNext);
    let (attempt, revocation) = tokio::join!(
        store::apply(&web, &revoked, request, Some(&release), &later),
        wait_and_revoke,
    );
    revocation?;
    assert_eq!(attempt?, Outcome::Denied);
    assert_eq!(store::read_place(&web, &revoked, &later).await?, None);
    assert_revision(&owner, &revoked, completed.revision).await?;
    println!("revocation under the member lock denied the waiting opening");

    let waiting = member(&owner, 3).await?;
    let completed = prepare(&web, &waiting, &release).await?;
    let request = command(completed.revision, 2, Action::OpenNext);
    let mut activation = owner.begin().await?;
    sqlx::query("UPDATE active_edition SET digest = digest WHERE singleton")
        .execute(&mut *activation)
        .await?;
    let after_expiry = std::sync::atomic::AtomicBool::new(false);
    let clock = || {
        if after_expiry.load(std::sync::atomic::Ordering::Relaxed) {
            utc("2027-01-01T00:00:00Z")
        } else {
            later()
        }
    };
    let expire_while_waiting = async {
        wait_for_web_locks(&mut admin, 1).await?;
        after_expiry.store(true, std::sync::atomic::Ordering::Relaxed);
        activation.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (attempt, activation) = tokio::join!(
        store::apply(&web, &waiting, request, Some(&release), &clock),
        expire_while_waiting,
    );
    activation?;
    assert_eq!(attempt?, Outcome::Denied);
    assert_revision(&owner, &waiting, completed.revision).await?;
    println!("the clock was sampled after the edition lock and the session expired");

    let missing = member(&owner, 4).await?;
    let completed = prepare(&web, &missing, &release).await?;
    let request = command(completed.revision, 2, Action::OpenNext);
    assert_eq!(
        store::apply(&web, &missing, request, Some(&unknown), &later).await?,
        Outcome::EditionUnavailable(completed),
    );
    assert_eq!(
        store::read_place(&web, &missing, &later).await?,
        Some(completed)
    );
    set_edition(&owner, None).await?;
    assert_eq!(
        store::apply(&web, &missing, request, None, &later).await?,
        Outcome::EditionUnavailable(completed),
    );
    assert_revision(&owner, &missing, completed.revision).await?;
    set_edition(&owner, Some(EDITION)).await?;
    assert!(matches!(
        store::apply(&web, &missing, request, Some(&release), &later).await?,
        Outcome::Changed(_),
    ));
    println!("an unknown or missing edition preserved progress and the verified release resumed");

    let wrong_member = Session {
        member_id: missing.member_id,
        digest: competing.digest,
    };
    let begin = command(0, 1, Action::Begin(chrono_tz::UTC));
    assert_eq!(
        store::apply(&web, &wrong_member, begin, Some(&release), &opened).await?,
        Outcome::Denied
    );
    assert_eq!(store::read_place(&web, &wrong_member, &opened).await?, None);
    let web_update = sqlx::query("UPDATE active_edition SET digest = NULL WHERE singleton")
        .execute(&web)
        .await;
    assert_denied(web_update);
    let jobs_update = sqlx::query("UPDATE places SET complete = false")
        .execute(&jobs)
        .await;
    assert_denied(jobs_update);
    println!("the constrained roles and session ownership enforced their boundaries");
    Ok(())
}

fn lesson(number: u32) -> LessonNo {
    LessonNo(number.try_into().unwrap())
}

fn utc(value: &str) -> DateTime<Utc> {
    value.parse().unwrap()
}

fn command(revision: i64, number: u32, action: Action) -> Command {
    Command {
        revision,
        number: lesson(number),
        action,
    }
}

async fn member(owner: &PgPool, fixture: u8) -> TestResult<Session> {
    let member_id: Uuid = sqlx::query_scalar(
        "INSERT INTO members (seller, customer, login, verified_until)
         VALUES ('fixture-seller', $1, $2, '2027-02-01T00:00:00Z') RETURNING id",
    )
    .bind(format!("invented-{fixture}"))
    .bind(format!("fixture-{fixture}@example.invalid"))
    .fetch_one(owner)
    .await?;
    let digest = [fixture; 32];
    sqlx::query(
        "INSERT INTO sessions (digest, member_id, idle_until, expires_at)
         VALUES ($1, $2, '2027-01-01T00:00:00Z', '2027-02-01T00:00:00Z')",
    )
    .bind(&digest[..])
    .bind(member_id)
    .execute(owner)
    .await?;
    Ok(Session { member_id, digest })
}

async fn set_edition(owner: &PgPool, digest: Option<&str>) -> TestResult {
    sqlx::query("UPDATE active_edition SET digest = $1 WHERE singleton")
        .bind(digest)
        .execute(owner)
        .await?;
    Ok(())
}

async fn prepare(web: &PgPool, session: &Session, release: &Release<'_>) -> TestResult<Place> {
    let opened = || utc("2026-12-14T20:00:00Z");
    let completed = || utc("2026-12-18T20:00:00Z");
    assert_eq!(
        store::read_place(web, session, &opened).await?,
        Some(Place::default())
    );
    let begin = command(0, 1, Action::Begin(chrono_tz::UTC));
    let Outcome::Changed(place) = store::apply(web, session, begin, Some(release), &opened).await?
    else {
        return Err("the member did not begin".into());
    };
    let finish = command(place.revision, 1, Action::Complete);
    let Outcome::Changed(done) =
        store::apply(web, session, finish, Some(release), &completed).await?
    else {
        return Err("the member did not complete lesson one".into());
    };
    assert_eq!(done.current.unwrap().opened, place.current.unwrap().opened);
    assert!(done.current.unwrap().complete);
    Ok(done)
}

async fn wait_for_web_locks(admin: &mut PgConnection, count: i64) -> TestResult {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                 WHERE usename = 'course_web' AND wait_event_type = 'Lock'",
            )
            .fetch_one(&mut *admin)
            .await?;
            if waiting == count {
                return Ok::<(), sqlx::Error>(());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await??;
    Ok(())
}

async fn assert_revision(owner: &PgPool, session: &Session, expected: i64) -> TestResult {
    let revision: i64 = sqlx::query_scalar("SELECT revision FROM places WHERE member_id = $1")
        .bind(session.member_id)
        .fetch_one(owner)
        .await?;
    assert_eq!(revision, expected);
    Ok(())
}

fn assert_denied(result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>) {
    let error = result.unwrap_err();
    assert_eq!(
        error
            .as_database_error()
            .and_then(|error| error.code())
            .as_deref(),
        Some("42501")
    );
}
