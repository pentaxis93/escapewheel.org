use std::future::Future;
use std::num::NonZeroU16;

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::clock::Clock;
use crate::mail::{CodeMail, Sender, deliver};
use crate::merchant::{Environment, Snapshot};
use crate::polar::LookupError;
use crate::session::{Browser, Security, Write, active_member, random};
use crate::store::StoreError;

const CODE_LIFE: TimeDelta = TimeDelta::minutes(10);
const RATE_WINDOW: TimeDelta = TimeDelta::minutes(10);

pub trait Purchases: Send + Sync {
    fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Snapshot>, LookupError>> + Send;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requested;

impl Requested {
    pub const MESSAGE: &str = "If you can sign in with that address, a code will arrive by email.";
}

#[derive(Clone, Copy)]
pub enum Proof {
    Export,
    Delete,
    Close,
}

impl Proof {
    fn purpose(self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::Delete => "delete",
            Self::Close => "close",
        }
    }
}

/// Independent sender allowances per ten minutes.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SenderBudget {
    pub sign_in: NonZeroU16,
    pub account: NonZeroU16,
}

impl Default for SenderBudget {
    fn default() -> Self {
        Self {
            sign_in: NonZeroU16::new(20).expect("nonzero sign-in allowance"),
            account: NonZeroU16::new(10).expect("nonzero account allowance"),
        }
    }
}

pub struct Login {
    pool: PgPool,
    security: Security,
    seller: Uuid,
    environment: Environment,
    sender_budget: SenderBudget,
}

#[derive(FromRow)]
struct Attempt {
    id: Uuid,
    mailbox: String,
    member_id: Option<Uuid>,
    customer: Option<Uuid>,
    verifier: Vec<u8>,
    expires_at: DateTime<Utc>,
    pair: Option<Uuid>,
}

struct Reservation {
    id: Uuid,
    previous: Option<(Uuid, Vec<u8>)>,
}

struct Recipient {
    mailbox: String,
    member_id: Option<Uuid>,
    customer: Option<Uuid>,
    pair: Option<Uuid>,
}

impl Login {
    pub async fn new(
        pool: PgPool,
        security: Security,
        seller: Uuid,
        environment: Environment,
    ) -> Result<Self, StoreError> {
        sqlx::query("SELECT bind_course_merchant($1)")
            .bind(environment.name())
            .execute(&pool)
            .await?;
        Ok(Self {
            pool,
            security,
            seller,
            environment,
            sender_budget: SenderBudget::default(),
        })
    }

    pub fn with_sender_budget(mut self, sender_budget: SenderBudget) -> Self {
        self.sender_budget = sender_budget;
        self
    }

    pub async fn request(
        &self,
        write: Write<'_>,
        mailbox: &str,
        sender_scope: &[u8],
        purchases: &impl Purchases,
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Requested {
        if self
            .request_login(write, mailbox, sender_scope, purchases, sender, clock)
            .await
            .is_err()
        {
            tracing::warn!("course sign-in request could not be processed");
        }
        Requested
    }

    async fn request_login(
        &self,
        write: Write<'_>,
        mailbox: &str,
        sender_scope: &[u8],
        purchases: &impl Purchases,
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Result<(), StoreError> {
        let Some(browser) = self.security.browser_write(write, b"challenge") else {
            return Ok(());
        };
        let Some(mailbox) = address(mailbox) else {
            return Ok(());
        };
        let now = clock.now();
        let Some(reservation) = self
            .reserve(&browser, "sign-in", mailbox, sender_scope, now)
            .await?
        else {
            return Ok(());
        };

        let recipient = if let Some((member_id, mailbox)) = self.owner(mailbox, now).await? {
            Recipient {
                mailbox,
                member_id: Some(member_id),
                customer: None,
                pair: None,
            }
        } else {
            let pending = sqlx::query_scalar::<_, Uuid>(
                "SELECT customer FROM pending_login
                 WHERE seller = $1 AND mailbox = $2 AND expires_at > $3 LIMIT 2",
            )
            .bind(self.seller)
            .bind(mailbox)
            .bind(now)
            .fetch_all(&self.pool)
            .await?;
            let (customer, mailbox) = match pending.as_slice() {
                &[customer] => (customer, mailbox.to_owned()),
                [] => match self.purchase(purchases, mailbox, now).await? {
                    Some(snapshot) => (snapshot.key.customer, snapshot.mailbox.unwrap()),
                    None => return Ok(()),
                },
                _ => {
                    self.conflict(&mut *self.pool.acquire().await?, mailbox, None, now)
                        .await?;
                    return Ok(());
                }
            };
            let existing = sqlx::query_as::<_, (Uuid, String, bool)>(
                "SELECT id, login, COALESCE(course_retention_deadline(confirmed_lapse) <= $3, false)
                 FROM members WHERE seller = $1 AND customer = $2",
            )
            .bind(self.seller.to_string())
            .bind(customer.to_string())
            .bind(now)
            .fetch_optional(&self.pool)
            .await?;
            match existing {
                Some((member_id, login, false)) if login == mailbox => Recipient {
                    mailbox: login,
                    member_id: Some(member_id),
                    customer: None,
                    pair: None,
                },
                Some((_, _, false)) => {
                    self.conflict(
                        &mut *self.pool.acquire().await?,
                        &mailbox,
                        Some(customer),
                        now,
                    )
                    .await?;
                    return Ok(());
                }
                _ => Recipient {
                    mailbox,
                    member_id: None,
                    customer: Some(customer),
                    pair: None,
                },
            }
        };
        self.send(reservation, &browser, "sign-in", recipient, sender, clock)
            .await
    }

    pub async fn complete(
        &self,
        write: Write<'_>,
        code: &str,
        purchases: &impl Purchases,
        clock: &impl Clock,
    ) -> Result<Option<Browser>, StoreError> {
        let Some(browser) = self.security.browser_write(write, b"challenge") else {
            return Ok(None);
        };
        let Some(attempt) = self.check(&browser, "sign-in", code, clock.now()).await? else {
            return Ok(None);
        };
        let evidence = if let Some(customer) = attempt.customer {
            let epoch: i64 = sqlx::query_scalar("SELECT course_purchase_epoch(false)")
                .fetch_one(&self.pool)
                .await?;
            let stamp =
                notice_stamp(&mut *self.pool.acquire().await?, self.seller, customer).await?;
            let Some(snapshot) = self
                .purchase(purchases, &attempt.mailbox, clock.now())
                .await?
            else {
                return Ok(None);
            };
            if snapshot.key.customer != customer {
                self.conflict(
                    &mut *self.pool.acquire().await?,
                    &attempt.mailbox,
                    Some(customer),
                    clock.now(),
                )
                .await?;
                return Ok(None);
            }
            Some((snapshot, stamp, epoch))
        } else {
            None
        };
        let mut tx = self.pool.begin().await?;
        let member = if let Some((snapshot, stamp, epoch)) = evidence {
            let key = snapshot.key;
            sqlx::query("SELECT lock_course_login($1, $2)")
                .bind(key.seller.to_string())
                .bind(key.customer.to_string())
                .execute(&mut *tx)
                .await?;
            let current_epoch: i64 = sqlx::query_scalar("SELECT course_purchase_epoch(true)")
                .fetch_one(&mut *tx)
                .await?;
            if current_epoch != epoch
                || notice_stamp(&mut tx, key.seller, key.customer).await? != stamp
                || !take(&mut tx, &attempt, clock.now()).await?
            {
                return Ok(None);
            }
            self.bind(&mut tx, &attempt.mailbox, snapshot, clock.now())
                .await?
        } else {
            let member = sqlx::query_scalar(
                "SELECT id FROM members WHERE id = $1 AND login = $2
                 AND COALESCE(course_retention_deadline(confirmed_lapse) > $3, true)
                 FOR NO KEY UPDATE",
            )
            .bind(attempt.member_id)
            .bind(&attempt.mailbox)
            .bind(clock.now())
            .fetch_optional(&mut *tx)
            .await?;
            if !take(&mut tx, &attempt, clock.now()).await? {
                return Ok(None);
            }
            member
        };
        let issued_at = clock.now();
        if issued_at >= attempt.expires_at {
            return Ok(None);
        }
        let session = match member {
            Some(id) => {
                let retained: bool = sqlx::query_scalar(
                    "SELECT COALESCE(course_retention_deadline(confirmed_lapse) > $2, true)
                     FROM members WHERE id = $1",
                )
                .bind(id)
                .bind(issued_at)
                .fetch_one(&mut *tx)
                .await?;
                if !retained {
                    return Ok(None);
                }
                Some(self.security.issue(&mut tx, id, issued_at).await?)
            }
            None => None,
        };
        tx.commit().await?;
        Ok(session)
    }

    pub async fn request_proof(
        &self,
        write: Write<'_>,
        proof: Proof,
        sender_scope: &[u8],
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Result<Requested, StoreError> {
        let Some(browser) = self.security.browser_write(write, b"session") else {
            return Ok(Requested);
        };
        let Some((member_id, mailbox)) = self.signed_in(&browser, clock.now()).await? else {
            return Ok(Requested);
        };
        self.request_bound(
            &browser,
            proof.purpose(),
            Recipient {
                mailbox,
                member_id: Some(member_id),
                customer: None,
                pair: None,
            },
            sender_scope,
            sender,
            clock,
        )
        .await?;
        Ok(Requested)
    }

    /// Charge the try before opening the proof transaction. Perform the action
    /// in the returned transaction so a rollback also restores the proof.
    pub async fn consume_proof(
        &self,
        write: Write<'_>,
        proof: Proof,
        code: &str,
        clock: &impl Clock,
    ) -> Result<Option<(Uuid, Transaction<'static, Postgres>)>, StoreError> {
        let Some(browser) = self.security.browser_write(write, b"session") else {
            return Ok(None);
        };
        let Some(attempt) = self
            .check(&browser, proof.purpose(), code, clock.now())
            .await?
        else {
            return Ok(None);
        };
        let mut tx = self.pool.begin().await?;
        if matches!(proof, Proof::Close) {
            let key: Option<(String, String)> =
                sqlx::query_as("SELECT seller, customer FROM members WHERE id = $1")
                    .bind(attempt.member_id)
                    .fetch_optional(&mut *tx)
                    .await?;
            let Some((seller, customer)) = key else {
                return Ok(None);
            };
            sqlx::query("SELECT lock_course_login($1, $2)")
                .bind(seller)
                .bind(customer)
                .execute(&mut *tx)
                .await?;
        }
        let Some((member, login)) = lock_owner(&mut tx, &browser, clock).await? else {
            return Ok(None);
        };
        if attempt.member_id != Some(member)
            || attempt.mailbox != login
            || !take(&mut tx, &attempt, clock.now()).await?
        {
            return Ok(None);
        }
        Ok(Some((member, tx)))
    }

    pub async fn request_login_change(
        &self,
        write: Write<'_>,
        new_mailbox: &str,
        sender_scope: &[u8],
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Result<Requested, StoreError> {
        let Some(browser) = self.security.browser_write(write, b"session") else {
            return Ok(Requested);
        };
        let Some(new_mailbox) = address(new_mailbox) else {
            return Ok(Requested);
        };
        let Some((member_id, old)) = self.signed_in(&browser, clock.now()).await? else {
            return Ok(Requested);
        };
        if old == new_mailbox {
            return Ok(Requested);
        }
        let pair = Some(Uuid::from_bytes(random()?));
        for (purpose, mailbox) in [("old-login", old), ("new-login", new_mailbox.to_owned())] {
            self.request_bound(
                &browser,
                purpose,
                Recipient {
                    mailbox,
                    member_id: Some(member_id),
                    customer: None,
                    pair,
                },
                sender_scope,
                sender,
                clock,
            )
            .await?;
        }
        Ok(Requested)
    }

    pub async fn change_login(
        &self,
        write: Write<'_>,
        old_code: &str,
        new_code: &str,
        clock: &impl Clock,
    ) -> Result<bool, StoreError> {
        let Some(browser) = self.security.browser_write(write, b"session") else {
            return Ok(false);
        };
        let mut tx = self.pool.begin().await?;
        let Some((member, login)) = lock_owner(&mut tx, &browser, clock).await? else {
            return Ok(false);
        };
        let now = clock.now();
        let old = self
            .check_in(&mut tx, &browser, "old-login", old_code, now)
            .await?;
        let new = self
            .check_in(&mut tx, &browser, "new-login", new_code, now)
            .await?;
        let (Some(old), Some(new)) = (old, new) else {
            tx.commit().await?;
            return Ok(false);
        };
        if old.member_id != Some(member)
            || new.member_id != Some(member)
            || old.mailbox != login
            || old.pair.is_none()
            || old.pair != new.pair
        {
            tx.commit().await?;
            return Ok(false);
        }
        if !take(&mut tx, &old, clock.now()).await? || !take(&mut tx, &new, clock.now()).await? {
            return Ok(false);
        }
        sqlx::query(
            "SELECT expire_course_member(id, $2) FROM members WHERE login = $1
             AND course_retention_deadline(confirmed_lapse) <= $2",
        )
        .bind(&new.mailbox)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        sqlx::query("SAVEPOINT change_course_login")
            .execute(&mut *tx)
            .await?;
        let change = sqlx::query("UPDATE members SET login = $2 WHERE id = $1")
            .bind(member)
            .bind(&new.mailbox)
            .execute(&mut *tx)
            .await;
        if let Err(error) = change {
            if !error
                .as_database_error()
                .is_some_and(|error| error.is_unique_violation())
            {
                return Err(error.into());
            }
            sqlx::query("ROLLBACK TO SAVEPOINT change_course_login")
                .execute(&mut *tx)
                .await?;
            self.conflict(&mut tx, &new.mailbox, None, now).await?;
            tx.commit().await?;
            return Ok(false);
        }
        sqlx::query(
            "UPDATE sessions SET revoked_at = $2 WHERE member_id = $1 AND revoked_at IS NULL",
        )
        .bind(member)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn signed_in(
        &self,
        browser: &[u8; 32],
        now: DateTime<Utc>,
    ) -> Result<Option<(Uuid, String)>, StoreError> {
        Ok(sqlx::query_as(
            "SELECT m.id, m.login FROM members m JOIN sessions s ON s.member_id = m.id
             WHERE s.digest = $1 AND s.revoked_at IS NULL AND s.idle_until > $2 AND s.expires_at > $2
             AND COALESCE(course_retention_deadline(m.confirmed_lapse) > $2, true)",
        ).bind(&browser[..]).bind(now).fetch_optional(&self.pool).await?)
    }

    async fn owner(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<(Uuid, String)>, StoreError> {
        Ok(sqlx::query_as(
            "SELECT id, login FROM members WHERE login = $1
             AND COALESCE(course_retention_deadline(confirmed_lapse) > $2, true)",
        )
        .bind(mailbox)
        .bind(now)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn request_bound(
        &self,
        browser: &[u8; 32],
        purpose: &str,
        recipient: Recipient,
        sender_scope: &[u8],
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Result<(), StoreError> {
        if let Some(reservation) = self
            .reserve(
                browser,
                purpose,
                &recipient.mailbox,
                sender_scope,
                clock.now(),
            )
            .await?
        {
            self.send(reservation, browser, purpose, recipient, sender, clock)
                .await?;
        }
        Ok(())
    }

    async fn reserve(
        &self,
        browser: &[u8; 32],
        purpose: &str,
        mailbox: &str,
        sender_scope: &[u8],
        now: DateTime<Utc>,
    ) -> Result<Option<Reservation>, StoreError> {
        if sender_scope.is_empty() || sender_scope.len() > 128 {
            return Ok(None);
        }
        let mut tx = self.pool.begin().await?;
        let (class, sender_limit) = if purpose == "sign-in" {
            (b"sign-in".as_slice(), self.sender_budget.sign_in)
        } else {
            (b"account".as_slice(), self.sender_budget.account)
        };
        let mut allowed = true;
        for (scope, value, limit) in [
            ("browser", browser.as_slice(), 5),
            ("destination", mailbox.as_bytes(), 5),
            ("sender", sender_scope, i32::from(sender_limit.get())),
        ] {
            // Sign-in traffic cannot consume the owner-only proof allowance.
            let tag = self
                .security
                .tag(b"rate", &[class, scope.as_bytes(), value]);
            let requests: i32 = sqlx::query_scalar(
                "INSERT INTO login_rates (scope, key, expires_at, requests) VALUES ($1, $2, $3, 1)
                 ON CONFLICT (scope, key) DO UPDATE SET
                    requests = CASE WHEN login_rates.expires_at <= $4 THEN 1
                                    ELSE LEAST(login_rates.requests + 1, $5) END,
                    expires_at = CASE WHEN login_rates.expires_at <= $4 THEN $3 ELSE login_rates.expires_at END
                 RETURNING requests",
            ).bind(scope).bind(&tag[..]).bind(now + RATE_WINDOW).bind(now).bind(limit + 1).fetch_one(&mut *tx).await?;
            allowed &= requests <= limit;
        }
        let reservation = if allowed {
            let previous = sqlx::query_as(
                "SELECT id, verifier FROM login_attempts
                 WHERE browser = $1 AND purpose = $2 AND verifier IS NOT NULL FOR UPDATE",
            )
            .bind(&browser[..])
            .bind(purpose)
            .fetch_optional(&mut *tx)
            .await?;
            let id = sqlx::query_scalar(
                "INSERT INTO login_attempts (browser, purpose, expires_at) VALUES ($1, $2, $3)
                 ON CONFLICT (browser, purpose) DO UPDATE SET id = gen_random_uuid(), expires_at = $3,
                    tries = 5, verifier = NULL, mailbox = NULL, member_id = NULL, customer = NULL, pair = NULL
                 RETURNING id",
            ).bind(&browser[..]).bind(purpose).bind(now + CODE_LIFE).fetch_one(&mut *tx).await?;
            Some(Reservation { id, previous })
        } else {
            None
        };
        tx.commit().await?;
        self.prune(now).await?;
        Ok(reservation)
    }

    async fn prune(&self, now: DateTime<Utc>) -> Result<(), StoreError> {
        for statement in [
            "DELETE FROM login_attempts WHERE id IN (SELECT id FROM login_attempts
             WHERE expires_at <= $1 LIMIT 32 FOR UPDATE SKIP LOCKED)",
            "DELETE FROM login_rates WHERE (scope, key) IN (SELECT scope, key FROM login_rates
             WHERE expires_at <= $1 LIMIT 32 FOR UPDATE SKIP LOCKED)",
            "DELETE FROM pending_login WHERE (seller, customer) IN (SELECT seller, customer FROM pending_login
             WHERE expires_at <= $1 LIMIT 32)",
        ] {
            sqlx::query(statement).bind(now).execute(&self.pool).await?;
        }
        Ok(())
    }

    async fn send(
        &self,
        reservation: Reservation,
        browser: &[u8; 32],
        purpose: &str,
        recipient: Recipient,
        sender: &impl Sender,
        clock: &impl Clock,
    ) -> Result<(), StoreError> {
        let id = reservation.id;
        let code = loop {
            let code = generate_code()?;
            let repeats = reservation
                .previous
                .as_ref()
                .is_some_and(|(previous, verifier)| {
                    self.security.matches(
                        b"code",
                        &[
                            previous.as_bytes(),
                            browser,
                            purpose.as_bytes(),
                            code.as_bytes(),
                        ],
                        verifier,
                    )
                });
            if !repeats {
                break code;
            }
        };
        let verifier = self.security.tag(
            b"code",
            &[id.as_bytes(), browser, purpose.as_bytes(), code.as_bytes()],
        );
        let expires_at = sqlx::query_scalar(
            "UPDATE login_attempts SET verifier = $2, mailbox = $3, member_id = $4, customer = $5, pair = $6
             WHERE id = $1 AND expires_at > $7 RETURNING expires_at",
        )
        .bind(id)
        .bind(&verifier[..])
        .bind(&recipient.mailbox)
        .bind(recipient.member_id)
        .bind(recipient.customer)
        .bind(recipient.pair)
        .bind(clock.now())
        .fetch_optional(&self.pool)
        .await?;
        if let Some(expires_at) = expires_at {
            deliver(
                sender,
                &CodeMail {
                    delivery_id: id,
                    mailbox: &recipient.mailbox,
                    code: &code,
                    expires_at,
                },
                clock,
            )
            .await;
        }
        Ok(())
    }

    async fn check(
        &self,
        browser: &[u8; 32],
        purpose: &str,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Attempt>, StoreError> {
        let mut db = self.pool.acquire().await?;
        self.check_in(&mut db, browser, purpose, code, now).await
    }

    async fn check_in(
        &self,
        db: &mut PgConnection,
        browser: &[u8; 32],
        purpose: &str,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Attempt>, StoreError> {
        let attempt = sqlx::query_as::<_, Attempt>(
            "UPDATE login_attempts SET tries = tries - 1
             WHERE browser = $1 AND purpose = $2 AND expires_at > $3 AND tries > 0 AND verifier IS NOT NULL
             RETURNING id, mailbox, member_id, customer, verifier, expires_at, pair",
        ).bind(&browser[..]).bind(purpose).bind(now).fetch_optional(db).await?;
        Ok(attempt.filter(|attempt| {
            code.len() == 8
                && self.security.matches(
                    b"code",
                    &[
                        attempt.id.as_bytes(),
                        browser,
                        purpose.as_bytes(),
                        code.as_bytes(),
                    ],
                    &attempt.verifier,
                )
        }))
    }

    async fn purchase(
        &self,
        purchases: &impl Purchases,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, StoreError> {
        match purchases.exact(mailbox, now).await {
            Ok(Some(mut snapshot))
                if snapshot.environment == self.environment
                    && snapshot.key.seller == self.seller
                    && !snapshot.key.customer.is_nil()
                    && snapshot.mailbox.as_deref() == Some(mailbox) =>
            {
                crate::merchant::remove_pending(
                    &mut *self.pool.acquire().await?,
                    &mut snapshot.grants,
                )
                .await?;
                Ok(snapshot
                    .grants
                    .iter()
                    .any(|grant| grant.valid_until > now)
                    .then_some(snapshot))
            }
            Err(LookupError::Inconsistent) => {
                self.conflict(&mut *self.pool.acquire().await?, mailbox, None, now)
                    .await?;
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    async fn bind(
        &self,
        db: &mut PgConnection,
        mailbox: &str,
        snapshot: Snapshot,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StoreError> {
        let key = snapshot.key;
        let seller = key.seller.to_string();
        let customer = key.customer.to_string();
        let mut grants = snapshot.grants;
        crate::merchant::remove_pending(db, &mut grants).await?;
        grants.retain(|grant| grant.valid_until > now);
        let Some(until) = grants.iter().map(|grant| grant.valid_until).max() else {
            return Ok(None);
        };
        sqlx::query(
            "SELECT expire_course_member(id, $3) FROM (
                SELECT id FROM members WHERE ((seller = $1 AND customer = $2) OR login = $4)
                AND course_retention_deadline(confirmed_lapse) <= $3 ORDER BY id FOR UPDATE
             ) AS expired",
        )
        .bind(&seller)
        .bind(&customer)
        .bind(now)
        .bind(mailbox)
        .execute(&mut *db)
        .await?;
        let inserted = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO members (seller, customer, login, verified_until) VALUES ($1, $2, $3, $4)
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(&seller)
        .bind(&customer)
        .bind(mailbox)
        .bind(until)
        .fetch_optional(&mut *db)
        .await?;
        if let Some(id) = inserted {
            for grant in grants {
                sqlx::query(
                    "INSERT INTO course_grants (subscription, member_id, order_id, benefit_grant, valid_until)
                     VALUES ($1, $2, $3, $4, $5)",
                ).bind(grant.subscription).bind(id).bind(grant.order).bind(grant.benefit_grant)
                    .bind(grant.valid_until).execute(&mut *db).await?;
            }
            sqlx::query("DELETE FROM pending_login WHERE seller = $1 AND customer = $2")
                .bind(key.seller)
                .bind(key.customer)
                .execute(&mut *db)
                .await?;
            return Ok(Some(id));
        }
        let rows = sqlx::query_as::<_, (Uuid, String, String, String)>(
            "SELECT id, seller, customer, login FROM members
             WHERE login = $1 OR (seller = $2 AND customer = $3) ORDER BY id FOR NO KEY UPDATE",
        )
        .bind(mailbox)
        .bind(&seller)
        .bind(&customer)
        .fetch_all(&mut *db)
        .await?;
        if let [(id, bound_seller, bound_customer, login)] = rows.as_slice()
            && bound_seller == &seller
            && bound_customer == &customer
            && login == mailbox
        {
            return Ok(Some(*id));
        }
        self.conflict(db, mailbox, Some(key.customer), now).await?;
        Ok(None)
    }

    async fn conflict(
        &self,
        db: &mut PgConnection,
        mailbox: &str,
        customer: Option<Uuid>,
        now: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        sqlx::query(
            "INSERT INTO login_conflicts (seller, customer, mailbox, last_seen) VALUES ($1, $2, $3, $4)
             ON CONFLICT (seller, customer, mailbox) DO UPDATE SET last_seen = EXCLUDED.last_seen",
        ).bind(self.seller).bind(customer).bind(mailbox).bind(now).execute(db).await?;
        Ok(())
    }
}

pub(crate) fn address(input: &str) -> Option<&str> {
    let input = input.trim();
    let (local, domain) = input.split_once('@')?;
    (input.len() <= 254
        && !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && input.bytes().all(|byte| byte.is_ascii_graphic()))
    .then_some(input)
}

async fn notice_stamp(
    db: &mut PgConnection,
    seller: Uuid,
    customer: Uuid,
) -> Result<Option<Uuid>, StoreError> {
    Ok(
        sqlx::query_scalar("SELECT stamp FROM login_notices WHERE seller = $1 AND customer = $2")
            .bind(seller.to_string())
            .bind(customer.to_string())
            .fetch_optional(db)
            .await?,
    )
}

async fn take(
    db: &mut PgConnection,
    attempt: &Attempt,
    now: DateTime<Utc>,
) -> Result<bool, StoreError> {
    if now >= attempt.expires_at {
        return Ok(false);
    }
    let removed = sqlx::query("DELETE FROM login_attempts WHERE id = $1 AND expires_at > $2")
        .bind(attempt.id)
        .bind(now)
        .execute(db)
        .await?;
    Ok(removed.rows_affected() == 1)
}

async fn lock_owner(
    db: &mut PgConnection,
    browser: &[u8; 32],
    clock: &impl Clock,
) -> Result<Option<(Uuid, String)>, StoreError> {
    let Some(member) = active_member(db, browser, clock.now()).await? else {
        return Ok(None);
    };
    let login = sqlx::query_scalar("SELECT login FROM members WHERE id = $1 FOR NO KEY UPDATE")
        .bind(member)
        .fetch_optional(&mut *db)
        .await?;
    sqlx::query("SELECT member_id FROM sessions WHERE digest = $1 FOR UPDATE")
        .bind(&browser[..])
        .execute(&mut *db)
        .await?;
    if active_member(db, browser, clock.now()).await? != Some(member) {
        return Ok(None);
    }
    Ok(login.map(|login| (member, login)))
}

fn generate_code() -> Result<String, StoreError> {
    const RANGE: u32 = 100_000_000;
    const CEILING: u32 = u32::MAX - u32::MAX % RANGE;
    loop {
        let sample = u32::from_ne_bytes(random()?);
        if sample < CEILING {
            return Ok(format!("{:08}", sample % RANGE));
        }
    }
}
