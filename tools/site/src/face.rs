//! A kept face, `faces/<face>/`: what draws it, and what the Installation page
//! states of it. face-unpack writes the facts of its package in its manifest,
//! and keeps no package (ADR 0043); what its code reads is read here from the
//! code. What the page could not say truly is a problem.

use std::collections::BTreeSet;

use face_check::gap::sources_in;
use face_unpack::facts::{Facts, SIGNER};
use roxmltree::Document;
use serde::Deserialize;
use toml::Value;

use crate::text::{is_hex, listed, sha256};
use crate::tree::Tree;

#[derive(Debug, Clone)]
pub struct Face {
    /// Its directory under `faces/`.
    pub name: String,
    /// Its watch face XML's path inside `face/`.
    pub watchface: String,
    /// Its width and height in the watch's pixels.
    pub size: (u32, u32),
    /// The neutral sample data its manifest gives.
    pub sample: serde_json::Value,
    /// Its watch face XML, and the SHA-256 that names its prayer.
    pub xml: Vec<u8>,
    pub hash: String,
    /// The facts of its package.
    pub package: Facts,
    /// What its code reads beyond the clock, in the page's words and order.
    pub reads: Vec<&'static str>,
}

#[derive(Deserialize)]
struct Manifest {
    face: Package,
    person: Person,
}

#[derive(Deserialize)]
struct Package {
    watchface: String,
    wff_version: String,
    min_sdk: String,
    signer: String,
    sha256: String,
}

#[derive(Deserialize)]
struct Person {
    name: String,
    #[serde(default)]
    sample_data: toml::Table,
}

/// Refuses every package under `faces/`, whether or not an entry names its face:
/// the repository keeps none (ADR 0043).
pub fn packages(tree: &mut Tree) {
    for file in tree.files("faces") {
        if file.to_lowercase().ends_with(".apk") {
            tree.refuse(file, "the repository keeps no face's package (ADR 0043)");
        }
    }
}

/// The kept face in `faces/<face>/`, whose manifest names it `name`.
pub fn load(tree: &mut Tree, face: &str, name: &str) -> Option<Face> {
    let at = format!("faces/{face}");
    let kept = face_unpack::check(&tree.root.join(&at));
    for path in tree.take(&at, kept)? {
        tree.refuse(&at, format!("{path} is not as its manifest records it"));
    }
    let file = format!("{at}/manifest.toml");
    let manifest: Manifest = tree.needed_toml(&file)?;
    if manifest.person.name != name {
        let why = format!(
            "its name is {}, and its entry's is {name}",
            manifest.person.name
        );
        tree.refuse(&file, why);
    }
    let sample = &manifest.person.sample_data;
    let plain = |value: &Value| {
        let finite = value.as_float().is_some_and(f64::is_finite);
        value.is_str() || value.is_integer() || finite || value.is_bool()
    };
    if !sample.values().all(plain) {
        let why = "its sample data, which its page carries, are numbers, words, and true or false";
        tree.refuse(&file, why);
    }
    let package = manifest.face;
    let min_sdk = tree.take(format_args!("{file}: min_sdk"), package.min_sdk.parse())?;
    if !is_hex(&package.sha256, 64) || package.wff_version.is_empty() || package.signer != SIGNER {
        let why = format!(
            "it records its package's SHA-256, its format's version, and that {SIGNER} signed it"
        );
        tree.refuse(&file, why);
    }
    let at = format!("{at}/face/{}", package.watchface);
    let text = tree.needed(&at)?;
    let xml = tree.take(&at, Document::parse(&text))?;
    let side = |name| xml.root_element().attribute(name)?.parse().ok();
    let (Some(width), Some(height)) = (side("width"), side("height")) else {
        tree.refuse(at, "its WatchFace has no width and height");
        return None;
    };
    Some(Face {
        name: face.to_owned(),
        watchface: package.watchface,
        size: (width, height),
        sample: tree.take(&file, serde_json::to_value(manifest.person.sample_data))?,
        hash: sha256(text.as_bytes()),
        package: Facts {
            min_sdk,
            format: package.wff_version,
            signer: package.signer,
        },
        reads: reads(tree, &at, &xml),
        xml: text.into_bytes(),
    })
}

/// How the sources of the time and the date begin. The moon's phase is among
/// them, since the format computes it from the date, and so is a configuration,
/// the wearer's own setting of the face.
const CLOCK: &str = "UTC_TIMESTAMP MILLISECOND SECOND MINUTE HOUR DAY \
    FIRST_DAY_OF_WEEK MONTH YEAR WEEK_IN_ IS_24_HOUR_MODE IS_DAYLIGHT_SAVING_TIME \
    TIMEZONE AMPM_ MOON_PHASE_ CONFIGURATION.";

/// What else a face can read, in the order a page lists it: how the sources'
/// names begin, and the word that is true of any of them.
const SENSES: [(&str, &str); 7] = [
    ("LANGUAGE_LOCALE_NAME", "language"),
    ("HEART_RATE", "heart rate"),
    ("STEP_", "steps"),
    ("BATTERY_", "battery"),
    ("ACCELEROMETER_", "motion"),
    ("UNREAD_NOTIFICATION_COUNT", "notifications"),
    ("WEATHER", "weather"),
];

/// The format's elements that read nothing of the watch but the clock, unless
/// they name a source in a text or an attribute. A `Gyro` moves its part by the
/// watch's tilt. Any other, as a complication's slot, which shows what another
/// app supplies, is refused.
const ELEMENTS: &str = "WatchFace Metadata Scene Group Variant Transform \
    Condition Expressions Expression Compare Default Parameter Reference PartText \
    Text TextCircular Template Font Underline StrikeThrough Upper Lower \
    InlineImage BitmapFonts BitmapFont Character Word PartImage Image Images \
    PartAnimatedImage AnimatedImage AnimatedImages SequenceImages Thumbnail \
    PartDraw Line Arc Ellipse Rectangle RoundRectangle Fill Stroke \
    LinearGradient RadialGradient SweepGradient AnalogClock HourHand MinuteHand \
    SecondHand Sweep Tick DigitalClock TimeText UserConfigurations \
    ListConfiguration ListOption BooleanConfiguration BooleanOption \
    ColorConfiguration ColorOption ScreenReader Gyro";

/// What a face's code reads beyond the clock, as words in the page's order.
fn reads(tree: &mut Tree, at: &str, xml: &Document) -> Vec<&'static str> {
    let why = "and the Installation page has no word for it (tools/site/src/face.rs)";
    let mut sources = BTreeSet::new();
    for node in xml.descendants() {
        sources.extend(sources_in(node.text().unwrap_or_default()));
        for attribute in node.attributes() {
            sources.extend(sources_in(attribute.value()));
        }
        let name = node.tag_name().name();
        if name == "Gyro" {
            sources.insert("ACCELEROMETER_".to_owned());
        } else if node.is_element() && !ELEMENTS.split_whitespace().any(|known| known == name) {
            tree.refuse(at, format!("its code holds <{name}>, {why}"));
        }
    }
    // A name that does not begin with a capital is a reference or a parameter.
    sources.retain(|source| {
        let clock = CLOCK
            .split_whitespace()
            .any(|begins| source.starts_with(begins));
        source.starts_with(|c: char| c.is_ascii_uppercase()) && !clock
    });
    let read = |source: &str| {
        SENSES
            .iter()
            .position(|(begins, _)| source.starts_with(begins))
    };
    for source in sources.iter().filter(|source| read(source).is_none()) {
        tree.refuse(at, format!("its code reads [{source}], {why}"));
    }
    let read: BTreeSet<usize> = sources.iter().filter_map(|source| read(source)).collect();
    read.into_iter().map(|i| SENSES[i].1).collect()
}

impl Face {
    /// What its package requires of a watch: the Wear OS version that its least
    /// API level is, where that is known.
    #[must_use]
    pub fn requires(&self) -> String {
        let level = self.package.min_sdk;
        let version = match level {
            33 => "4",
            34 => "5",
            35 => "5.1",
            36 => "6",
            _ => return format!("API level {level} or later"),
        };
        format!("Wear OS {version} or later (API level {level})")
    }

    /// What it reads, as the page's line.
    #[must_use]
    pub fn reading(&self) -> String {
        let all: Vec<&str> = ["The clock"]
            .into_iter()
            .chain(self.reads.iter().copied())
            .collect();
        listed(&all, "and")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_reads_the_clock_and_what_its_code_names() {
        for (code, read, refused) in [
            (
                "<Text>[HOUR_0_23_Z]:[MINUTE_Z] [DAY_OF_WEEK_S] [MOON_PHASE_TYPE]</Text>",
                vec![],
                "",
            ),
            (
                r#"<PartDraw angle="[SECOND] * 6 + [reference.own] + [CONFIGURATION.color]"/>"#,
                vec![],
                "",
            ),
            (
                r#"<Expression expression="[BATTERY_PERCENT] &gt; 20 &amp;&amp; [STEP_COUNT] &lt; [STEP_GOAL]"/>"#,
                vec!["steps", "battery"],
                "",
            ),
            (
                "<Text>[WEATHER.IS_DAY][UNREAD_NOTIFICATION_COUNT][LANGUAGE_LOCALE_NAME]</Text>",
                vec!["language", "notifications", "weather"],
                "",
            ),
            ("<Text>[HEART_RATE_Z]</Text>", vec!["heart rate"], ""),
            (
                r#"<PartImage><Gyro x="2"/></PartImage>"#,
                vec!["motion"],
                "",
            ),
            (
                r#"<ComplicationSlot slotId="0"/>"#,
                vec![],
                "<ComplicationSlot>",
            ),
            ("<Text>[BLOOD_OXYGEN]</Text>", vec![], "[BLOOD_OXYGEN]"),
        ] {
            let mut tree = Tree::new(std::path::Path::new("."));
            assert_eq!(
                reads(&mut tree, "face", &Document::parse(code).unwrap()),
                read,
                "{code}"
            );
            let refusals = tree.problems.join("");
            assert!(
                refusals.contains(refused) && refusals.is_empty() == refused.is_empty(),
                "{refusals}"
            );
        }
    }
}
