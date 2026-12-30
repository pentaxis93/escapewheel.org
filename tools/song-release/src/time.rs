use chrono::{DateTime, SecondsFormat};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(pub u64);

impl Moment {
    pub fn now() -> Self {
        Self(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        )
    }

    pub fn plus(self, seconds: u64) -> Self {
        Self(self.0.saturating_add(seconds))
    }

    pub fn since(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }

    pub fn next_eight_utc(self) -> Self {
        let since_eight = (self.0 + 16 * 3600) % 86400;
        self.plus(86400 - since_eight)
    }
}

impl TryFrom<String> for Moment {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let invalid = "expected an RFC 3339 moment at or after the epoch";
        let time = DateTime::parse_from_rfc3339(&text).map_err(|_| invalid)?;
        Ok(Self(u64::try_from(time.timestamp()).map_err(|_| invalid)?))
    }
}

impl From<Moment> for String {
    fn from(moment: Moment) -> Self {
        DateTime::from_timestamp(moment.0 as i64, 0)
            .expect("job timestamps are within the calendar range")
            .to_rfc3339_opts(SecondsFormat::Secs, true)
    }
}
