//! What the Installation page states of a face: the facts of its package,
//! and what its code reads from the watch. Each is read here from the
//! package and the code themselves, and whatever the page could not say
//! truly is a problem, so that `site check` stops before the page is wrong.

use std::collections::BTreeSet;

use face_check::gap::sources_in;
use face_check::personal::package_certificates;
use face_unpack::axml::{self, Element};
use face_unpack::zip::Zip;

use crate::source::sha256;

/// The facts of one face's package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The lowercase hex SHA-256 of the package's bytes.
    pub sha256: String,
    /// The lowest API level it declares it runs on.
    pub min_sdk: u32,
    /// The version of the Watch Face Format it declares.
    pub format: String,
}

/// Who signs the packages: the common name every package's certificates
/// must bear. It is the app the faces are made in, which the page says
/// signed them and does not name.
const SIGNER: &str = "Pujie";

/// Who signed the packages, as the page says it.
pub const SIGNED_BY: &str = "The app the faces are made in";

/// The property that declares a package's Watch Face Format version.
const FORMAT: &str = "com.google.wear.watchface.format.version";

/// The elements a Watch Face Push package's manifest may hold, by Android's
/// rule for such a package. None of them asks a permission.
const ELEMENTS: [&str; 6] = [
    "manifest",
    "uses-feature",
    "uses-sdk",
    "application",
    "property",
    "meta-data",
];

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

/// The package's facts.
///
/// # Errors
///
/// Everything in the package that would make the Installation page untrue.
pub fn read(bytes: &[u8]) -> Result<Package, Vec<String>> {
    let zip = Zip::open(bytes).map_err(|e| vec![format!("is not a package: {e}")])?;
    let mut problems = held(zip.names());
    let (min_sdk, format) = match zip
        .read_name("AndroidManifest.xml")
        .and_then(|data| axml::decode(&data, None))
    {
        Ok(manifest) => {
            let (min_sdk, format, mut found) = declared(&manifest);
            problems.append(&mut found);
            (min_sdk, format)
        }
        Err(e) => {
            problems.push(format!("its manifest cannot be read: {e}"));
            (None, None)
        }
    };
    match package_certificates(bytes) {
        Ok(names) => problems.extend(signed(&names)),
        Err(e) => problems.push(format!("its certificates cannot be read: {e}")),
    }
    match (min_sdk, format) {
        (Some(min_sdk), Some(format)) if problems.is_empty() => Ok(Package {
            sha256: sha256(bytes),
            min_sdk,
            format,
        }),
        _ => Err(problems),
    }
}

/// A problem for each file that is not one a face's package holds: its
/// manifest, its resource table, its signature, and the face's XML, images
/// and fonts, each in its own directory of resources.
fn held<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    names
        .filter(|n| {
            // A directory's own entry holds nothing.
            !(n.ends_with('/')
                || *n == "AndroidManifest.xml"
                || *n == "resources.arsc"
                || n.starts_with("META-INF/")
                || resource(n))
        })
        .map(|n| format!("holds {n}, which is not a face's XML, image or font"))
        .collect()
}

/// True for the face's XML, an image or a font, where a package keeps each.
fn resource(name: &str) -> bool {
    let Some((dir, file)) = name
        .strip_prefix("res/")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    let kinds: &[&str] = match dir {
        "raw" | "xml" => &["xml"],
        "drawable" => &["png", "jpg", "jpeg", "webp", "gif"],
        "font" => &["ttf", "otf"],
        _ => return false,
    };
    !file.contains('/')
        && file
            .rsplit_once('.')
            .is_some_and(|(_, kind)| kinds.contains(&kind))
}

/// The minimum API level and the format version a manifest declares, and
/// every way it departs from what the page says of a package.
fn declared(manifest: &Element) -> (Option<u32>, Option<String>, Vec<String>) {
    let mut problems = Vec::new();
    let mut min_sdk = None;
    let mut format = None;
    let mut code = None;
    let mut seen = BTreeSet::new();
    let mut stack = vec![manifest];
    while let Some(e) = stack.pop() {
        if !ELEMENTS.contains(&e.name.as_str()) {
            problems.push(format!(
                "its manifest holds <{}>, which a Watch Face Push package may not",
                e.name
            ));
        }
        match e.name.as_str() {
            // One of each: a second would leave it unsaid which the watch
            // takes.
            "uses-sdk" | "application" if !seen.insert(e.name.as_str()) => {
                problems.push(format!("its manifest holds <{}> twice", e.name));
            }
            "uses-sdk" => {
                min_sdk = e
                    .attr("android:minSdkVersion")
                    .and_then(|v| v.parse::<u32>().ok());
            }
            "application" => code = e.attr("android:hasCode").map(str::to_owned),
            "property" if e.attr("android:name") == Some(FORMAT) => {
                format = e.attr("android:value").map(str::to_owned);
            }
            _ => {}
        }
        stack.extend(e.elements());
    }
    if code.as_deref() != Some("false") {
        problems.push("its manifest does not declare hasCode=\"false\"".to_owned());
    }
    if min_sdk.is_none() {
        problems.push("its manifest declares no minimum API level".to_owned());
    }
    if format.is_none() {
        problems.push("its manifest declares no Watch Face Format version".to_owned());
    }
    (min_sdk, format, problems)
}

/// A problem unless the certificates' common names are the signer's alone.
fn signed(names: &BTreeSet<String>) -> Vec<String> {
    let common: Vec<&str> = names.iter().filter_map(|n| n.strip_prefix("CN=")).collect();
    if common == [SIGNER] {
        Vec::new()
    } else {
        vec![format!(
            "its certificates name {}, not {SIGNER}, whose app the Installation page says signed it",
            if common.is_empty() {
                "no one".to_owned()
            } else {
                common.join(", ")
            }
        )]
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

    use face_unpack::axml::Node;

    use super::*;

    fn element(name: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Element {
        Element {
            name: name.to_owned(),
            namespaces: Vec::new(),
            attrs: attrs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
            children: children.into_iter().map(Node::Element).collect(),
        }
    }

    /// A manifest as a face's package has it, with `extra` among its
    /// children and these attributes on its application.
    fn manifest(sdk: &str, application: &[(&str, &str)], extra: Vec<Element>) -> Element {
        let mut children = vec![
            element("uses-feature", &[], Vec::new()),
            element("uses-sdk", &[("android:minSdkVersion", sdk)], Vec::new()),
            element(
                "application",
                application,
                vec![element(
                    "property",
                    &[("android:name", FORMAT), ("android:value", "4")],
                    Vec::new(),
                )],
            ),
        ];
        children.extend(extra);
        element("manifest", &[], children)
    }

    #[test]
    fn a_faces_manifest_declares_its_level_and_format() {
        let m = manifest("36", &[("android:hasCode", "false")], Vec::new());
        assert_eq!(declared(&m), (Some(36), Some("4".to_owned()), Vec::new()));
    }

    #[test]
    fn a_permission_is_refused() {
        let m = manifest(
            "36",
            &[("android:hasCode", "false")],
            vec![element("uses-permission", &[], Vec::new())],
        );
        assert_eq!(
            declared(&m).2,
            ["its manifest holds <uses-permission>, which a Watch Face Push package may not"]
        );
    }

    #[test]
    fn code_is_refused() {
        for application in [&[][..], &[("android:hasCode", "true")][..]] {
            let m = manifest("36", application, Vec::new());
            assert_eq!(
                declared(&m).2,
                ["its manifest does not declare hasCode=\"false\""]
            );
        }
    }

    #[test]
    fn a_manifest_with_no_level_or_format_is_refused() {
        let m = element(
            "manifest",
            &[],
            vec![element(
                "application",
                &[("android:hasCode", "false")],
                Vec::new(),
            )],
        );
        assert_eq!(
            declared(&m).2,
            [
                "its manifest declares no minimum API level",
                "its manifest declares no Watch Face Format version"
            ]
        );
    }

    #[test]
    fn what_a_package_requires_is_said_in_words() {
        assert_eq!(requires(36), "Wear OS 6 or later (API level 36)");
        assert_eq!(requires(35), "Wear OS 5.1 or later (API level 35)");
        assert_eq!(requires(37), "API level 37 or later");
    }

    #[test]
    fn a_second_application_or_level_is_refused() {
        let m = manifest(
            "36",
            &[("android:hasCode", "false")],
            vec![
                element("application", &[("android:hasCode", "true")], Vec::new()),
                element("uses-sdk", &[], Vec::new()),
            ],
        );
        let found = declared(&m).2;
        for problem in [
            "its manifest holds <application> twice",
            "its manifest holds <uses-sdk> twice",
        ] {
            assert!(found.iter().any(|p| p == problem), "{problem}: {found:?}");
        }
    }

    #[test]
    fn a_file_that_is_no_resource_is_refused() {
        let names = [
            "res/",
            "res/raw/",
            "AndroidManifest.xml",
            "resources.arsc",
            "res/raw/watchface.xml",
            "res/xml/watch_face_info.xml",
            "res/drawable/preview.png",
            "res/font/cinzel_600_v26.ttf",
            "META-INF/MANIFEST.MF",
            "classes.dex",
            "res/raw/program.bin",
            "res/lib/code.so",
        ];
        assert_eq!(
            held(names.into_iter()),
            [
                "holds classes.dex, which is not a face's XML, image or font",
                "holds res/raw/program.bin, which is not a face's XML, image or font",
                "holds res/lib/code.so, which is not a face's XML, image or font",
            ]
        );
    }

    #[test]
    fn another_signer_is_refused() {
        let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect();
        assert_eq!(signed(&names(&["CN=Pujie", "O=PujieWatchFaces"])), [""; 0]);
        assert_eq!(
            signed(&names(&["CN=Someone", "O=PujieWatchFaces"])),
            [
                "its certificates name Someone, not Pujie, whose app the Installation page says signed it"
            ]
        );
        assert_eq!(
            signed(&names(&["O=PujieWatchFaces"])),
            [
                "its certificates name no one, not Pujie, whose app the Installation page says signed it"
            ]
        );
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
