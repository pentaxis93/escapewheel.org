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
