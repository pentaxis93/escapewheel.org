//! Invented dependencies for the loopback course fixture.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::Purchases;
use crate::clock::Clock;
use crate::edition::{Casting, Lesson, LessonNo, Source};
use crate::inventory::{Inventory, VERSION};
use crate::mail::{CodeMail, DeliveryFailure, Sender};
use crate::merchant::{CustomerKey, Environment, Grant, Snapshot};
use crate::polar::LookupError;

pub const SELLER: Uuid = Uuid::from_u128(101);
pub const FIRST: &str = "first-reader@example.invalid";
pub const SECOND: &str = "second-reader@example.invalid";
pub const PRIVATE_LESSON: &str = "invented-lesson-guidance-apple-river";

pub struct InventedPurchases;

impl Purchases for InventedPurchases {
    async fn exact(
        &self,
        mailbox: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Snapshot>, LookupError> {
        let customer = match mailbox {
            FIRST => 111,
            SECOND => 121,
            _ => return Ok(None),
        };
        Ok(Some(Snapshot {
            environment: Environment::Sandbox,
            key: CustomerKey {
                seller: SELLER,
                customer: Uuid::from_u128(customer),
            },
            mailbox: Some(mailbox.to_owned()),
            grants: vec![Grant {
                subscription: Uuid::from_u128(customer + 1),
                order: Uuid::from_u128(customer + 2),
                benefit_grant: Uuid::from_u128(customer + 3),
                valid_until: now + TimeDelta::days(30),
            }],
        }))
    }
}

#[derive(Clone, Default)]
pub struct InventedMail(Arc<Mutex<BTreeMap<String, String>>>);

impl InventedMail {
    pub fn take_code(&self, mailbox: &str) -> Option<String> {
        self.0.lock().unwrap().remove(mailbox)
    }
}

impl Sender for InventedMail {
    async fn send(&self, mail: &CodeMail<'_>) -> Result<(), DeliveryFailure> {
        self.0
            .lock()
            .unwrap()
            .insert(mail.mailbox.to_owned(), mail.code.to_owned());
        Ok(())
    }

    fn failed(&self, _: Uuid, _: DeliveryFailure) {}
}

#[derive(Clone)]
pub struct FixtureClock(Arc<Mutex<DateTime<Utc>>>);

impl FixtureClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self(Arc::new(Mutex::new(now)))
    }

    pub fn advance(&self, elapsed: TimeDelta) {
        *self.0.lock().unwrap() += elapsed;
    }
}

impl Clock for FixtureClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// Produce two lessons with equivalent text and a deliberately unreadable movie.
pub fn edition(root: &Path) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    use std::fs;

    fs::create_dir(root)?;
    let mut inventory = Inventory {
        version: VERSION,
        source_revision: "a".repeat(40),
        review_digest: String::new(),
        lessons: Vec::new(),
        reviewed_inputs: BTreeMap::new(),
        files: BTreeMap::new(),
    };
    for number in [1_u32, 2] {
        let lesson = root.join(number.to_string());
        fs::create_dir(&lesson)?;
        let body = format!(
            "<h1>Lesson {number}</h1><p>{PRIVATE_LESSON}</p><video controls preload=\"none\" src=\"video.mp4\"></video><h2>Demonstration as text</h2><p>Set the imaginary dial on the table.</p>"
        );
        for (file, bytes) in [
            ("index.html", body.as_bytes()),
            ("video.mp4", b"invented unreadable movie".as_slice()),
        ] {
            fs::write(lesson.join(file), bytes)?;
            inventory.files.insert(
                format!("{number}/{file}"),
                format!("{:x}", Sha256::digest(bytes)),
            );
        }
        inventory.lessons.push(Lesson {
            number: LessonNo(number.try_into()?),
            source: Source::Station(Casting {
                seq: number - 1,
                slug: format!("{number}-invented"),
                position: 2,
            }),
            starts_new_pass: false,
        });
    }
    inventory.review_digest = inventory.digest()?;
    fs::write(root.join("inventory.json"), serde_json::to_vec(&inventory)?)?;
    Ok(inventory.review_digest)
}
