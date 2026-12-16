use std::error::Error;
use std::num::NonZeroU16;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use course::account;
use course::auth::{Login, Proof, Purchases, SenderBudget};
use course::edition::LessonNo;
use course::jobs::{Cadence, CallBudget, Lease, Queue};
use course::mail::{CodeMail, DeliveryFailure, Sender};
use course::merchant::{CustomerKey, Environment, Revocation, Revoker, Snapshot};
use course::place::{Action, Command, Place};
use course::polar::{
    API_VERSION, Config, Delivery, Headers, LookupError, Polar, SecretFormat, WebhookVerifier,
};
use course::session::{Browser, Security, Write};
use course::store::{self, Access, Outcome, Release, Session};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection, PgPool};
use tokio::sync::Barrier;
use tracing::instrument::WithSubscriber;
use uuid::Uuid;

#[path = "support/cluster.rs"]
mod cluster;

use cluster::{DATABASE, TestResult, options, pool};

#[derive(Clone, Default)]
struct Warnings(Arc<Mutex<Vec<u8>>>);

impl Warnings {
    fn subscriber(&self) -> impl tracing::Subscriber + Send + Sync + 'static {
        let warnings = self.clone();
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::WARN)
            .with_ansi(false)
            .with_writer(move || warnings.clone())
            .finish()
    }

    fn text(&self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.0.lock().unwrap().clone())
    }
}

impl std::io::Write for Warnings {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

const EDITION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const UNKNOWN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [directory] = args.as_slice() else {
        eprintln!("usage: course-db-test SOCKET-DIRECTORY");
        return ExitCode::from(2);
    };
    let result = (|| -> TestResult {
        let directory = cluster::private_cluster(Path::new(directory))?;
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

async fn run(directory: &Path) -> TestResult {
    let (mut admin, owner, web) = cluster::create(directory).await?;
    let jobs = pool(directory, "course_jobs").await?;

    journal_rows_are_owner_only(directory, &owner, &web).await?;
    reader_journey(&owner, &web).await?;
    journal_journey(&owner, &web, &jobs, &mut admin).await?;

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
    login_sessions(&owner, &web).await?;
    login_limits(&owner, &web).await?;
    proof_mail_has_its_own_allowance(&owner, &web).await?;
    enrollment(&owner, &web, &jobs).await?;
    registration_budget(&jobs).await?;
    closed_account_rejects_pending_subscription(&owner, &web, &jobs).await?;
    retention_boundary_applies_without_a_sweep(&owner, &web, &jobs).await?;
    removal_replay_preserves_later_writing(&owner).await?;
    entry_replay_preserves_other_and_later_writing(&owner).await?;
    account_replay_erases_only_records_at_the_cutoff(&owner).await?;
    Ok(())
}

#[derive(Clone, Default)]
struct RecordedMail {
    deliveries: Arc<Mutex<Vec<(String, String)>>>,
}

impl RecordedMail {
    fn code(&self, mailbox: &str) -> String {
        self.deliveries
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(|(to, code)| (to == mailbox).then(|| code.clone()))
            .expect("the fixture mailbox must receive a code")
    }

    fn count(&self) -> usize {
        self.deliveries.lock().unwrap().len()
    }
}

impl Sender for RecordedMail {
    async fn send(&self, mail: &CodeMail<'_>) -> Result<(), DeliveryFailure> {
        self.deliveries
            .lock()
            .unwrap()
            .push((mail.mailbox.to_owned(), mail.code.to_owned()));
        Ok(())
    }

    fn failed(&self, _: Uuid, _: DeliveryFailure) {
        panic!("the recording sender does not fail")
    }
}

struct TestPurchases {
    calls: AtomicUsize,
    terms: AtomicUsize,
    key: CustomerKey,
}

impl TestPurchases {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            terms: AtomicUsize::new(usize::MAX),
            key: CustomerKey {
                seller: POLAR_SELLER.parse().unwrap(),
                customer: POLAR_CUSTOMER.parse().unwrap(),
            },
        }
    }
}

impl Purchases for TestPurchases {
    async fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        match (self.terms.load(Ordering::Relaxed), mailbox) {
            (usize::MAX, _) => Err(LookupError::Unavailable),
            (0..=3, "fixture@example.invalid") => {
                let terms = self.terms.load(Ordering::Relaxed) as u8;
                polar_fixture(self.key, terms, now).map(Some)
            }
            _ => Ok(None),
        }
    }
}

const COURSE_ORIGIN: &str = "https://course.example.invalid";

fn form(browser: &Browser) -> Write<'_> {
    Write {
        handle: &browser.handle,
        form_token: &browser.form_token,
        origin: Some(COURSE_ORIGIN),
    }
}

async fn login_sessions(owner: &PgPool, web: &PgPool) -> TestResult {
    let existing = member(owner, 12).await?;
    let purchases = TestPurchases::new();
    let mail = RecordedMail::default();
    let security = Security::new([67; 32], COURSE_ORIGIN).unwrap();
    let now = || utc("2026-12-18T20:00:00Z");
    sqlx::query("UPDATE members SET verified_until = NULL, confirmed_lapse = $2 WHERE id = $1")
        .bind(existing.member_id)
        .bind(now())
        .execute(owner)
        .await?;
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let browser = security.challenge()?;
    let other = security.challenge()?;
    let address = "fixture-12@example.invalid";
    let reply = login
        .request(
            form(&browser),
            address,
            b"fixture returning",
            &purchases,
            &mail,
            &now,
        )
        .await;
    assert_eq!(
        reply,
        login
            .request(
                form(&other),
                "unknown@example.invalid",
                b"fixture unknown",
                &purchases,
                &mail,
                &now
            )
            .await,
        "an unavailable lookup must give the ordinary sign-in response"
    );
    assert_eq!(mail.count(), 1);
    let code = mail.code(address);
    let cross_origin = Write {
        origin: Some("https://elsewhere.example.invalid"),
        ..form(&browser)
    };
    assert!(
        login
            .complete(cross_origin, &code, &purchases, &now)
            .await?
            .is_none()
    );
    assert!(
        login
            .complete(form(&other), &code, &purchases, &now)
            .await?
            .is_none()
    );

    let (a, b) = tokio::join!(
        login.complete(form(&browser), &code, &purchases, &now),
        login.complete(form(&browser), &code, &purchases, &now),
    );
    let (a, b) = (a?, b?);
    assert_ne!(
        a.is_some(),
        b.is_some(),
        "exactly one concurrent submission must succeed"
    );
    let session = a.or(b).unwrap();
    assert!(session.handle != browser.handle);
    let signed_in = security
        .read(web, &session.handle, &now, false)
        .await?
        .unwrap();
    assert_eq!(
        store::read_access(web, &signed_in, &now).await?,
        Access::Lapsed
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions WHERE member_id = $1")
        .bind(existing.member_id)
        .fetch_one(owner)
        .await?;
    assert_eq!(count, 2, "one existing fixture session and one new session");
    assert_eq!(
        purchases.calls.load(Ordering::Relaxed),
        1,
        "returning owners sign in locally"
    );

    let no_origin = Write {
        origin: None,
        ..form(&session)
    };
    login
        .request_proof(no_origin, Proof::Export, b"fixture returning", &mail, &now)
        .await?;
    let code = mail.code(address);
    assert!(
        login
            .consume_proof(form(&session), Proof::Delete, &code, &now)
            .await?
            .is_none()
    );
    let (proved, tx) = login
        .consume_proof(form(&session), Proof::Export, &code, &now)
        .await?
        .expect("the code proves the requested action");
    assert_eq!(proved, existing.member_id);
    tx.rollback().await?;
    let (proved, tx) = login
        .consume_proof(form(&session), Proof::Export, &code, &now)
        .await?
        .expect("rolling back the action restores the proof");
    assert_eq!(proved, existing.member_id);
    tx.commit().await?;
    assert!(
        login
            .consume_proof(form(&session), Proof::Export, &code, &now)
            .await?
            .is_none()
    );

    login
        .request_proof(
            form(&session),
            Proof::Delete,
            b"fixture returning",
            &mail,
            &now,
        )
        .await?;
    let code = mail.code(address);
    let wrong = if code == "00000000" {
        "00000001"
    } else {
        "00000000"
    };
    for _ in 0..5 {
        assert!(
            login
                .consume_proof(form(&session), Proof::Delete, wrong, &now)
                .await?
                .is_none()
        );
    }
    assert!(
        login
            .consume_proof(form(&session), Proof::Delete, &code, &now)
            .await?
            .is_none(),
        "five rejected proof tries must exhaust the code without an action commit"
    );
    let other_member = member(owner, 14).await?;
    let occupied = "fixture-14@example.invalid";
    login
        .request_login_change(form(&session), occupied, b"fixture returning", &mail, &now)
        .await?;
    assert!(
        !login
            .change_login(
                form(&session),
                &mail.code(address),
                &mail.code(occupied),
                &now
            )
            .await?,
        "confirming both mailboxes cannot move a login onto another member"
    );
    assert!(
        security
            .read(web, &session.handle, &now, false)
            .await?
            .is_some()
    );
    let owner_of = |mailbox: &'static str| {
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM members WHERE login = $1")
            .bind(mailbox)
            .fetch_one(owner)
    };
    assert_eq!(owner_of(address).await?, existing.member_id);
    assert_eq!(owner_of(occupied).await?, other_member.member_id);
    let change_conflict: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM login_conflicts WHERE seller = $1 AND customer IS NULL AND mailbox = $2)",
    )
    .bind(purchases.key.seller)
    .bind(occupied)
    .fetch_one(owner)
    .await?;
    assert!(
        change_conflict,
        "a mailbox change collision requires private resolution"
    );
    let after_idle = || now() + TimeDelta::minutes(30);
    let just_before_idle = || now() + TimeDelta::minutes(29);
    assert!(
        security
            .read(web, &session.handle, &just_before_idle, false)
            .await?
            .is_some()
    );
    assert!(
        security
            .read(web, &session.handle, &after_idle, false)
            .await?
            .is_none()
    );
    assert!(security.logout(web, form(&session), &now).await?);
    assert!(
        security
            .read(web, &session.handle, &now, false)
            .await?
            .is_none()
    );
    assert_revision(owner, &existing, 0).await?;
    println!(
        "single-use login, browser and origin binding, proof scope, idle expiry, and logout passed"
    );
    Ok(())
}

async fn proof_mail_has_its_own_allowance(owner: &PgPool, web: &PgPool) -> TestResult {
    let existing = member(owner, 95).await?;
    member(owner, 96).await?;
    let mail = RecordedMail::default();
    let purchases = TestPurchases::new();
    let security = Security::new([95; 32], COURSE_ORIGIN).unwrap();
    let now = || utc("2026-12-18T20:00:00Z");
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?
    .with_sender_budget(SenderBudget {
        sign_in: NonZeroU16::new(1).unwrap(),
        account: NonZeroU16::new(2).unwrap(),
    });
    let address = "fixture-95@example.invalid";
    let browser = security.challenge()?;
    login
        .request(form(&browser), address, b"course", &purchases, &mail, &now)
        .await;
    let session = login
        .complete(form(&browser), &mail.code(address), &purchases, &now)
        .await?
        .expect("sign in within its allowance");
    let other = security.challenge()?;
    login
        .request(
            form(&other),
            "fixture-96@example.invalid",
            b"course",
            &purchases,
            &mail,
            &now,
        )
        .await;
    assert_eq!(mail.count(), 1, "the shared public allowance is spent");
    login
        .request_proof(form(&session), Proof::Export, b"course", &mail, &now)
        .await?;
    assert_eq!(mail.count(), 2, "an owner still receives their proof");
    let (member, transaction) = login
        .consume_proof(form(&session), Proof::Export, &mail.code(address), &now)
        .await?
        .expect("verify the owner proof");
    assert_eq!(member, existing.member_id);
    transaction.rollback().await?;
    println!("sign-in limits left the independent owner proof allowance available");
    Ok(())
}

async fn login_limits(owner: &PgPool, web: &PgPool) -> TestResult {
    member(owner, 13).await?;
    let purchases = TestPurchases::new();
    let mail = RecordedMail::default();
    let security = Security::new([68; 32], COURSE_ORIGIN).unwrap();
    let now = || utc("2026-12-18T20:00:00Z");
    let later = || now() + TimeDelta::minutes(1);
    let expired = || now() + TimeDelta::minutes(10);
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let browser = security.challenge()?;
    let address = "fixture-13@example.invalid";

    login
        .request(
            form(&browser),
            address,
            b"fixture expiry",
            &purchases,
            &mail,
            &now,
        )
        .await;
    let code = mail.code(address);
    assert!(
        login
            .complete(form(&browser), &code, &purchases, &expired)
            .await?
            .is_none()
    );
    login
        .request(
            form(&browser),
            address,
            b"fixture expiry",
            &purchases,
            &mail,
            &expired,
        )
        .await;
    let old = mail.code(address);
    login
        .request(
            form(&browser),
            address,
            b"fixture expiry",
            &purchases,
            &mail,
            &expired,
        )
        .await;
    let fresh = mail.code(address);
    assert!(
        login
            .complete(form(&browser), &old, &purchases, &expired)
            .await?
            .is_none()
    );
    for _ in 0..4 {
        assert!(
            login
                .complete(form(&browser), "", &purchases, &expired)
                .await?
                .is_none()
        );
    }
    assert!(
        login
            .complete(form(&browser), &fresh, &purchases, &expired)
            .await?
            .is_none()
    );

    let new_device = security.challenge()?;
    login
        .request(
            form(&new_device),
            address,
            b"fixture expiry",
            &purchases,
            &mail,
            &expired,
        )
        .await;
    let new_session = login
        .complete(form(&new_device), &mail.code(address), &purchases, &expired)
        .await?
        .expect("a new request recovers from lost or late mail");
    for tick in 1..36 {
        let active = || expired() + TimeDelta::minutes(20 * tick);
        assert!(
            security
                .read(web, &new_session.handle, &active, true)
                .await?
                .is_some()
        );
    }
    let at_absolute = || expired() + TimeDelta::hours(12);
    assert!(
        security
            .read(web, &new_session.handle, &at_absolute, true)
            .await?
            .is_none()
    );

    for _ in 0..6 {
        let unknown = security.challenge()?;
        login
            .request(
                form(&unknown),
                "rate-miss@example.invalid",
                b"fixture destination",
                &purchases,
                &mail,
                &now,
            )
            .await;
    }
    assert_eq!(
        purchases.calls.load(Ordering::Relaxed),
        5,
        "a miss is charged to its destination"
    );
    let unknown = security.challenge()?;
    for index in 0..6 {
        let address = format!("unknown-{index}@example.invalid");
        login
            .request(
                form(&unknown),
                &address,
                b"fixture challenge",
                &purchases,
                &mail,
                &now,
            )
            .await;
    }
    assert_eq!(
        purchases.calls.load(Ordering::Relaxed),
        10,
        "a miss is charged to its challenge"
    );
    for index in 0..21 {
        let unknown = security.challenge()?;
        let address = format!("another-{index}@example.invalid");
        login
            .request(
                form(&unknown),
                &address,
                b"fixture sender",
                &purchases,
                &mail,
                &later,
            )
            .await;
    }
    assert_eq!(
        purchases.calls.load(Ordering::Relaxed),
        30,
        "a miss is charged to its sender"
    );
    println!(
        "resend, expiry, attempt and request limits, mail recovery, and absolute session expiry passed"
    );
    Ok(())
}

struct NoticeDuringLookup<'a> {
    purchases: &'a TestPurchases,
    queue: &'a Queue,
}

impl Purchases for NoticeDuringLookup<'_> {
    async fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        let reply = self.purchases.exact(mailbox, now).await;
        let notice = signed_notice("notice-during-enrollment", now)
            .unwrap()
            .verify(now)
            .unwrap();
        assert!(self.queue.accept(notice).await.unwrap());
        reply
    }
}

async fn enrollment(owner: &PgPool, web: &PgPool, jobs: &PgPool) -> TestResult {
    // The grant tests use this invented buyer first. Clear their membership
    // so the enrollment cases exercise the same purchase from first use.
    sqlx::query("DELETE FROM members WHERE seller = $1 AND customer = $2")
        .bind(POLAR_SELLER)
        .bind(POLAR_CUSTOMER)
        .execute(owner)
        .await?;
    let purchases = TestPurchases::new();
    purchases.terms.store(1, Ordering::Relaxed);
    let mail = RecordedMail::default();
    let security = Security::new([63; 32], COURSE_ORIGIN).unwrap();
    let now = || utc("2026-12-18T20:00:00Z");
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let a = security.challenge()?;
    let b = security.challenge()?;
    let address = "fixture@example.invalid";
    login
        .request(
            form(&a),
            "fixture+alias@example.invalid",
            b"fixture exact",
            &purchases,
            &mail,
            &now,
        )
        .await;
    assert_eq!(mail.count(), 0, "an alias does not identify a purchase");
    login
        .request(
            form(&a),
            " fixture@example.invalid ",
            b"fixture exact",
            &purchases,
            &mail,
            &now,
        )
        .await;
    let first = mail.code(address);
    purchases.terms.store(0, Ordering::Relaxed);
    assert!(
        login
            .complete(form(&a), &first, &purchases, &now)
            .await?
            .is_none()
    );
    purchases.terms.store(1, Ordering::Relaxed);
    // Another customer takes the mailbox after the registration code was sent.
    let occupied = member(owner, 15).await?;
    sqlx::query("UPDATE members SET login = $2 WHERE id = $1")
        .bind(occupied.member_id)
        .bind(address)
        .execute(owner)
        .await?;
    assert!(
        login
            .complete(form(&a), &first, &purchases, &now)
            .await?
            .is_none(),
        "the registration must not sign in as the other mailbox owner"
    );
    let conflict: Option<String> = sqlx::query_scalar(
        "DELETE FROM login_conflicts
         WHERE seller = $1 AND customer = $2 AND mailbox = $3 RETURNING mailbox",
    )
    .bind(purchases.key.seller)
    .bind(purchases.key.customer)
    .bind(address)
    .fetch_optional(owner)
    .await?;
    assert_eq!(
        conflict.as_deref(),
        Some(address),
        "a registration collision requires private resolution"
    );
    sqlx::query("DELETE FROM members WHERE id = $1")
        .bind(occupied.member_id)
        .execute(owner)
        .await?;

    login
        .request(form(&a), address, b"fixture exact", &purchases, &mail, &now)
        .await;
    let code_a = mail.code(address);
    let cadence = Cadence::new(
        TimeDelta::hours(1),
        TimeDelta::seconds(10),
        TimeDelta::minutes(10),
        CallBudget::new(TimeDelta::minutes(1), 1024, 64).unwrap(),
    )
    .unwrap();
    let queue = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    queue.schedule(purchases.key, now()).await?;
    let lease = queue
        .claim(now(), TimeDelta::seconds(10), 32)
        .await?
        .into_iter()
        .find(|lease| lease.key() == purchases.key)
        .expect("the unbound customer has a due refresh");
    assert!(
        queue
            .finish(&lease, polar_fixture(purchases.key, 1, now()), &now)
            .await?
    );
    let lookups = purchases.calls.load(Ordering::Relaxed);
    login
        .request(form(&b), address, b"fixture exact", &purchases, &mail, &now)
        .await;
    let code_b = mail.code(address);
    assert_eq!(
        purchases.calls.load(Ordering::Relaxed),
        lookups,
        "the current verified invitation supplies the recorded mailbox"
    );

    let racing = NoticeDuringLookup {
        purchases: &purchases,
        queue: &queue,
    };
    assert!(
        login
            .complete(form(&a), &code_a, &racing, &now)
            .await?
            .is_none(),
        "a notice received during verification must prevent a stale grant"
    );
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pending_login WHERE seller = $1 AND customer = $2)",
    )
    .bind(purchases.key.seller)
    .bind(purchases.key.customer)
    .fetch_one(owner)
    .await?;
    assert!(
        !pending,
        "a verified notice invalidates pending invitation evidence"
    );

    let (a, b) = tokio::join!(
        login.complete(form(&a), &code_a, &purchases, &now),
        login.complete(form(&b), &code_b, &purchases, &now),
    );
    let a = a?.expect("the first browser can register without a receipt");
    let b = b?.expect("the second verified browser can sign in to the same account");
    let a_session = security.read(web, &a.handle, &now, false).await?.unwrap();
    let b_session = security.read(web, &b.handle, &now, false).await?.unwrap();
    assert_eq!(a_session.member_id, b_session.member_id);
    assert!(matches!(
        store::read_access(web, &a_session, &now).await?,
        Access::Available(_)
    ));

    let new_address = "new-fixture@example.invalid";
    let expired = member(owner, 97).await?;
    sqlx::query(
        "UPDATE members SET login = $2, verified_until = NULL, confirmed_lapse = $3 WHERE id = $1",
    )
    .bind(expired.member_id)
    .bind(new_address)
    .bind(now() - TimeDelta::days(370))
    .execute(owner)
    .await?;
    login
        .request_login_change(form(&a), new_address, b"fixture exact", &mail, &now)
        .await?;
    let old_code = mail.code(address);
    let new_code = mail.code(new_address);
    assert!(!login.change_login(form(&a), &old_code, "", &now).await?);
    assert!(
        login
            .change_login(form(&a), &old_code, &new_code, &now)
            .await?
    );
    assert!(security.read(web, &a.handle, &now, false).await?.is_none());
    assert!(security.read(web, &b.handle, &now, false).await?.is_none());
    let saved: (String, String) =
        sqlx::query_as("SELECT login, customer FROM members WHERE id = $1")
            .bind(a_session.member_id)
            .fetch_one(owner)
            .await?;
    assert_eq!(saved, (new_address.to_owned(), POLAR_CUSTOMER.to_owned()));
    assert!(
        !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM members WHERE id = $1)")
            .bind(expired.member_id)
            .fetch_one(owner)
            .await?
    );
    let other = security.challenge()?;
    let deliveries = mail.count();
    login
        .request(
            form(&other),
            address,
            b"fixture exact",
            &purchases,
            &mail,
            &now,
        )
        .await;
    assert_eq!(
        mail.count(),
        deliveries,
        "billing still uses the former login address"
    );
    let conflict: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM login_conflicts WHERE seller = $1 AND customer = $2 AND mailbox = $3)",
    ).bind(purchases.key.seller).bind(purchases.key.customer).bind(address).fetch_one(owner).await?;
    assert!(
        conflict,
        "a customer already bound to another login requires private resolution"
    );
    assert_revision(owner, &a_session, 0).await?;
    println!("first registration rechecked the purchase and concurrent enrollment converged");
    Ok(())
}

struct DelayedRevocation(AtomicUsize);

impl Revoker for DelayedRevocation {
    async fn revoke(
        &self,
        subscription: Uuid,
        _requested_at: DateTime<Utc>,
    ) -> Result<Revocation, LookupError> {
        assert_eq!(subscription, FIRST_SUBSCRIPTION.parse::<Uuid>().unwrap());
        Ok(if self.0.fetch_add(1, Ordering::Relaxed) == 0 {
            Revocation::Pending
        } else {
            Revocation::Confirmed {
                further_charges: vec![SECOND_ORDER.parse().unwrap()],
            }
        })
    }
}

async fn closed_account_rejects_pending_subscription(
    owner: &PgPool,
    web: &PgPool,
    jobs: &PgPool,
) -> TestResult {
    let now = || utc("2026-12-18T21:00:00Z");
    let purchases = TestPurchases::new();
    let cadence = Cadence::new(
        TimeDelta::hours(1),
        TimeDelta::seconds(10),
        TimeDelta::minutes(10),
        CallBudget::new(TimeDelta::minutes(1), 1024, 64).unwrap(),
    )
    .unwrap();
    let queue = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    let security = Security::new([83; 32], COURSE_ORIGIN).unwrap();
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;

    let challenge = security.challenge()?;
    let mail = RecordedMail::default();
    let owner_address = "new-fixture@example.invalid";
    login
        .request(
            form(&challenge),
            owner_address,
            b"fixture closure",
            &purchases,
            &mail,
            &now,
        )
        .await;
    let browser = login
        .complete(
            form(&challenge),
            &mail.code(owner_address),
            &purchases,
            &now,
        )
        .await?
        .expect("an existing owner can sign in during an outage");
    let session = security
        .read(web, &browser.handle, &now, false)
        .await?
        .unwrap();
    let lessons = [lesson(1)];
    let release = Release::new(EDITION, &lessons).unwrap();
    let Outcome::Changed(place) = store::apply(
        web,
        &session,
        command(0, 1, Action::Begin(chrono_tz::UTC)),
        Some(&release),
        &now,
    )
    .await?
    else {
        return Err("the owner could not open lesson one before lapse".into());
    };
    for terms in [0, 1] {
        queue.schedule(purchases.key, now()).await?;
        let lease = queue
            .claim(now(), TimeDelta::seconds(60), 32)
            .await?
            .into_iter()
            .find(|lease| lease.key() == purchases.key)
            .unwrap();
        assert!(
            queue
                .finish(&lease, polar_fixture(purchases.key, terms, now()), &now)
                .await?
        );
        if terms == 0 {
            assert_eq!(
                store::read_access(web, &session, &now).await?,
                Access::Lapsed
            );
        }
    }
    assert_eq!(
        store::read_access(web, &session, &now).await?,
        Access::Available(place)
    );

    queue.schedule(purchases.key, now()).await?;
    let stale = queue
        .claim(now(), TimeDelta::seconds(60), 32)
        .await?
        .into_iter()
        .find(|lease| lease.key() == purchases.key)
        .unwrap();
    login
        .request_proof(
            form(&browser),
            Proof::Close,
            b"fixture closure",
            &mail,
            &now,
        )
        .await?;
    let code = mail.code(owner_address);
    assert!(!account::close(&login, form(&browser), &code, false, &now).await?);
    assert!(account::close(&login, form(&browser), &code, true, &now).await?);
    assert!(
        !queue
            .finish(&stale, polar_fixture(purchases.key, 1, now()), &now)
            .await?
    );
    assert!(!account::close(&login, form(&browser), &code, true, &now).await?);
    assert!(
        security
            .read(web, &browser.handle, &now, false)
            .await?
            .is_none()
    );
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pending_revoke WHERE subscription_ref = $1)",
    )
    .bind(FIRST_SUBSCRIPTION)
    .fetch_one(owner)
    .await?;
    assert!(
        pending,
        "closure must keep a subscription pending during the outage"
    );

    // The merchant is reachable again, but still reports the old term as active.
    purchases.terms.store(1, Ordering::Relaxed);
    let browser = security.challenge()?;
    let mail = RecordedMail::default();
    let address = "fixture@example.invalid";
    login
        .request(
            form(&browser),
            address,
            b"fixture reopened account",
            &purchases,
            &mail,
            &now,
        )
        .await;
    assert_eq!(
        mail.count(),
        0,
        "a grant awaiting revocation cannot send a registration code"
    );
    let recreated: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM members WHERE seller = $1 AND customer = $2)",
    )
    .bind(POLAR_SELLER)
    .bind(POLAR_CUSTOMER)
    .fetch_one(owner)
    .await?;
    assert!(!recreated, "the erased membership must stay erased");

    let merchant = DelayedRevocation(AtomicUsize::new(0));
    let warnings = Warnings::default();
    assert!(
        queue
            .revoke_once(&merchant, &now)
            .with_subscriber(warnings.subscriber())
            .await?
    );
    let warning = warnings.text()?;
    assert!(
        warning.contains("course subscription revocation will retry")
            && warning.contains("attempt=1")
            && warning.contains("kind=\"pending\""),
        "pending revocation must report its attempt and cause: {warning}"
    );
    assert!(!warning.contains(FIRST_SUBSCRIPTION));
    assert!(!queue.revoke_once(&merchant, &now).await?);
    let retry = || now() + TimeDelta::minutes(3);
    queue
        .schedule(purchases.key, retry() - TimeDelta::days(1))
        .await?;
    let in_flight = queue
        .claim(retry(), TimeDelta::seconds(60), 32)
        .await?
        .into_iter()
        .find(|lease| lease.key() == purchases.key)
        .unwrap();
    let prior_purchase = polar_fixture(purchases.key, 1, retry())?;
    assert!(queue.revoke_once(&merchant, &retry).await?);
    assert!(
        !queue.finish(&in_flight, Ok(prior_purchase), &retry).await?,
        "a confirmed revocation must fence out a purchase refresh already in flight"
    );
    let invited: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pending_login WHERE seller = $1 AND customer = $2)",
    )
    .bind(purchases.key.seller)
    .bind(purchases.key.customer)
    .fetch_one(owner)
    .await?;
    assert!(
        !invited,
        "an old purchase refresh must not restore a pending invitation"
    );
    let fresh = queue
        .claim(retry(), TimeDelta::seconds(60), 32)
        .await?
        .into_iter()
        .find(|lease| lease.key() == purchases.key)
        .expect("a discarded refresh must release its lease immediately");
    assert!(
        queue
            .finish(&fresh, polar_fixture(purchases.key, 0, retry()), &retry)
            .await?
    );
    let queued = sqlx::query_scalar::<_, String>("SELECT subscription_ref FROM pending_revoke")
        .fetch_optional(owner)
        .await?;
    assert!(
        queued.is_none(),
        "confirmed termination must discard the reference"
    );
    let order: Uuid = sqlx::query_scalar("SELECT order_ref FROM course_refund_review")
        .fetch_one(owner)
        .await?;
    assert_eq!(order, SECOND_ORDER.parse::<Uuid>().unwrap());

    purchases.terms.store(2, Ordering::Relaxed);
    let browser = security.challenge()?;
    login
        .request(
            form(&browser),
            address,
            b"fixture next purchase",
            &purchases,
            &mail,
            &retry,
        )
        .await;
    let fresh = login
        .complete(form(&browser), &mail.code(address), &purchases, &retry)
        .await?
        .expect("a new qualifying purchase can create a new account");
    let fresh = security
        .read(web, &fresh.handle, &retry, false)
        .await?
        .unwrap();
    assert_ne!(fresh.member_id, session.member_id);
    assert_eq!(
        store::read_place(web, &fresh, &retry).await?,
        Some(Place::default())
    );
    sqlx::query(
        "UPDATE members SET login = $2, verified_until = NULL, confirmed_lapse = $3 WHERE id = $1",
    )
    .bind(fresh.member_id)
    .bind("expired-login@example.invalid")
    .bind(utc("2025-12-18T21:03:00Z"))
    .execute(owner)
    .await?;
    assert_eq!(
        store::read_access(web, &fresh, &retry).await?,
        Access::SignedOut
    );
    let expired_mailbox =
        member_for(owner, 98, POLAR_SELLER, &Uuid::from_u128(9800).to_string()).await?;
    sqlx::query(
        "UPDATE members SET login = $2, verified_until = NULL, confirmed_lapse = $3 WHERE id = $1",
    )
    .bind(expired_mailbox.member_id)
    .bind(address)
    .bind(retry() - TimeDelta::days(370))
    .execute(owner)
    .await?;
    let browser = security.challenge()?;
    login
        .request(
            form(&browser),
            address,
            b"fixture return after expiry",
            &purchases,
            &mail,
            &retry,
        )
        .await;
    let returned = login
        .complete(form(&browser), &mail.code(address), &purchases, &retry)
        .await?
        .expect("verified purchase evidence can start a new record after expiry");
    let returned = security
        .read(web, &returned.handle, &retry, false)
        .await?
        .unwrap();
    assert_ne!(returned.member_id, fresh.member_id);
    for expired in [fresh.member_id, expired_mailbox.member_id] {
        assert!(
            !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM members WHERE id = $1)")
                .bind(expired)
                .fetch_one(owner)
                .await?
        );
    }
    assert_eq!(
        store::read_place(web, &returned, &retry).await?,
        Some(Place::default())
    );
    println!(
        "confirmed lapse, return, closure, stale grants, delayed termination, and fresh enrollment passed"
    );
    Ok(())
}

async fn retention_boundary_applies_without_a_sweep(
    owner: &PgPool,
    web: &PgPool,
    jobs: &PgPool,
) -> TestResult {
    let member_id = member(owner, 88).await?.member_id;
    let lapse = utc("2028-02-29T23:59:59.125678Z");
    let deadline = account::retention_deadline(lapse).unwrap();
    let (sql_deadline, incarnation): (DateTime<Utc>, Uuid) = sqlx::query_as(
        "UPDATE members SET verified_until = NULL, confirmed_lapse = $2 WHERE id = $1
         RETURNING course_retention_deadline(confirmed_lapse), removal_incarnation",
    )
    .bind(member_id)
    .bind(lapse)
    .fetch_one(owner)
    .await?;
    assert_eq!(deadline, utc("2029-02-28T23:59:59.125678Z"));
    assert_eq!(
        sql_deadline, deadline,
        "SQL and Rust leap-day deadlines differ"
    );

    let before = || deadline - TimeDelta::microseconds(1);
    let at = || deadline;
    let purchases = TestPurchases::new();
    let security = Security::new([88; 32], COURSE_ORIGIN).unwrap();
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let mail = RecordedMail::default();
    let address = "fixture-88@example.invalid";
    let challenge = security.challenge()?;
    login
        .request(
            form(&challenge),
            address,
            b"fixture leap-day retention",
            &purchases,
            &mail,
            &before,
        )
        .await;
    let browser = login
        .complete(form(&challenge), &mail.code(address), &purchases, &before)
        .await?
        .expect("an owner can sign in one microsecond before the deadline");
    let session = security
        .read(web, &browser.handle, &before, false)
        .await?
        .expect("the session must be readable before the deadline");
    assert_eq!(session.member_id, member_id);
    assert!(
        security
            .read(web, &browser.handle, &before, true)
            .await?
            .is_some()
    );
    assert_eq!(
        store::read_access(web, &session, &before).await?,
        Access::Lapsed
    );
    assert!(
        course::journal::index(web, &session, &before)
            .await?
            .is_some()
    );
    let pending = security.challenge()?;
    login
        .request(
            form(&pending),
            address,
            b"fixture leap-day retention",
            &purchases,
            &mail,
            &before,
        )
        .await;
    assert_eq!(
        mail.count(),
        2,
        "owner sign-in must work until the deadline"
    );
    assert!(
        login
            .complete(form(&pending), &mail.code(address), &purchases, &at)
            .await?
            .is_none(),
        "a code requested before the deadline must stop working at the deadline"
    );
    let expired = security.challenge()?;
    login
        .request(
            form(&expired),
            address,
            b"fixture leap-day retention",
            &purchases,
            &mail,
            &at,
        )
        .await;
    assert_eq!(
        mail.count(),
        2,
        "an expired owner must not get a sign-in code"
    );
    assert_eq!(purchases.calls.load(Ordering::Relaxed), 1);
    for renew_idle in [false, true] {
        assert!(
            security
                .read(web, &browser.handle, &at, renew_idle)
                .await?
                .is_none()
        );
    }
    assert_eq!(
        store::read_access(web, &session, &at).await?,
        Access::SignedOut
    );
    assert!(course::journal::index(web, &session, &at).await?.is_none());
    for (time, erased) in [(before(), false), (deadline, true), (deadline, false)] {
        let removed: bool = sqlx::query_scalar("SELECT expire_course_member($1, $2)")
            .bind(member_id)
            .bind(time)
            .fetch_one(jobs)
            .await?;
        assert_eq!(removed, erased);
    }
    let count = course::removal::ledger(owner)
        .await?
        .iter()
        .filter(|marker| marker.incarnation == incarnation && marker.scope == "account")
        .count();
    assert_eq!(count, 1, "expiry must write exactly one account removal");
    println!(
        "retention access and owner recovery stopped at the exact leap-day deadline before expiry cleanup"
    );
    Ok(())
}

async fn removal_replay_preserves_later_writing(owner: &PgPool) -> TestResult {
    use course::removal::{self, Marker};

    let member = member(owner, 87).await?;
    let incarnation: Uuid = sqlx::query_scalar(
        "INSERT INTO journal_state (member_id, generation) VALUES ($1, 3) RETURNING incarnation",
    )
    .bind(member.member_id)
    .fetch_one(owner)
    .await?;
    sqlx::query(
        "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, generation, body)
         VALUES ($1, 1, CURRENT_TIMESTAMP, 1, 2, 'erased'),
                ($1, 2, CURRENT_TIMESTAMP, 1, 3, 'later entry')",
    )
    .bind(member.member_id)
    .execute(owner)
    .await?;
    let markers = [Marker {
        id: 1,
        incarnation,
        scope: "journal".into(),
        lesson: None,
        generation_cutoff: 2,
    }];
    for _ in 0..2 {
        removal::replay(owner, &markers).await?;
        let bodies: Vec<String> = sqlx::query_scalar(
            "SELECT body FROM journal_entries WHERE member_id = $1 ORDER BY lesson",
        )
        .bind(member.member_id)
        .fetch_all(owner)
        .await?;
        assert_eq!(bodies, ["later entry"]);
    }
    println!("removal replay was repeatable and preserved later writing");
    Ok(())
}

async fn entry_replay_preserves_other_and_later_writing(owner: &PgPool) -> TestResult {
    use course::removal::{self, Marker};

    let member = member(owner, 91).await?;
    let incarnation: Uuid = sqlx::query_scalar(
        "INSERT INTO journal_state (member_id, generation) VALUES ($1, 2) RETURNING incarnation",
    )
    .bind(member.member_id)
    .fetch_one(owner)
    .await?;
    sqlx::query(
        "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, generation, body)
         VALUES ($1, 1, CURRENT_TIMESTAMP, 1, 2, 'erased'),
                ($1, 2, CURRENT_TIMESTAMP, 1, 2, 'other lesson')",
    )
    .bind(member.member_id)
    .execute(owner)
    .await?;
    let markers = [Marker {
        id: 1,
        incarnation,
        scope: "entry".into(),
        lesson: Some(1),
        generation_cutoff: 2,
    }];
    removal::replay(owner, &markers).await?;
    let remaining: Vec<(i64, String)> = sqlx::query_as(
        "SELECT lesson, body FROM journal_entries WHERE member_id = $1 ORDER BY lesson",
    )
    .bind(member.member_id)
    .fetch_all(owner)
    .await?;
    assert_eq!(remaining, [(2, "other lesson".into())]);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT generation FROM journal_state WHERE member_id = $1")
            .bind(member.member_id)
            .fetch_one(owner)
            .await?,
        3
    );
    sqlx::query(
        "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, generation, body)
         SELECT member_id, 1, CURRENT_TIMESTAMP, 1, generation, 'later entry'
         FROM journal_state WHERE member_id = $1",
    )
    .bind(member.member_id)
    .execute(owner)
    .await?;
    for _ in 0..2 {
        removal::replay(owner, &markers).await?;
        let entries: Vec<(i64, String)> = sqlx::query_as(
            "SELECT lesson, body FROM journal_entries WHERE member_id = $1 ORDER BY lesson",
        )
        .bind(member.member_id)
        .fetch_all(owner)
        .await?;
        assert_eq!(
            entries,
            [(1, "later entry".into()), (2, "other lesson".into())]
        );
    }
    println!("entry replay erased only the old version of the marked lesson");
    Ok(())
}

async fn account_replay_erases_only_records_at_the_cutoff(owner: &PgPool) -> TestResult {
    use course::removal::{self, Marker};

    let seller = Uuid::from_u128(89).to_string();
    let customer = Uuid::from_u128(90).to_string();
    let erased = member_for(owner, 89, &seller, &customer).await?;
    let kept = member(owner, 90).await?;
    sqlx::query("INSERT INTO journal_state (member_id, generation) VALUES ($1, 2)")
        .bind(kept.member_id)
        .execute(owner)
        .await?;
    let ids = [erased.member_id, kept.member_id];
    let incarnations: Vec<Uuid> =
        sqlx::query_scalar("SELECT removal_incarnation FROM members WHERE id = ANY($1)")
            .bind(&ids[..])
            .fetch_all(owner)
            .await?;

    // Capture real closure markers, then return to the rows a backup would hold.
    let mut closure = owner.begin().await?;
    for id in ids {
        assert!(
            sqlx::query_scalar::<_, bool>("SELECT close_course_member($1, CURRENT_TIMESTAMP)")
                .bind(id)
                .fetch_one(&mut *closure)
                .await?
        );
    }
    let markers: Vec<Marker> = sqlx::query_as(
        "SELECT id, incarnation, scope, lesson, generation_cutoff
         FROM course_removals WHERE scope = 'account' AND incarnation = ANY($1) ORDER BY id",
    )
    .bind(&incarnations)
    .fetch_all(&mut *closure)
    .await?;
    assert_eq!(
        markers
            .iter()
            .map(|marker| marker.generation_cutoff)
            .collect::<Vec<_>>(),
        [0, 2]
    );
    closure.rollback().await?;

    sqlx::query("UPDATE journal_state SET generation = 3 WHERE member_id = $1")
        .bind(kept.member_id)
        .execute(owner)
        .await?;
    sqlx::query(
        "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, generation, body)
         VALUES ($1, 1, CURRENT_TIMESTAMP, 1, 3, 'later writing')",
    )
    .bind(kept.member_id)
    .execute(owner)
    .await?;

    for pass in 0..=2 {
        if pass > 0 {
            removal::replay(owner, &markers).await?;
        }
        let present: (bool, bool, bool) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM members WHERE id = $1),
                    EXISTS(SELECT 1 FROM sessions WHERE member_id = $1),
                    EXISTS(SELECT 1 FROM refresh WHERE seller = $2 AND customer = $3)",
        )
        .bind(erased.member_id)
        .bind(&seller)
        .bind(&customer)
        .fetch_one(owner)
        .await?;
        let expected = pass == 0;
        assert_eq!(present, (expected, expected, expected));
        assert_eq!(
            sqlx::query_scalar::<_, String>(
                "SELECT body FROM journal_entries WHERE member_id = $1"
            )
            .bind(kept.member_id)
            .fetch_one(owner)
            .await?,
            "later writing"
        );
    }
    println!(
        "account replay twice purged the account, sessions, and refresh while preserving later writing"
    );
    Ok(())
}

async fn registration_budget(jobs: &PgPool) -> TestResult {
    // Start after the earlier workers' reservations have expired.
    let now: DateTime<Utc> =
        sqlx::query_scalar("SELECT COALESCE(max(expires_at), $1) FROM course_call_reservation")
            .bind(utc("2026-12-19T20:00:00Z"))
            .fetch_one(jobs)
            .await?;
    let window = TimeDelta::minutes(1);
    let cadence = Cadence::new(
        TimeDelta::hours(1),
        TimeDelta::seconds(10),
        TimeDelta::minutes(10),
        CallBudget::new(window, 64, 32).unwrap(),
    )
    .unwrap();
    let queue = Queue::initialize(jobs.clone(), Environment::Sandbox, cadence).await?;
    let polar = Polar::new(polar_config(POLAR_SELLER.parse()?), "fixture-token").unwrap();
    let registration = queue.registration(&polar);
    // The address decoder rejects an empty mailbox without using the network.
    assert!(registration.exact("", now).await?.is_none());
    assert!(registration.exact("", now).await?.is_none());
    let expires = now + TimeDelta::seconds(60) + window;
    for at in [now, expires - TimeDelta::seconds(1)] {
        assert!(
            matches!(
                registration.exact("", at).await,
                Err(LookupError::Unavailable)
            ),
            "registration must refuse a lookup while the shared budget is full"
        );
    }
    assert!(registration.exact("", expires).await?.is_none());
    println!("registration shared the merchant call cap and recovered after reservation expiry");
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

fn polar_config(seller: Uuid) -> Config {
    Config::new(
        Environment::Sandbox,
        seller,
        "10000000-0000-4000-8000-000000000003".parse().unwrap(),
        "10000000-0000-4000-8000-000000000004".parse().unwrap(),
        "10000000-0000-4000-8000-000000000006".parse().unwrap(),
        None,
    )
    .unwrap()
}

fn polar_fixture(key: CustomerKey, terms: u8, now: DateTime<Utc>) -> Result<Snapshot, LookupError> {
    polar_config(key.seller).lookup_with(key, now, |path, query| {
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

async fn journal_rows_are_owner_only(directory: &Path, owner: &PgPool, web: &PgPool) -> TestResult {
    let mut connection = web.acquire().await?;
    for table in ["public.journal_entries", "public.journal_state"] {
        let active: bool =
            sqlx::query_scalar("SELECT COALESCE(row_security_active(to_regclass($1)), false)")
                .bind(table)
                .fetch_one(&mut *connection)
                .await?;
        assert!(
            active,
            "the web role must have active row security on {table}"
        );
    }

    let first = member(owner, 70).await?;
    let second = member(owner, 71).await?;
    let mut admin =
        PgConnection::connect_with(&options(directory, "course_db_test_admin", DATABASE)).await?;
    for (member, body) in [(&first, "invented one"), (&second, "invented two")] {
        sqlx::query("INSERT INTO journal_state (member_id) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(member.member_id)
            .execute(&mut admin)
            .await?;
        sqlx::query(
            "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, body)
             VALUES ($1, 1, '2026-12-14T20:00:00Z', 1, $2)",
        )
        .bind(member.member_id)
        .bind(body)
        .execute(&mut admin)
        .await?;
    }

    let second_entry_rows =
        "SELECT to_jsonb(entry) FROM journal_entries AS entry WHERE member_id = $1 ORDER BY lesson";
    let second_state_row =
        "SELECT to_jsonb(state) FROM journal_state AS state WHERE member_id = $1";
    let original_entries: Vec<Value> = sqlx::query_scalar(second_entry_rows)
        .bind(second.member_id)
        .fetch_all(&mut admin)
        .await?;
    let original_state: Value = sqlx::query_scalar(second_state_row)
        .bind(second.member_id)
        .fetch_one(&mut admin)
        .await?;

    for expected in [
        None,
        Some(first.member_id),
        None,
        Some(second.member_id),
        None,
    ] {
        let mut transaction = sqlx::Connection::begin(&mut *connection).await?;
        if let Some(member_id) = expected {
            sqlx::query("SELECT set_config('course.member', $1, true)")
                .bind(member_id.to_string())
                .execute(&mut *transaction)
                .await?;
        }
        let entries: Vec<Uuid> = sqlx::query_scalar(
            "SELECT member_id FROM journal_entries WHERE lesson = 1 ORDER BY member_id",
        )
        .fetch_all(&mut *transaction)
        .await?;
        let states: Vec<Uuid> =
            sqlx::query_scalar("SELECT member_id FROM journal_state ORDER BY member_id")
                .fetch_all(&mut *transaction)
                .await?;
        let visible: Vec<_> = expected.into_iter().collect();
        assert_eq!(
            entries, visible,
            "journal entries must be scoped to the owner"
        );
        assert_eq!(
            states, visible,
            "journal generations must be scoped to the owner"
        );

        if expected == Some(first.member_id) {
            let other: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE member_id = $1 AND lesson = 1)",
            )
            .bind(second.member_id)
            .fetch_one(&mut *transaction)
            .await?;
            assert!(
                !other,
                "an explicit key cannot reveal a second owner's entry"
            );
            for (operation, statement) in [
                (
                    "replace an entry",
                    "UPDATE journal_entries SET body = 'changed' WHERE member_id = $1 AND lesson = 1",
                ),
                (
                    "delete an entry",
                    "DELETE FROM journal_entries WHERE member_id = $1 AND lesson = 1",
                ),
                (
                    "advance the journal generation",
                    "UPDATE journal_state SET generation = generation + 1 WHERE member_id = $1",
                ),
            ] {
                let result = sqlx::query(statement)
                    .bind(second.member_id)
                    .execute(&mut *transaction)
                    .await?;
                assert_eq!(
                    result.rows_affected(),
                    0,
                    "the web role cannot {operation} for a second owner"
                );
            }

            for statement in [
                "INSERT INTO journal_entries (member_id, lesson, saved_at, revision, body)
                 VALUES ($1, 2, '2026-12-14T20:00:00Z', 1, 'changed')",
                "INSERT INTO journal_state (member_id) VALUES ($1) ON CONFLICT DO NOTHING",
            ] {
                // An expected denial aborts the savepoint without losing the owner's context.
                let mut insert = sqlx::Acquire::begin(&mut transaction).await?;
                assert_denied(
                    sqlx::query(statement)
                        .bind(second.member_id)
                        .execute(&mut *insert)
                        .await,
                );
                insert.rollback().await?;
            }
            transaction.commit().await?;
        } else {
            transaction.rollback().await?;
        }
    }

    let entries: Vec<Value> = sqlx::query_scalar(second_entry_rows)
        .bind(second.member_id)
        .fetch_all(&mut admin)
        .await?;
    let state: Value = sqlx::query_scalar(second_state_row)
        .bind(second.member_id)
        .fetch_one(&mut admin)
        .await?;
    assert_eq!(entries, original_entries, "second owner's entries changed");
    assert_eq!(
        state, original_state,
        "second owner's journal state changed"
    );

    println!("journal reads and writes were owner-only and context cleared on connection reuse");
    Ok(())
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

async fn reader_journey(owner: &PgPool, web: &PgPool) -> TestResult {
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode, header};
    use course::edition::{Casting, Lesson, Source};
    use course::http::{App, router};
    use course::inventory::{Inventory, VERSION, activate};

    use tower::ServiceExt;

    fn package(parent: &Path, label: &str, count: u32) -> TestResult<(PathBuf, String)> {
        let path = parent.join(label);
        std::fs::create_dir(&path)?;
        let mut files = std::collections::BTreeMap::new();
        let mut lessons = Vec::new();
        for n in 1..=count {
            std::fs::create_dir(path.join(n.to_string()))?;
            for (file, bytes) in [
                ("index.html", b"<h1>Invented lesson text</h1>".as_slice()),
                ("video.mp4", b"invented demonstration bytes".as_slice()),
            ] {
                let name = format!("{n}/{file}");
                std::fs::write(path.join(&name), bytes)?;
                files.insert(name, format!("{:x}", Sha256::digest(bytes)));
            }
            lessons.push(Lesson {
                number: lesson(n),
                source: Source::Station(Casting {
                    seq: n - 1,
                    slug: format!("{n}-invented"),
                    position: 2,
                }),
                starts_new_pass: false,
            });
        }
        let mut inventory = Inventory {
            version: VERSION,
            source_revision: "a".repeat(40),
            review_digest: String::new(),
            lessons,
            reviewed_inputs: Default::default(),
            files,
        };
        inventory.review_digest = inventory.digest()?;
        std::fs::write(path.join("inventory.json"), serde_json::to_vec(&inventory)?)?;
        Ok((path, inventory.review_digest))
    }

    assert!(store::check_schema(web).await?);
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("editions");
    std::fs::create_dir(&root)?;
    let (release, digest) = package(temp.path(), "approved", 2)?;
    assert!(
        activate(owner, &release, &root, &"b".repeat(64))
            .await
            .is_err()
    );
    assert_eq!(store::active_digest(web).await?, None);
    let (tampered, tampered_digest) = package(temp.path(), "tampered", 2)?;
    std::fs::write(tampered.join("2/video.mp4"), b"changed")?;
    assert!(
        activate(owner, &tampered, &root, &tampered_digest)
            .await
            .is_err()
    );
    assert_eq!(store::active_digest(web).await?, None);
    tokio::try_join!(
        activate(owner, &release, &root, &digest),
        activate(owner, &release, &root, &digest),
    )
    .map_err(|error| format!("concurrent activation of the same edition failed: {error}"))?;
    assert_eq!(store::active_digest(web).await?, Some(digest.clone()));

    let fixture = member(owner, 64).await?;
    let security = Security::new([67; 32], COURSE_ORIGIN).unwrap();
    let mail = RecordedMail::default();
    let purchases = TestPurchases::new();
    let clock = || utc("2026-12-18T20:00:00Z");
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let mut devices = Vec::new();
    for scope in [b"reader device A", b"reader device B"] {
        let browser = security.challenge()?;
        let mailbox = "fixture-64@example.invalid";
        login
            .request(form(&browser), mailbox, scope, &purchases, &mail, &clock)
            .await;
        devices.push(
            login
                .complete(form(&browser), &mail.code(mailbox), &purchases, &clock)
                .await?
                .expect("fixture session"),
        );
    }
    let app = router(App {
        pool: web.clone(),
        security,
        login,
        purchases,
        sender: mail,
        clock,
        editions: root.clone(),
        help: "https://course.example.invalid/help/".to_owned(),
        webhook: None,
    });
    let request =
        |method, path: &str, device: Option<usize>, range: Option<&str>, fields: Option<String>| {
            let mut builder = Request::builder().method(method).uri(path);
            if let Some(device) = device {
                builder = builder.header(
                    header::COOKIE,
                    format!("__Host-course={}", devices[device].handle),
                );
            }
            if let Some(range) = range {
                builder = builder.header(header::RANGE, range);
            }
            if fields.is_some() {
                builder = builder
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .header(header::ORIGIN, COURSE_ORIGIN);
            }
            app.clone().oneshot(
                builder
                    .body(Body::from(fields.unwrap_or_default()))
                    .unwrap(),
            )
        };
    for (method, path, range) in [
        (Method::GET, "/course/lessons/2/", None),
        (Method::GET, "/course/lessons/2/video.mp4", None),
        (
            Method::HEAD,
            "/course/lessons/2/video.mp4",
            Some("bytes=1-4"),
        ),
        (
            Method::GET,
            "/course/lessons/2/video.mp4",
            Some("bytes=1-4"),
        ),
    ] {
        let result = request(method, path, Some(0), range, None).await?;
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        assert_eq!(result.headers()[header::CACHE_CONTROL], "private, no-store");
        assert_eq!(result.headers()[header::REFERRER_POLICY], "no-referrer");
        assert!(!result.headers().contains_key(header::CONTENT_RANGE));
        let body = to_bytes(result.into_body(), 100_000).await?;
        assert!(!String::from_utf8_lossy(&body).contains("Invented lesson text"));
        assert!(!String::from_utf8_lossy(&body).contains("invented demonstration"));
    }
    let home = request(Method::GET, "/course/", Some(0), None, None).await?;
    assert_eq!(home.status(), StatusCode::OK);
    let poll = request(Method::GET, "/progress/", Some(0), None, None).await?;
    assert_eq!(poll.status(), StatusCode::OK);
    let prefetch = Request::builder()
        .uri("/course/lessons/1/")
        .header("sec-purpose", "prefetch")
        .header(
            header::COOKIE,
            format!("__Host-course={}", devices[0].handle),
        )
        .body(Body::empty())?;
    assert_eq!(
        app.clone().oneshot(prefetch).await?.status(),
        StatusCode::FORBIDDEN
    );
    assert_revision(owner, &fixture, 0).await?;

    let write = |path, n, revision, zone| {
        let fields = format!(
            "token={}&number={n}&revision={revision}{zone}",
            devices[0].form_token
        );
        request(Method::POST, path, Some(0), None, Some(fields))
    };
    assert_eq!(
        write("/progress/begin", 1, 0, "&zone=UTC").await?.status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        write("/progress/complete", 1, 1, "").await?.status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        write("/progress/next", 2, 2, "").await?.status(),
        StatusCode::SEE_OTHER
    );
    assert_revision(owner, &fixture, 2).await?;

    let video = "/course/lessons/1/video.mp4";
    let response = request(Method::GET, video, None, Some("bytes=1-4"), None).await?;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(!response.headers().contains_key(header::CONTENT_RANGE));
    let response = request(Method::GET, video, Some(1), Some("bytes=1-4"), None).await?;
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(to_bytes(response.into_body(), 100).await?.as_ref(), b"nven");
    let active_video = root.join(&digest).join("1/video.mp4");
    let warnings = Warnings::default();
    std::fs::set_permissions(&active_video, std::fs::Permissions::from_mode(0o000))?;
    let response = request(Method::GET, video, Some(1), None, None)
        .with_subscriber(warnings.subscriber())
        .await;
    std::fs::set_permissions(&active_video, std::fs::Permissions::from_mode(0o440))?;
    assert_eq!(response?.status(), StatusCode::SERVICE_UNAVAILABLE);
    let warning = warnings.text()?;
    assert!(
        warning.contains("course request failed operation=\"open lesson file\""),
        "unreadable lesson video did not emit an operation-specific warning: {warning}"
    );
    let response = request(Method::GET, "/course/", Some(1), None, None).await?;
    let html = to_bytes(response.into_body(), 100_000).await?;
    assert!(String::from_utf8_lossy(&html).contains("Completed lessons: 1"));
    let response = request(Method::GET, "/course/lessons/3/", Some(1), None, None).await?;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let (short, short_digest) = package(temp.path(), "short", 1)?;
    assert!(activate(owner, &short, &root, &short_digest).await.is_err());
    assert_eq!(store::active_digest(web).await?, Some(digest.clone()));
    let (append, append_digest) = package(temp.path(), "append", 3)?;
    // Simulate an interruption after promotion and before the pointer commits.
    let (promoted, promoted_digest) = package(temp.path(), "promoted", 3)?;
    assert_eq!(promoted_digest, append_digest);
    let destination = root.join(&append_digest);
    std::fs::rename(promoted, &destination)?;
    let promoted_video = destination.join("3/video.mp4");
    std::fs::write(&promoted_video, b"changed after promotion")?;
    let mut edition_lock = owner.begin().await?;
    sqlx::query("SELECT digest FROM active_edition WHERE singleton FOR UPDATE")
        .execute(&mut *edition_lock)
        .await?;
    let error = tokio::time::timeout(
        Duration::from_secs(3),
        activate(owner, &append, &root, &append_digest),
    )
    .await
    .expect("activation waited for the edition lock before rejecting corrupt files")
    .expect_err("activation accepted changed bytes in a promoted edition");
    edition_lock.rollback().await?;
    assert_eq!(
        error
            .downcast_ref::<std::io::Error>()
            .map(std::io::Error::kind),
        Some(std::io::ErrorKind::InvalidData)
    );
    assert_eq!(store::active_digest(web).await?, Some(digest.clone()));

    std::fs::copy(append.join("3/video.mp4"), promoted_video)?;
    let ids = [lesson(1), lesson(2)];
    let stale = Release::new(&digest, &ids).unwrap();
    let tomorrow = || utc("2026-12-19T20:00:00Z");
    let mut hold = owner.begin().await?;
    sqlx::query("SELECT id FROM members WHERE id = $1 FOR NO KEY UPDATE")
        .bind(fixture.member_id)
        .execute(&mut *hold)
        .await?;
    let activate_before_opening = async {
        activate(owner, &append, &root, &append_digest)
            .await
            .map_err(|error| format!("activation retry rejected intact promoted bytes: {error}"))?;
        hold.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (opening, activate) = tokio::join!(
        store::apply(
            web,
            &fixture,
            command(2, 2, Action::OpenNext),
            Some(&stale),
            &tomorrow
        ),
        activate_before_opening,
    );
    activate?;
    assert_eq!(
        store::active_digest(web).await?.as_deref(),
        Some(append_digest.as_str())
    );
    assert!(matches!(opening?, Outcome::EditionUnavailable(_)));
    assert_revision(owner, &fixture, 2).await?;
    let response = request(Method::GET, "/course/lessons/1/", Some(1), None, None).await?;
    assert_eq!(response.status(), StatusCode::OK);
    let bundle = course::inventory::Bundle::active(&root, &append_digest)?;
    assert!(matches!(
        store::apply(
            web,
            &fixture,
            command(2, 2, Action::OpenNext),
            Some(&bundle.release()),
            &tomorrow
        )
        .await?,
        Outcome::Changed(_)
    ));
    sqlx::query("DELETE FROM members WHERE id = $1")
        .bind(fixture.member_id)
        .execute(owner)
        .await?;
    let watermark: i64 =
        sqlx::query_scalar("SELECT number FROM course_opening_watermark WHERE singleton")
            .fetch_one(owner)
            .await?;
    assert_eq!(watermark, 2);
    println!(
        "reader denied deep links and ranges before Begin, completed without writing, and returned on another device"
    );
    println!("activation refused unreviewed, damaged, shortened, and stale editions");
    println!("activation retry rejected altered promoted bytes and accepted intact promoted bytes");
    println!("corrupt retry returned before acquiring the edition lock");
    println!("an unreadable lesson video returned 503 and logged the failed operation");
    Ok(())
}

async fn journal_journey(
    owner: &PgPool,
    web: &PgPool,
    jobs: &PgPool,
    admin: &mut PgConnection,
) -> TestResult {
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode as Status, header};
    use course::http::{App, router};
    use course::journal::{self, Read, Save, Version};
    use std::sync::atomic::AtomicBool;
    use tower::ServiceExt;

    assert!(journal::check_role(web).await?);
    let worker_access: bool = sqlx::query_scalar(
        "SELECT has_table_privilege('journal_entries', 'SELECT')
             OR has_table_privilege('journal_state', 'SELECT')",
    )
    .fetch_one(jobs)
    .await?;
    assert!(!worker_access);

    let fixture = member(owner, 72).await?;
    let clock = || utc("2026-12-19T20:00:00Z");
    let security = Security::new([72; 32], COURSE_ORIGIN).unwrap();
    let mail = RecordedMail::default();
    let purchases = TestPurchases::new();
    let login = Login::new(
        web.clone(),
        security.clone(),
        purchases.key.seller,
        Environment::Sandbox,
    )
    .await?;
    let mailbox = "fixture-72@example.invalid";
    let challenge = security.challenge()?;
    login
        .request(
            form(&challenge),
            mailbox,
            b"journal journey",
            &purchases,
            &mail,
            &clock,
        )
        .await;
    let browser = login
        .complete(form(&challenge), &mail.code(mailbox), &purchases, &clock)
        .await?
        .expect("fixture session");
    let app = router(App {
        pool: web.clone(),
        security: security.clone(),
        login,
        purchases,
        sender: mail.clone(),
        clock,
        editions: PathBuf::new(),
        help: "https://course.example.invalid/help/".to_owned(),
        webhook: None,
    });
    let send = |method, path: &str, fields: Option<String>| {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::COOKIE, format!("__Host-course={}", browser.handle))
            .header(header::ORIGIN, COURSE_ORIGIN)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(fields.unwrap_or_default()))
            .unwrap();
        app.clone().oneshot(request)
    };
    let get = |path| send(Method::GET, path, None);
    let post = |path, fields: String| {
        send(
            Method::POST,
            path,
            Some(format!("token={}&{fields}", browser.form_token)),
        )
    };
    let edit = |path, generation, revision, body| {
        post(
            path,
            format!("generation={generation}&revision={revision}&body={body}"),
        )
    };
    let first = "/journal/1/";
    let second = "/journal/2/";
    let journal = "/journal/";
    let export = "/journal/export/";
    let erase_first = "/journal/1/erase/";
    let erase_all = "/journal/erase/";
    let text = "\n雪\n<words> & 🌕";
    let encoded = "%0A%E9%9B%AA%0A%3Cwords%3E+%26+%F0%9F%8C%95";

    assert_eq!(get(first).await?.status(), Status::FORBIDDEN);
    assert_eq!(
        edit(first, 0, 0, "unopened").await?.status(),
        Status::FORBIDDEN
    );
    sqlx::query(
        "UPDATE places SET zone = 'UTC', number = 2, opened = '2026-12-19' WHERE member_id = $1",
    )
    .bind(fixture.member_id)
    .execute(owner)
    .await?;
    assert_eq!(get(first).await?.status(), Status::OK);
    let too_large = "x".repeat(journal::MAX_BODY_BYTES + 1);
    assert_eq!(
        edit(first, 0, 0, &too_large).await?.status(),
        Status::PAYLOAD_TOO_LARGE
    );

    assert_eq!(edit(second, 0, 0, "second").await?.status(), Status::OK);
    // Drop the reply and resend the same form. Only one save may commit.
    drop(edit(first, 0, 0, encoded).await?);
    let retry = edit(first, 0, 0, encoded).await?;
    assert_eq!(retry.status(), Status::CONFLICT);
    assert_eq!(retry.headers()[header::CACHE_CONTROL], "private, no-store");
    let large_draft = "x".repeat(9000);
    assert_eq!(
        edit(first, 0, 0, &large_draft).await?.status(),
        Status::CONFLICT,
    );
    let conflict = edit(first, 0, 0, "%3Csubmitted%3E").await?;
    let conflict_body = String::from_utf8(to_bytes(conflict.into_body(), 100_000).await?.to_vec())?;
    assert!(conflict_body.contains("&lt;words&gt; &amp; 🌕"));
    assert!(conflict_body.contains("&lt;submitted&gt;"));
    assert!(!conflict_body.contains("<submitted>"));

    // Make a real write fail inside PostgreSQL and confirm revision and body roll back.
    sqlx::query("ALTER TABLE journal_entries ADD CHECK (body <> 'fixture-rollback')")
        .execute(owner)
        .await?;
    assert_eq!(
        edit(first, 0, 1, "fixture-rollback").await?.status(),
        Status::SERVICE_UNAVAILABLE
    );
    let Read::Editor(saved) = journal::editor(web, &fixture, lesson(1), &clock).await? else {
        return Err("the opened journal must remain available after rollback".into());
    };
    assert_eq!(saved.version.revision, Some(1));
    assert_eq!(saved.entry.unwrap().body, text);

    let mut gate = owner.begin().await?;
    sqlx::query("SELECT id FROM members WHERE id = $1 FOR NO KEY UPDATE")
        .bind(fixture.member_id)
        .execute(&mut *gate)
        .await?;
    let elapsed = AtomicBool::new(false);
    let waiting_clock = || {
        if elapsed.load(Ordering::Acquire) {
            utc("2027-01-02T00:00:00Z")
        } else {
            clock()
        }
    };
    let save = journal::save(
        web,
        &fixture,
        lesson(1),
        saved.version,
        "after expiry",
        &waiting_clock,
    );
    let advance = async {
        wait_for_web_locks(admin, 1).await?;
        elapsed.store(true, Ordering::Release);
        gate.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (save, advance) = tokio::join!(save, advance);
    advance?;
    assert!(matches!(save?, Save::SignedOut));

    let mut lapse = owner.begin().await?;
    sqlx::query("UPDATE members SET confirmed_lapse = $2 WHERE id = $1")
        .bind(fixture.member_id)
        .bind(clock())
        .execute(&mut *lapse)
        .await?;
    let waiting_save = journal::save(
        web,
        &fixture,
        lesson(1),
        saved.version,
        "after lapse",
        &clock,
    );
    let confirm_lapse = async {
        wait_for_web_locks(admin, 1).await?;
        lapse.commit().await?;
        Ok::<(), Box<dyn Error>>(())
    };
    let (save, confirmed) = tokio::join!(waiting_save, confirm_lapse);
    confirmed?;
    assert!(matches!(save?, Save::Unavailable));
    assert_eq!(
        edit(first, 0, 1, "lapsed").await?.status(),
        Status::FORBIDDEN
    );
    assert_eq!(get(first).await?.status(), Status::OK);
    let index = get(journal).await?;
    let index_body = String::from_utf8(to_bytes(index.into_body(), 100_000).await?.to_vec())?;
    assert!(index_body.find("Lesson 1").unwrap() < index_body.find("Lesson 2").unwrap());
    assert_eq!(
        post(export, "operation=complete&code=invalid".to_owned())
            .await?
            .status(),
        Status::FORBIDDEN
    );
    assert_eq!(
        post(export, "operation=request".to_owned()).await?.status(),
        Status::OK
    );
    let download = post(
        export,
        format!("operation=complete&code={}", mail.code(mailbox)),
    )
    .await?;
    assert_eq!(download.status(), Status::OK);
    assert_eq!(
        download.headers()[header::CONTENT_TYPE],
        "text/plain; charset=utf-8"
    );
    assert_eq!(
        to_bytes(download.into_body(), 100_000).await?.as_ref(),
        format!("Lesson 1 · 2026-12-19\n\n{text}\n\nLesson 2 · 2026-12-19\n\nsecond\n\n")
            .as_bytes(),
    );

    assert_eq!(
        post(erase_first, "operation=request".to_owned())
            .await?
            .status(),
        Status::OK
    );
    let deletion = format!("operation=complete&code={}", mail.code(mailbox));
    assert_eq!(
        post(erase_first, deletion.clone()).await?.status(),
        Status::BAD_REQUEST
    );
    assert_eq!(
        post(erase_first, format!("{deletion}&confirm=erase"))
            .await?
            .status(),
        Status::SEE_OTHER
    );
    sqlx::query("UPDATE members SET confirmed_lapse = NULL WHERE id = $1")
        .bind(fixture.member_id)
        .execute(owner)
        .await?;
    assert_eq!(
        edit(first, 0, 0, "stale after erase").await?.status(),
        Status::CONFLICT
    );
    assert_eq!(edit(first, 1, 0, "new entry").await?.status(), Status::OK);

    assert_eq!(
        post(erase_all, "operation=request".to_owned())
            .await?
            .status(),
        Status::OK
    );
    let erase = format!(
        "operation=complete&code={}&confirm=erase",
        mail.code(mailbox)
    );
    assert_eq!(post(erase_all, erase).await?.status(), Status::SEE_OTHER);
    assert_eq!(
        edit(first, 1, 0, "stale after erase all").await?.status(),
        Status::CONFLICT
    );
    assert_eq!(
        edit(first, 2, 0, "another new entry").await?.status(),
        Status::OK
    );
    let markers: Vec<(String, Option<i64>, i64)> =
        sqlx::query_as("SELECT scope, lesson, generation_cutoff FROM course_removals ORDER BY id")
            .fetch_all(owner)
            .await?;
    assert_eq!(
        markers,
        vec![
            ("entry".to_owned(), Some(1), 0),
            ("journal".to_owned(), None, 1)
        ]
    );
    assert_revision(owner, &fixture, 0).await?;

    assert!(security.logout(web, form(&browser), &clock).await?);
    let expired = edit(first, 2, 1, "private expired draft marker").await?;
    assert_eq!(expired.status(), Status::UNAUTHORIZED);
    let body = String::from_utf8(to_bytes(expired.into_body(), 100_000).await?.to_vec())?;
    assert!(!body.contains("private expired draft marker"));
    assert!(!body.contains("another new entry"));

    let forged = Session {
        member_id: Uuid::nil(),
        digest: fixture.digest,
    };
    assert!(matches!(
        journal::save(
            web,
            &forged,
            lesson(1),
            Version {
                generation: 0,
                revision: None
            },
            "denied",
            &clock,
        )
        .await?,
        Save::SignedOut,
    ));

    println!("journal saves, conflicts, lapse recovery, export, erasures and expiry passed");
    Ok(())
}
