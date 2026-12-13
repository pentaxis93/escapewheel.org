use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use course::merchant::{CustomerKey, Environment, Snapshot};
use course::polar::{API_VERSION, Config, Headers, LookupError, SecretFormat, WebhookVerifier};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use uuid::Uuid;

const SELLER: &str = "10000000-0000-4000-8000-000000000001";
const CUSTOMER: &str = "10000000-0000-4000-8000-000000000002";
const MONTH: &str = "10000000-0000-4000-8000-000000000003";
const YEAR: &str = "10000000-0000-4000-8000-000000000004";
const BENEFIT: &str = "10000000-0000-4000-8000-000000000006";
const NOW: &str = "2026-12-18T20:00:00Z";

#[test]
fn the_course_migrator_includes_durable_grant_reconciliation() {
    let migrations = sqlx::migrate!("./migrations");

    assert!(
        migrations
            .iter()
            .any(|migration| migration.version == 2 && migration.description == "grants"),
        "the member schema needs its durable grant reconciliation migration",
    );
}

fn config() -> Config {
    Config::new(
        Environment::Sandbox,
        SELLER.parse().unwrap(),
        MONTH.parse().unwrap(),
        YEAR.parse().unwrap(),
        BENEFIT.parse().unwrap(),
        Some(TimeDelta::hours(24)),
    )
    .unwrap()
}

fn key() -> CustomerKey {
    CustomerKey {
        seller: SELLER.parse().unwrap(),
        customer: CUSTOMER.parse().unwrap(),
    }
}

fn lookup(edit: impl Fn(&str, &mut Value)) -> Result<Snapshot, LookupError> {
    config().lookup_with(key(), NOW.parse().unwrap(), |path, _| {
        let fixture = if path.ends_with("/state") {
            include_str!("fixtures/polar/state.json")
        } else if path.starts_with("/v1/subscriptions/") {
            include_str!("fixtures/polar/subscription.json")
        } else if path == "/v1/benefit-grants/" {
            include_str!("fixtures/polar/benefits.json")
        } else {
            assert_eq!(path, "/v1/orders/");
            include_str!("fixtures/polar/orders.json")
        };
        let mut value = serde_json::from_str(fixture).unwrap();
        edit(path, &mut value);
        Ok(serde_json::to_vec(&value).unwrap())
    })
}

#[test]
fn a_zero_order_with_matching_records_verifies_access() {
    let access = lookup(|_, _| {}).unwrap();
    assert_eq!(access.key(), key());
    assert_eq!(access.mailbox(), Some("fixture@example.invalid"));
    assert_eq!(access.grants().len(), 1);
    assert_eq!(
        access.grants()[0].valid_until,
        "2027-01-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap()
    );
}

#[test]
fn a_wrong_seller_cannot_grant_access() {
    let result = lookup(|path, value| {
        if path.ends_with("/state") {
            value["organization_id"] = json!(Uuid::nil());
        }
    });
    assert!(matches!(result, Err(LookupError::Inconsistent)));
}

#[test]
fn a_kit_order_cannot_satisfy_course_purchase_evidence() {
    let result = lookup(|path, value| {
        if path == "/v1/orders/" {
            value["items"][0]["product_id"] = json!(Uuid::nil());
        }
    });
    assert!(matches!(result, Err(LookupError::Inconsistent)));
}

#[test]
fn a_kit_buyer_without_a_course_benefit_has_no_course_grant() {
    let kit_benefit = "20000000-0000-4000-8000-000000000006";
    let kit_product = "20000000-0000-4000-8000-000000000003";
    let snapshot = lookup(|path, value| {
        if path.ends_with("/state") {
            value["granted_benefits"][0]["benefit_id"] = json!(kit_benefit);
            value["active_subscriptions"] = json!([]);
        } else if path == "/v1/orders/" {
            let order = &mut value["items"][0];
            order["product_id"] = json!(kit_product);
            order["product"]["id"] = json!(kit_product);
            order["product"]["is_recurring"] = json!(false);
            order["product"]["recurring_interval"] = Value::Null;
            order["product"]["recurring_interval_count"] = Value::Null;
            order["subscription_id"] = Value::Null;
            order["subscription"] = Value::Null;
            order["billing_reason"] = json!("purchase");
        }
    })
    .unwrap();
    assert_eq!(snapshot.key(), key());
    assert_eq!(snapshot.mailbox(), Some("fixture@example.invalid"));
    assert!(snapshot.grants().is_empty());
}

#[test]
fn cancellation_at_the_boundary_preserves_the_term() {
    let snapshot = lookup(|path, value| {
        if path.starts_with("/v1/subscriptions/") {
            value["cancel_at_period_end"] = json!(true);
            value["ends_at"] = json!("2027-01-01T00:00:00Z");
        }
    })
    .unwrap();
    assert_eq!(snapshot.grants().len(), 1);
}

#[test]
fn grace_ends_at_the_verified_failure_window() {
    let snapshot = lookup(|path, value| {
        if path.ends_with("/state") {
            value["active_subscriptions"] = json!([]);
        } else if path.starts_with("/v1/subscriptions/") {
            value["status"] = json!("past_due");
            value["past_due_at"] = json!("2026-12-18T01:00:00Z");
        }
    })
    .unwrap();
    assert_eq!(
        snapshot.grants()[0].valid_until,
        "2026-12-19T01:00:00Z".parse::<DateTime<Utc>>().unwrap()
    );
}

#[test]
fn revoked_grace_cannot_extend_access() {
    let snapshot = lookup(|path, value| {
        if path.ends_with("/state") {
            value["active_subscriptions"] = json!([]);
        } else if path == "/v1/benefit-grants/" {
            value["items"][0]["is_granted"] = json!(false);
            value["items"][0]["is_revoked"] = json!(true);
            value["items"][0]["revoked_at"] = json!("2026-12-18T19:00:00Z");
        }
    })
    .unwrap();
    assert!(snapshot.grants().is_empty());
}

#[test]
fn failed_renewal_does_not_inherit_the_previous_order() {
    let snapshot = lookup(|path, value| {
        if path == "/v1/orders/" {
            value["items"][0]["created_at"] = json!("2026-11-01T00:00:00Z");
        }
    })
    .unwrap();
    assert!(snapshot.grants().is_empty());
}

#[test]
fn verified_delivery_checks_original_bytes_and_freshness() {
    let now: DateTime<Utc> = NOW.parse().unwrap();
    let timestamp = now.timestamp().to_string();
    let body = format!(
        "{{\"type\":\"customer.state_changed\",\"api_version\":\"{API_VERSION}\",\"data\":{{\"id\":\"{CUSTOMER}\",\"organization_id\":\"{SELLER}\",\"type\":\"individual\"}}}}"
    );
    let key = [11; 32];
    let verifier = WebhookVerifier::new(
        Environment::Sandbox,
        SELLER.parse().unwrap(),
        &format!("whsec_{}", STANDARD.encode(key)),
        SecretFormat::Standard,
    )
    .unwrap();
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).unwrap();
    mac.update(format!("notice-1.{timestamp}.{body}").as_bytes());
    let signature = format!("v1,{}", STANDARD.encode(mac.finalize().into_bytes()));
    let headers = Headers {
        id: "notice-1",
        timestamp: &timestamp,
        signature: &signature,
        api_version: API_VERSION,
    };
    assert!(
        verifier
            .verify(headers, body.as_bytes(), now)
            .unwrap()
            .is_some()
    );
    assert!(
        verifier
            .verify(headers, format!("{body}\n").as_bytes(), now)
            .is_err()
    );
    assert!(
        verifier
            .verify(headers, body.as_bytes(), now + TimeDelta::seconds(301))
            .is_err()
    );
}
