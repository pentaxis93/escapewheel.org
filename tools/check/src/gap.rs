//! The gap check: every element, attribute, data source and font the face's
//! XML uses, set against wff_web's coverage.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::coverage::Coverage;

/// Data the watch supplies and a browser cannot: drawn empty or with neutral
/// sample data, and recorded as a known kind of difference.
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
pub fn system_font(family: &str) -> bool {
    family == "SYNC_TO_DEVICE"
        || ["sans-serif", "serif", "monospace", "cursive", "casual"]
            .iter()
            .any(|g| family == *g || family.starts_with(&format!("{g}-")))
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Elements neither the coverage documents nor wff_web's source name: a
    /// gap.
    pub elements: BTreeSet<String>,
    /// Elements the source names but no coverage row lists: to be read
    /// against the source, and a gap if it does not draw them.
    pub unlisted_elements: BTreeSet<String>,
    /// Attributes no coverage row's words name, by element: to be read
    /// against the source, and a gap if it ignores them. Whether the source
    /// mentions the word at all is in `attributes_unnamed`.
    pub attributes: BTreeMap<String, BTreeSet<String>>,
    /// Of those, the attributes the source never mentions: most likely gaps.
    pub attributes_unnamed: BTreeMap<String, BTreeSet<String>>,
    /// Everything the face uses: each element with its attributes, and every
    /// source it reads.
    pub used: BTreeMap<String, BTreeSet<String>>,
    pub used_sources: BTreeSet<String>,
    /// Time and other sources wff_web's source never names: a gap.
    pub sources: BTreeSet<String>,
    /// Device data the face reads: a known kind of difference, not a gap.
    pub device_data: BTreeSet<String>,
    /// User configuration the face reads.
    pub configuration: BTreeSet<String>,
    /// Font families the face names that the package does not carry: a gap.
    pub fonts: BTreeSet<String>,
}

impl Report {
    /// True when nothing in the report is a gap. Attributes are to be read,
    /// not counted.
    pub fn clear(&self) -> bool {
        self.elements.is_empty() && self.sources.is_empty() && self.fonts.is_empty()
    }
}

/// Every `[NAME]` in an expression, also where it stands inside other
/// brackets or after a stray one: a bracketed text that is not a name gives
/// up only its opening bracket, and the scan goes on from there.
pub fn sources_in(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find(']') else { break };
        let name = &rest[..end];
        if !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        {
            out.push(name.to_string());
            rest = &rest[end + 1..];
        }
    }
    out
}

/// Sorts one `[NAME]`. A name that does not begin with an upper-case letter
/// is a Reference's or a Parameter's, not a data source.
fn classify(report: &mut Report, coverage: &Coverage, source: String) {
    if !source.starts_with(|c: char| c.is_ascii_uppercase()) {
        return;
    }
    report.used_sources.insert(source.clone());
    if let Some(id) = source.strip_prefix("CONFIGURATION.") {
        report.configuration.insert(id.to_string());
    } else if DEVICE_DATA.iter().any(|p| source.starts_with(p)) {
        report.device_data.insert(source);
    } else if !coverage
        .names
        .contains(source.split('.').next().unwrap_or(&source))
    {
        report.sources.insert(source);
    }
}

/// `carried_fonts` are the font resources the package carries, by name.
pub fn check(
    xml: &str,
    coverage: &Coverage,
    carried_fonts: &BTreeSet<String>,
) -> Result<Report, String> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| format!("the face's XML does not parse: {e}"))?;
    let mut report = Report::default();
    for node in doc.descendants() {
        if node.is_text() {
            for s in sources_in(node.text().unwrap_or("")) {
                classify(&mut report, coverage, s);
            }
            continue;
        }
        if !node.is_element() {
            continue;
        }
        let name = node.tag_name().name().to_string();
        report.used.entry(name.clone()).or_default();
        if !coverage.elements.contains(&name) {
            if coverage.identifiers.contains(&name) {
                report.unlisted_elements.insert(name.clone());
            } else {
                report.elements.insert(name.clone());
            }
        }
        for a in node.attributes() {
            report
                .used
                .entry(name.clone())
                .or_default()
                .insert(a.name().to_string());
            if !coverage.identifiers.contains(a.name()) {
                report
                    .attributes_unnamed
                    .entry(name.clone())
                    .or_default()
                    .insert(a.name().to_string());
            }
            if !coverage.words.contains(a.name()) {
                report
                    .attributes
                    .entry(name.clone())
                    .or_default()
                    .insert(a.name().to_string());
            }
            for s in sources_in(a.value()) {
                classify(&mut report, coverage, s);
            }
            if name == "Font" && a.name() == "family" {
                let family = a.value().trim_start_matches("@font/");
                if !system_font(family) && !carried_fonts.contains(family) {
                    report.fonts.insert(family.to_string());
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_source_inside_brackets_or_after_a_stray_one_is_found() {
        assert_eq!(sources_in("[[HEART_RATE]]"), ["HEART_RATE"]);
        assert_eq!(sources_in("[ [HEART_RATE] ]"), ["HEART_RATE"]);
        assert_eq!(
            sources_in("x [ y [WEATHER.TEMPERATURE]"),
            ["WEATHER.TEMPERATURE"]
        );
        assert_eq!(
            sources_in("[HEART_RATE][STEP_COUNT]"),
            ["HEART_RATE", "STEP_COUNT"]
        );
        assert_eq!(sources_in("[a b] [SECOND] [x"), ["SECOND"]);
    }

    use std::collections::BTreeSet;

    use super::{check, sources_in};
    use crate::coverage::Coverage;

    fn coverage() -> Coverage {
        let mut c = Coverage::default();
        c.add_document("| `WatchFace`, `Scene`, `PartDraw`, `Transform`, `Font`, `PartText`, `Text` | width, height, target, value, family, size | v4 | B |\n");
        c.add_source(
            "sources.SECOND_MILLISECOND = 1; sources.HOUR_0_23 = 2; el.tagName === \"SecondHand\";",
        );
        c
    }

    #[test]
    fn expressions_give_their_sources() {
        assert_eq!(
            sources_in("[SECOND_MILLISECOND] * 6 + [CONFIGURATION.ink]"),
            ["SECOND_MILLISECOND", "CONFIGURATION.ink"]
        );
        assert!(sources_in("a [b c] d").is_empty());
    }

    #[test]
    fn a_covered_face_is_clear() {
        let xml = r#"<WatchFace width="456" height="456"><Scene><PartDraw width="1" height="1"><Transform target="angle" value="[SECOND_MILLISECOND] * 6"/></PartDraw></Scene></WatchFace>"#;
        let r = check(xml, &coverage(), &BTreeSet::new()).unwrap();
        assert!(r.clear(), "{r:?}");
        assert!(r.attributes.is_empty());
    }

    #[test]
    fn gaps_are_named() {
        let xml = r#"<WatchFace width="456"><Scene><Hologram depth="3"/><SecondHand resource="hand"/><PartText><Font family="salt" size="20"/><Font family="sans-serif-condensed"/><Text>[MOON_PHASE] [STEP_COUNT] [CONFIGURATION.ink] [hour]</Text></PartText></Scene></WatchFace>"#;
        let r = check(xml, &coverage(), &BTreeSet::new()).unwrap();
        assert!(!r.clear());
        assert!(r.elements.contains("Hologram"));
        assert!(r.attributes["Hologram"].contains("depth"));
        assert!(r.unlisted_elements.contains("SecondHand") && !r.elements.contains("SecondHand"));
        assert!(r.attributes["SecondHand"].contains("resource"));
        assert!(r.attributes_unnamed["SecondHand"].contains("resource"));
        assert!(r.used["Hologram"].contains("depth") && r.used_sources.contains("MOON_PHASE"));
        assert!(r.sources.contains("MOON_PHASE"));
        assert!(r.device_data.contains("STEP_COUNT"));
        assert!(r.configuration.contains("ink"));
        assert!(r.fonts.contains("salt"));
        assert_eq!(
            r.fonts.len(),
            1,
            "a system family is not a gap: {:?}",
            r.fonts
        );
        assert!(
            !r.sources.contains("hour"),
            "a Reference's name is not a source"
        );
        let carried: BTreeSet<String> = ["salt".to_string()].into();
        assert!(
            !check(xml, &coverage(), &carried)
                .unwrap()
                .fonts
                .contains("salt")
        );
    }

    #[test]
    fn received_channels_are_device_data() {
        // SENSOR_LIGHT is an arbitrary name under its prefix.
        let xml = r#"<WatchFace><Scene><PartText><Text>[WEATHER.TEMPERATURE] [WEATHER.IS_DAY] [ACCELEROMETER_ANGLE_X] [SENSOR_LIGHT] [HEART_RATE] [BATTERY_PERCENT] [STEP_PERCENT] [ORBIT_COUNT]</Text></PartText></Scene></WatchFace>"#;
        let r = check(xml, &coverage(), &BTreeSet::new()).unwrap();
        for s in [
            "WEATHER.TEMPERATURE",
            "WEATHER.IS_DAY",
            "ACCELEROMETER_ANGLE_X",
            "SENSOR_LIGHT",
            "HEART_RATE",
            "BATTERY_PERCENT",
            "STEP_PERCENT",
        ] {
            assert!(r.device_data.contains(s), "{s} is device data");
            assert!(!r.sources.contains(s), "{s} is not a gap");
        }
        assert!(
            r.sources.contains("ORBIT_COUNT"),
            "a source neither covered nor device data is a gap"
        );
        assert!(!r.clear());
    }
}
