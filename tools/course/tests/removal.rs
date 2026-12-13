use chrono::{DateTime, Utc};
use course::account::retention_deadline;

fn utc(value: &str) -> DateTime<Utc> {
    value.parse().unwrap()
}

#[test]
fn retirement_deadline_clamps_leap_day_in_utc() {
    assert_eq!(
        retention_deadline(utc("2028-02-29T23:59:59.125Z")),
        Some(utc("2029-02-28T23:59:59.125Z"))
    );
}

#[test]
fn retirement_deadline_preserves_ordinary_calendar_dates_and_times() {
    assert_eq!(
        retention_deadline(utc("2027-03-01T04:05:06Z")),
        Some(utc("2028-03-01T04:05:06Z"))
    );
}
