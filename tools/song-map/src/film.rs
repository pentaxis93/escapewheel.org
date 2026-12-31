//! Shared film identity and delivery profile.
use serde::Deserialize;
use serde_json::Value;
use std::{path::Path, process::Command};

pub const MAX_FILM_BYTES: u64 = 1024 * 1024 * 1024;
pub const FRAME_RATE: u64 = 24;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilmRecord {
    pub sha256: String,
    pub bytes: u64,
    pub master_sha256: String,
    pub map_sha256: String,
}

impl FilmRecord {
    /// Verify the actual kept file against the gathered identity.
    pub fn verify_file(&self, path: &Path) -> Result<(), String> {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut file = std::fs::File::open(path).map_err(|e| format!("film: {e}"))?;
        if file.metadata().map_err(|e| e.to_string())?.len() != self.bytes {
            return Err("film size differs from record".into());
        }
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 65536];
        loop {
            let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if actual != self.sha256 {
            return Err("film digest differs from record".into());
        }
        Ok(())
    }

    pub fn checked(value: toml::Value) -> Result<Self, String> {
        let record: Self = value.try_into().map_err(|e| format!("film record: {e}"))?;
        let valid_digest = |s: &str| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        if !valid_digest(&record.sha256)
            || !valid_digest(&record.master_sha256)
            || !valid_digest(&record.map_sha256)
            || record.bytes == 0
            || record.bytes > MAX_FILM_BYTES
        {
            return Err("invalid film identity or size".into());
        }
        Ok(record)
    }
}

pub fn frame_count(samples: u64, rate: u64) -> Result<u64, String> {
    if samples == 0 || rate == 0 {
        return Err("empty master or zero sample rate".into());
    }
    let scaled = samples
        .checked_mul(FRAME_RATE)
        .ok_or("frame count overflow")?;
    Ok(scaled / rate + u64::from(scaled % rate != 0))
}

fn text_number(value: &Value) -> Option<f64> {
    value
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite())
}

/// Check ffprobe's full stream, format and decoded-frame report.
pub fn check_probe(
    info: &Value,
    bytes: u64,
    samples: u64,
    rate: u64,
    finished: bool,
) -> Result<(), String> {
    let count = frame_count(samples, rate)?;
    if finished && bytes > MAX_FILM_BYTES {
        return Err("film exceeds 1 GiB".into());
    }
    let streams = info["streams"].as_array().ok_or("missing streams")?;
    if streams.len() != if finished { 2 } else { 1 } {
        return Err("wrong stream count".into());
    }
    let video: Vec<_> = streams
        .iter()
        .filter(|s| s["codec_type"] == "video")
        .collect();
    if video.len() != 1 {
        return Err("expected one video stream".into());
    }
    let v = video[0];
    if v["codec_name"] != "h264"
        || v["pix_fmt"] != "yuv420p"
        || v["width"] != 1920
        || v["height"] != 1080
        || v["r_frame_rate"] != "24/1"
        || v["avg_frame_rate"] != "24/1"
        || text_number(&v["start_time"]) != Some(0.0)
    {
        return Err("invalid video profile or start".into());
    }
    let (num, den) = v["time_base"]
        .as_str()
        .and_then(|s| s.split_once('/'))
        .and_then(|(a, b)| Some((a.parse::<i128>().ok()?, b.parse::<i128>().ok()?)))
        .filter(|(a, b)| *a > 0 && a.checked_mul(24).is_some_and(|minimum| *b >= minimum))
        .ok_or("invalid video time base")?;
    let frames = info["frames"].as_array().ok_or("missing frame timing")?;
    let video_index = v["index"].as_u64().ok_or("missing video index")?;
    let frames: Vec<_> = frames
        .iter()
        .filter(|f| f["media_type"] == "video" && f["stream_index"].as_u64() == Some(video_index))
        .collect();
    if u64::try_from(frames.len()).ok() != Some(count) {
        return Err("wrong frame count".into());
    }
    let mut previous = None;
    for (i, frame) in frames.iter().enumerate() {
        let pts = frame["best_effort_timestamp"]
            .as_i64()
            .ok_or("missing frame timestamp")? as i128;
        if previous.is_some_and(|prior| pts <= prior) {
            return Err("invalid video cadence".into());
        }
        previous = Some(pts);
        let actual = pts
            .checked_mul(num)
            .and_then(|n| n.checked_mul(24))
            .ok_or("timestamp overflow")?;
        let expected = (i as i128).checked_mul(den).ok_or("timestamp overflow")?;
        let difference = actual
            .checked_sub(expected)
            .and_then(i128::checked_abs)
            .ok_or("timestamp overflow")?;
        let tolerance = num.checked_mul(12).ok_or("timestamp overflow")?;
        if difference > tolerance || (i == 0 && pts != 0) {
            return Err("invalid video cadence".into());
        }
    }
    if finished {
        let audio: Vec<_> = streams
            .iter()
            .filter(|s| s["codec_type"] == "audio")
            .collect();
        if audio.len() != 1 {
            return Err("expected one audio stream".into());
        }
        let a = audio[0];
        if a["codec_name"] != "aac"
            || a["profile"] != "LC"
            || a["sample_rate"] != "48000"
            || a["channels"] != 2
            || text_number(&a["start_time"]) != Some(0.0)
        {
            return Err("invalid audio profile or start".into());
        }
        let expected = samples as f64 / rate as f64;
        for value in [&a["duration"], &info["format"]["duration"]] {
            let duration = text_number(value)
                .filter(|n| *n > 0.0)
                .ok_or("invalid duration")?;
            if (duration - expected).abs() > 0.050000001 {
                return Err("duration differs from master by more than 50 ms".into());
            }
        }
    }
    Ok(())
}

pub fn check_media(
    probe: &Path,
    file: &Path,
    samples: u64,
    rate: u64,
    finished: bool,
) -> Result<(), String> {
    let bytes = std::fs::metadata(file)
        .map_err(|e| format!("film: {e}"))?
        .len();
    if finished && bytes > MAX_FILM_BYTES {
        return Err("film exceeds 1 GiB".into());
    }
    let output = Command::new(probe)
        .args([
            "-v",
            "error",
            "-of",
            "json",
            "-show_streams",
            "-show_format",
            "-show_frames",
        ])
        .arg(file)
        .output()
        .map_err(|e| format!("ffprobe: {e}"))?;
    if !output.status.success() {
        return Err("ffprobe failed".into());
    }
    let info = serde_json::from_slice(&output.stdout).map_err(|e| format!("ffprobe JSON: {e}"))?;
    check_probe(&info, bytes, samples, rate, finished)
}
