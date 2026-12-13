use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Environment {
    Sandbox,
    Production,
}

impl Environment {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox",
            Self::Production => "production",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CustomerKey {
    pub seller: Uuid,
    pub customer: Uuid,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grant {
    pub subscription: Uuid,
    pub order: Uuid,
    pub benefit_grant: Uuid,
    pub valid_until: DateTime<Utc>,
}

/// A complete merchant read for one named customer.
pub struct Snapshot {
    pub(crate) environment: Environment,
    pub(crate) key: CustomerKey,
    pub(crate) mailbox: Option<String>,
    pub(crate) grants: Vec<Grant>,
}

impl Snapshot {
    pub fn key(&self) -> CustomerKey {
        self.key
    }

    pub fn mailbox(&self) -> Option<&str> {
        self.mailbox.as_deref()
    }

    pub fn grants(&self) -> &[Grant] {
        &self.grants
    }
}

pub enum Revocation {
    Pending,
    Confirmed { further_charges: Vec<Uuid> },
}

pub trait Revoker: Send + Sync {
    fn revoke(
        &self,
        subscription: Uuid,
        requested_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<Revocation, crate::polar::LookupError>> + Send;
}

pub(crate) async fn remove_pending(
    database: &mut sqlx::PgConnection,
    grants: &mut Vec<Grant>,
) -> Result<(), sqlx::Error> {
    let references: Vec<_> = grants
        .iter()
        .map(|grant| grant.subscription.to_string())
        .collect();
    let pending: Vec<String> = sqlx::query_scalar("SELECT course_pending_revoke_refs($1)")
        .bind(&references)
        .fetch_all(database)
        .await?;
    grants.retain(|grant| !pending.contains(&grant.subscription.to_string()));
    Ok(())
}
