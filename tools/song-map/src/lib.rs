pub mod measurement;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, io::Write, path::Path};

const KEY: &str = include_str!("../key.md");
const MOODS: &str = include_str!("../../../craft/skills/palate/references/mood.md");

#[derive(Deserialize)]
struct FileIdentity {
    sha256: String,
    bytes: u64,
}
#[derive(Deserialize)]
struct Receipt {
    clip_id: String,
    wav: FileIdentity,
    mp3: FileIdentity,
}
#[derive(Deserialize)]
struct Hearing {
    clip_id: String,
    heard_ms: f64,
    precision_ms: f64,
    parts: Vec<HeardPart>,
    #[serde(default)]
    voice: Option<Vec<HeardVoice>>,
    #[serde(default)]
    instruments: Option<Vec<HeardInstrument>>,
    #[serde(default)]
    silences: Option<Vec<HeardSpan>>,
    #[serde(default)]
    struck_notes: Option<Vec<HeardPoint>>,
    #[serde(default)]
    beat: Option<Vec<HeardBeat>>,
}
#[derive(Deserialize)]
struct HeardPart {
    id: String,
    #[serde(deserialize_with = "required_option")]
    letter: Option<String>,
    start_ms: f64,
    end_ms: f64,
    precision_ms: f64,
    mood: Option<String>,
}
#[derive(Deserialize)]
struct HeardSpan {
    start_ms: f64,
    end_ms: f64,
    precision_ms: f64,
}
#[derive(Deserialize)]
struct HeardVoice {
    start_ms: f64,
    end_ms: f64,
    precision_ms: f64,
    count: Option<u32>,
    contour: Option<String>,
}
#[derive(Deserialize)]
struct HeardInstrument {
    start_ms: f64,
    end_ms: f64,
    precision_ms: f64,
    name: String,
}
#[derive(Deserialize)]
struct HeardPoint {
    time_ms: f64,
    precision_ms: f64,
}
#[derive(Deserialize)]
struct HeardBeat {
    time_ms: f64,
    #[serde(deserialize_with = "required_option")]
    downbeat: Option<bool>,
    #[serde(default)]
    precision_ms: Option<f64>,
}
fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}
#[derive(Serialize)]
struct Recording {
    #[serde(serialize_with = "decimal_seconds")]
    length_s: f64,
    sha256: String,
    bytes: u64,
    sample_rate: u32,
    frames: u64,
}
#[derive(Serialize)]
struct Line<T> {
    basis: &'static str,
    method: &'static str,
    values: Option<Vec<T>>,
}
#[derive(Serialize)]
struct Part {
    id: Option<String>,
    letter: Option<String>,
    #[serde(serialize_with = "decimal_seconds")]
    start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    end_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    precision_s: Option<f64>,
    basis: &'static str,
}
#[derive(Serialize)]
struct Mood {
    part_id: String,
    name: String,
}
#[derive(Serialize)]
struct Voice {
    #[serde(serialize_with = "decimal_seconds")]
    start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    precision_s: f64,
    count: Option<u32>,
    contour: Option<String>,
}
#[derive(Serialize)]
struct Instrument {
    #[serde(serialize_with = "decimal_seconds")]
    start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    precision_s: f64,
    name: String,
}
#[derive(Serialize)]
struct Span {
    #[serde(serialize_with = "decimal_seconds")]
    start_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    end_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    precision_s: f64,
    measurement_support: bool,
}
#[derive(Serialize)]
struct Point {
    #[serde(serialize_with = "decimal_seconds")]
    time_s: f64,
    #[serde(serialize_with = "decimal_seconds")]
    precision_s: f64,
    measurement_support: bool,
}
#[derive(Serialize)]
struct Beat {
    #[serde(serialize_with = "decimal_seconds")]
    time_s: f64,
    #[serde(serialize_with = "optional_seconds")]
    precision_s: Option<f64>,
    downbeat: Option<bool>,
}
#[derive(Serialize)]
struct Swell {
    #[serde(serialize_with = "decimal_seconds")]
    start_s: f64,
    value: f64,
}
#[derive(Serialize)]
struct Map {
    version: u8,
    recording: Recording,
    parts: Line<Part>,
    voice: Line<Voice>,
    instruments: Line<Instrument>,
    mood: Line<Mood>,
    silences: Line<Span>,
    struck_notes: Line<Point>,
    beat: Line<Beat>,
    swell: Line<Swell>,
}
fn decimal_seconds<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let mut repr = value.to_string();
    if !repr.contains(['e', 'E']) {
        if !repr.contains('.') {
            repr.push('.');
        }
        let digits = repr.split_once('.').map_or(0, |(_, tail)| tail.len());
        for _ in digits..3 {
            repr.push('0');
        }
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
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn seconds(ms: f64) -> f64 {
    ms / 1000.0
}
fn line<T>(values: Option<Vec<T>>, basis: &'static str, method: &'static str) -> Line<T> {
    if values.is_some() {
        Line {
            basis,
            method,
            values,
        }
    } else {
        Line {
            basis: "unknown",
            method: "not supplied",
            values,
        }
    }
}
fn valid_number(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}
fn span(start: f64, end: f64, precision: f64, length: f64) -> Result<(), String> {
    if !valid_number(start)
        || !valid_number(end)
        || !valid_number(precision)
        || start >= end
        || end > length
    {
        return Err("invalid interval or precision".into());
    }
    Ok(())
}
fn hearing_block(notes: &str) -> Result<&str, String> {
    let mut in_hearing = false;
    let mut fence = false;
    let mut start = 0;
    let mut found = None;
    let mut offset = 0;
    for line in notes.split_inclusive('\n') {
        let t = line.trim_end_matches(['\r', '\n']);
        if !fence && t.starts_with("## ") {
            in_hearing = t == "## Hearing";
        } else if in_hearing && !fence && t == "```json" {
            fence = true;
            start = offset + line.len();
        } else if fence && t == "```" {
            if found.is_some() {
                return Err("multiple hearing blocks".into());
            }
            found = Some(&notes[start..offset]);
            fence = false;
        }
        offset += line.len();
    }
    if fence {
        return Err("unterminated hearing".into());
    }
    found.ok_or_else(|| "missing hearing block".into())
}
fn verify_file(id: &FileIdentity, bytes: &[u8]) -> bool {
    id.bytes == bytes.len() as u64 && id.sha256 == hash(bytes)
}
fn part_id_ok(s: &str) -> bool {
    s.strip_prefix('p')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
fn instrument_ok(s: &str) -> bool {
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

pub fn write_map(
    notes: &str,
    receipts: &str,
    wav: &[u8],
    mp3: &[u8],
    output: &Path,
) -> Result<(), String> {
    let hearing: Hearing =
        serde_json::from_str(hearing_block(notes)?).map_err(|e| format!("hearing: {e}"))?;
    let receipts: Vec<Receipt> =
        serde_json::from_str(receipts).map_err(|e| format!("receipts: {e}"))?;
    let matches: Vec<_> = receipts
        .iter()
        .filter(|r| r.clip_id == hearing.clip_id)
        .collect();
    if matches.len() != 1
        || !verify_file(&matches[0].wav, wav)
        || !verify_file(&matches[0].mp3, mp3)
    {
        return Err("receipt missing, ambiguous, or does not match kept files".into());
    }
    let measured = measurement::measure(wav)?;
    if !valid_number(hearing.heard_ms)
        || !valid_number(hearing.precision_ms)
        || (hearing.heard_ms - measured.length_s * 1000.0).abs()
            > hearing.precision_ms + f64::EPSILON * hearing.heard_ms.max(measured.length_s * 1000.0)
    {
        return Err("hearing duration does not match recording".into());
    }
    if hearing.parts.is_empty() {
        return Err("hearing has no parts".into());
    }
    let length = measured.length_s * 1000.0;
    let mut ids = BTreeSet::new();
    let mut parts = Vec::new();
    let mut moods = Vec::new();
    let mut cursor = 0.0;
    for p in &hearing.parts {
        span(p.start_ms, p.end_ms, p.precision_ms, length)?;
        if p.start_ms < cursor
            || !part_id_ok(&p.id)
            || !ids.insert(&p.id)
            || p.letter
                .as_ref()
                .is_some_and(|s| s.len() != 1 || !s.as_bytes()[0].is_ascii_uppercase())
        {
            return Err("invalid part order, ID, or letter".into());
        }
        let mood = p.mood.as_ref().ok_or("part has no mood")?;
        if !MOODS.lines().any(|l| l == format!("### {mood}")) {
            return Err("unknown mood".into());
        }
        if p.start_ms > cursor {
            parts.push(Part {
                id: None,
                letter: None,
                start_s: seconds(cursor),
                end_s: seconds(p.start_ms),
                precision_s: None,
                basis: "unknown",
            });
        }
        parts.push(Part {
            id: Some(p.id.clone()),
            letter: p.letter.clone(),
            start_s: seconds(p.start_ms),
            end_s: seconds(p.end_ms),
            precision_s: Some(seconds(p.precision_ms)),
            basis: "heard",
        });
        moods.push(Mood {
            part_id: p.id.clone(),
            name: mood.clone(),
        });
        cursor = p.end_ms;
    }
    if cursor < length {
        parts.push(Part {
            id: None,
            letter: None,
            start_s: seconds(cursor),
            end_s: measured.length_s,
            precision_s: None,
            basis: "unknown",
        });
    }
    for starts in [
        hearing
            .voice
            .as_ref()
            .map(|v| v.iter().map(|p| p.start_ms).collect::<Vec<_>>()),
        hearing
            .instruments
            .as_ref()
            .map(|v| v.iter().map(|p| p.start_ms).collect::<Vec<_>>()),
        hearing
            .silences
            .as_ref()
            .map(|v| v.iter().map(|p| p.start_ms).collect::<Vec<_>>()),
        hearing
            .struck_notes
            .as_ref()
            .map(|v| v.iter().map(|p| p.time_ms).collect::<Vec<_>>()),
    ]
    .into_iter()
    .flatten()
    {
        if starts.windows(2).any(|p| p[0] > p[1]) {
            return Err("observations are out of order".into());
        }
    }
    let voice = hearing
        .voice
        .map(|v| {
            v.into_iter()
                .map(|p| {
                    span(p.start_ms, p.end_ms, p.precision_ms, length)?;
                    if p.count == Some(0)
                        || p.contour.as_ref().is_some_and(|c| {
                            !["rising", "falling", "level", "mixed"].contains(&c.as_str())
                        })
                    {
                        return Err("invalid voice".into());
                    }
                    Ok(Voice {
                        start_s: seconds(p.start_ms),
                        end_s: seconds(p.end_ms),
                        precision_s: seconds(p.precision_ms),
                        count: p.count,
                        contour: p.contour,
                    })
                })
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?;
    let instruments = hearing
        .instruments
        .map(|v| {
            v.into_iter()
                .map(|p| {
                    span(p.start_ms, p.end_ms, p.precision_ms, length)?;
                    if !instrument_ok(&p.name) {
                        return Err("invalid instrument".into());
                    }
                    Ok(Instrument {
                        start_s: seconds(p.start_ms),
                        end_s: seconds(p.end_ms),
                        precision_s: seconds(p.precision_ms),
                        name: p.name,
                    })
                })
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?;
    // A candidate is only supporting evidence for a maker's observation.
    let mut quiet = Vec::new();
    let mut quiet_start: Option<u64> = None;
    for (i, w) in measured.swell.iter().enumerate() {
        if w.value <= 0.01 {
            quiet_start.get_or_insert(w.start_frame);
        } else if let Some(start) = quiet_start.take()
            && u128::from(w.start_frame - start) * 10 >= u128::from(measured.rate)
        {
            quiet.push((start as f64 / f64::from(measured.rate), w.start_s));
        }
        if i + 1 == measured.swell.len()
            && let Some(start) = quiet_start.take()
            && u128::from(measured.frames - start) * 10 >= u128::from(measured.rate)
        {
            quiet.push((start as f64 / f64::from(measured.rate), measured.length_s));
        }
    }
    let mut rises = Vec::new();
    let mut previous = 0.0;
    for w in &measured.swell {
        if w.value - previous >= 0.05 {
            rises.push(w.start_s);
        }
        previous = w.value;
    }
    let silences = hearing
        .silences
        .map(|v| {
            v.into_iter()
                .map(|p| {
                    span(p.start_ms, p.end_ms, p.precision_ms, length)?;
                    Ok(Span {
                        start_s: seconds(p.start_ms),
                        end_s: seconds(p.end_ms),
                        precision_s: seconds(p.precision_ms),
                        measurement_support: quiet.iter().any(|&(a, b)| {
                            a <= seconds(p.start_ms + p.precision_ms)
                                && b >= seconds(p.end_ms - p.precision_ms)
                        }),
                    })
                })
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?;
    let struck_notes = hearing
        .struck_notes
        .map(|v| {
            v.into_iter()
                .map(|p| {
                    if !valid_number(p.time_ms)
                        || p.time_ms >= length
                        || !valid_number(p.precision_ms)
                    {
                        return Err("invalid struck note".into());
                    }
                    Ok(Point {
                        time_s: seconds(p.time_ms),
                        precision_s: seconds(p.precision_ms),
                        measurement_support: rises.iter().any(|&t| {
                            (t - seconds(p.time_ms)).abs() <= seconds(p.precision_ms) + 0.05
                        }),
                    })
                })
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?;
    let beat = hearing
        .beat
        .map(|v| {
            let mut last = None;
            v.into_iter()
                .map(|p| {
                    if !valid_number(p.time_ms)
                        || p.time_ms >= length
                        || p.precision_ms.is_some_and(|x| !valid_number(x))
                        || last.is_some_and(|x| p.time_ms <= x)
                    {
                        return Err("invalid beat".into());
                    }
                    last = Some(p.time_ms);
                    Ok(Beat {
                        time_s: seconds(p.time_ms),
                        precision_s: p.precision_ms.map(seconds),
                        downbeat: p.downbeat,
                    })
                })
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?;
    let map = Map {
        version: 1,
        recording: Recording {
            length_s: measured.length_s,
            sha256: hash(wav),
            bytes: wav.len() as u64,
            sample_rate: measured.rate,
            frames: measured.frames,
        },
        parts: line(Some(parts), "heard", "song maker"),
        voice: line(voice, "heard", "song maker"),
        instruments: line(instruments, "heard", "song maker"),
        mood: line(Some(moods), "chosen", "song maker"),
        silences: line(
            silences,
            "heard",
            "song maker; support: RMS <= 0.01 for at least 0.1 s in 0.05 s windows",
        ),
        struck_notes: line(
            struck_notes,
            "heard",
            "song maker; support: RMS rise >= 0.05 in 0.05 s windows",
        ),
        beat: line(beat, "heard", "song maker"),
        swell: line(
            Some(
                measured
                    .swell
                    .into_iter()
                    .map(|w| Swell {
                        start_s: w.start_s,
                        value: w.value,
                    })
                    .collect(),
            ),
            "measured",
            "50 ms RMS across channels",
        ),
    };
    let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    write!(temp, "{KEY}\n```json\n{json}\n```\n").map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(output).map_err(|e| e.to_string())?;
    Ok(())
}
