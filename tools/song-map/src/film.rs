//! Shared film identity and delivery profile.
use serde::Deserialize;
use serde_json::Value;
use std::{path::Path, process::Command};

pub const MAX_FILM_BYTES: u64 = 1024 * 1024 * 1024;
pub const FRAME_RATE: u64 = 24;

/// Read the master clock in sample frames, not interleaved channel samples.
pub fn master_clock(path: &Path) -> Result<(u64, u64), String> {
    let wav = hound::WavReader::open(path).map_err(|e| format!("master WAV: {e}"))?;
    let samples = u64::from(wav.duration());
    let rate = u64::from(wav.spec().sample_rate);
    if samples == 0 || rate == 0 {
        return Err("empty master or zero sample rate".into());
    }
    Ok((samples, rate))
}

#[derive(Debug)]
pub struct FilmRecord {
    pub sha256: String,
    pub bytes: u64,
    pub master_sha256: String,
    pub map_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFilmRecord {
    sha256: String,
    bytes: u64,
    master_sha256: String,
    map_sha256: String,
}

impl FilmRecord {
    /// Verify the actual kept file against the gathered identity.
    pub fn verify_file(&self, path: &Path) -> Result<(), String> {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut file = std::fs::File::open(path).map_err(|e| format!("film: {e}"))?;
        let metadata = file.metadata().map_err(|e| e.to_string())?;
        if !metadata.is_file()
            || !(1..=MAX_FILM_BYTES).contains(&self.bytes)
            || metadata.len() != self.bytes
        {
            return Err("film size differs from record".into());
        }
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 65536];
        let mut total = 0u64;
        loop {
            let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            total += count as u64;
            hash.update(&buffer[..count]);
        }
        if total != self.bytes {
            return Err("film size differs from record".into());
        }
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if actual != self.sha256 {
            return Err("film digest differs from record".into());
        }
        Ok(())
    }

    pub fn checked(value: toml::Value) -> Result<Self, String> {
        let record: RawFilmRecord = value.try_into().map_err(|e| format!("film record: {e}"))?;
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
        Ok(Self {
            sha256: record.sha256,
            bytes: record.bytes,
            master_sha256: record.master_sha256,
            map_sha256: record.map_sha256,
        })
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

#[derive(Deserialize)]
struct ProbeReport {
    streams: Vec<Stream>,
    #[serde(default)]
    format: Format,
    frames: Vec<Frame>,
}
#[derive(Deserialize)]
struct Stream {
    index: Option<u64>,
    codec_type: Option<String>,
    codec_name: Option<String>,
    pix_fmt: Option<String>,
    width: Option<u64>,
    height: Option<u64>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    start_time: Option<String>,
    time_base: Option<String>,
    profile: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u64>,
    duration: Option<String>,
}
#[derive(Default, Deserialize)]
struct Format {
    duration: Option<String>,
}
#[derive(Deserialize)]
struct Frame {
    media_type: Option<String>,
    stream_index: Option<u64>,
    best_effort_timestamp: Option<i64>,
}

fn text_number(value: Option<&str>) -> Option<f64> {
    value
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite())
}

/// Check ffprobe's stream, format and decoded-frame report.
pub fn check_probe(
    info: &Value,
    bytes: u64,
    samples: u64,
    rate: u64,
    finished: bool,
) -> Result<(), String> {
    let report: ProbeReport =
        serde_json::from_value(info.clone()).map_err(|e| format!("ffprobe JSON: {e}"))?;
    check_report(&report, bytes, samples, rate, finished)
}

fn check_report(
    info: &ProbeReport,
    bytes: u64,
    samples: u64,
    rate: u64,
    finished: bool,
) -> Result<(), String> {
    let count = frame_count(samples, rate)?;
    if finished && !(1..=MAX_FILM_BYTES).contains(&bytes) {
        return Err("invalid film size".into());
    }
    if info.streams.len() != if finished { 2 } else { 1 } {
        return Err("wrong stream count".into());
    }
    let videos: Vec<_> = info
        .streams
        .iter()
        .filter(|s| s.codec_type.as_deref() == Some("video"))
        .collect();
    if videos.len() != 1 {
        return Err("expected one video stream".into());
    }
    let v = videos[0];
    if v.codec_name.as_deref() != Some("h264")
        || v.pix_fmt.as_deref() != Some("yuv420p")
        || v.width != Some(1920)
        || v.height != Some(1080)
        || v.r_frame_rate.as_deref() != Some("24/1")
        || v.avg_frame_rate.as_deref() != Some("24/1")
        || text_number(v.start_time.as_deref()) != Some(0.0)
    {
        return Err("invalid video profile or start".into());
    }
    let fps = i128::from(FRAME_RATE);
    let (num, den) = v
        .time_base
        .as_deref()
        .and_then(|s| s.split_once('/'))
        .and_then(|(a, b)| Some((a.parse::<i128>().ok()?, b.parse::<i128>().ok()?)))
        .filter(|(a, b)| *a > 0 && a.checked_mul(fps).is_some_and(|minimum| *b >= minimum))
        .ok_or("invalid video time base")?;
    let video_index = v.index.ok_or("missing video index")?;
    let frames = info.frames.iter().filter(|f| {
        f.media_type.as_deref() == Some("video") && f.stream_index == Some(video_index)
    });
    let mut previous = None;
    let mut found = 0u64;
    for (i, frame) in frames.enumerate() {
        found += 1;
        let pts = i128::from(
            frame
                .best_effort_timestamp
                .ok_or("missing frame timestamp")?,
        );
        if previous.is_some_and(|prior| pts <= prior) {
            return Err("invalid video cadence".into());
        }
        previous = Some(pts);
        let actual = pts
            .checked_mul(num)
            .and_then(|n| n.checked_mul(fps))
            .ok_or("timestamp overflow")?;
        let expected = (i as i128).checked_mul(den).ok_or("timestamp overflow")?;
        let difference = actual
            .checked_sub(expected)
            .and_then(i128::checked_abs)
            .ok_or("timestamp overflow")?;
        let tolerance = num.checked_mul(fps / 2).ok_or("timestamp overflow")?;
        if difference > tolerance || (i == 0 && pts != 0) {
            return Err("invalid video cadence".into());
        }
    }
    if found != count {
        return Err("wrong frame count".into());
    }
    if finished {
        let audio: Vec<_> = info
            .streams
            .iter()
            .filter(|s| s.codec_type.as_deref() == Some("audio"))
            .collect();
        if audio.len() != 1 {
            return Err("expected one audio stream".into());
        }
        let a = audio[0];
        if a.codec_name.as_deref() != Some("aac")
            || a.profile.as_deref() != Some("LC")
            || a.sample_rate.as_deref() != Some("48000")
            || a.channels != Some(2)
            || text_number(a.start_time.as_deref()) != Some(0.0)
        {
            return Err("invalid audio profile or start".into());
        }
        let expected = samples as f64 / rate as f64;
        for value in [a.duration.as_deref(), info.format.duration.as_deref()] {
            let duration = text_number(value)
                .filter(|n| *n > 0.0)
                .ok_or("invalid duration")?;
            // One nanosecond absorbs floating-point rounding at the 50 ms boundary.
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
    let metadata = std::fs::metadata(file).map_err(|e| format!("film: {e}"))?;
    let bytes = metadata.len();
    if !metadata.is_file() || (finished && !(1..=MAX_FILM_BYTES).contains(&bytes)) {
        return Err("invalid film file or size".into());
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
            "-show_entries",
            "stream=index,codec_type,codec_name,pix_fmt,width,height,r_frame_rate,avg_frame_rate,start_time,time_base,profile,sample_rate,channels,duration:format=duration:frame=media_type,stream_index,best_effort_timestamp",
        ])
        .arg(file)
        .output()
        .map_err(|e| format!("ffprobe: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = stderr
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .or_else(|| stdout.lines().rev().find(|line| !line.trim().is_empty()))
            .unwrap_or("unknown error");
        return Err(format!("ffprobe failed: {detail}"));
    }
    let info: ProbeReport =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("ffprobe JSON: {e}"))?;
    check_report(&info, bytes, samples, rate, finished)
}
