use crate::map::Map;
use serde::Deserialize;
use std::path::Path;

use crate::{KEY, sha256_hex, write_atomic};

#[derive(Deserialize)]
struct Identity {
    sha256: String,
    bytes: u64,
}
#[derive(Deserialize)]
struct Receipt {
    wav: Identity,
}

/// The numeric clock and identity of a validated map.
#[derive(Debug)]
pub struct CheckedMap {
    pub sha256: String,
    pub rate_hz: u32,
    pub length_s: f64,
    pub beat_s: Option<Vec<f64>>,
    pub swell: Option<Vec<(f64, Option<f64>)>>,
}

/// Check the entire map, kept WAV, and its receipt before exposing numeric values.
pub fn check_map(text: &str, receipts: &str, wav: &[u8]) -> Result<CheckedMap, String> {
    let body = text
        .strip_prefix(KEY)
        .and_then(|s| s.strip_prefix("\n```json\n"))
        .and_then(|s| s.strip_suffix("\n```\n"))
        .ok_or("invalid map envelope or key")?;
    let map: Map = serde_json::from_str(body).map_err(|e| format!("map: {e}"))?;
    map.validate()?;
    let hash = sha256_hex(wav);
    let receipts: Vec<Receipt> =
        serde_json::from_str(receipts).map_err(|e| format!("receipts: {e}"))?;
    if map.recording.sha256 != hash
        || map.recording.bytes != wav.len() as u64
        || receipts
            .iter()
            .filter(|r| r.wav.sha256 == hash && r.wav.bytes == wav.len() as u64)
            .count()
            != 1
    {
        return Err("WAV or receipt does not match map".into());
    }
    let measured = crate::measurement::measure(wav)?;
    if measured.rate != map.recording.sample_rate || measured.frames != map.recording.frames {
        return Err("WAV clock does not match map".into());
    }
    Ok(CheckedMap {
        sha256: sha256_hex(text.as_bytes()),
        rate_hz: map.recording.sample_rate,
        length_s: map.recording.length_s,
        beat_s: map
            .beat
            .values
            .map(|v| v.into_iter().map(|b| b.time_s).collect()),
        swell: map
            .swell
            .values
            .map(|v| v.into_iter().map(|s| (s.start_s, s.value)).collect()),
    })
}

fn float(v: f64) -> String {
    let mut s = (if v == 0.0 { 0.0 } else { v }).to_string();
    if !s.contains('.') {
        s.push_str(".0");
    }
    s
}

/// Atomically generate the Blood unit after all checks have succeeded.
pub fn write_clock(map: &CheckedMap, output: &Path) -> Result<(), String> {
    let beats = map.beat_s.as_deref().unwrap_or(&[]);
    let swell = map.swell.as_deref().unwrap_or(&[]);
    let contents = format!(
        "namespace bloodshot.song_clock\n\npub const RATE_HZ: u64 = {}\npub const LENGTH_S: f64 = {}\npub const BEAT_KNOWN: bool = {}\npub const BEAT_S: [f64; {}] = [{}]\npub const SWELL_KNOWN: bool = {}\npub const SWELL_S: [f64; {}] = [{}]\npub const SWELL_RMS: [Option<f64>; {}] = [{}]\n",
        map.rate_hz,
        float(map.length_s),
        map.beat_s.is_some(),
        beats.len(),
        beats
            .iter()
            .map(|&v| float(v))
            .collect::<Vec<_>>()
            .join(", "),
        map.swell.is_some(),
        swell.len(),
        swell
            .iter()
            .map(|v| float(v.0))
            .collect::<Vec<_>>()
            .join(", "),
        swell.len(),
        swell
            .iter()
            .map(|v| v
                .1
                .map_or(".None".into(), |n| format!(".Some({})", float(n))))
            .collect::<Vec<_>>()
            .join(", ")
    );
    write_atomic(output, contents.as_bytes())
}
