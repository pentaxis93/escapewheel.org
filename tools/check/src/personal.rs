//! What in a face could be personal: the data it reads, and every text it
//! holds, for a person to read.

use std::collections::BTreeSet;

use crate::gap::sources_in;

/// Sources whose values are a person's own data, which a capture must not
/// show. The received families (heart rate, steps, weather, the wrist's
/// motion, the watch's sensors) are not, by the operator's decision of
/// 2026-12-20; a target the wearer enters, such as the step goal, is left
/// to the craft rather than flagged here.
const PERSONAL: [&str; 3] = ["COMPLICATION", "UNREAD_", "NOTIFICATION"];

#[derive(Debug, Default)]
pub struct Report {
    pub complication_slots: usize,
    pub sources: BTreeSet<String>,
    /// Every text and comment, and every attribute with a space in it but an
    /// expression: one where a face keeps its expressions, that reads a source
    /// and quotes no words.
    pub texts: BTreeSet<String>,
}

impl Report {
    /// True when no capture of the face can show a person's own data.
    pub fn captures_clear(&self) -> bool {
        self.complication_slots == 0 && self.sources.is_empty()
    }

    /// Adds what one of the face's XML files holds.
    pub fn read(&mut self, xml: &str) -> Result<(), String> {
        let doc = roxmltree::Document::parse(xml).map_err(|e| format!("does not parse: {e}"))?;
        for node in doc.descendants() {
            if node.has_tag_name("ComplicationSlot") {
                self.complication_slots += 1;
            }
            if node.is_text() || node.is_comment() {
                let text = node.text().unwrap_or("").trim();
                self.sources.extend(sources_in(text));
                if !text.is_empty() {
                    self.texts.insert(text.to_owned());
                }
            }
            for a in node.attributes() {
                let sources = sources_in(a.value());
                let expression = !sources.is_empty()
                    && !a.value().contains(['\'', '"'])
                    && (a.name() == "expression"
                        || node.has_tag_name("Transform") && a.name() == "value");
                if !expression && a.value().contains(char::is_whitespace) {
                    self.texts.insert(a.value().to_owned());
                }
                self.sources.extend(sources);
            }
        }
        self.sources
            .retain(|s| PERSONAL.iter().any(|p| s.starts_with(p)));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(scene: &str) -> Report {
        let mut r = Report::default();
        r.read(&format!("<WatchFace><Scene>{scene}</Scene></WatchFace>"))
            .unwrap();
        r
    }

    #[test]
    fn complications_and_personal_sources_are_found() {
        let r = report(r#"<ComplicationSlot slotId="1"/>"#);
        assert!(r.complication_slots == 1 && !r.captures_clear());
        // NOTIFICATION_COUNT is an arbitrary name under its prefix.
        for source in [
            "COMPLICATION.TEXT",
            "UNREAD_NOTIFICATION_COUNT",
            "NOTIFICATION_COUNT",
        ] {
            for scene in [
                format!("<Text>[{source}] new</Text>"),
                format!(r#"<Transform value="[{source}] * 6"/>"#),
            ] {
                let r = report(&scene);
                assert!(r.sources.contains(source) && !r.captures_clear(), "{scene}");
            }
        }
    }

    #[test]
    fn received_channels_leave_captures_clear() {
        // SENSOR_LIGHT is an arbitrary name under its prefix: the format
        // defines no SENSOR_ source today.
        let r = report(
            "<Text>[HEART_RATE] [STEP_COUNT]/[STEP_GOAL] [STEP_PERCENT]</Text>\
             <Text>[WEATHER.TEMPERATURE] [WEATHER.CONDITION] [WEATHER.IS_DAY]</Text>\
             <Text>[ACCELEROMETER_ANGLE_X] [SENSOR_LIGHT]</Text>",
        );
        assert!(r.captures_clear(), "{r:?}");
    }

    #[test]
    fn comments_and_prose_attributes_are_texts() {
        let mut r = report(
            r#"<!-- made for R. Q. --><Metadata key="note" value="For Rosa [VIP]"/>
               <Group name="hands"><Transform value="[SECOND] * 6"/></Group>
               <Transform value="no source"/><Parameter expression="[SECOND] + 1"/>
               <Parameter expression="'For R. [q]'"/>"#,
        );
        r.read(r#"<resources><!-- a note --><string name="a">Salt</string></resources>"#)
            .unwrap();
        assert!(
            r.texts.iter().eq([
                "'For R. [q]'",
                "For Rosa [VIP]",
                "Salt",
                "a note",
                "made for R. Q.",
                "no source"
            ]),
            "{:?}",
            r.texts
        );
    }
}
