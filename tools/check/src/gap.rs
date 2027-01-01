//! The gap check: what the face's XML uses, set against what wff_web's source
//! names and what the face carries.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Data the watch supplies and a browser cannot: drawn at 0 or with neutral
/// sample data, and so a known kind of difference, not a gap.
const DEVICE_DATA: [&str; 9] = [
    "BATTERY_",
    "STEP_",
    "HEART_RATE",
    "WEATHER",
    "COMPLICATION",
    "SENSOR_",
    "ACCELEROMETER_",
    "UNREAD_",
    "NOTIFICATION",
];

/// Font families the system supplies: the device's own, and Android's
/// generic families and their variants (`sans-serif-condensed` and the rest).
fn system_font(family: &str) -> bool {
    family == "SYNC_TO_DEVICE"
        || ["sans-serif", "serif", "monospace", "cursive", "casual"]
            .iter()
            .any(|g| family == *g || family.starts_with(&format!("{g}-")))
}

/// What wff_web's source names, at one commit: an element, an attribute or a
/// data source that is not here is one it cannot draw.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Coverage {
    pub commit: String,
    pub identifiers: BTreeSet<String>,
}

impl Coverage {
    pub fn add_source(&mut self, typescript: &str) {
        let words = typescript.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        self.identifiers.extend(
            words
                .filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic()))
                .map(str::to_owned),
        );
    }
}

/// One line to a finding.
#[derive(Debug, Default)]
pub struct Report {
    /// What the browser would leave out or draw wrongly.
    pub gaps: BTreeSet<String>,
    /// What to know of the drawing: the watch's data the face reads, and each
    /// attribute wff_web's source never names.
    pub notes: BTreeSet<String>,
}

/// Every `[NAME]` in an expression, also where it stands inside other
/// brackets or after a stray one: a bracketed text that is not a name gives
/// up only its opening bracket, and the scan goes on from there.
pub fn sources_in(text: &str) -> Vec<String> {
    text.split('[')
        .skip(1)
        .filter_map(|rest| rest.split_once(']'))
        .map(|(name, _)| name)
        .filter(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        })
        .map(str::to_owned)
        .collect()
}

/// Whether a bracketed name has a data source's form: capitals, three or more.
/// Another name is a Reference's, a Parameter's, or prose.
pub fn is_source(name: &str) -> bool {
    let root = name.split('.').next().unwrap_or(name);
    root.len() >= 3 && !root.contains(|c: char| c.is_ascii_lowercase())
}

/// `carried` names every image and font the face carries, as `image: seal`.
pub fn check(xml: &str, coverage: &Coverage, carried: &BTreeSet<String>) -> Result<Report, String> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| format!("the face's XML does not parse: {e}"))?;
    let named = |name: &str| coverage.identifiers.contains(name);
    let mut report = Report::default();
    for node in doc.descendants() {
        let mut expressions = vec![node.text().filter(|_| node.is_text()).unwrap_or("")];
        let element = node.tag_name().name();
        if node.is_element() && !named(element) {
            report.gaps.insert(format!("element: {element}"));
        }
        for a in node.attributes() {
            expressions.push(a.value());
            if !named(a.name()) {
                report
                    .notes
                    .insert(format!("attribute: {element} {}", a.name()));
            }
            let (kind, name) = match a.name() {
                "resource" | "defaultImageResource" | "thumbnail" => {
                    ("image", a.value().trim_start_matches("@drawable/"))
                }
                "family" if element == "Font" => ("font", a.value().trim_start_matches("@font/")),
                _ => continue,
            };
            let given = match kind {
                "font" => system_font(name),
                _ => name.is_empty() || name.starts_with('['),
            };
            let asset = format!("{kind}: {name}");
            if !given && !carried.contains(&asset) {
                report.gaps.insert(asset);
            }
        }
        for source in expressions.into_iter().flat_map(sources_in) {
            // A name that does not begin with an upper-case letter is a
            // Reference's or a Parameter's, and CONFIGURATION is the face's own.
            if !source.starts_with(|c: char| c.is_ascii_uppercase())
                || source.starts_with("CONFIGURATION.")
            {
                continue;
            }
            if DEVICE_DATA.iter().any(|d| source.starts_with(d)) {
                report.notes.insert(format!("device data: {source}"));
            } else if !is_source(&source) || !named(source.split('.').next().unwrap_or(&source)) {
                report.gaps.insert(format!("source: {source}"));
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_found_wherever_its_brackets_stand() {
        for (text, sources) in [
            (
                "[SECOND_MILLISECOND] * 6 + [CONFIGURATION.ink]",
                &["SECOND_MILLISECOND", "CONFIGURATION.ink"][..],
            ),
            ("[[HEART_RATE]]", &["HEART_RATE"]),
            ("x [ y [WEATHER.TEMPERATURE]", &["WEATHER.TEMPERATURE"]),
            ("[HEART_RATE][STEP_COUNT]", &["HEART_RATE", "STEP_COUNT"]),
            ("[a b] [SECOND] [x", &["SECOND"]),
        ] {
            assert_eq!(sources_in(text), sources, "{text}");
        }
    }

    fn report(scene: &str, carried: &[&str]) -> Report {
        let mut coverage = Coverage::default();
        coverage.add_source(
            "el.tagName === \"Scene\"; WatchFace PartImage PartText Font Text Transform US; \
             resource family value; sources.SECOND_MILLISECOND = 1;",
        );
        let xml = format!("<WatchFace><Scene>{scene}</Scene></WatchFace>");
        let carried = carried.iter().map(|&c| c.to_owned()).collect();
        check(&xml, &coverage, &carried).unwrap()
    }

    #[test]
    fn a_face_wholly_drawn_has_no_gap() {
        let r = report(
            r#"<PartImage resource="@drawable/seal"/><PartImage resource="[CONFIGURATION.ink]"/>
               <Font family="salt"/><Font family="sans-serif-condensed"/>
               <Transform value="[SECOND_MILLISECOND] * 6 + [hour]"/>"#,
            &["image: seal", "font: salt"],
        );
        assert!(r.gaps.is_empty() && r.notes.is_empty(), "{r:?}");
    }

    #[test]
    fn what_would_not_be_drawn_is_a_gap() {
        let r = report(
            r#"<Hologram depth="3"/><PartImage resource="seal"/><PartImage resource="serif"/>
               <Font family="salt"/><Font family=""/><Text>[ORBIT_COUNT] [Text] [US]</Text>"#,
            &["font: seal", "image: salt"],
        );
        let gaps = [
            "element: Hologram",
            "font: ",
            "font: salt",
            "image: seal",
            "image: serif",
            "source: ORBIT_COUNT",
            "source: Text",
            "source: US",
        ];
        assert!(r.gaps.iter().eq(gaps), "{r:?}");
        assert!(r.notes.iter().eq(["attribute: Hologram depth"]), "{r:?}");
    }

    #[test]
    fn what_the_watch_supplies_is_no_gap() {
        // SENSOR_LIGHT is an arbitrary name under its prefix.
        for source in [
            "WEATHER.TEMPERATURE",
            "WEATHER.IS_DAY",
            "ACCELEROMETER_ANGLE_X",
            "SENSOR_LIGHT",
            "HEART_RATE",
            "BATTERY_PERCENT",
            "STEP_PERCENT",
        ] {
            let r = report(&format!("<Text>[{source}]</Text>"), &[]);
            assert!(r.gaps.is_empty(), "{r:?}");
            assert!(r.notes.contains(&format!("device data: {source}")), "{r:?}");
        }
    }
}
