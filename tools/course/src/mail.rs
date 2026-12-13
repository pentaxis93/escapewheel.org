use std::future::Future;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::clock::Clock;

pub struct CodeMail<'a> {
    pub delivery_id: Uuid,
    pub mailbox: &'a str,
    pub code: &'a str,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeliveryFailure {
    Retryable,
    Unavailable,
    Bounced,
}

pub trait Sender: Send + Sync {
    /// Deduplicate retries by delivery ID. Never log the message or its recipient.
    fn send(&self, mail: &CodeMail<'_>)
    -> impl Future<Output = Result<(), DeliveryFailure>> + Send;

    /// Record a private outcome without the mailbox or the code.
    fn failed(&self, delivery_id: Uuid, failure: DeliveryFailure);
}

pub(crate) async fn deliver(sender: &impl Sender, mail: &CodeMail<'_>, clock: &impl Clock) {
    for attempt in 1..=3 {
        if clock.now() >= mail.expires_at {
            return;
        }
        match sender.send(mail).await {
            Err(DeliveryFailure::Retryable) if attempt < 3 => {}
            Err(failure) => {
                sender.failed(mail.delivery_id, failure);
                return;
            }
            Ok(()) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use chrono::{TimeDelta, TimeZone};

    use super::*;

    #[derive(Default)]
    struct Mailbox {
        results: Mutex<VecDeque<DeliveryFailure>>,
        attempted: Mutex<Vec<Uuid>>,
        failed: Mutex<Vec<(Uuid, DeliveryFailure)>>,
    }

    impl Sender for Mailbox {
        async fn send(&self, mail: &CodeMail<'_>) -> Result<(), DeliveryFailure> {
            self.attempted.lock().unwrap().push(mail.delivery_id);
            self.results.lock().unwrap().pop_front().map_or(Ok(()), Err)
        }

        fn failed(&self, delivery_id: Uuid, failure: DeliveryFailure) {
            self.failed.lock().unwrap().push((delivery_id, failure));
        }
    }

    #[test]
    fn retries_are_bounded_and_bounces_report_only_the_delivery_outcome() {
        let now = Utc.with_ymd_and_hms(2026, 12, 18, 20, 0, 0).unwrap();
        let delivery_id = Uuid::from_u128(41);
        let mail = CodeMail {
            delivery_id,
            mailbox: "fixture@example.invalid",
            code: "12345678",
            expires_at: now + TimeDelta::minutes(10),
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let retry = Mailbox {
            results: Mutex::new(VecDeque::from([DeliveryFailure::Retryable; 4])),
            ..Mailbox::default()
        };
        runtime.block_on(deliver(&retry, &mail, &|| now));
        assert_eq!(*retry.attempted.lock().unwrap(), [delivery_id; 3]);
        assert_eq!(
            *retry.failed.lock().unwrap(),
            [(delivery_id, DeliveryFailure::Retryable)]
        );

        let bounce = Mailbox {
            results: Mutex::new(VecDeque::from([DeliveryFailure::Bounced])),
            ..Mailbox::default()
        };
        runtime.block_on(deliver(&bounce, &mail, &|| mail.expires_at));
        assert!(bounce.attempted.lock().unwrap().is_empty());
        runtime.block_on(deliver(&bounce, &mail, &|| now));
        assert_eq!(*bounce.attempted.lock().unwrap(), [delivery_id]);
        assert_eq!(
            *bounce.failed.lock().unwrap(),
            [(delivery_id, DeliveryFailure::Bounced)]
        );
    }
}
