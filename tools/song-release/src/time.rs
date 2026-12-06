use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(pub u64);

impl Moment {
    /// The shell's clock read; decisions receive a moment instead.
    pub fn now() -> Self {
        Self(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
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
        let within_day = self.0 % 86_400;
        let wait = if within_day < 28_800 {
            28_800 - within_day
        } else {
            86_400 - within_day + 28_800
        };
        self.plus(wait)
    }
}

fn leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn month_days(year: u64, month: u64) -> u64 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A Gregorian cycle has 400 years and 146,097 days. Starting at
        // 1970 keeps the remaining walk below 400 years, even for large moments.
        let days = self.0 / 86_400;
        let mut year = 1970 + (days / 146_097) * 400;
        let mut remaining = days % 146_097;
        loop {
            let length = if leap(year) { 366 } else { 365 };
            if remaining < length {
                break;
            }
            remaining -= length;
            year += 1;
        }
        let mut month = 1;
        while remaining >= month_days(year, month) {
            remaining -= month_days(year, month);
            month += 1;
        }
        let seconds = self.0 % 86_400;
        write!(
            f,
            "{year:04}-{month:02}-{:02}T{:02}:{:02}:{:02}Z",
            remaining + 1,
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}

impl FromStr for Moment {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid =
            || "expected a UTC moment as YYYY-MM-DDTHH:MM:SSZ at or after the epoch".to_string();
        let bytes = text.as_bytes();
        if bytes.len() != 20
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || bytes[10] != b'T'
            || bytes[13] != b':'
            || bytes[16] != b':'
            || bytes[19] != b'Z'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, b)| matches!(i, 4 | 7 | 10 | 13 | 16 | 19) || b.is_ascii_digit())
        {
            return Err(invalid());
        }
        let number = |from, to| text[from..to].parse::<u64>().map_err(|_| invalid());
        let year = number(0, 4)?;
        let month = number(5, 7)?;
        let day = number(8, 10)?;
        let hour = number(11, 13)?;
        let minute = number(14, 16)?;
        let second = number(17, 19)?;
        if year < 1970
            || !(1..=12).contains(&month)
            || day == 0
            || day > month_days(year, month)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(invalid());
        }
        let leap_days_before = |y: u64| y / 4 - y / 100 + y / 400;
        let days = 365 * (year - 1970) + leap_days_before(year - 1) - leap_days_before(1969)
            + (1..month).map(|m| month_days(year, m)).sum::<u64>()
            + day
            - 1;
        Ok(Self(days * 86_400 + hour * 3600 + minute * 60 + second))
    }
}
impl TryFrom<String> for Moment {
    type Error = String;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}
impl From<Moment> for String {
    fn from(moment: Moment) -> Self {
        moment.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written_and_read_as_rfc_3339() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_827_696, "2000-02-29T12:34:56Z"),
            (1_796_585_340, "2026-12-06T19:29:00Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            let moment = Moment(seconds);
            assert_eq!(moment.to_string(), text);
            assert_eq!(text.parse::<Moment>().unwrap(), moment);
            let json = serde_json::to_string(&moment).unwrap();
            assert_eq!(json, format!("\"{text}\""));
            assert_eq!(serde_json::from_str::<Moment>(&json).unwrap(), moment);
        }
        for bad in [
            "not a moment",
            "",
            "2026-02-29T00:00:00Z",
            "2100-02-29T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:60Z",
            "1969-12-31T23:59:59Z",
            "2026-01-01T00:00:00+00:00",
            "2026-01-01T00:00:00.1Z",
            "é026-01-01T00:00:00Z",
        ] {
            assert!(bad.parse::<Moment>().is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn the_next_eight_utc_is_today_before_eight_and_tomorrow_from_eight() {
        for (before, after) in [
            ("2026-12-06T07:59:59Z", "2026-12-06T08:00:00Z"),
            ("2026-12-06T08:00:00Z", "2026-12-07T08:00:00Z"),
            ("2026-12-31T23:59:59Z", "2027-01-01T08:00:00Z"),
            ("2000-02-28T08:00:00Z", "2000-02-29T08:00:00Z"),
        ] {
            assert_eq!(
                before.parse::<Moment>().unwrap().next_eight_utc(),
                after.parse().unwrap()
            );
        }
    }

    #[test]
    fn a_moment_adds_seconds_and_measures_elapsed_seconds() {
        assert_eq!(Moment(10).plus(70), Moment(80));
        assert_eq!(Moment(80).since(Moment(10)), 70);
        assert_eq!(Moment(10).since(Moment(80)), 0);
    }
}
