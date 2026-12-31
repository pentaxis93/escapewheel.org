use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Recording {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) length_s: f64,
    pub(crate) sha256: String,
    pub(crate) bytes: u64,
    pub(crate) sample_rate: u32,
    pub(crate) frames: u64,
}
#[derive(Serialize)]
pub(crate) struct Line<T> {
    pub(crate) basis: &'static str,
    pub(crate) method: &'static str,
    pub(crate) values: Option<Vec<T>>,
}
#[derive(Serialize)]
pub(crate) struct Part {
    pub(crate) id: Option<String>,
    pub(crate) letter: Option<String>,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    pub(crate) precision_s: Option<f64>,
    pub(crate) basis: &'static str,
}
#[derive(Serialize)]
pub(crate) struct Mood {
    pub(crate) part_id: String,
    pub(crate) name: String,
}
#[derive(Serialize)]
pub(crate) struct Voice {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) count: Option<u32>,
    pub(crate) contour: Option<String>,
}
#[derive(Serialize)]
pub(crate) struct Instrument {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) name: String,
}
#[derive(Serialize)]
pub(crate) struct Span {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) measurement_support: bool,
}
#[derive(Serialize)]
pub(crate) struct Point {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) time_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) measurement_support: bool,
}
#[derive(Serialize)]
pub(crate) struct Beat {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) time_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    pub(crate) precision_s: Option<f64>,
    pub(crate) downbeat: Option<bool>,
}
#[derive(Serialize)]
pub(crate) struct Swell {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    pub(crate) value: f64,
}
#[derive(Serialize)]
pub(crate) struct Map {
    pub(crate) version: u8,
    pub(crate) recording: Recording,
    pub(crate) parts: Line<Part>,
    pub(crate) voice: Line<Voice>,
    pub(crate) instruments: Line<Instrument>,
    pub(crate) mood: Line<Mood>,
    pub(crate) silences: Line<Span>,
    pub(crate) struck_notes: Line<Point>,
    pub(crate) beat: Line<Beat>,
    pub(crate) swell: Line<Swell>,
}
fn decimal_seconds<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let mut repr = (if *value == 0.0 { 0.0 } else { *value }).to_string();
    if !repr.contains('.') {
        repr.push('.');
    }
    let digits = repr.split_once('.').map_or(0, |(_, tail)| tail.len());
    for _ in digits..3 {
        repr.push('0');
    }
    let raw = serde_json::value::RawValue::from_string(repr).map_err(serde::ser::Error::custom)?;
    raw.serialize(serializer)
}
fn optional_seconds<S: serde::Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => decimal_seconds(value, serializer),
        None => serializer.serialize_none(),
    }
}

impl Map {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let length = self.recording.length_s;
        let number = |x: f64| x.is_finite() && x >= 0.0;
        let interval =
            |a: f64, b: f64, p: f64| number(a) && number(b) && number(p) && a < b && b <= length;
        if !number(length)
            || length == 0.0
            || self.recording.sample_rate == 0
            || self.recording.frames == 0
        {
            return Err("invalid recording".into());
        }
        let parts = self.parts.values.as_ref().ok_or("missing parts")?;
        let mut cursor = 0.0;
        for p in parts {
            if p.start_s != cursor || !interval(p.start_s, p.end_s, p.precision_s.unwrap_or(0.0)) {
                return Err("invalid part coverage".into());
            }
            cursor = p.end_s;
        }
        if cursor != length {
            return Err("invalid part coverage".into());
        }
        if self.voice.values.as_ref().is_some_and(|values| {
            values
                .iter()
                .any(|p| !interval(p.start_s, p.end_s, p.precision_s))
                || values.windows(2).any(|p| p[0].start_s > p[1].start_s)
        }) {
            return Err("invalid voice intervals".into());
        }
        if self.instruments.values.as_ref().is_some_and(|values| {
            values
                .iter()
                .any(|p| !interval(p.start_s, p.end_s, p.precision_s))
                || values.windows(2).any(|p| p[0].start_s > p[1].start_s)
        }) {
            return Err("invalid instrument intervals".into());
        }
        if self.silences.values.as_ref().is_some_and(|values| {
            values
                .iter()
                .any(|p| !interval(p.start_s, p.end_s, p.precision_s))
                || values.windows(2).any(|p| p[0].start_s > p[1].start_s)
        }) {
            return Err("invalid silence intervals".into());
        }
        if self.struck_notes.values.as_ref().is_some_and(|values| {
            values
                .iter()
                .any(|p| !number(p.time_s) || p.time_s >= length || !number(p.precision_s))
                || values.windows(2).any(|p| p[0].time_s > p[1].time_s)
        }) {
            return Err("invalid struck notes".into());
        }
        if self.beat.values.as_ref().is_some_and(|values| {
            values.iter().any(|p| {
                !number(p.time_s) || p.time_s >= length || p.precision_s.is_some_and(|x| !number(x))
            }) || values.windows(2).any(|p| p[0].time_s >= p[1].time_s)
        }) {
            return Err("invalid beats".into());
        }
        if self.swell.values.as_ref().is_some_and(|values| {
            values
                .iter()
                .any(|p| !number(p.start_s) || p.start_s >= length || !number(p.value))
                || values.windows(2).any(|p| p[0].start_s >= p[1].start_s)
        }) {
            return Err("invalid swell".into());
        }
        Ok(())
    }
}

const MOODS: &str = include_str!("../../../craft/skills/palate/references/mood.md");

pub(crate) fn mood_ok(mood: &str) -> bool {
    MOODS.lines().any(|l| l.strip_prefix("### ") == Some(mood))
}

pub(crate) fn part_id_ok(s: &str) -> bool {
    s.strip_prefix('p')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
pub(crate) fn instrument_ok(s: &str) -> bool {
    const NAMES: &[&str] = &[
        "piano",
        "organ",
        "synthesizer",
        "guitar",
        "bass",
        "drums",
        "percussion",
        "violin",
        "viola",
        "cello",
        "double-bass",
        "harp",
        "flute",
        "clarinet",
        "oboe",
        "bassoon",
        "saxophone",
        "trumpet",
        "trombone",
        "horn",
        "tuba",
        "strings",
        "brass",
        "woodwinds",
        "bells",
        "chimes",
    ];
    NAMES.contains(&s)
}
