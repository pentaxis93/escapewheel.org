use std::time::Instant;

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::clock::Clock;
use crate::merchant::{CustomerKey, Environment, Revocation, Revoker, Snapshot};
use crate::polar::{
    Delivery, Headers, LookupError, MAX_LOOKUP_CALLS, Polar, WebhookError, WebhookVerifier,
};

const MAX_BATCH: i64 = 32;

#[derive(Clone, Copy)]
pub struct CallBudget {
    window: TimeDelta,
    calls: u32,
    reserve: u32,
}

impl CallBudget {
    /// Supply the measured call limit and window shared by this deployment's workers.
    /// Each share must be able to fund one complete lookup.
    pub fn new(window: TimeDelta, calls: u32, reserve: u32) -> Option<Self> {
        (window >= TimeDelta::seconds(1)
            && reserve >= MAX_LOOKUP_CALLS
            && calls.saturating_sub(reserve) >= MAX_LOOKUP_CALLS)
            .then_some(Self {
                window,
                calls,
                reserve,
            })
    }
}

#[derive(Clone, Copy)]
pub struct Cadence {
    interval: TimeDelta,
    retry_min: TimeDelta,
    retry_max: TimeDelta,
    budget: CallBudget,
}

impl Cadence {
    /// The deployment supplies its polling interval, retry limits, and measured call budget.
    pub fn new(
        interval: TimeDelta,
        retry_min: TimeDelta,
        retry_max: TimeDelta,
        budget: CallBudget,
    ) -> Option<Self> {
        (interval >= TimeDelta::seconds(1)
            && retry_min >= TimeDelta::seconds(1)
            && retry_min <= retry_max)
            .then_some(Self {
                interval,
                retry_min,
                retry_max,
                budget,
            })
    }

    fn delay(self, lease: &Lease, failed: bool) -> TimeDelta {
        let jitter =
            u64::from(lease.key.customer.as_u128() as u32).wrapping_add(lease.generation as u64);
        if failed {
            self.retry_delay(lease.attempts, jitter)
        } else {
            let seconds = self.interval.num_seconds();
            let variation = TimeDelta::seconds((jitter % (seconds / 10 + 1) as u64) as i64);
            self.interval
                .checked_add(&variation)
                .unwrap_or(self.interval)
        }
    }

    fn retry_delay(self, attempts: i32, jitter: u64) -> TimeDelta {
        let minimum = self.retry_min.num_seconds();
        let ceiling = minimum
            .saturating_mul(1_i64 << attempts.clamp(0, 20))
            .min(self.retry_max.num_seconds());
        let floor = minimum.max(ceiling - ceiling / 5);
        TimeDelta::seconds(floor + (jitter % (ceiling - floor + 1) as u64) as i64)
    }
}

#[derive(Clone)]
pub struct Queue {
    pool: PgPool,
    environment: Environment,
    cadence: Cadence,
}

pub struct Registration<'a> {
    queue: &'a Queue,
    polar: &'a Polar,
}

impl crate::auth::Purchases for Registration<'_> {
    async fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        if self.polar.environment() != self.queue.environment {
            return Err(LookupError::Inconsistent);
        }
        let allowed = self
            .queue
            .reserve_registration(now)
            .await
            .map_err(|_| LookupError::Unavailable)?;
        if !allowed {
            return Err(LookupError::Unavailable);
        }
        self.polar.lookup_address(mailbox, now).await
    }
}

#[derive(Debug)]
pub struct Lease {
    key: CustomerKey,
    revision: i64,
    generation: i64,
    revoke_epoch: i64,
    attempts: i32,
}

impl Lease {
    pub fn key(&self) -> CustomerKey {
        self.key
    }
}

#[derive(FromRow)]
struct Claimed {
    seller: String,
    customer: String,
    revision: i64,
    lease_generation: i64,
    attempts: i32,
}

#[derive(FromRow)]
struct Member {
    id: Uuid,
    verified_until: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct RefreshRow {
    revision: i64,
    lease_generation: i64,
    leased_until: Option<DateTime<Utc>>,
    term_end: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct PendingRevoke {
    subscription_ref: String,
    attempts: i32,
    requested_at: DateTime<Utc>,
}

#[derive(Debug)]
pub enum Error {
    Database(Option<String>),
    Inconsistent,
}

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(Some(code)) => write!(out, "course refresh database error ({code})"),
            Self::Database(None) => out.write_str("course refresh database error"),
            Self::Inconsistent => out.write_str("course refresh evidence did not match its claim"),
        }
    }
}

impl std::error::Error for Error {}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(
            error
                .as_database_error()
                .and_then(|error| error.code())
                .map(|code| code.into_owned()),
        )
    }
}

impl Queue {
    pub async fn initialize(
        pool: PgPool,
        environment: Environment,
        cadence: Cadence,
    ) -> Result<Self, Error> {
        sqlx::query("SELECT bind_course_merchant($1)")
            .bind(environment.name())
            .execute(&pool)
            .await?;
        Ok(Self {
            pool,
            environment,
            cadence,
        })
    }

    /// Return the response status after verifying the request and committing its refresh.
    pub async fn receive_notice(
        &self,
        verifier: &WebhookVerifier,
        headers: Headers<'_>,
        body: &[u8],
        now: DateTime<Utc>,
    ) -> u16 {
        match verifier.verify(headers, body, now) {
            Ok(Some(delivery)) if delivery.environment != self.environment => 403,
            Ok(Some(delivery)) => match self.accept(delivery).await {
                Ok(_) => 202,
                Err(_) => 503,
            },
            Ok(None) => 202,
            Err(WebhookError::TooLarge) => 413,
            Err(WebhookError::Signature) => 403,
            Err(WebhookError::Payload) => 400,
        }
    }

    /// The web caller can acknowledge delivery after this statement commits.
    pub async fn accept(&self, delivery: Delivery) -> Result<bool, Error> {
        if delivery.environment != self.environment {
            return Err(Error::Inconsistent);
        }
        Ok(
            sqlx::query_scalar("SELECT queue_course_notice($1, $2, $3, $4, $5)")
                .bind(self.environment.name())
                .bind(delivery.id)
                .bind(delivery.key.seller.to_string())
                .bind(delivery.key.customer.to_string())
                .bind(delivery.received)
                .fetch_one(&self.pool)
                .await?,
        )
    }

    /// Schedule an explicit recheck using the reserved capacity.
    pub async fn schedule(&self, key: CustomerKey, due: DateTime<Utc>) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO refresh (seller, customer, due_at, expedited) VALUES ($1, $2, $3, true)
             ON CONFLICT (seller, customer) DO UPDATE
             SET due_at = LEAST(refresh.due_at, EXCLUDED.due_at), expedited = true,
                 revision = refresh.revision + 1, attempts = 0",
        )
        .bind(key.seller.to_string())
        .bind(key.customer.to_string())
        .bind(due)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub fn registration<'a>(&'a self, polar: &'a Polar) -> Registration<'a> {
        Registration { queue: self, polar }
    }

    async fn reserve_registration(&self, now: DateTime<Utc>) -> Result<bool, Error> {
        let budget = self.cadence.budget;
        let expires_at = now
            .checked_add_signed(TimeDelta::seconds(60))
            .and_then(|end| end.checked_add_signed(budget.window))
            .ok_or(Error::Inconsistent)?;
        let mut tx = self.pool.begin().await?;
        let (used, _) = call_usage(&mut tx, now).await?;
        let cost = i64::from(MAX_LOOKUP_CALLS);
        if used + cost > i64::from(budget.calls) {
            return Ok(false);
        }
        reserve_calls(&mut tx, expires_at, cost, 0).await?;
        tx.commit().await?;
        Ok(true)
    }

    pub async fn claim(
        &self,
        now: DateTime<Utc>,
        duration: TimeDelta,
        batch: u32,
    ) -> Result<Vec<Lease>, Error> {
        let until = now
            .checked_add_signed(duration)
            .filter(|until| *until > now)
            .ok_or(Error::Inconsistent)?;
        let budget = self.cadence.budget;
        let expires_at = until
            .checked_add_signed(budget.window)
            .ok_or(Error::Inconsistent)?;
        let mut tx = self.pool.begin().await?;

        // Reserve calls and lease the rows together so concurrent workers and crashes
        // cannot spend the same capacity. Keep the reservation through one full
        // window after the latest possible call start, even if a lease is superseded.
        let (used, routine_used) = call_usage(&mut tx, now).await?;
        let lookup_cost = i64::from(MAX_LOOKUP_CALLS);
        let batch = i64::from(batch).min(MAX_BATCH);
        let total_slots = (i64::from(budget.calls) - used).max(0) / lookup_cost;
        let routine_slots =
            (i64::from(budget.calls - budget.reserve) - routine_used).max(0) / lookup_cost;
        let mut rows = claim_due(&mut tx, now, until, true, batch.min(total_slots)).await?;
        let priority_count = rows.len() as i64;
        let routine_limit = (batch.min(total_slots) - priority_count).min(routine_slots);
        rows.extend(claim_due(&mut tx, now, until, false, routine_limit).await?);

        let count = rows.len() as i64;
        if count == 0 {
            tx.commit().await?;
            return Ok(Vec::new());
        }
        reserve_calls(
            &mut tx,
            expires_at,
            count * lookup_cost,
            (count - priority_count) * lookup_cost,
        )
        .await?;
        let revoke_epoch: i64 = sqlx::query_scalar("SELECT course_purchase_epoch(false)")
            .fetch_one(&mut *tx)
            .await?;
        let leases = rows
            .into_iter()
            .map(|row| {
                Ok(Lease {
                    key: CustomerKey {
                        seller: row.seller.parse().map_err(|_| Error::Inconsistent)?,
                        customer: row.customer.parse().map_err(|_| Error::Inconsistent)?,
                    },
                    revision: row.revision,
                    generation: row.lease_generation,
                    revoke_epoch,
                    attempts: row.attempts,
                })
            })
            .collect::<Result<_, Error>>()?;
        tx.commit().await?;
        Ok(leases)
    }

    /// Prune a bounded batch of old delivery IDs every time the worker checks for work.
    pub async fn prune_deliveries(&self, now: DateTime<Utc>) -> Result<(), Error> {
        sqlx::query(
            "WITH expired AS (
                SELECT environment, delivery_id FROM course_delivery
                WHERE accepted_at <= $1::timestamptz - interval '24 hours'
                ORDER BY accepted_at LIMIT 128 FOR UPDATE SKIP LOCKED
             )
             DELETE FROM course_delivery d USING expired e
             WHERE (d.environment, d.delivery_id) = (e.environment, e.delivery_id)",
        )
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Persist a verified snapshot or the retry state for the matching lease.
    pub async fn finish(
        &self,
        lease: &Lease,
        result: Result<Snapshot, LookupError>,
        clock: &impl Clock,
    ) -> Result<bool, Error> {
        if result.as_ref().is_ok_and(|snapshot| {
            snapshot.environment != self.environment || snapshot.key != lease.key
        }) {
            return Err(Error::Inconsistent);
        }
        let seller = lease.key.seller.to_string();
        let customer = lease.key.customer.to_string();
        let mut tx = self.pool.begin().await?;

        sqlx::query("SELECT lock_course_login($1, $2)")
            .bind(&seller)
            .bind(&customer)
            .execute(&mut *tx)
            .await?;
        // Match enrollment's lock order. The shared epoch lock holds through
        // the grant or invitation commit, after which a revocation can advance it.
        let revoke_epoch: i64 = sqlx::query_scalar("SELECT course_purchase_epoch(true)")
            .fetch_one(&mut *tx)
            .await?;
        // Notice delivery and access mutations take the member before the queue.
        let member = sqlx::query_as::<_, Member>(
            "SELECT id, verified_until FROM members
             WHERE seller = $1 AND customer = $2 FOR NO KEY UPDATE",
        )
        .bind(&seller)
        .bind(&customer)
        .fetch_optional(&mut *tx)
        .await?;
        let row = sqlx::query_as::<_, RefreshRow>(
            "SELECT revision, lease_generation, leased_until, term_end FROM refresh
             WHERE seller = $1 AND customer = $2 FOR UPDATE",
        )
        .bind(&seller)
        .bind(&customer)
        .fetch_optional(&mut *tx)
        .await?;
        let now = clock.now();
        let Some(row) = row.filter(|row| {
            row.lease_generation == lease.generation
                && row.leased_until.is_some_and(|end| now < end)
        }) else {
            return Ok(false);
        };
        if row.revision != lease.revision || revoke_epoch != lease.revoke_epoch {
            // A newer notice or revocation invalidated the lookup. Release its
            // lease without changing the schedule or applying stale evidence.
            sqlx::query(
                "UPDATE refresh SET leased_until = NULL WHERE seller = $1 AND customer = $2",
            )
            .bind(&seller)
            .bind(&customer)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            return Ok(false);
        }

        let Some(member) = member else {
            if let Ok(snapshot) = &result {
                remember_invitation(&mut tx, snapshot, now).await?;
            }
            // Leases have globally distinct generations, even after this key is reused.
            sqlx::query("DELETE FROM refresh WHERE seller = $1 AND customer = $2")
                .bind(seller)
                .bind(customer)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            return Ok(true);
        };

        if sqlx::query_scalar("SELECT expire_course_member($1, $2)")
            .bind(member.id)
            .bind(now)
            .fetch_one(&mut *tx)
            .await?
        {
            tx.commit().await?;
            return Ok(true);
        }

        let failed = result.is_err();
        let delay = self.cadence.delay(lease, failed);
        let next = now.checked_add_signed(delay).ok_or(Error::Inconsistent)?;
        let (term_end, attempts) = match result {
            Ok(snapshot) => (apply_snapshot(&mut tx, member, snapshot, now).await?, 0),
            Err(error) => {
                if error == LookupError::Inconsistent {
                    sqlx::query("UPDATE members SET grant_uncertain = true WHERE id = $1")
                        .bind(member.id)
                        .execute(&mut *tx)
                        .await?;
                }
                (row.term_end, (lease.attempts + 1).min(20))
            }
        };

        let due = term_end
            .filter(|end| *end > now)
            .map_or(next, |end| next.min(end));
        sqlx::query(
            "UPDATE refresh SET leased_until = NULL, due_at = $3, attempts = $4,
                 expedited = expedited AND $5, term_end = $6
             WHERE seller = $1 AND customer = $2",
        )
        .bind(seller)
        .bind(customer)
        .bind(due)
        .bind(attempts)
        .bind(failed)
        .bind(term_end)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    pub async fn revoke_once(
        &self,
        merchant: &impl Revoker,
        clock: &impl Clock,
    ) -> Result<bool, Error> {
        let now = clock.now();
        let lease = now
            .checked_add_signed(TimeDelta::seconds(60))
            .ok_or(Error::Inconsistent)?;
        let capacity_through = lease
            .checked_add_signed(self.cadence.budget.window)
            .ok_or(Error::Inconsistent)?;
        let mut tx = self.pool.begin().await?;
        let (used, _) = call_usage(&mut tx, now).await?;
        let cost = i64::from(MAX_LOOKUP_CALLS);
        if used + cost > i64::from(self.cadence.budget.calls) {
            return Ok(false);
        }
        let Some(pending) = sqlx::query_as::<_, PendingRevoke>(
            "WITH next AS (
                SELECT subscription_ref FROM pending_revoke
                WHERE due_at <= $1 AND (leased_until IS NULL OR leased_until <= $1)
                ORDER BY due_at, subscription_ref LIMIT 1 FOR UPDATE SKIP LOCKED
             )
             UPDATE pending_revoke r SET leased_until = $2 FROM next
             WHERE r.subscription_ref = next.subscription_ref
             RETURNING r.subscription_ref, r.attempts, r.requested_at",
        )
        .bind(now)
        .bind(lease)
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(false);
        };
        reserve_calls(&mut tx, capacity_through, cost, 0).await?;
        tx.commit().await?;

        let subscription: Uuid = pending
            .subscription_ref
            .parse()
            .map_err(|_| Error::Inconsistent)?;
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(55),
            merchant.revoke(subscription, pending.requested_at),
        )
        .await;
        let now = clock.now();
        let mut tx = self.pool.begin().await?;
        let kind = match result {
            Ok(Ok(Revocation::Confirmed { further_charges })) => {
                sqlx::query("SET LOCAL synchronous_commit = 'on'")
                    .execute(&mut *tx)
                    .await?;
                let finished = sqlx::query(
                    "DELETE FROM pending_revoke WHERE subscription_ref = $1 AND leased_until = $2
                     AND leased_until > $3",
                )
                .bind(&pending.subscription_ref)
                .bind(lease)
                .bind(now)
                .execute(&mut *tx)
                .await?;
                if finished.rows_affected() == 1 {
                    sqlx::query("UPDATE course_revoke_epoch SET epoch = epoch + 1")
                        .execute(&mut *tx)
                        .await?;
                    if !further_charges.is_empty() {
                        sqlx::query(
                            "INSERT INTO course_refund_review (order_ref, due_at)
                             SELECT id, $2 FROM unnest($1::uuid[]) AS id ON CONFLICT DO NOTHING",
                        )
                        .bind(&further_charges)
                        .bind(now)
                        .execute(&mut *tx)
                        .await?;
                        tracing::warn!("a course charge after account closure needs a full remedy");
                    }
                }
                tx.commit().await?;
                return Ok(true);
            }
            Ok(Ok(Revocation::Pending)) => "pending",
            Ok(Err(LookupError::Inconsistent)) => "inconsistent",
            Ok(Err(LookupError::Unavailable)) => "unavailable",
            Err(_) => "timeout",
        };
        let next = now
            .checked_add_signed(
                self.cadence
                    .retry_delay(pending.attempts, subscription.as_u128() as u64),
            )
            .ok_or(Error::Inconsistent)?;
        let attempt = (pending.attempts + 1).min(20);
        let retry = sqlx::query(
            "UPDATE pending_revoke SET attempts = $4, due_at = $3,
             leased_until = NULL WHERE subscription_ref = $1 AND leased_until = $2",
        )
        .bind(&pending.subscription_ref)
        .bind(lease)
        .bind(next)
        .bind(attempt)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        if retry.rows_affected() == 1 {
            tracing::warn!(attempt, kind, "course subscription revocation will retry");
        }
        Ok(true)
    }

    /// Do a bounded iteration without holding a database transaction across a merchant call.
    pub async fn run_once(&self, polar: &Polar, clock: &impl Clock) -> Result<bool, Error> {
        if polar.environment() != self.environment {
            return Err(Error::Inconsistent);
        }
        // Start the lookup clock before claiming: its 45-second bound is inside the
        // 60-second lease even when the database or blocking executor is delayed.
        let started = Instant::now();
        let now = clock.now();
        self.prune_deliveries(now).await?;
        if self.revoke_once(polar, clock).await? {
            return Ok(true);
        }
        let Some(lease) = self.claim(now, TimeDelta::seconds(60), 1).await?.pop() else {
            return Ok(false);
        };
        let polar = polar.clone();
        let key = lease.key;
        let result = tokio::task::spawn_blocking(move || polar.lookup_started(key, now, started))
            .await
            .unwrap_or_else(|_| {
                tracing::warn!(stage = "worker", "Polar customer lookup failed");
                Err(LookupError::Unavailable)
            });
        self.finish(&lease, result, clock).await?;
        Ok(true)
    }
}

async fn call_usage(db: &mut sqlx::PgConnection, now: DateTime<Utc>) -> Result<(i64, i64), Error> {
    sqlx::query("LOCK TABLE course_call_reservation IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM course_call_reservation WHERE expires_at <= $1")
        .bind(now)
        .execute(&mut *db)
        .await?;
    Ok(sqlx::query_as(
        "SELECT COALESCE(sum(calls), 0), COALESCE(sum(routine_calls), 0)
         FROM course_call_reservation",
    )
    .fetch_one(db)
    .await?)
}

async fn reserve_calls(
    db: &mut sqlx::PgConnection,
    expires_at: DateTime<Utc>,
    calls: i64,
    routine_calls: i64,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO course_call_reservation (expires_at, calls, routine_calls) VALUES ($1, $2, $3)",
    )
    .bind(expires_at)
    .bind(i32::try_from(calls).map_err(|_| Error::Inconsistent)?)
    .bind(i32::try_from(routine_calls).map_err(|_| Error::Inconsistent)?)
    .execute(db).await?;
    Ok(())
}

async fn claim_due(
    tx: &mut Transaction<'_, Postgres>,
    now: DateTime<Utc>,
    until: DateTime<Utc>,
    priority: bool,
    limit: i64,
) -> Result<Vec<Claimed>, Error> {
    Ok(sqlx::query_as(
        "WITH due AS (
            SELECT seller, customer FROM refresh
            WHERE due_at <= $1 AND (leased_until IS NULL OR leased_until <= $1)
                AND (expedited OR COALESCE(term_end <= $1, false)) = $4
            ORDER BY due_at, seller, customer
            LIMIT $2 FOR UPDATE SKIP LOCKED
         )
         UPDATE refresh r SET leased_until = $3,
            lease_generation = nextval('course_refresh_generation')
         FROM due WHERE (r.seller, r.customer) = (due.seller, due.customer)
         RETURNING r.seller, r.customer, r.revision, r.lease_generation, r.attempts",
    )
    .bind(now)
    .bind(limit)
    .bind(until)
    .bind(priority)
    .fetch_all(&mut **tx)
    .await?)
}

async fn apply_snapshot(
    tx: &mut Transaction<'_, Postgres>,
    member: Member,
    snapshot: Snapshot,
    now: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, Error> {
    let mut grants = snapshot.grants;
    crate::merchant::remove_pending(tx, &mut grants).await?;
    grants.retain(|grant| grant.valid_until > now);
    let subscriptions: Vec<_> = grants.iter().map(|grant| grant.subscription).collect();
    sqlx::query(
        "UPDATE course_grants SET lost_at = LEAST(valid_until, $2)
         WHERE member_id = $1 AND lost_at IS NULL AND NOT (subscription = ANY($3))",
    )
    .bind(member.id)
    .bind(now)
    .bind(&subscriptions)
    .execute(&mut **tx)
    .await?;
    for grant in &grants {
        let update = sqlx::query(
            "INSERT INTO course_grants (subscription, member_id, order_id, benefit_grant, valid_until)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (subscription) DO UPDATE SET order_id = EXCLUDED.order_id,
                benefit_grant = EXCLUDED.benefit_grant, valid_until = EXCLUDED.valid_until,
                lost_at = NULL
             WHERE course_grants.member_id = EXCLUDED.member_id",
        )
        .bind(grant.subscription)
        .bind(member.id)
        .bind(grant.order)
        .bind(grant.benefit_grant)
        .bind(grant.valid_until)
        .execute(&mut **tx)
        .await?;
        if update.rows_affected() != 1 {
            return Err(Error::Inconsistent);
        }
    }

    let boundary = grants.iter().map(|grant| grant.valid_until).max();
    let loss = member.verified_until.map(|until| until.min(now));
    sqlx::query(
        "UPDATE members SET verified_until = $2, grant_uncertain = false,
           confirmed_lapse = CASE WHEN $2 IS NULL THEN COALESCE(confirmed_lapse, $3) ELSE NULL END
         WHERE id = $1",
    )
    .bind(member.id)
    .bind(boundary)
    .bind(loss)
    .execute(&mut **tx)
    .await?;

    Ok(grants.iter().map(|grant| grant.valid_until).min())
}

async fn remember_invitation(
    db: &mut sqlx::PgConnection,
    snapshot: &Snapshot,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let key = snapshot.key();
    let mailbox = snapshot
        .mailbox()
        .filter(|mailbox| crate::auth::address(mailbox) == Some(*mailbox));
    let mut grants = snapshot.grants.clone();
    crate::merchant::remove_pending(db, &mut grants).await?;
    let end = grants
        .iter()
        .map(|grant| grant.valid_until)
        .filter(|end| *end > now)
        .max();
    if let (Some(mailbox), Some(end)) = (mailbox, end) {
        sqlx::query(
            "INSERT INTO pending_login (seller, customer, mailbox, expires_at) VALUES ($1, $2, $3, $4)
             ON CONFLICT (seller, customer) DO UPDATE SET mailbox = EXCLUDED.mailbox, expires_at = EXCLUDED.expires_at",
        )
        .bind(key.seller).bind(key.customer).bind(mailbox).bind(end.min(now + TimeDelta::hours(24)))
        .execute(db).await?;
    } else {
        sqlx::query("DELETE FROM pending_login WHERE seller = $1 AND customer = $2")
            .bind(key.seller)
            .bind(key.customer)
            .execute(db)
            .await?;
    }
    Ok(())
}
