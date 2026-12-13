use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use course::edition::LessonNo;
use course::place::{Action, Command, Place, may_open};

#[test]
fn friday_completion_does_not_cost_an_extra_day() {
    let monday = "2026-12-14".parse().unwrap();
    let friday = "2026-12-18".parse().unwrap();

    assert!(!may_open(monday, false, friday));
    assert!(may_open(monday, true, friday));
    assert!(!may_open(friday, true, friday));
    assert!(!may_open(friday, true, monday));
}

fn lesson(number: u32) -> LessonNo {
    LessonNo(number.try_into().unwrap())
}

fn release(last: u32) -> Vec<LessonNo> {
    (1..=last).map(lesson).collect()
}

fn utc(value: &str) -> DateTime<Utc> {
    value.parse().unwrap()
}

fn submit(
    place: Place,
    action: Action,
    number: u32,
    released: &[LessonNo],
    at: &str,
) -> Option<Place> {
    place
        .transition(
            Command {
                revision: place.revision,
                number: lesson(number),
                action,
            },
            released,
            utc(at),
        )
        .unwrap()
}

fn begin(released: &[LessonNo], zone: Tz, at: &str) -> Place {
    submit(Place::default(), Action::Begin(zone), 1, released, at).unwrap()
}

fn complete(place: Place, number: u32, released: &[LessonNo], at: &str) -> Place {
    submit(place, Action::Complete, number, released, at).unwrap()
}

#[test]
fn the_begin_zone_still_applies_after_travel() {
    let ids = release(3);
    let at = "2026-12-15T07:50:00Z";
    let started = begin(&ids, chrono_tz::America::Los_Angeles, at);
    let done = complete(started, 1, &ids, at);
    assert_eq!(
        started.current.unwrap().opened,
        done.current.unwrap().opened
    );
    assert_eq!(done.revision, started.revision + 1);
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-12-15T07:59:59Z").is_none());
    let next = submit(done, Action::OpenNext, 2, &ids, "2026-12-15T08:00:00Z").unwrap();
    let opening = next.current.unwrap();
    assert_eq!(opening.zone, chrono_tz::America::Los_Angeles);
    assert_eq!(opening.number, lesson(2));
    assert!(!opening.complete);
}

#[test]
fn a_backward_clock_does_not_open_another_lesson() {
    let ids = release(2);
    let at = "2026-12-15T00:01:00Z";
    let done = complete(begin(&ids, chrono_tz::UTC, at), 1, &ids, at);
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-12-14T23:59:00Z").is_none());
}

#[test]
fn a_short_day_ends_before_twenty_four_hours() {
    let ids = release(2);
    let at = "2026-03-08T05:30:00Z";
    let done = complete(begin(&ids, chrono_tz::America::New_York, at), 1, &ids, at);
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-03-09T03:59:59Z").is_none());
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-03-09T04:00:00Z").is_some());
}

#[test]
fn a_long_day_can_still_be_current_after_twenty_four_hours() {
    let ids = release(2);
    let at = "2026-11-01T04:00:00Z";
    let done = complete(begin(&ids, chrono_tz::America::New_York, at), 1, &ids, at);
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-11-02T04:59:59Z").is_none());
    assert!(submit(done, Action::OpenNext, 2, &ids, "2026-11-02T05:00:00Z").is_some());
}

#[test]
fn a_skipped_midnight_still_changes_the_local_date() {
    let ids = release(2);
    let at = "2018-11-04T02:59:59Z";
    let done = complete(begin(&ids, chrono_tz::America::Sao_Paulo, at), 1, &ids, at);
    assert!(submit(done, Action::OpenNext, 2, &ids, at).is_none());
    let next = submit(done, Action::OpenNext, 2, &ids, "2018-11-04T03:00:00Z").unwrap();
    assert_eq!(next.current.unwrap().opened.to_string(), "2018-11-04");
}

#[test]
fn a_month_away_still_allows_only_the_immediate_successor() {
    let ids = release(3);
    let at = "2026-11-15T20:00:00Z";
    let later = "2026-12-15T20:00:00Z";
    let done = complete(begin(&ids, chrono_tz::UTC, at), 1, &ids, later);
    assert!(submit(done, Action::OpenNext, 3, &ids, later).is_none());
    let next = submit(done, Action::OpenNext, 2, &ids, later).unwrap();
    let done = complete(next, 2, &ids, later);
    assert!(submit(done, Action::OpenNext, 3, &ids, later).is_none());
}

#[test]
fn lesson_eight_opens_only_after_release() {
    let ids = release(8);
    let at = "2026-12-14T12:00:00Z";
    let mut place = complete(begin(&ids[..7], chrono_tz::UTC, at), 1, &ids, at);
    for number in 2..=7 {
        let at = format!("2026-12-{}T12:00:00Z", 13 + number);
        let next = submit(place, Action::OpenNext, number, &ids[..7], &at).unwrap();
        place = complete(next, number, &ids, &at);
    }
    let at = "2026-12-21T12:00:00Z";
    assert!(submit(place, Action::OpenNext, 8, &ids[..7], at).is_none());
    assert!(submit(place, Action::OpenNext, 8, &ids, at).is_some());
}

#[test]
fn a_late_joiner_begins_at_one() {
    let ids = release(8);
    let at = "2030-12-15T20:00:00Z";
    let empty = Place::default();
    assert!(submit(empty, Action::Begin(chrono_tz::UTC), 8, &ids, at).is_none());
    assert_eq!(
        begin(&ids, chrono_tz::UTC, at).current.unwrap().number,
        lesson(1)
    );
}

#[test]
fn a_stale_form_and_a_wrong_completion_do_not_change_place() {
    let ids = release(3);
    let at = "2026-12-14T12:00:00Z";
    let started = begin(&ids, chrono_tz::UTC, at);
    assert!(submit(started, Action::Complete, 2, &ids, at).is_none());
    let done = complete(started, 1, &ids, at);
    let stale = Command {
        revision: started.revision,
        number: lesson(2),
        action: Action::OpenNext,
    };
    assert_eq!(
        done.transition(stale, &ids, utc("2026-12-15T12:00:00Z"))
            .unwrap(),
        None
    );
}
