use std::error::Error;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use course::edition::LessonNo;
use course::jobs::{Cadence, CallBudget, Lease, Queue};
use course::merchant::{CustomerKey, Environment, Snapshot};
use course::place::{Action, Command, Place};
use course::polar::{
    API_VERSION, Config, Delivery, Headers, LookupError, SecretFormat, WebhookVerifier,
};
use course::store::{self, Access, Outcome, Release, Session};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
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

    stale_lookup_cannot_restore_revoked_access(&owner, &web, &jobs).await?;
    routine_backlog_leaves_room_for_registration(&owner, &jobs).await?;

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

const POLAR_SELLER: &str = "10000000-0000-4000-8000-000000000001";
const POLAR_CUSTOMER: &str = "10000000-0000-4000-8000-000000000002";
const FIRST_SUBSCRIPTION: &str = "10000000-0000-4000-8000-000000000005";
const FIRST_GRANT: &str = "10000000-0000-4000-8000-000000000007";
const FIRST_ORDER: &str = "10000000-0000-4000-8000-000000000008";
const SECOND_SUBSCRIPTION: &str = "20000000-0000-4000-8000-000000000005";
const SECOND_GRANT: &str = "20000000-0000-4000-8000-000000000007";
const SECOND_ORDER: &str = "20000000-0000-4000-8000-000000000008";

async fn stale_lookup_cannot_restore_revoked_access(
    owner: &PgPool,
    web: &PgPool,
    jobs: &PgPool,
) -> TestResult {
    let session = member_for(owner, 5, POLAR_SELLER, POLAR_CUSTOMER).await?;
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM refresh WHERE customer = $1")
        .bind(POLAR_CUSTOMER)
        .fetch_one(jobs)
        .await?;
    assert_eq!(
        queued, 1,
        "binding a member also schedules its first reconciliation"
    );
    let key = CustomerKey {
        seller: POLAR_SELLER.parse()?,
        customer: POLAR_CUSTOMER.parse()?,
    };
    let cadence = Cadence::new(
        TimeDelta::hours(1),
        TimeDelta::seconds(10),
        TimeDelta::minutes(10),
        CallBudget::new(TimeDelta::minutes(1), 1024, 64).unwrap(),
    )
    .unwrap();
    let queue = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    let inbox = Queue::initialize(web.clone(), Environment::Sandbox, cadence).await?;
    let Err(wrong_environment) =
        Queue::initialize(jobs.clone(), Environment::Production, cadence).await
    else {
        panic!("one database cannot bind both Polar environments");
    };
    let started = utc("2026-12-18T20:00:00Z");
    let lease_duration = TimeDelta::seconds(10);

    queue.schedule(key, started).await?;
    let initial = claim_refresh(&queue, started, lease_duration).await?;
    assert!(
        queue
            .finish(&initial, polar_fixture(key, 1, started), &|| started)
            .await?
    );
    assert_eq!(
        store::read_place(web, &session, &|| started).await?,
        Some(Place::default())
    );

    queue.schedule(key, started).await?;
    let crashed = claim_refresh(&queue, started, lease_duration).await?;
    let started = started + lease_duration;
    let replacement = claim_refresh(&queue, started, lease_duration).await?;
    assert!(
        !queue
            .finish(&crashed, polar_fixture(key, 1, started), &|| started)
            .await?,
        "a reclaimed lease must reject the earlier generation without a new notice",
    );
    assert!(
        queue
            .finish(&replacement, polar_fixture(key, 1, started), &|| started)
            .await?
    );

    queue.schedule(key, started).await?;
    let before_recheck = claim_refresh(&queue, started, lease_duration).await?;
    queue.schedule(key, started).await?;
    assert!(
        queue.claim(started, lease_duration, 1).await?.is_empty(),
        "an explicit recheck must wait for the in-flight lookup",
    );
    assert!(
        !queue
            .finish(&before_recheck, polar_fixture(key, 0, started), &|| started)
            .await?,
        "an explicit recheck must fence out a lookup already in flight",
    );
    assert_eq!(
        store::read_place(web, &session, &|| started).await?,
        Some(Place::default()),
    );
    let recheck = claim_refresh(&queue, started, lease_duration).await?;
    assert_eq!(recheck.key(), key);
    assert!(
        queue
            .finish(&recheck, polar_fixture(key, 1, started), &|| started)
            .await?
    );
    assert!(
        wrong_environment.to_string().contains("P0001"),
        "the database error should carry PostgreSQL's SQLSTATE: {wrong_environment}",
    );

    let mut rolled_back = web.begin().await?;
    let queued: bool = sqlx::query_scalar("SELECT queue_course_notice($1, $2, $3, $4, $5)")
        .bind("sandbox")
        .bind("revocation")
        .bind(POLAR_SELLER)
        .bind(POLAR_CUSTOMER)
        .bind(started)
        .fetch_one(&mut *rolled_back)
        .await?;
    assert!(queued);
    rolled_back.rollback().await?;
    assert_eq!(
        store::read_place(web, &session, &|| started).await?,
        Some(Place::default()),
        "a webhook rolled back before acknowledgment leaves access alone",
    );

    queue.schedule(key, started).await?;
    let old = claim_refresh(&queue, started, lease_duration).await?;
    let notice = signed_notice("revocation", started)?;
    assert_eq!(
        inbox
            .receive_notice(&notice.verifier, notice.headers(), b"{}", started)
            .await,
        403,
    );
    assert_eq!(
        inbox
            .receive_notice(
                &notice.verifier,
                notice.headers(),
                notice.body.as_bytes(),
                started
            )
            .await,
        202,
    );
    assert!(!inbox.accept(notice.verify(started)?).await?);
    assert_eq!(store::read_place(web, &session, &|| started).await?, None);
    assert_eq!(
        store::read_access(web, &session, &|| started).await?,
        Access::Retry
    );
    assert_eq!(confirmed_lapse(jobs, &session).await?, None);
    assert!(queue.claim(started, lease_duration, 1).await?.is_empty());
    assert!(
        !queue
            .finish(&old, polar_fixture(key, 1, started), &|| started)
            .await?,
        "a verified notice must fence out an otherwise unexpired lookup",
    );

    let reclaimed = started + lease_duration;
    let current = claim_refresh(&queue, reclaimed, lease_duration).await?;
    assert!(
        queue
            .finish(&current, polar_fixture(key, 0, reclaimed), &|| reclaimed)
            .await?
    );
    assert!(
        !queue
            .finish(&old, polar_fixture(key, 1, started), &|| reclaimed)
            .await?
    );
    assert_eq!(store::read_place(web, &session, &|| reclaimed).await?, None);
    assert_eq!(
        store::read_access(web, &session, &|| reclaimed).await?,
        Access::Lapsed
    );
    assert_eq!(confirmed_lapse(jobs, &session).await?, Some(reclaimed));

    let later = reclaimed + TimeDelta::seconds(1);
    assert!(
        inbox
            .accept(signed_notice("older-notice", started)?.verify(later)?)
            .await?
    );
    let delayed_notice = claim_refresh(&queue, later, lease_duration).await?;
    assert!(
        queue
            .finish(&delayed_notice, polar_fixture(key, 0, later), &|| later)
            .await?
    );
    assert_eq!(confirmed_lapse(jobs, &session).await?, Some(reclaimed));

    // The independently scheduled poll recovers from missed recovery notices.
    let routine = later + TimeDelta::hours(2);
    let recovered = claim_refresh(&queue, routine, lease_duration).await?;
    assert!(
        queue
            .finish(&recovered, polar_fixture(key, 3, routine), &|| routine)
            .await?
    );
    assert_eq!(confirmed_lapse(jobs, &session).await?, None);
    assert_eq!(
        store::read_place(web, &session, &|| routine).await?,
        Some(Place::default())
    );

    queue.schedule(key, routine).await?;
    let renewal = claim_refresh(&queue, routine, lease_duration).await?;
    assert!(
        queue
            .finish(&renewal, polar_fixture(key, 2, routine), &|| routine)
            .await?
    );
    let (active, lost): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE lost_at IS NULL),
                count(*) FILTER (WHERE lost_at IS NOT NULL)
         FROM course_grants WHERE member_id = $1",
    )
    .bind(session.member_id)
    .fetch_one(jobs)
    .await?;
    assert_eq!((active, lost), (1, 1));
    assert_eq!(
        store::read_place(web, &session, &|| routine).await?,
        Some(Place::default())
    );

    queue.schedule(key, routine).await?;
    let poll = claim_refresh(&queue, routine, lease_duration).await?;
    assert!(
        queue
            .finish(&poll, Err(LookupError::Unavailable), &|| routine)
            .await?
    );
    assert_eq!(
        store::read_place(web, &session, &|| routine).await?,
        Some(Place::default()),
        "routine outage preserves the verified term",
    );
    let expiry = utc("2027-01-01T00:00:00Z");
    sqlx::query("UPDATE sessions SET idle_until = '2027-02-01T00:00:00Z' WHERE member_id = $1")
        .bind(session.member_id)
        .execute(owner)
        .await?;
    let expired = claim_refresh(&queue, expiry, lease_duration).await?;
    assert!(
        queue
            .finish(&expired, Err(LookupError::Unavailable), &|| expiry)
            .await?
    );
    assert_eq!(
        store::read_access(web, &session, &|| expiry).await?,
        Access::Retry
    );
    assert_eq!(store::read_place(web, &session, &|| expiry).await?, None);
    assert_eq!(confirmed_lapse(jobs, &session).await?, None);
    let recovered_link = expiry + TimeDelta::minutes(11);
    let checked = claim_refresh(&queue, recovered_link, lease_duration).await?;
    assert!(
        queue
            .finish(&checked, polar_fixture(key, 0, recovered_link), &|| {
                recovered_link
            })
            .await?
    );
    assert_eq!(confirmed_lapse(jobs, &session).await?, Some(expiry));

    println!(
        "Polar notices, lease reclamation, duplicate terms, and outage preserved grant boundaries"
    );
    Ok(())
}

async fn routine_backlog_leaves_room_for_registration(owner: &PgPool, jobs: &PgPool) -> TestResult {
    let started = Utc::now() + TimeDelta::days(365);
    let lease_duration = TimeDelta::seconds(10);
    let window = TimeDelta::minutes(1);
    let next_window = started + lease_duration + window;
    let registration = "30000000-0000-4000-8000-000000000003";
    let at_term_end = "30000000-0000-4000-8000-000000000004";
    let explicit = CustomerKey {
        seller: POLAR_SELLER.parse()?,
        customer: "30000000-0000-4000-8000-000000000005".parse()?,
    };
    sqlx::query(
        "INSERT INTO refresh (seller, customer, due_at, term_end) VALUES
         ($1, '30000000-0000-4000-8000-000000000001', $2, NULL),
         ($1, '30000000-0000-4000-8000-000000000002', $2, NULL),
         ($1, $3, $4, $4)",
    )
    .bind(POLAR_SELLER)
    .bind(utc("2000-01-01T00:00:00Z"))
    .bind(at_term_end)
    .bind(next_window)
    .execute(owner)
    .await?;
    let cadence = Cadence::new(
        TimeDelta::hours(1),
        TimeDelta::seconds(10),
        TimeDelta::minutes(10),
        CallBudget::new(window, 64, 32).unwrap(),
    )
    .unwrap();
    let first = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    let second = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    let (a, b) = tokio::try_join!(
        first.claim(started, lease_duration, 2),
        second.claim(started, lease_duration, 2),
    )?;
    assert_eq!(
        a.len() + b.len(),
        1,
        "workers share the routine budget while overdue rows remain",
    );

    member_for(owner, 6, POLAR_SELLER, registration).await?;
    let registered = claim_refresh(&second, started, lease_duration).await?;
    assert_eq!(
        registered.key().customer,
        registration.parse::<Uuid>()?,
        "an overdue routine row cannot take precedence over a new registration",
    );
    assert!(
        second
            .finish(
                &registered,
                polar_fixture(registered.key(), 0, started),
                &|| started,
            )
            .await?
    );

    first
        .schedule(explicit, next_window - TimeDelta::seconds(1))
        .await?;
    assert!(
        second
            .claim(next_window - TimeDelta::seconds(1), lease_duration, 3)
            .await?
            .is_empty(),
        "the full budget stays charged after lease expiry and completion",
    );
    let ready = second.claim(next_window, lease_duration, 3).await?;
    let keys: Vec<_> = ready.iter().map(|lease| lease.key().customer).collect();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&explicit.customer));
    assert!(keys.contains(&at_term_end.parse()?));
    println!("Polar call capacity was shared across workers and reserved for priority checks");
    Ok(())
}

async fn claim_refresh(
    queue: &Queue,
    now: DateTime<Utc>,
    duration: TimeDelta,
) -> TestResult<Lease> {
    Ok(queue
        .claim(now, duration, 1)
        .await?
        .pop()
        .expect("a refresh was due"))
}

async fn confirmed_lapse(jobs: &PgPool, session: &Session) -> TestResult<Option<DateTime<Utc>>> {
    Ok(
        sqlx::query_scalar("SELECT confirmed_lapse FROM members WHERE id = $1")
            .bind(session.member_id)
            .fetch_one(jobs)
            .await?,
    )
}

struct SignedNotice {
    verifier: WebhookVerifier,
    id: String,
    timestamp: String,
    signature: String,
    body: String,
}

impl SignedNotice {
    fn headers(&self) -> Headers<'_> {
        Headers {
            id: &self.id,
            timestamp: &self.timestamp,
            signature: &self.signature,
            api_version: API_VERSION,
        }
    }

    fn verify(&self, received: DateTime<Utc>) -> TestResult<Delivery> {
        Ok(self
            .verifier
            .verify(self.headers(), self.body.as_bytes(), received)?
            .unwrap())
    }
}

fn signed_notice(id: &str, sent: DateTime<Utc>) -> TestResult<SignedNotice> {
    let key = [11; 32];
    let verifier = WebhookVerifier::new(
        Environment::Sandbox,
        POLAR_SELLER.parse()?,
        &format!("whsec_{}", STANDARD.encode(key)),
        SecretFormat::Standard,
    )
    .unwrap();
    let body = json!({
        "type": "customer.state_changed", "api_version": API_VERSION,
        "data": {"type": "individual", "organization_id": POLAR_SELLER, "id": POLAR_CUSTOMER},
    })
    .to_string();
    let timestamp = sent.timestamp().to_string();
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).unwrap();
    mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
    let signature = format!("v1,{}", STANDARD.encode(mac.finalize().into_bytes()));
    Ok(SignedNotice {
        verifier,
        id: id.to_owned(),
        timestamp,
        signature,
        body,
    })
}

fn polar_fixture(key: CustomerKey, terms: u8, now: DateTime<Utc>) -> Result<Snapshot, LookupError> {
    let config = Config::new(
        Environment::Sandbox,
        key.seller,
        "10000000-0000-4000-8000-000000000003".parse().unwrap(),
        "10000000-0000-4000-8000-000000000004".parse().unwrap(),
        "10000000-0000-4000-8000-000000000006".parse().unwrap(),
        None,
    )
    .unwrap();
    config.lookup_with(key, now, |path, query| {
        let state = path.ends_with("/state");
        let grants = path == "/v1/benefit-grants/";
        let second = path.ends_with(SECOND_SUBSCRIPTION)
            || query
                .iter()
                .any(|(name, value)| *name == "subscription_id" && value == SECOND_SUBSCRIPTION);
        let fixture = if state {
            include_str!("../../tests/fixtures/polar/state.json")
        } else if grants {
            include_str!("../../tests/fixtures/polar/benefits.json")
        } else if path.starts_with("/v1/subscriptions/") {
            include_str!("../../tests/fixtures/polar/subscription.json")
        } else {
            assert_eq!(path, "/v1/orders/");
            include_str!("../../tests/fixtures/polar/orders.json")
        };
        let mut value: Value = serde_json::from_str(fixture).unwrap();
        if state {
            value["id"] = json!(key.customer);
            replace_fixture_items(&mut value["active_subscriptions"], terms);
            replace_fixture_items(&mut value["granted_benefits"], terms);
        } else if grants {
            replace_fixture_items(&mut value["items"], terms);
            value["pagination"]["total_count"] = json!(value["items"].as_array().unwrap().len());
        } else if second {
            value = second_fixture(&value);
        }
        Ok(serde_json::to_vec(&value).unwrap())
    })
}

fn replace_fixture_items(value: &mut Value, terms: u8) {
    let first = value[0].clone();
    let second = second_fixture(&first);
    *value = match terms {
        0 => json!([]),
        1 => json!([first]),
        2 => json!([second]),
        3 => json!([first, second]),
        _ => unreachable!(),
    };
}

fn second_fixture(value: &Value) -> Value {
    serde_json::from_str(
        &value
            .to_string()
            .replace(FIRST_SUBSCRIPTION, SECOND_SUBSCRIPTION)
            .replace(FIRST_GRANT, SECOND_GRANT)
            .replace(FIRST_ORDER, SECOND_ORDER),
    )
    .unwrap()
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
    member_for(
        owner,
        fixture,
        "fixture-seller",
        &format!("invented-{fixture}"),
    )
    .await
}

async fn member_for(
    owner: &PgPool,
    fixture: u8,
    seller: &str,
    customer: &str,
) -> TestResult<Session> {
    let member_id: Uuid = sqlx::query_scalar(
        "INSERT INTO members (seller, customer, login, verified_until)
         VALUES ($1, $2, $3, '2027-02-01T00:00:00Z') RETURNING id",
    )
    .bind(seller)
    .bind(customer)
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
