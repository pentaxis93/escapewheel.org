#[test]
fn the_course_migrator_includes_durable_login_attempts() {
    let migrations = sqlx::migrate!("./migrations");

    assert!(
        migrations
            .iter()
            .any(|migration| migration.version == 3 && migration.description == "login"),
        "the member schema needs durable login attempts for single-use codes",
    );
}

use course::session::{COOKIE_NAME, Security, clear_cookie, cookie};

#[test]
fn the_course_cookie_is_opaque_and_host_only() {
    let security = Security::new([67; 32], "https://course.example.invalid").unwrap();
    let challenge = security.challenge().unwrap();
    let value = cookie(&challenge.handle).unwrap();

    assert!(value.starts_with(&format!("{COOKIE_NAME}=")));
    assert!(value.ends_with("; Path=/; Secure; HttpOnly; SameSite=Lax"));
    assert!(!value.contains("Domain="));
    assert!(cookie("not an opaque handle").is_none());
    assert!(clear_cookie().ends_with("; Max-Age=0"));
}

#[test]
fn a_configured_origin_cannot_include_a_path_or_credentials() {
    let key = [67; 32];
    assert!(Security::new(key, "http://course.example.invalid").is_none());
    assert!(Security::new(key, "https://course.example.invalid/lesson").is_none());
    assert!(Security::new(key, "https://user@course.example.invalid").is_none());
}

#[test]
fn the_merchant_address_filter_requires_one_exact_individual() {
    use chrono::{TimeZone, Utc};
    use course::merchant::Environment;
    use course::polar::{Config, LookupError};
    use serde_json::json;
    use uuid::Uuid;

    let seller = Uuid::from_u128(41);
    let config = Config::new(
        Environment::Sandbox,
        seller,
        Uuid::from_u128(42),
        Uuid::from_u128(43),
        Uuid::from_u128(44),
        None,
    )
    .unwrap();
    let mailbox = "fixture@example.invalid";
    let now = Utc.with_ymd_and_hms(2026, 12, 14, 20, 0, 0).unwrap();
    let reply = |addresses: &[&str]| {
        let items: Vec<_> = addresses
            .iter()
            .enumerate()
            .map(|(index, email)| {
                json!({
                    "id": Uuid::from_u128(index as u128 + 50),
                    "organization_id": seller,
                    "type": "individual",
                    "deleted_at": null,
                    "email": email,
                })
            })
            .collect();
        serde_json::to_vec(&json!({
            "items": items,
            "pagination": {"total_count": items.len(), "max_page": 1},
        }))
        .unwrap()
    };

    let alias = config.lookup_address_with(mailbox, now, |path, query| {
        assert_eq!(path, "/v1/customers/");
        assert!(
            query
                .iter()
                .any(|(name, value)| *name == "email" && value == mailbox)
        );
        Ok(reply(&["fixture+alias@example.invalid"]))
    });
    assert!(matches!(alias, Ok(None)));

    let duplicate = config.lookup_address_with(mailbox, now, |path, _| {
        assert_eq!(path, "/v1/customers/");
        Ok(reply(&[mailbox, mailbox]))
    });
    assert!(matches!(duplicate, Err(LookupError::Inconsistent)));
}
