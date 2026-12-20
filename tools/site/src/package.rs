//! What the Installation page states of a face: the facts of its package,
//! as its manifest records them, and what its code reads from the watch.
//! face-unpack reads the facts from the package and keeps no face whose
//! package would make the page untrue (ADR 0043); what the code reads is
//! read here from the code itself, and whatever the page could not say
//! truly is a problem, so that `site check` stops before the page is wrong.

use std::collections::BTreeSet;

use face_check::gap::sources_in;

pub use face_unpack::facts::SIGNER;

/// The Wear OS version an API level is, for the levels a Watch Face Format
/// package can declare.
fn wear_os(level: u32) -> Option<&'static str> {
    match level {
        33 => Some("4"),
        34 => Some("5"),
        35 => Some("5.1"),
        36 => Some("6"),
        _ => None,
    }
}

/// What a package requires of a watch, in words: the Wear OS version its
/// minimum API level is, where the table has it.
#[must_use]
pub fn requires(level: u32) -> String {
    match wear_os(level) {
        Some(version) => format!("Wear OS {version} or later (API level {level})"),
        None => format!("API level {level} or later"),
    }
}

/// The word for what every face reads: the time and the date.
pub const CLOCK: &str = "The clock";

/// The sources of the time and the date, by how their names begin. The moon's
/// phase is among them: the format computes it from the date.
const CLOCK_SOURCES: [&str; 14] = [
    "UTC_TIMESTAMP",
    "MILLISECOND",
    "SECOND",
    "MINUTE",
    "HOUR",
    "DAY",
    "FIRST_DAY_OF_WEEK",
    "MONTH",
    "YEAR",
    "WEEK_IN_",
    "IS_24_HOUR_MODE",
    "IS_DAYLIGHT_SAVING_TIME",
    "TIMEZONE",
    "AMPM_",
];

/// The moon's phase, which the format computes from the date.
const MOON: &str = "MOON_PHASE_";

/// What else a face can read, in the order a page lists it: how the
/// sources' names begin, and the word that is true of any of them.
const FAMILIES: [(&str, &str); 7] = [
    ("LANGUAGE_LOCALE_NAME", "language"),
    ("HEART_RATE", "heart rate"),
    ("STEP_", "steps"),
    ("BATTERY_", "battery"),
    ("ACCELEROMETER_", "motion"),
    ("UNREAD_NOTIFICATION_COUNT", "notifications"),
    ("WEATHER", "weather"),
];

/// The format's elements that read nothing of the watch but the clock, and
/// that only where they are the clock's own: the face's structure, its
/// texts, images and drawing, its conditions, its clocks and hands, and the
/// wearer's own settings of it. What such an element takes from the watch
/// it names as a `[SOURCE]` in a text or an attribute, which is read apart.
const ELEMENTS_READING_NOTHING: [&str; 62] = [
    "WatchFace",
    "Metadata",
    "Scene",
    "Group",
    "Variant",
    "Transform",
    "Condition",
    "Expressions",
    "Expression",
    "Compare",
    "Default",
    "Parameter",
    "Reference",
    "PartText",
    "Text",
    "TextCircular",
    "Template",
    "Font",
    "Underline",
    "StrikeThrough",
    "Upper",
    "Lower",
    "InlineImage",
    "BitmapFonts",
    "BitmapFont",
    "Character",
    "Word",
    "PartImage",
    "Image",
    "Images",
    "PartAnimatedImage",
    "AnimatedImage",
    "AnimatedImages",
    "SequenceImages",
    "Thumbnail",
    "PartDraw",
    "Line",
    "Arc",
    "Ellipse",
    "Rectangle",
    "RoundRectangle",
    "Fill",
    "Stroke",
    "LinearGradient",
    "RadialGradient",
    "SweepGradient",
    "AnalogClock",
    "HourHand",
    "MinuteHand",
    "SecondHand",
    "Sweep",
    "Tick",
    "DigitalClock",
    "TimeText",
    "UserConfigurations",
    "ListConfiguration",
    "ListOption",
    "BooleanConfiguration",
    "BooleanOption",
    "ColorConfiguration",
    "ColorOption",
    "ScreenReader",
];

/// The elements that read the watch with no source named, each with the
/// word of [`FAMILIES`] that says what it reads: a `Gyro` moves its part by
/// the watch's tilt.
const ELEMENTS_READING: [(&str, &str); 1] = [("Gyro", "motion")];

/// What a face's code reads beyond the clock, as words in the page's order.
///
/// # Errors
///
/// Each thing the code reads that the page has no word for, and each
/// element the page cannot say reads nothing: a complication slot, which
/// shows what another app supplies, and any element in neither list above.
pub fn reads(xml: &str) -> Result<Vec<&'static str>, Vec<String>> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| vec![format!("its code does not parse: {e}")])?;
    let mut sources = BTreeSet::new();
    let mut problems = Vec::new();
    // The families read, each by its place in the page's order.
    let mut read = BTreeSet::new();
    for node in doc.descendants() {
        if node.is_text() {
            sources.extend(sources_in(node.text().unwrap_or("")));
        } else if node.is_element() {
            let name = node.tag_name().name();
            if let Some((_, word)) = ELEMENTS_READING.iter().find(|(e, _)| *e == name) {
                read.extend(FAMILIES.iter().position(|(_, w)| w == word));
            } else if !ELEMENTS_READING_NOTHING.contains(&name) {
                problems.push(format!(
                    "its code holds <{name}>, and the Installation page cannot say whether it reads the watch (tools/site/src/package.rs)"
                ));
            }
            for attr in node.attributes() {
                sources.extend(sources_in(attr.value()));
            }
        }
    }
    for source in sources {
        // A name that does not begin with an upper-case letter is a
        // reference or a parameter, and a configuration is the wearer's own
        // setting of the face: neither is read from the watch.
        if !source.starts_with(|c: char| c.is_ascii_uppercase())
            || source.starts_with("CONFIGURATION.")
            || source.starts_with(MOON)
            || CLOCK_SOURCES.iter().any(|p| source.starts_with(p))
        {
            continue;
        }
        match FAMILIES.iter().position(|(p, _)| source.starts_with(p)) {
            Some(i) => {
                read.insert(i);
            }
            None => problems.push(format!(
                "its code reads [{source}], and the Installation page has no word for it (tools/site/src/package.rs)"
            )),
        }
    }
    if problems.is_empty() {
        Ok(read.into_iter().map(|i| FAMILIES[i].1).collect())
    } else {
        problems.sort();
        problems.dedup();
        Err(problems)
    }
}

/// What a face reads, as the page's line: the clock, then each word.
#[must_use]
pub fn reads_line(words: &[&str]) -> String {
    match words {
        [] => CLOCK.to_owned(),
        [one] => format!("{CLOCK} and {one}"),
        [most @ .., last] => format!("{CLOCK}, {}, and {last}", most.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn what_a_package_requires_is_said_in_words() {
        assert_eq!(requires(36), "Wear OS 6 or later (API level 36)");
        assert_eq!(requires(35), "Wear OS 5.1 or later (API level 35)");
        assert_eq!(requires(37), "API level 37 or later");
    }

    #[test]
    fn a_face_reads_the_clock_and_what_its_code_names() {
        let xml = r#"<WatchFace><Scene><PartText><Text>[HOUR_0_23_Z]:[MINUTE_Z] [DAY_OF_WEEK_S] [MOON_PHASE_TYPE]</Text></PartText><PartDraw angle="[SECOND] * 6 + [reference.own] + [CONFIGURATION.color]"/></Scene></WatchFace>"#;
        assert_eq!(reads(xml), Ok(Vec::new()));
        let xml = r#"<WatchFace><Scene><Condition><Expression expression="[BATTERY_PERCENT] &gt; 20 &amp;&amp; [STEP_COUNT] &lt; [STEP_GOAL]"/></Condition><PartText><Text>[HEART_RATE] [WEATHER.TEMPERATURE]</Text></PartText></Scene></WatchFace>"#;
        assert_eq!(
            reads(xml),
            Ok(vec!["heart rate", "steps", "battery", "weather"])
        );
        // Each family by one of its sources, in the page's order whatever
        // the code's.
        for (source, word) in [
            ("LANGUAGE_LOCALE_NAME", "language"),
            ("HEART_RATE_Z", "heart rate"),
            ("STEP_PERCENT", "steps"),
            ("BATTERY_CHARGING_STATUS", "battery"),
            ("ACCELEROMETER_ANGLE_X", "motion"),
            ("UNREAD_NOTIFICATION_COUNT", "notifications"),
            ("WEATHER.IS_DAY", "weather"),
        ] {
            let xml = format!(
                "<WatchFace><Scene><PartText><Text>[{source}] [SECOND]</Text></PartText></Scene></WatchFace>"
            );
            assert_eq!(reads(&xml), Ok(vec![word]), "{source}");
        }
        let xml = "<WatchFace><Scene><PartText><Text>[WEATHER.IS_DAY][UNREAD_NOTIFICATION_COUNT][LANGUAGE_LOCALE_NAME]</Text></PartText></Scene></WatchFace>";
        assert_eq!(reads(xml), Ok(vec!["language", "notifications", "weather"]));
    }

    #[test]
    fn an_element_that_reads_the_watch_with_no_source_is_counted() {
        let xml = r#"<WatchFace><Scene><PartImage><Gyro x="2"/><Image resource="a"/></PartImage></Scene></WatchFace>"#;
        assert_eq!(reads(xml), Ok(vec!["motion"]));
    }

    #[test]
    fn what_the_page_has_no_word_for_is_refused() {
        let xml = r#"<WatchFace><Scene><ComplicationSlot slotId="0"/><Photos/><PartText><Text>[BLOOD_OXYGEN] [COMPLICATION.TEXT] [BLOOD_OXYGEN]</Text></PartText></Scene></WatchFace>"#;
        assert_eq!(
            reads(xml),
            Err(vec![
                "its code holds <ComplicationSlot>, and the Installation page cannot say whether it reads the watch (tools/site/src/package.rs)".to_owned(),
                "its code holds <Photos>, and the Installation page cannot say whether it reads the watch (tools/site/src/package.rs)".to_owned(),
                "its code reads [BLOOD_OXYGEN], and the Installation page has no word for it (tools/site/src/package.rs)".to_owned(),
                "its code reads [COMPLICATION.TEXT], and the Installation page has no word for it (tools/site/src/package.rs)".to_owned(),
            ])
        );
    }

    #[test]
    fn the_line_begins_at_the_clock() {
        assert_eq!(reads_line(&[]), "The clock");
        assert_eq!(reads_line(&["steps"]), "The clock and steps");
        assert_eq!(
            reads_line(&["heart rate", "steps", "battery"]),
            "The clock, heart rate, steps, and battery"
        );
    }
}
