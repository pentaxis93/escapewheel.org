use song_release::frame::arguments;
use std::{ffi::OsStr, path::Path};

#[test]
fn the_arguments_fit_the_cover_whole_and_pad_with_the_fill() {
    let args = arguments(
        Path::new("made-up cover.png"),
        Path::new("made-up master.wav"),
        Path::new("made-up video.mp4"),
        "navy",
    );

    let filters: Vec<_> = args
        .windows(2)
        .filter(|pair| pair[0] == OsStr::new("-vf"))
        .map(|pair| pair[1].as_os_str())
        .collect();
    assert_eq!(
        filters,
        [OsStr::new(
            "scale=1920:1080:force_original_aspect_ratio=decrease,\
             pad=1920:1080:(ow-iw)/2:(oh-ih)/2:color=navy,setsar=1,format=yuv420p"
        )],
        "the whole cover must fit inside the frame, centered on the supplied fill"
    );
}

fn has_pair(args: &[std::ffi::OsString], key: &str, value: &str) -> bool {
    args.windows(2)
        .any(|pair| pair[0] == OsStr::new(key) && pair[1] == OsStr::new(value))
}

fn sample_arguments() -> Vec<std::ffi::OsString> {
    arguments(
        Path::new("cover"),
        Path::new("master"),
        Path::new("out"),
        "black",
    )
}

#[test]
fn the_audio_is_aac_at_384_kbit_48_khz_and_two_channels() {
    let args = sample_arguments();
    for (flag, value) in [
        ("-c:a", "aac"),
        ("-profile:a", "aac_low"),
        ("-b:a", "384k"),
        ("-ar", "48000"),
        ("-ac", "2"),
    ] {
        assert!(has_pair(&args, flag, value), "missing {flag} {value}");
    }
}

#[test]
fn the_video_is_h264_yuv420p_for_a_still_at_24_frames() {
    let args = sample_arguments();
    for (flag, value) in [
        ("-loop", "1"),
        ("-framerate", "24"),
        ("-c:v", "libx264"),
        ("-tune", "stillimage"),
        ("-pix_fmt", "yuv420p"),
        ("-movflags", "+faststart"),
    ] {
        assert!(has_pair(&args, flag, value), "missing {flag} {value}");
    }
    assert!(args.contains(&"-nostdin".into()));
    assert!(args.contains(&"-shortest".into()));
    assert_eq!(args.last().unwrap(), "out");
}

use song_release::{frame::Ffmpeg, ports::Framer};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

// Keep script writes and subprocess creation in separate tests from
// overlapping: a fork can briefly inherit another test's writable script.
static SCRIPTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn stand_in(folder: &Path, body: &str) -> Ffmpeg {
    let ffmpeg = folder.join("ffmpeg");
    let ffprobe = folder.join("ffprobe");
    script(&ffmpeg, body);
    script(
        &ffprobe,
        r#"
case "$*" in
    *width*height*) printf '%s\n' '{"streams":[{"width":800,"height":300}]}' ;;
    *) printf '%s\n' '{"format":{"duration":"3.000000"}}' ;;
esac
"#,
    );
    Ffmpeg {
        ffmpeg,
        ffprobe,
        fill: "black".into(),
    }
}

const WRITE_VIDEO: &str = r#"
for output do :; done
case "$output" in *.part.mp4) ;; *) echo 'not a partial mp4' >&2; exit 1 ;; esac
printf 'made-up mp4 bytes' > "$output"
"#;

#[test]
fn the_video_is_written_under_another_name_and_renamed() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let framer = stand_in(folder.path(), WRITE_VIDEO);
    let out = folder.path().join("video with spaces.mp4");
    framer
        .frame(Path::new("cover"), Path::new("master"), &out)
        .unwrap();
    assert_eq!(fs::read(&out).unwrap(), b"made-up mp4 bytes");
    assert!(
        !folder
            .path()
            .join("video with spaces.mp4.part.mp4")
            .exists()
    );
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 3);
}

#[test]
fn the_covers_size_is_answered_as_ffprobe_gave_it() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let framer = stand_in(folder.path(), WRITE_VIDEO);
    assert_eq!(
        framer
            .frame(
                Path::new("cover"),
                Path::new("master"),
                &folder.path().join("out.mp4")
            )
            .unwrap(),
        (800, 300)
    );
}

#[test]
fn a_failed_ffmpeg_leaves_no_video_and_answers_its_last_line() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let framer = stand_in(
        folder.path(),
        r#"
for output do :; done
printf 'unfinished bytes' > "$output"
printf 'first diagnostic\nlast diagnostic\n' >&2
exit 1
"#,
    );
    let out = folder.path().join("out.mp4");
    assert_eq!(
        framer
            .frame(Path::new("cover"), Path::new("master"), &out)
            .unwrap_err(),
        "last diagnostic"
    );
    assert!(!out.exists());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
}

#[test]
fn a_failed_probe_leaves_no_video_and_answers_its_last_line() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let framer = stand_in(folder.path(), WRITE_VIDEO);
    script(
        &framer.ffprobe,
        "printf 'first diagnostic\\nprobe failed\\n' >&2\nexit 1",
    );
    let out = folder.path().join("out.mp4");
    assert_eq!(
        framer
            .frame(Path::new("cover"), Path::new("master"), &out)
            .unwrap_err(),
        "probe failed"
    );
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
}

#[test]
fn an_invalid_probe_answer_is_refused_before_a_video_is_made() {
    let _scripts = SCRIPTS.lock().unwrap();
    for answer in [
        "not JSON",
        r#"{"streams":[]}"#,
        r#"{"streams":[{"width":0,"height":3}]}"#,
        r#"{"streams":[{"width":4294967296,"height":3}]}"#,
    ] {
        let folder = tempfile::tempdir().unwrap();
        let framer = stand_in(folder.path(), WRITE_VIDEO);
        fs::write(folder.path().join("answer"), answer).unwrap();
        script(&framer.ffprobe, "cat \"$(dirname \"$0\")/answer\"");
        assert!(
            framer
                .frame(
                    Path::new("cover"),
                    Path::new("master"),
                    &folder.path().join("out.mp4")
                )
                .is_err()
        );
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 3);
    }
}

#[test]
fn the_master_duration_bounds_the_looped_cover() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let framer = stand_in(
        folder.path(),
        r#"
previous=''
bounded=''
for argument do
    if [ "$previous" = '-t' ] && [ "$argument" = '3.000000' ]; then bounded=yes; fi
    previous="$argument"
done
[ "$bounded" = yes ] || { echo 'master duration is missing' >&2; exit 1; }
for output do :; done
printf 'bounded video' > "$output"
"#,
    );
    let out = folder.path().join("out.mp4");
    framer
        .frame(Path::new("cover"), Path::new("master"), &out)
        .unwrap();
    assert_eq!(fs::read(&out).unwrap(), b"bounded video");
}

#[test]
fn frame_reads_the_settings_and_prints_the_covers_size() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    stand_in(folder.path(), WRITE_VIDEO);
    let config = folder.path().join(".config/song-release");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"), "fill='black'\nliaison='liaison'\nmayor='mayor'\ncity='/made-up/city'\nfrom='song-release'\n").unwrap();
    let out = folder.path().join("out.mp4");
    let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .args([
            OsStr::new("frame"),
            OsStr::new("cover"),
            OsStr::new("master"),
            out.as_os_str(),
        ])
        .env("HOME", folder.path())
        .env("PATH", folder.path())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("800 by 300"));
    assert_eq!(fs::read(out).unwrap(), b"made-up mp4 bytes");
}

#[test]
fn frame_requires_settings_and_prove_needs_none() {
    let _scripts = SCRIPTS.lock().unwrap();
    let folder = tempfile::tempdir().unwrap();
    script(
        &folder.path().join("ffmpeg"),
        "echo 'made-up encoder failure' >&2\nexit 1",
    );
    let frame = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .args(["frame", "cover", "master", "out"])
        .env("HOME", folder.path())
        .env("PATH", folder.path())
        .output()
        .unwrap();
    assert_eq!(frame.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&frame.stderr).contains("config.toml"));
    let prove = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .arg("prove")
        .env("HOME", folder.path())
        .env("PATH", folder.path())
        .output()
        .unwrap();
    assert_eq!(prove.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&prove.stderr).trim(),
        "made-up encoder failure"
    );
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}
