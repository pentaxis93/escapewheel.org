use std::fmt::Write as _;

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;

use crate::edition::{LessonNo, successor};
use crate::place::{Place, may_open};

const INDEX: &str = include_str!("../templates/index.html");
const LESSON: &str = include_str!("../templates/lesson.html");
const SIGN_IN: &str = include_str!("../templates/sign-in.html");

pub(crate) fn escape(value: &str) -> String {
    let mut result = String::new();
    for ch in value.chars() {
        match ch {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#39;"),
            _ => result.push(ch),
        }
    }
    result
}

pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut html = String::new();
    for (index, piece) in template.split("{{").enumerate() {
        if index == 0 {
            html.push_str(piece);
        } else {
            let (key, tail) = piece.split_once("}}").expect("closed template marker");
            let (_, value) = values
                .iter()
                .find(|(name, _)| *name == key)
                .expect("known template marker");
            html.push_str(value);
            html.push_str(tail);
        }
    }
    html
}

fn witnesses(path: &str, row: &str) -> String {
    format!(
        "<a class=\"count\" href=\"https://escapewheel.org/statistics/#{row}\" data-counts=\"/counts\" data-addresses=\"{path}\" rel=\"noreferrer\">Witnesses</a>"
    )
}

pub fn lesson_document(number: LessonNo, lesson: &str) -> String {
    reading_document(number, lesson, "")
}

pub(crate) fn reading_document(number: LessonNo, lesson: &str, completion: &str) -> String {
    let number = number.0.to_string();
    fill(
        LESSON,
        &[
            ("number", &number),
            ("lesson", lesson),
            ("completion", completion),
            (
                "witnesses",
                &witnesses(
                    &format!("/course/lessons/{number}/"),
                    &format!("page-course-lessons-{number}"),
                ),
            ),
        ],
    )
}

pub(crate) fn sign_in(token: &str, message: &str, help: &str) -> String {
    fill(
        SIGN_IN,
        &[
            ("token", &escape(token)),
            ("message", &escape(message)),
            ("help", &escape(help)),
        ],
    )
}

pub(crate) fn document(title: &str, message: &str, help: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title} · Guided Practice</title><link rel=\"stylesheet\" href=\"/course/assets/course.css\"><main><h1>{title}</h1><p>{message}</p><p><a href=\"/course/\">Your place</a></p><p><a href=\"{}\">Help</a></p></main></html>",
        escape(help)
    )
}

pub(crate) fn index(controls: &str, place: Place, token: &str, help: &str) -> String {
    let mut earlier = String::new();
    if let Some(current) = place.current
        && current.number.0.get() > 1
    {
        earlier.push_str("<section><h2>Earlier lessons</h2><ul>");
        for n in 1..current.number.0.get() {
            let _ = write!(
                earlier,
                "<li><a href=\"/course/lessons/{n}/\">Lesson {n}</a></li>"
            );
        }
        earlier.push_str("</ul></section>");
    }
    let logout = format!(
        "<form method=\"post\" action=\"/course/sign-out\"><input type=\"hidden\" name=\"token\" value=\"{}\"><button>Sign out</button></form>",
        escape(token)
    );
    earlier.push_str("<p><a href=\"/journal/\">Your journal</a></p>");
    fill(
        INDEX,
        &[
            ("progress", controls),
            ("earlier", &earlier),
            ("logout", &logout),
            ("help", &escape(help)),
            ("witnesses", &witnesses("/course/", "page-course")),
        ],
    )
}

fn progress_form(
    name: &str,
    label: &str,
    number: LessonNo,
    extra: &str,
    token: &str,
    revision: i64,
) -> String {
    format!(
        "<form method=\"post\" action=\"/progress/{name}\"><input type=\"hidden\" name=\"token\" value=\"{}\"><input type=\"hidden\" name=\"number\" value=\"{}\"><input type=\"hidden\" name=\"revision\" value=\"{revision}\">{extra}<button id=\"{name}\">{label}</button></form>",
        escape(token),
        number.0,
    )
}

pub(crate) fn lesson_completion(place: Place, number: LessonNo, token: &str) -> String {
    if place
        .current
        .is_some_and(|opening| opening.number == number && !opening.complete)
    {
        progress_form(
            "complete",
            "Mark complete",
            number,
            "",
            token,
            place.revision,
        )
    } else {
        String::new()
    }
}

pub(crate) fn controls(
    place: Place,
    numbers: &[LessonNo],
    token: &str,
    now: DateTime<Utc>,
    help: &str,
) -> String {
    let mut html = String::new();
    let action = |name, label, number, extra: &str| {
        progress_form(name, label, number, extra, token, place.revision)
    };
    if let Some(current) = place.current {
        let local = now.with_timezone(&current.zone);
        let date = local.date_naive();
        let n = current.number.0.get();
        let completed = if current.complete { n } else { n - 1 };
        let status = if current.complete {
            "Complete"
        } else {
            "In progress"
        };
        let _ = write!(
            html,
            "<p><a href=\"/course/lessons/{n}/\">Lesson {n}</a> · {status}</p><p>Completed lessons: {completed}</p><p>Time zone: {} · <time>{date}</time></p>",
            current.zone
        );
        if let Some(next) = next_boundary(now, current.zone) {
            let shown = next
                .with_timezone(&current.zone)
                .format("%Y-%m-%d %H:%M %Z");
            let refresh_after = next.signed_duration_since(now).num_milliseconds();
            let _ = write!(
                html,
                "<p>Next local date begins <time data-refresh-after=\"{refresh_after}\" datetime=\"{}\">{shown}</time>.</p>",
                next.to_rfc3339()
            );
        }
        if let Some(due) = current.opened.succ_opt() {
            let _ = write!(html, "<p>Earliest next opening: <time>{due}</time>.</p>");
        }
        if !current.complete {
            html.push_str(&action("complete", "Mark complete", current.number, ""));
        } else if may_open(current.opened, current.complete, date) {
            if let Some(next) = successor(Some(current.number), numbers) {
                html.push_str(&action("next", "Open next lesson", next, ""));
            } else {
                tracing::warn!("course publication cannot serve an eligible next lesson");
                let _ = write!(
                    html,
                    "<p>The next lesson is temporarily unavailable. Your completed work is saved. <a href=\"{}\">Get help</a>.</p>",
                    escape(help)
                );
            }
        }
    } else {
        html.push_str("<p>Completed lessons: 0</p>");
        if let Some(first) = successor(None, numbers) {
            let mut select = String::from(
                "<label for=\"zone\">Time zone</label><select id=\"zone\" name=\"zone\" required><option value=\"\">Choose your time zone</option>",
            );
            for zone in chrono_tz::TZ_VARIANTS {
                let _ = write!(select, "<option>{zone}</option>");
            }
            select.push_str("</select>");
            html.push_str(&action("begin", "Begin", first, &select));
        } else {
            tracing::warn!("course publication has no first lesson");
            let _ = write!(
                html,
                "<p>The first lesson is temporarily unavailable. <a href=\"{}\">Get help</a>.</p>",
                escape(help)
            );
        }
    }
    html
}

/// Find the first representable instant of the following local date,
/// including a midnight gap or an entirely skipped calendar date.
pub fn next_boundary(now: DateTime<Utc>, zone: Tz) -> Option<DateTime<Utc>> {
    let today = now.with_timezone(&zone).date_naive();
    let next = today.succ_opt()?;
    if let Some(midnight) = local_midnight_after(zone, next, now) {
        return Some(midnight);
    }
    // Midnight falls in a gap. Search UTC for the first instant on a
    // later local date. An offset transition can skip more than one day.
    let mut start = now.timestamp();
    let mut end = now.checked_add_signed(TimeDelta::days(3))?.timestamp();
    if DateTime::from_timestamp(end, 0)?
        .with_timezone(&zone)
        .date_naive()
        <= today
    {
        return None;
    }
    while end - start > 1 {
        let middle = start + (end - start) / 2;
        let local = DateTime::from_timestamp(middle, 0)?
            .with_timezone(&zone)
            .date_naive();
        if local > today {
            end = middle;
        } else {
            start = middle;
        }
    }
    DateTime::from_timestamp(end, 0)
}

fn local_midnight_after(zone: Tz, date: NaiveDate, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let midnight = zone.from_local_datetime(&date.and_hms_opt(0, 0, 0)?);
    let convert = |local: DateTime<Tz>| local.to_utc();
    midnight
        .earliest()
        .map(convert)
        .filter(|time| *time > now)
        .or_else(|| midnight.latest().map(convert).filter(|time| *time > now))
}
