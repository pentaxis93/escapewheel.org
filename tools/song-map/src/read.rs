use crate::map::Map;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{io::Write, path::Path};

const KEY: &str = include_str!("../key.md");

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
pub struct CheckedMap {
    pub sha256: String,
    pub rate_hz: u32,
    pub length_s: f64,
    pub beat_s: Option<Vec<f64>>,
    pub swell: Option<Vec<(f64, Option<f64>)>>,
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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
    let hash = digest(wav);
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
        sha256: digest(text.as_bytes()),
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
    let mut s = v.to_string();
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    s
}

/// Atomically generate the Blood unit after all checks have succeeded.
pub fn write_clock(map: &CheckedMap, output: &Path) -> Result<(), String> {
    let beats = map.beat_s.as_deref().unwrap_or(&[]);
    let swell = map.swell.as_deref().unwrap_or(&[]);
    let times = |v: Vec<String>| v.join(", ");
    let contents = format!(
        "namespace bloodshot.celadon_proof_clock\n\npub const RATE_HZ: u64 = {}\npub const LENGTH_S: f64 = {}\npub const BEAT_KNOWN: bool = {}\npub const BEAT_S: [f64; {}] = [{}]\npub const SWELL_KNOWN: bool = {}\npub const SWELL_S: [f64; {}] = [{}]\npub const SWELL_RMS: [Option<f64>; {}] = [{}]\n",
        map.rate_hz,
        float(map.length_s),
        map.beat_s.is_some(),
        beats.len(),
        times(beats.iter().map(|&v| float(v)).collect()),
        map.swell.is_some(),
        swell.len(),
        times(swell.iter().map(|v| float(v.0)).collect()),
        swell.len(),
        times(
            swell
                .iter()
                .map(|v| v
                    .1
                    .map_or(".None".into(), |n| format!(".Some({})", float(n))))
                .collect()
        )
    );
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(contents.as_bytes())
        .map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(output).map_err(|e| e.to_string())?;
    Ok(())
}
