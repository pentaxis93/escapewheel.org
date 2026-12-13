use std::collections::BTreeSet;
use std::io::Read;
use std::time::{Duration, Instant};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use hmac::{Hmac, Mac};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use sha2::Sha256;
use uuid::Uuid;

use crate::merchant::{CustomerKey, Environment, Grant, Snapshot};

/// https://polar.sh/docs/openapi/2026-10.openapi.json
/// Schema SHA-256: 13a92737362f7d6abe2c71a22c389b49dbbdf0530681daf431a2878119c0ebd9.
pub const API_VERSION: &str = "2026-10";
pub const MAX_WEBHOOK_BYTES: usize = 256 * 1024;
const MAX_RESPONSE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_PAGES: u32 = 4;
pub(crate) const MAX_LOOKUP_CALLS: u32 = 32;

#[derive(Clone)]
pub struct Config {
    environment: Environment,
    seller: Uuid,
    monthly: Uuid,
    annual: Uuid,
    benefit: Uuid,
    grace: Option<TimeDelta>,
}

impl Config {
    pub fn new(
        environment: Environment,
        seller: Uuid,
        monthly: Uuid,
        annual: Uuid,
        benefit: Uuid,
        grace_confirmed_by_seller: Option<TimeDelta>,
    ) -> Option<Self> {
        ([seller, monthly, annual, benefit]
            .iter()
            .all(|id| !id.is_nil())
            && monthly != annual
            && grace_confirmed_by_seller.is_none_or(|grace| grace > TimeDelta::zero()))
        .then_some(Self {
            environment,
            seller,
            monthly,
            annual,
            benefit,
            grace: grace_confirmed_by_seller,
        })
    }

    pub fn lookup_address_with(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
        mut get: impl FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError>,
    ) -> Result<Option<Snapshot>, LookupError> {
        if crate::auth::address(mailbox) != Some(mailbox) {
            return Ok(None);
        }
        let buyers = read_pages::<ListedBuyer>(
            &mut get,
            "/v1/customers/",
            &[
                ("organization_id", self.seller.to_string()),
                ("email", mailbox.to_owned()),
            ],
        )?;
        let mut matches = buyers.into_iter().filter_map(|row| {
            let key = CustomerKey {
                seller: self.seller,
                customer: row.buyer.id,
            };
            (row.buyer.matches(key) && row.email.as_deref() == Some(mailbox)).then_some(key)
        });
        let Some(key) = matches.next() else {
            return Ok(None);
        };
        if matches.next().is_some() {
            return Err(LookupError::Inconsistent);
        }
        let snapshot = self.lookup_with(key, now, get)?;
        Ok((snapshot.mailbox() == Some(mailbox)).then_some(snapshot))
    }

    /// Both the live client and invented response fixtures use this decoder.
    pub fn lookup_with(
        &self,
        key: CustomerKey,
        now: DateTime<Utc>,
        mut get: impl FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError>,
    ) -> Result<Snapshot, LookupError> {
        if key.seller != self.seller || key.customer.is_nil() {
            return Err(LookupError::Inconsistent);
        }
        let state: CustomerState = read(
            &mut get,
            &format!("/v1/customers/{}/state", key.customer),
            &[],
        )?;
        let mut snapshot = Snapshot {
            environment: self.environment,
            key,
            mailbox: None,
            grants: Vec::new(),
        };
        if state.buyer.id != key.customer || state.buyer.organization_id != key.seller {
            return Err(LookupError::Inconsistent);
        }
        if state.buyer.kind != "individual" || state.buyer.deleted_at.is_some() {
            return Ok(snapshot);
        }
        snapshot.mailbox.clone_from(&state.email);
        let mut grant_ids = BTreeSet::new();
        let mut subscription_ids = BTreeSet::new();
        for grant in &state.granted_benefits {
            if !grant_ids.insert(grant.id) {
                return Err(LookupError::Inconsistent);
            }
        }
        let relevant: BTreeSet<_> = state
            .granted_benefits
            .iter()
            .filter(|grant| grant.benefit_id == self.benefit && grant.benefit_type == "custom")
            .map(|grant| grant.id)
            .collect();
        if relevant.is_empty() {
            return Ok(snapshot);
        }

        let filters = [
            ("organization_id", key.seller.to_string()),
            ("customer_id", key.customer.to_string()),
        ];
        let grants = read_pages::<BenefitGrant>(&mut get, "/v1/benefit-grants/", &filters)?;
        let mut matched = BTreeSet::new();
        for grant in grants {
            if !relevant.contains(&grant.id) {
                continue;
            }
            if !matched.insert(grant.id)
                || grant.customer_id != key.customer
                || !grant.customer.matches(key)
                || grant.benefit_id != self.benefit
                || !grant.benefit.matches(self.seller, self.benefit)
            {
                return Err(LookupError::Inconsistent);
            }
            let Some(subscription_id) = grant.subscription_id else {
                continue;
            };
            if grant.is_revoked || grant.revoked_at.is_some() || grant.error.is_some() {
                continue;
            }
            if !grant.is_granted || grant.granted_at.is_none_or(|at| at > now) {
                return Err(LookupError::Inconsistent);
            }
            let subscription: Subscription = read(
                &mut get,
                &format!("/v1/subscriptions/{subscription_id}"),
                &[],
            )?;
            if subscription.term.id != subscription_id
                || subscription.customer_id != key.customer
                || !subscription.customer.matches(key)
                || subscription.product.id != subscription.term.product_id
                || subscription.product.organization_id != key.seller
            {
                return Err(LookupError::Inconsistent);
            }
            let Some(interval) = self.interval(subscription.term.product_id) else {
                continue;
            };
            if !subscription.product.is_recurring
                || subscription.product.recurring_interval.as_deref() != Some(interval)
                || subscription.product.recurring_interval_count != Some(1)
                || subscription.recurring_interval_count != 1
                || subscription.term.recurring_interval != interval
                || subscription.term.currency != "usd"
                || subscription.term.amount < 0
                || !subscription
                    .product
                    .benefits
                    .iter()
                    .any(|benefit| benefit.matches(key.seller, self.benefit))
            {
                return Err(LookupError::Inconsistent);
            }
            let Some((valid_until, in_grace)) = self.boundary(&state, &subscription, now)? else {
                continue;
            };
            let Some(order) = verify_order(&mut get, key, &subscription, &grant, now, in_grace)?
            else {
                continue;
            };
            if !subscription_ids.insert(subscription_id) {
                return Err(LookupError::Inconsistent);
            }
            snapshot.grants.push(Grant {
                subscription: subscription_id,
                order,
                benefit_grant: grant.id,
                valid_until,
            });
        }
        if matched != relevant {
            return Err(LookupError::Inconsistent);
        }
        Ok(snapshot)
    }

    fn interval(&self, product: Uuid) -> Option<&'static str> {
        if product == self.monthly {
            Some("month")
        } else if product == self.annual {
            Some("year")
        } else {
            None
        }
    }

    fn boundary(
        &self,
        state: &CustomerState,
        subscription: &Subscription,
        now: DateTime<Utc>,
    ) -> Result<Option<(DateTime<Utc>, bool)>, LookupError> {
        let term = &subscription.term;
        if term.started_at.is_none_or(|started| started > now)
            || subscription.ended_at.is_some_and(|end| end <= now)
        {
            return Ok(None);
        }
        let (boundary, in_grace) = match term.status.as_str() {
            "active" => {
                if !state.active_subscriptions.iter().any(|entry| {
                    entry.id == term.id
                        && entry.product_id == term.product_id
                        && entry.status == "active"
                        && entry.current_period_start == term.current_period_start
                        && entry.current_period_end == term.current_period_end
                }) {
                    return Err(LookupError::Inconsistent);
                }
                (term.current_period_end, false)
            }
            "past_due" => {
                let Some((since, grace)) = subscription.past_due_at.zip(self.grace) else {
                    return Ok(None);
                };
                if since > now {
                    return Err(LookupError::Inconsistent);
                }
                let boundary = since
                    .checked_add_signed(grace)
                    .ok_or(LookupError::Inconsistent)?;
                (boundary, true)
            }
            "canceled" | "unpaid" | "paused" | "trialing" | "trial_ended" | "incomplete"
            | "incomplete_expired" => return Ok(None),
            _ => return Err(LookupError::Inconsistent),
        };
        let boundary = term.ends_at.map_or(boundary, |end| end.min(boundary));
        Ok((term.current_period_start <= now && now < boundary).then_some((boundary, in_grace)))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LookupError {
    Unavailable,
    Inconsistent,
}

impl std::fmt::Display for LookupError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => out.write_str("Polar customer lookup is unavailable"),
            Self::Inconsistent => out.write_str("Polar customer evidence is inconsistent"),
        }
    }
}

impl std::error::Error for LookupError {}

#[derive(Clone)]
pub struct Polar {
    config: Config,
    token: String,
    agent: ureq::Agent,
}

impl Polar {
    pub fn new(config: Config, token: &str) -> Option<Self> {
        if token.is_empty() || token.bytes().any(|byte| !byte.is_ascii_graphic()) {
            return None;
        }
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .proxy(None)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(8)))
            .build()
            .into();
        Some(Self {
            config,
            token: token.to_owned(),
            agent,
        })
    }

    pub fn environment(&self) -> Environment {
        self.config.environment
    }

    pub fn lookup(&self, key: CustomerKey, now: DateTime<Utc>) -> Result<Snapshot, LookupError> {
        self.lookup_started(key, now, Instant::now())
    }

    pub(crate) fn lookup_started(
        &self,
        key: CustomerKey,
        now: DateTime<Utc>,
        started: Instant,
    ) -> Result<Snapshot, LookupError> {
        self.with_customer_lookup(started, |get| self.config.lookup_with(key, now, get))
    }

    fn with_customer_lookup<T>(
        &self,
        started: Instant,
        lookup: impl FnOnce(&mut Transport<'_>) -> Result<T, LookupError>,
    ) -> Result<T, LookupError> {
        self.with_transport(
            self.origin(),
            started,
            "Polar customer lookup failed",
            |request| lookup(&mut |path, query| request(Request::Get, path, query)),
        )
    }

    fn with_transport<T>(
        &self,
        origin: &str,
        started: Instant,
        failure_message: &str,
        operation: impl FnOnce(&mut RequestFn<'_>) -> Result<T, LookupError>,
    ) -> Result<T, LookupError> {
        let mut calls = 0;
        let mut stage = "evidence";
        let mut http_status = None;
        let result = operation(&mut |method, path, query| {
            calls += 1;
            http_status = None;
            if calls > MAX_LOOKUP_CALLS || started.elapsed() >= Duration::from_secs(45) {
                stage = "lookup_limit";
                return Err(LookupError::Unavailable);
            }
            let url = format!("{origin}{path}");
            let request = match method {
                Request::Get => {
                    stage = "transport";
                    self.agent.get(url)
                }
                Request::Revoke => {
                    stage = "revoke";
                    self.agent.delete(url)
                }
            };
            let mut answer = request
                .header("Authorization", format!("Bearer {}", self.token))
                .header("Accept", "application/json")
                .header("Polar-Version", API_VERSION)
                .query_pairs(query.iter().map(|(name, value)| (*name, value.as_str())))
                .call()
                .map_err(|_| LookupError::Unavailable)?;
            let status = answer.status();
            if matches!(method, Request::Revoke) {
                if status.is_success() {
                    return Ok(Vec::new());
                }
                http_status = Some(status.as_u16());
                // Both a denied request and an already-canceled subscription can return 403.
                if status.as_u16() == 403
                    && response_body(&mut answer).ok().is_some_and(|bytes| {
                        serde_json::from_slice::<serde_json::Value>(&bytes)
                            .is_ok_and(|value| value["error"] == "AlreadyCanceledSubscription")
                    })
                {
                    return Ok(Vec::new());
                }
                return Err(LookupError::Unavailable);
            }
            if status.as_u16() != 200 {
                stage = "http_status";
                http_status = Some(status.as_u16());
                return Err(LookupError::Unavailable);
            }
            stage = "api_version";
            if answer
                .headers()
                .get("Polar-Version")
                .and_then(|v| v.to_str().ok())
                != Some(API_VERSION)
            {
                return Err(LookupError::Inconsistent);
            }
            stage = "response_body";
            let bytes = response_body(&mut answer)?;
            stage = "evidence";
            Ok(bytes)
        });
        if let Err(error) = &result {
            tracing::warn!(stage, http_status, ?error, "{failure_message}");
        }
        result
    }

    fn origin(&self) -> &'static str {
        match self.environment() {
            Environment::Sandbox => "https://sandbox-api.polar.sh",
            Environment::Production => "https://api.polar.sh",
        }
    }

    fn revoke_subscription(
        &self,
        origin: &str,
        reference: Uuid,
        requested_at: DateTime<Utc>,
        started: Instant,
    ) -> Result<crate::merchant::Revocation, LookupError> {
        use crate::merchant::Revocation;

        let path = format!("/v1/subscriptions/{reference}");
        self.with_transport(
            origin,
            started,
            "Polar subscription revocation failed",
            |request| {
                let verify = |subscription: &Subscription| {
                    if subscription.term.id != reference
                        || subscription.product.id != subscription.term.product_id
                        || subscription.product.organization_id != self.config.seller
                        || self.config.interval(subscription.term.product_id).is_none()
                        || subscription.customer.organization_id != self.config.seller
                        || subscription.customer.id != subscription.customer_id
                    {
                        return Err(LookupError::Inconsistent);
                    }
                    Ok(subscription.term.status == "canceled" && subscription.ended_at.is_some())
                };
                let read_subscription = |request: &mut RequestFn<'_>| {
                    read::<Subscription>(
                        &mut |path, query| request(Request::Get, path, query),
                        &path,
                        &[],
                    )
                };
                let mut subscription = read_subscription(request)?;
                if !verify(&subscription)? {
                    request(Request::Revoke, &path, &[])?;
                    // A reply to DELETE alone does not establish termination.
                    subscription = read_subscription(request)?;
                    if !verify(&subscription)? {
                        return Ok(Revocation::Pending);
                    }
                }

                let filters = [
                    ("organization_id", self.config.seller.to_string()),
                    ("subscription_id", reference.to_string()),
                ];
                let orders = read_pages::<Order>(
                    &mut |path, query| request(Request::Get, path, query),
                    "/v1/orders/",
                    &filters,
                )?;
                let mut further_charges = Vec::new();
                for order in orders {
                    if order.subscription_id != Some(reference)
                        || order.product_id != Some(subscription.term.product_id)
                        || order.customer_id != subscription.customer_id
                        || order.customer.id != subscription.customer_id
                        || order.customer.organization_id != self.config.seller
                    {
                        return Err(LookupError::Inconsistent);
                    }
                    if order.created_at >= requested_at && order.paid && order.total_amount > 0 {
                        further_charges.push(order.id);
                    }
                }
                Ok(Revocation::Confirmed { further_charges })
            },
        )
    }
}

impl crate::merchant::Revoker for Polar {
    async fn revoke(
        &self,
        subscription: Uuid,
        requested_at: DateTime<Utc>,
    ) -> Result<crate::merchant::Revocation, LookupError> {
        let polar = self.clone();
        let started = Instant::now();
        tokio::task::spawn_blocking(move || {
            polar.revoke_subscription(polar.origin(), subscription, requested_at, started)
        })
        .await
        .map_err(|_| LookupError::Unavailable)?
    }
}

enum Request {
    Get,
    Revoke,
}

type RequestFn<'a> =
    dyn FnMut(Request, &str, &[(&str, String)]) -> Result<Vec<u8>, LookupError> + 'a;

fn response_body(answer: &mut ureq::http::Response<ureq::Body>) -> Result<Vec<u8>, LookupError> {
    let mut bytes = Vec::new();
    answer
        .body_mut()
        .as_reader()
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| LookupError::Unavailable)?;
    Ok(bytes)
}

type Transport<'a> = dyn FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError> + 'a;

impl Polar {
    pub(crate) async fn lookup_address(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        let polar = self.clone();
        let mailbox = mailbox.to_owned();
        tokio::task::spawn_blocking(move || {
            polar.with_customer_lookup(Instant::now(), |get| {
                polar.config.lookup_address_with(&mailbox, now, get)
            })
        })
        .await
        .map_err(|_| LookupError::Unavailable)?
    }
}

fn nullable<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    data: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(data)
}

#[derive(Deserialize)]
struct Buyer {
    id: Uuid,
    organization_id: Uuid,
    #[serde(rename = "type")]
    kind: String,
    #[serde(deserialize_with = "nullable")]
    deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
struct ListedBuyer {
    #[serde(flatten)]
    buyer: Buyer,
    email: Option<String>,
}

impl Buyer {
    fn matches(&self, key: CustomerKey) -> bool {
        self.id == key.customer
            && self.organization_id == key.seller
            && self.kind == "individual"
            && self.deleted_at.is_none()
    }
}

#[derive(Deserialize)]
struct CustomerState {
    #[serde(flatten)]
    buyer: Buyer,
    email: Option<String>,
    active_subscriptions: Vec<Term>,
    granted_benefits: Vec<StateGrant>,
}

#[derive(Deserialize)]
struct StateGrant {
    id: Uuid,
    benefit_id: Uuid,
    benefit_type: String,
}

#[derive(Deserialize)]
struct Term {
    id: Uuid,
    product_id: Uuid,
    amount: i64,
    currency: String,
    recurring_interval: String,
    status: String,
    started_at: Option<DateTime<Utc>>,
    current_period_start: DateTime<Utc>,
    current_period_end: DateTime<Utc>,
    #[serde(deserialize_with = "nullable")]
    ends_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
struct Subscription {
    #[serde(flatten)]
    term: Term,
    customer_id: Uuid,
    customer: Buyer,
    product: Product,
    recurring_interval_count: u32,
    #[serde(deserialize_with = "nullable")]
    ended_at: Option<DateTime<Utc>>,
    past_due_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
struct Product {
    id: Uuid,
    organization_id: Uuid,
    is_recurring: bool,
    recurring_interval: Option<String>,
    recurring_interval_count: Option<u32>,
    #[serde(default)]
    benefits: Vec<Benefit>,
}

#[derive(Deserialize)]
struct Benefit {
    id: Uuid,
    organization_id: Uuid,
    #[serde(rename = "type")]
    kind: String,
}

impl Benefit {
    fn matches(&self, seller: Uuid, benefit: Uuid) -> bool {
        self.organization_id == seller && self.id == benefit && self.kind == "custom"
    }
}

#[derive(Deserialize)]
struct BenefitGrant {
    id: Uuid,
    customer_id: Uuid,
    customer: Buyer,
    benefit_id: Uuid,
    benefit: Benefit,
    #[serde(deserialize_with = "nullable")]
    subscription_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    order_id: Option<Uuid>,
    granted_at: Option<DateTime<Utc>>,
    is_granted: bool,
    revoked_at: Option<DateTime<Utc>>,
    is_revoked: bool,
    error: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Order {
    id: Uuid,
    customer_id: Uuid,
    customer: Buyer,
    #[serde(deserialize_with = "nullable")]
    subscription_id: Option<Uuid>,
    subscription: Option<OrderSubscription>,
    product_id: Option<Uuid>,
    product: Option<Product>,
    created_at: DateTime<Utc>,
    paid: bool,
    status: String,
    total_amount: i64,
    currency: String,
    billing_reason: String,
    #[serde(deserialize_with = "nullable")]
    discount_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct OrderSubscription {
    id: Uuid,
    customer_id: Uuid,
    product_id: Uuid,
}

fn verify_order(
    get: &mut impl FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError>,
    key: CustomerKey,
    subscription: &Subscription,
    benefit: &BenefitGrant,
    now: DateTime<Utc>,
    in_grace: bool,
) -> Result<Option<Uuid>, LookupError> {
    let term = &subscription.term;
    let orders = read_pages::<Order>(
        get,
        "/v1/orders/",
        &[
            ("organization_id", key.seller.to_string()),
            ("customer_id", key.customer.to_string()),
            ("subscription_id", term.id.to_string()),
        ],
    )?;
    let mut matched_benefit_order = benefit.order_id.is_none();
    let mut selected: Option<Order> = None;
    for order in orders {
        if order.customer_id != key.customer
            || !order.customer.matches(key)
            || order.subscription_id != Some(term.id)
            || order.product_id != Some(term.product_id)
            || !order.subscription.as_ref().is_some_and(|reference| {
                reference.id == term.id
                    && reference.customer_id == key.customer
                    && reference.product_id == term.product_id
            })
            || !order.product.as_ref().is_some_and(|product| {
                product.id == term.product_id && product.organization_id == key.seller
            })
        {
            return Err(LookupError::Inconsistent);
        }
        matched_benefit_order |= benefit.order_id == Some(order.id);
        let settled = order.paid
            && matches!(order.status.as_str(), "paid" | "partially_refunded")
            && order.discount_id.is_none()
            && matches!(
                order.billing_reason.as_str(),
                "subscription_create" | "subscription_cycle"
            )
            && order.total_amount >= 0
            && order.currency == term.currency;
        let current = if in_grace {
            subscription
                .past_due_at
                .is_some_and(|since| order.created_at <= since)
        } else {
            term.current_period_start <= order.created_at
        };
        if settled
            && current
            && order.created_at <= now
            && selected
                .as_ref()
                .is_none_or(|prior| prior.created_at < order.created_at)
        {
            selected = Some(order);
        }
    }
    if !matched_benefit_order {
        return Err(LookupError::Inconsistent);
    }
    Ok(selected.map(|order| order.id))
}

#[derive(Deserialize)]
struct Page<T> {
    items: Vec<T>,
    pagination: Pagination,
}

#[derive(Deserialize)]
struct Pagination {
    total_count: usize,
    max_page: u32,
}

fn read_pages<T: DeserializeOwned>(
    get: &mut impl FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError>,
    path: &str,
    filters: &[(&str, String)],
) -> Result<Vec<T>, LookupError> {
    let mut all = Vec::new();
    let mut expected = None;
    for page in 1..=MAX_PAGES {
        let mut query = filters.to_vec();
        query.push(("limit", "100".to_owned()));
        query.push(("page", page.to_string()));
        let reply: Page<T> = read(get, path, &query)?;
        let count = reply.pagination.total_count;
        let pages = reply.pagination.max_page;
        if pages > MAX_PAGES || expected.is_some_and(|prior| prior != (count, pages)) {
            return Err(LookupError::Unavailable);
        }
        expected = Some((count, pages));
        all.extend(reply.items);
        if page >= pages {
            return if all.len() == count {
                Ok(all)
            } else {
                Err(LookupError::Unavailable)
            };
        }
    }
    Err(LookupError::Unavailable)
}

fn read<T: DeserializeOwned>(
    get: &mut impl FnMut(&str, &[(&str, String)]) -> Result<Vec<u8>, LookupError>,
    path: &str,
    query: &[(&str, String)],
) -> Result<T, LookupError> {
    let bytes = get(path, query)?;
    if bytes.len() as u64 > MAX_RESPONSE_BYTES {
        return Err(LookupError::Inconsistent);
    }
    serde_json::from_slice(&bytes).map_err(|_| LookupError::Inconsistent)
}

#[derive(Clone, Copy)]
pub struct Headers<'a> {
    pub id: &'a str,
    pub timestamp: &'a str,
    pub signature: &'a str,
    pub api_version: &'a str,
}

pub enum SecretFormat {
    Standard,
    OriginalPolar,
}

pub struct WebhookVerifier {
    environment: Environment,
    seller: Uuid,
    key: Vec<u8>,
}

pub struct Delivery {
    pub(crate) environment: Environment,
    pub(crate) key: CustomerKey,
    pub(crate) id: String,
    pub(crate) received: DateTime<Utc>,
}

#[derive(Debug)]
pub enum WebhookError {
    TooLarge,
    Signature,
    Payload,
}

impl std::fmt::Display for WebhookError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => out.write_str("Polar webhook body exceeds its limit"),
            Self::Signature => out.write_str("Polar webhook signature or timestamp is invalid"),
            Self::Payload => out.write_str("Polar webhook payload or version is invalid"),
        }
    }
}

impl std::error::Error for WebhookError {}

#[derive(Deserialize)]
struct Event<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    api_version: &'a str,
    data: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct EventCustomer {
    id: Uuid,
    organization_id: Uuid,
    #[serde(rename = "type")]
    kind: String,
}

impl WebhookVerifier {
    pub fn new(
        environment: Environment,
        seller: Uuid,
        secret: &str,
        format: SecretFormat,
    ) -> Option<Self> {
        let encoded = secret.strip_prefix("whsec_")?;
        let key = match format {
            SecretFormat::Standard => STANDARD.decode(encoded).ok()?,
            SecretFormat::OriginalPolar => secret.as_bytes().to_vec(),
        };
        (key.len() >= 16 && !seller.is_nil()).then_some(Self {
            environment,
            seller,
            key,
        })
    }

    pub fn verify(
        &self,
        headers: Headers<'_>,
        bytes: &[u8],
        now: DateTime<Utc>,
    ) -> Result<Option<Delivery>, WebhookError> {
        if bytes.len() > MAX_WEBHOOK_BYTES {
            return Err(WebhookError::TooLarge);
        }
        if headers.id.is_empty()
            || headers.id.len() > 128
            || !headers
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
            || headers.timestamp.len() > 20
            || !headers.timestamp.bytes().all(|byte| byte.is_ascii_digit())
            || headers.signature.len() > 1024
        {
            return Err(WebhookError::Signature);
        }
        let timestamp: i64 = headers
            .timestamp
            .parse()
            .map_err(|_| WebhookError::Signature)?;
        if now.timestamp().abs_diff(timestamp) > 300 {
            return Err(WebhookError::Signature);
        }
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.key).map_err(|_| WebhookError::Signature)?;
        mac.update(headers.id.as_bytes());
        mac.update(b".");
        mac.update(headers.timestamp.as_bytes());
        mac.update(b".");
        mac.update(bytes);
        let valid = headers.signature.split_ascii_whitespace().any(|signature| {
            signature
                .strip_prefix("v1,")
                .and_then(|value| STANDARD.decode(value).ok())
                .is_some_and(|digest| mac.clone().verify_slice(&digest).is_ok())
        });
        if !valid {
            return Err(WebhookError::Signature);
        }
        let notice: Event<'_> = serde_json::from_slice(bytes).map_err(|_| WebhookError::Payload)?;
        if headers.api_version != API_VERSION || notice.api_version != API_VERSION {
            return Err(WebhookError::Payload);
        }
        if notice.kind != "customer.state_changed" {
            return Ok(None);
        }
        let data = notice.data.ok_or(WebhookError::Payload)?;
        let customer: EventCustomer =
            serde_json::from_value(data).map_err(|_| WebhookError::Payload)?;
        if customer.organization_id != self.seller || customer.kind != "individual" {
            return Ok(None);
        }
        if customer.id.is_nil() {
            return Err(WebhookError::Payload);
        }
        Ok(Some(Delivery {
            environment: self.environment,
            key: CustomerKey {
                seller: self.seller,
                customer: customer.id,
            },
            id: headers.id.to_owned(),
            received: now,
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::merchant::Revocation;

    #[test]
    fn denied_revocation_reports_the_http_status_without_identifiers() {
        let (result, warning) = revoke_with_reply(r#"{"error":"Forbidden"}"#, false);
        assert!(matches!(result, Err(LookupError::Unavailable)));
        assert!(
            warning.contains("Polar subscription revocation failed"),
            "{warning}"
        );
        assert!(
            warning.contains("stage=\"revoke\"") && warning.contains("http_status=403"),
            "{warning}"
        );
        assert!(!warning.contains("fixture-token"));
        assert!(!warning.contains(&Uuid::from_u128(5).to_string()));
    }

    #[test]
    fn already_canceled_reply_requires_confirmed_termination() {
        let (result, _) = revoke_with_reply(r#"{"error":"AlreadyCanceledSubscription"}"#, true);
        let Ok(Revocation::Confirmed { further_charges }) = result else {
            panic!("a reread of the canceled subscription should confirm revocation");
        };
        assert!(further_charges.is_empty());
    }

    fn revoke_with_reply(reply: &str, ends: bool) -> (Result<Revocation, LookupError>, String) {
        let seller = Uuid::from_u128(1);
        let monthly = Uuid::from_u128(2);
        let customer = Uuid::from_u128(4);
        let subscription = Uuid::from_u128(5);
        let config = Config::new(
            Environment::Sandbox,
            seller,
            monthly,
            Uuid::from_u128(3),
            Uuid::from_u128(6),
            None,
        )
        .unwrap();
        let polar = Polar::new(config, "fixture-token").unwrap();
        let date = "2026-12-01T00:00:00Z";
        let mut term = json!({
            "id": subscription, "product_id": monthly, "amount": 1000, "currency": "usd",
            "recurring_interval": "month", "recurring_interval_count": 1, "status": "active",
            "current_period_start": date, "current_period_end": date, "ends_at": null,
            "ended_at": null, "customer_id": customer,
            "customer": {"id": customer, "organization_id": seller, "type": "individual", "deleted_at": null},
            "product": {"id": monthly, "organization_id": seller, "is_recurring": true}
        });
        let mut replies = vec![
            ("GET", "200 OK", term.to_string()),
            ("DELETE", "403 Forbidden", reply.into()),
        ];
        if ends {
            term["status"] = json!("canceled");
            term["ended_at"] = json!(date);
            replies.push(("GET", "200 OK", term.to_string()));
            replies.push((
                "GET",
                "200 OK",
                json!({
                    "items": [], "pagination": {"total_count": 0, "max_page": 1}
                })
                .to_string(),
            ));
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for (method, status, body) in replies {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(8)))
                    .unwrap();
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(line.split_whitespace().next(), Some(method));
                while !line.is_empty() && line != "\r\n" {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                }
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nPolar-Version: {API_VERSION}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        #[derive(Clone, Default)]
        struct Warnings(Arc<Mutex<Vec<u8>>>);
        impl Write for Warnings {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().write(bytes)
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let warnings = Warnings::default();
        let captured = warnings.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || captured.clone())
            .finish();
        let result = tracing::subscriber::with_default(subscriber, || {
            polar.revoke_subscription(&origin, subscription, date.parse().unwrap(), Instant::now())
        });
        let warning = String::from_utf8(warnings.0.lock().unwrap().clone()).unwrap();
        (result, warning)
    }
}
