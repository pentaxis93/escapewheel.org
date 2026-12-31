use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Recording {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) length_s: f64,
    pub(crate) sha256: String,
    pub(crate) bytes: u64,
    pub(crate) sample_rate: u32,
    pub(crate) frames: u64,
}
#[derive(Serialize, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub(crate) struct Line<T> {
    pub(crate) basis: String,
    pub(crate) method: String,
    #[serde(deserialize_with = "required_option")]
    pub(crate) values: Option<Vec<T>>,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Part {
    #[serde(deserialize_with = "required_option")]
    pub(crate) id: Option<String>,
    #[serde(deserialize_with = "required_option")]
    pub(crate) letter: Option<String>,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    #[serde(deserialize_with = "required_option")]
    pub(crate) precision_s: Option<f64>,
    pub(crate) basis: String,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Mood {
    pub(crate) part_id: String,
    pub(crate) name: String,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Voice {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    #[serde(deserialize_with = "required_option")]
    pub(crate) count: Option<u32>,
    #[serde(deserialize_with = "required_option")]
    pub(crate) contour: Option<String>,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Instrument {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) name: String,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Span {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) measurement_support: bool,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Point {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) time_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) precision_s: f64,
    pub(crate) measurement_support: bool,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Beat {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) time_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    #[serde(deserialize_with = "required_option")]
    pub(crate) precision_s: Option<f64>,
    #[serde(deserialize_with = "required_option")]
    pub(crate) downbeat: Option<bool>,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Swell {
    #[serde(serialize_with = "decimal_seconds")]
    pub(crate) start_s: f64,
    #[serde(deserialize_with = "required_option")]
    pub(crate) value: Option<f64>,
}
#[derive(Serialize, Deserialize)]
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

fn number(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}
fn interval(a: f64, b: f64, p: f64, length: f64) -> bool {
    number(a) && number(b) && number(p) && a < b && b <= length
}
fn ordered_spans<T>(
    values: Option<&[T]>,
    length: f64,
    span: impl Fn(&T) -> (f64, f64, f64),
) -> bool {
    values.is_none_or(|values| {
        values.iter().all(|p| {
            let (a, b, p) = span(p);
            interval(a, b, p, length)
        }) && values.windows(2).all(|p| span(&p[0]).0 <= span(&p[1]).0)
    })
}
impl Map {
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.validate_recording()?;
        self.validate_lines()?;
        self.validate_parts_and_moods()?;
        self.validate_observations()
    }
    fn validate_recording(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("unsupported version".into());
        }
        if self.recording.sha256.len() != 64
            || !self
                .recording
                .sha256
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            || self.recording.bytes == 0
        {
            return Err("invalid recording identity".into());
        }
        let length = self.recording.length_s;
        if !(length.is_finite() && length >= 0.0)
            || length == 0.0
            || self.recording.sample_rate == 0
            || self.recording.frames == 0
        {
            return Err("invalid recording".into());
        }
        if length != self.recording.frames as f64 / f64::from(self.recording.sample_rate) {
            return Err("recording clock mismatch".into());
        }
        Ok(())
    }
    fn validate_lines(&self) -> Result<(), String> {
        for (basis, method, known) in [
            (
                &self.parts.basis,
                &self.parts.method,
                self.parts.values.is_some(),
            ),
            (
                &self.voice.basis,
                &self.voice.method,
                self.voice.values.is_some(),
            ),
            (
                &self.instruments.basis,
                &self.instruments.method,
                self.instruments.values.is_some(),
            ),
            (
                &self.mood.basis,
                &self.mood.method,
                self.mood.values.is_some(),
            ),
            (
                &self.silences.basis,
                &self.silences.method,
                self.silences.values.is_some(),
            ),
            (
                &self.struck_notes.basis,
                &self.struck_notes.method,
                self.struck_notes.values.is_some(),
            ),
            (
                &self.beat.basis,
                &self.beat.method,
                self.beat.values.is_some(),
            ),
            (
                &self.swell.basis,
                &self.swell.method,
                self.swell.values.is_some(),
            ),
        ] {
            if method.is_empty()
                || (known && !["heard", "chosen", "measured"].contains(&basis.as_str()))
                || (!known && basis != "unknown")
            {
                return Err("invalid line basis".into());
            }
        }
        Ok(())
    }
    fn validate_parts_and_moods(&self) -> Result<(), String> {
        use std::collections::BTreeSet;
        let length = self.recording.length_s;
        let interval = |a, b, p| interval(a, b, p, length);
        let mut ids = BTreeSet::new();
        let parts = self.parts.values.as_ref().ok_or("missing parts")?;
        let mut cursor = 0.0;
        for p in parts {
            if p.start_s != cursor || !interval(p.start_s, p.end_s, p.precision_s.unwrap_or(0.0)) {
                return Err("invalid part coverage".into());
            }
            cursor = p.end_s;
            match (&p.id, p.basis.as_str()) {
                (Some(id), "heard")
                    if part_id_ok(id) && ids.insert(id) && p.precision_s.is_some() => {}
                (None, "unknown") if p.letter.is_none() && p.precision_s.is_none() => {}
                _ => return Err("invalid part identity".into()),
            }
            if !part_letter_ok(p.letter.as_deref()) {
                return Err("invalid part letter".into());
            }
        }
        if cursor != length {
            return Err("invalid part coverage".into());
        }
        let mut mood_ids = BTreeSet::new();
        for mood in self.mood.values.as_ref().ok_or("missing moods")? {
            if !ids.contains(&mood.part_id)
                || !mood_ids.insert(&mood.part_id)
                || !mood_ok(&mood.name)
            {
                return Err("invalid mood reference".into());
            }
        }
        if mood_ids.len() != ids.len() {
            return Err("missing part mood".into());
        }
        if self
            .instruments
            .values
            .as_ref()
            .is_some_and(|v| v.iter().any(|i| !instrument_ok(&i.name)))
        {
            return Err("invalid instrument".into());
        }
        if self
            .voice
            .values
            .as_ref()
            .is_some_and(|v| v.iter().any(|i| !voice_ok(i.count, i.contour.as_deref())))
        {
            return Err("invalid voice".into());
        }
        Ok(())
    }
    fn validate_observations(&self) -> Result<(), String> {
        let length = self.recording.length_s;
        if !ordered_spans(self.voice.values.as_deref(), length, |p| {
            (p.start_s, p.end_s, p.precision_s)
        }) {
            return Err("invalid voice intervals".into());
        }
        if !ordered_spans(self.instruments.values.as_deref(), length, |p| {
            (p.start_s, p.end_s, p.precision_s)
        }) {
            return Err("invalid instrument intervals".into());
        }
        if !ordered_spans(self.silences.values.as_deref(), length, |p| {
            (p.start_s, p.end_s, p.precision_s)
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
            values.iter().any(|p| {
                !number(p.start_s) || p.start_s >= length || p.value.is_some_and(|v| !number(v))
            }) || values.windows(2).any(|p| p[0].start_s >= p[1].start_s)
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

pub(crate) fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

pub(crate) fn part_letter_ok(letter: Option<&str>) -> bool {
    letter.is_none_or(|s| s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase())
}
pub(crate) fn voice_ok(count: Option<u32>, contour: Option<&str>) -> bool {
    count != Some(0) && contour.is_none_or(|s| ["rising", "falling", "level", "mixed"].contains(&s))
}
