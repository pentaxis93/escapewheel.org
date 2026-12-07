use crate::ports::Framer;
use serde_json::Value;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

/// ffmpeg's arguments for one frame, in order.
pub fn arguments(cover: &Path, master: &Path, out: &Path, fill: &str) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["-nostdin", "-y", "-loop", "1", "-framerate", "24", "-i"]
        .into_iter()
        .map(Into::into)
        .collect();
    args.push(cover.as_os_str().into());
    args.push("-i".into());
    args.push(master.as_os_str().into());
    args.extend(["-map", "0:v:0", "-map", "1:a:0", "-vf"].map(Into::into));
    args.push(
        format!(
            "scale=1920:1080:force_original_aspect_ratio=decrease,\
         pad=1920:1080:(ow-iw)/2:(oh-ih)/2:color={fill},setsar=1,format=yuv420p"
        )
        .into(),
    );
    args.extend(
        [
            "-c:v",
            "libx264",
            "-tune",
            "stillimage",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-profile:a",
            "aac_low",
            "-b:a",
            "384k",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-movflags",
            "+faststart",
            "-shortest",
        ]
        .map(Into::into),
    );
    args.push(out.as_os_str().into());
    args
}

pub struct Ffmpeg {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    pub fill: String,
}

impl Framer for Ffmpeg {
    fn frame(&self, cover: &Path, master: &Path, out: &Path) -> Result<(u32, u32), String> {
        let mut partial = out.as_os_str().to_os_string();
        partial.push(".part.mp4");
        let partial = PathBuf::from(partial);
        let result = (|| {
            let cover_info = probe(
                &self.ffprobe,
                cover,
                &[
                    "-select_streams",
                    "v:0",
                    "-show_entries",
                    "stream=width,height",
                ],
            )?;
            let stream = &cover_info["streams"][0];
            let dimension = |key| {
                stream[key]
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .filter(|&v| v > 0)
                    .ok_or_else(|| "ffprobe did not answer the cover's size".to_string())
            };
            let size = (dimension("width")?, dimension("height")?);
            let master_info = probe(&self.ffprobe, master, &["-show_entries", "format=duration"])?;
            let duration = duration_text(&master_info["format"]["duration"])?;
            let mut args = arguments(cover, master, &partial, &self.fill);
            // A looped image can outlast the audio despite -shortest. Bound
            // the output by the master's measured duration as well.
            let position = args.len() - 1;
            args.splice(position..position, [OsString::from("-t"), duration.into()]);
            run(Command::new(&self.ffmpeg).args(args))?;
            fs::rename(&partial, out)
                .map_err(|error| format!("could not keep the framed video: {error}"))?;
            Ok(size)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&partial);
        }
        result
    }
}

fn run(command: &mut Command) -> Result<Output, String> {
    let output = command
        .output()
        .map_err(|error| format!("could not run the media program: {error}"))?;
    if output.status.success() {
        return Ok(output);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    Err(stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .or_else(|| stdout.lines().rev().find(|line| !line.trim().is_empty()))
        .unwrap_or("the media program failed without a diagnostic")
        .to_string())
}

fn probe(program: &Path, path: &Path, args: &[&str]) -> Result<Value, String> {
    let output = run(Command::new(program)
        .args(["-v", "error", "-of", "json"])
        .args(args)
        .arg(path))?;
    serde_json::from_slice(&output.stdout).map_err(|_| "ffprobe did not answer with JSON".into())
}

fn duration_text(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|text| text.parse::<f64>().is_ok_and(|v| v.is_finite() && v > 0.0))
        .ok_or_else(|| "ffprobe did not answer a positive duration".into())
}

/// Makes covers and a master with ffmpeg, frames them, and checks each
/// result with ffprobe and a decoded RGB frame.
pub fn prove(ffmpeg: &Path, ffprobe: &Path, scratch: &Path) -> Result<Vec<String>, String> {
    let master = scratch.join("master.wav");
    run(Command::new(ffmpeg)
        .args([
            "-nostdin",
            "-y",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:sample_rate=44100:duration=3",
            "-ac",
            "1",
            "-c:a",
            "pcm_s16le",
        ])
        .arg(&master))?;
    let master_info = probe(ffprobe, &master, &["-show_streams", "-show_format"])?;
    let master_duration = duration_text(&master_info["format"]["duration"])?
        .parse::<f64>()
        .unwrap();
    let framer = Ffmpeg {
        ffmpeg: ffmpeg.into(),
        ffprobe: ffprobe.into(),
        fill: "black".into(),
    };
    let mut lines = Vec::new();
    for (name, width, height, left, top, right, bottom) in [
        ("square", 600, 600, 420, 0, 1500, 1080),
        ("wide", 800, 300, 0, 180, 1920, 900),
        ("tall", 300, 800, 757, 0, 1162, 1080),
    ] {
        let cover = scratch.join(format!("{name}.png"));
        let out = scratch.join(format!("{name}.mp4"));
        run(Command::new(ffmpeg)
            .args(["-nostdin", "-y", "-v", "error", "-f", "lavfi", "-i"])
            .arg(format!("color=c=0xE04020:s={width}x{height}"))
            .args(["-frames:v", "1", "-threads", "1"])
            .arg(&cover))?;
        if framer.frame(&cover, &master, &out)? != (width, height) {
            return Err(format!("{name}: the answered size is not the cover's own"));
        }
        let info = probe(ffprobe, &out, &["-show_streams", "-show_format"])?;
        check_streams(&info, master_duration).map_err(|why| format!("{name}: {why}"))?;
        let rgb = run(Command::new(ffmpeg)
            .args(["-nostdin", "-v", "error", "-i"])
            .arg(&out)
            .args([
                "-map",
                "0:v:0",
                "-frames:v",
                "1",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
                "-",
            ]))?
        .stdout;
        check_pixels(&rgb, left, top, right, bottom).map_err(|why| format!("{name}: {why}"))?;
        lines.push(format!(
            "{name}: {width} by {height}; frame, audio, duration, and colors hold"
        ));
    }
    Ok(lines)
}

fn check_streams(info: &Value, master_duration: f64) -> Result<(), String> {
    let streams = info["streams"]
        .as_array()
        .ok_or("ffprobe gave no streams")?;
    let videos: Vec<_> = streams
        .iter()
        .filter(|s| s["codec_type"] == "video")
        .collect();
    let audios: Vec<_> = streams
        .iter()
        .filter(|s| s["codec_type"] == "audio")
        .collect();
    if streams.len() != 2 || videos.len() != 1 || audios.len() != 1 {
        return Err("expected one video stream and one audio stream".into());
    }
    let video = videos[0];
    if video["codec_name"] != "h264"
        || video["width"] != 1920
        || video["height"] != 1080
        || video["pix_fmt"] != "yuv420p"
    {
        return Err("expected H.264, 1920 by 1080, and yuv420p".into());
    }
    let audio = audios[0];
    if audio["codec_name"] != "aac"
        || audio["profile"] != "LC"
        || audio["sample_rate"] != "48000"
        || audio["channels"] != 2
    {
        return Err("expected AAC-LC, 48,000 Hz, and two channels".into());
    }
    for (value, tolerance, name) in [
        (&audio["duration"], 0.05, "audio"),
        (&info["format"]["duration"], 1.0, "container"),
    ] {
        let duration = duration_text(value)?.parse::<f64>().unwrap();
        if (duration - master_duration).abs() > tolerance {
            return Err(format!(
                "{name} duration differs from the master's by more than {tolerance} s"
            ));
        }
    }
    Ok(())
}

fn check_pixels(
    rgb: &[u8],
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
) -> Result<(), String> {
    if rgb.len() != 1920 * 1080 * 3 {
        return Err("the decoded RGB frame is not 1920 by 1080".into());
    }
    let pixel = |x: usize, y: usize, expected: [u8; 3]| {
        let at = (y * 1920 + x) * 3;
        if rgb[at..at + 3]
            .iter()
            .zip(expected)
            .any(|(&value, expected)| value.abs_diff(expected) > 24)
        {
            Err(format!("the color at {x},{y} is not the expected color"))
        } else {
            Ok(())
        }
    };
    for (x, y) in [(0, 0), (1919, 0), (0, 1079), (1919, 1079)] {
        pixel(x, y, [0, 0, 0])?;
    }
    let color = [224, 64, 32];
    pixel(960, 540, color)?;
    // Sample all along both center axes, skipping eight pixels around
    // each boundary where 4:2:0 chroma interpolation mixes the colors.
    for x in 0_usize..1920 {
        if x.abs_diff(left) < 8 || x.abs_diff(right) < 8 {
            continue;
        }
        pixel(
            x,
            540,
            if (left..right).contains(&x) {
                color
            } else {
                [0, 0, 0]
            },
        )?;
    }
    for y in 0_usize..1080 {
        if y.abs_diff(top) < 8 || y.abs_diff(bottom) < 8 {
            continue;
        }
        pixel(
            960,
            y,
            if (top..bottom).contains(&y) {
                color
            } else {
                [0, 0, 0]
            },
        )?;
    }
    // Covers spanning an axis must reach its very edges too.
    if left == 0 {
        pixel(0, 540, color)?;
        pixel(1919, 540, color)?;
    }
    if top == 0 {
        pixel(960, 0, color)?;
        pixel(960, 1079, color)?;
    }
    Ok(())
}
