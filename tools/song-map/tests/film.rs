use serde_json::{Value, json};
use song_map::film::{FilmRecord, MAX_FILM_BYTES, check_probe, frame_count};

fn report() -> Value {
    json!({"streams":[{"index":0,"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"pix_fmt":"yuv420p","r_frame_rate":"24/1","avg_frame_rate":"24/1","start_time":"0.000000","time_base":"1/24000"},{"index":1,"codec_type":"audio","codec_name":"aac","profile":"LC","sample_rate":"48000","channels":2,"start_time":"0.000000","duration":"1.000"}],"format":{"duration":"1.000"},"frames":(0..24).map(|i|json!({"media_type":"video","stream_index":0,"best_effort_timestamp":i*1000})).collect::<Vec<_>>()})
}
#[cfg(unix)]
struct ProbeFixture {
    tmp: tempfile::TempDir,
}
#[cfg(unix)]
impl ProbeFixture {
    fn new() -> Self {
        use std::{fs, os::unix::fs::PermissionsExt};
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("film.mp4"), b"sample").unwrap();
        let probe = tmp.path().join("probe");
        fs::write(
            &probe,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nIFS= read -r line < '{}' || :\nprintf '%s\\n' \"$line\"\n",
                tmp.path().join("args").display(),
                tmp.path().join("report").display()
            ),
        )
        .unwrap();
        fs::set_permissions(probe, fs::Permissions::from_mode(0o755)).unwrap();
        Self { tmp }
    }
    fn check(&self, value: &Value, finished: bool) -> Result<(), String> {
        std::fs::write(
            self.tmp.path().join("report"),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
        song_map::film::check_media(
            &self.tmp.path().join("probe"),
            &self.tmp.path().join("film.mp4"),
            48000,
            48000,
            finished,
        )
    }
}

#[cfg(unix)]
#[test]
fn checks_media_profile_and_probe_arguments() {
    let fixture = ProbeFixture::new();
    let good = report();
    assert!(fixture.check(&good, true).is_ok());
    let args = std::fs::read_to_string(fixture.tmp.path().join("args")).unwrap();
    assert!(args.contains("-show_entries\nstream=index,codec_type"));
    assert!(args.contains(":frame=media_type,stream_index,best_effort_timestamp"));
    for (pointer, value) in [
        ("/streams/0/codec_name", json!("hevc")),
        ("/streams/0/r_frame_rate", json!("25/1")),
        ("/streams/0/start_time", json!("0.001")),
        ("/streams/1/profile", json!("HE-AAC")),
        ("/streams/1/sample_rate", json!("44100")),
        ("/streams/1/start_time", json!("0.1")),
        ("/frames/12/best_effort_timestamp", json!(12001)),
        ("/streams/1/duration", json!("1.051")),
        ("/format/duration", json!("0.949")),
        ("/streams/0/time_base", json!("1/12")),
        ("/frames/1/best_effort_timestamp", json!(0)),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(fixture.check(&bad, true).is_err(), "accepted {pointer}");
    }
    let mut extra = good.clone();
    extra["streams"]
        .as_array_mut()
        .unwrap()
        .push(json!({"codec_type":"subtitle"}));
    assert!(fixture.check(&extra, true).is_err());
    let mut fewer = good.clone();
    fewer["frames"].as_array_mut().unwrap().pop();
    assert!(fixture.check(&fewer, true).is_err());
    let mut edge = good.clone();
    edge["streams"][1]["duration"] = json!("1.050");
    edge["format"]["duration"] = json!("0.950");
    assert!(fixture.check(&edge, true).is_ok());
    let mut silent = good.clone();
    silent["streams"].as_array_mut().unwrap().pop();
    assert!(fixture.check(&silent, false).is_ok());
    assert!(fixture.check(&good, false).is_err());
    std::fs::write(fixture.tmp.path().join("report"), b"not json").unwrap();
    assert!(
        song_map::film::check_media(
            &fixture.tmp.path().join("probe"),
            &fixture.tmp.path().join("film.mp4"),
            48000,
            48000,
            true
        )
        .unwrap_err()
        .contains("JSON")
    );
}
#[test]
fn checked_frame_count_and_record() {
    assert_eq!(frame_count(1999, 48000).unwrap(), 1);
    assert_eq!(frame_count(2000, 48000).unwrap(), 1);
    assert_eq!(frame_count(2001, 48000).unwrap(), 2);
    assert!(frame_count(u64::MAX, 48000).is_err());
    assert!(frame_count(1, 0).is_err());
    let digest = "a".repeat(64);
    let raw = format!(
        "sha256 = '{digest}'\nbytes = 100\nmaster_sha256 = '{digest}'\nmap_sha256 = '{digest}'\n"
    );
    assert!(FilmRecord::checked(toml::Value::Table(toml::from_str(&raw).unwrap())).is_ok());
    assert!(FilmRecord::checked(toml::Value::Table(toml::from_str("bytes = 2").unwrap())).is_err());
    assert!(
        FilmRecord::checked(toml::Value::Table(
            toml::from_str(&raw.replace(&digest, "wrong")).unwrap()
        ))
        .is_err()
    );
}

#[test]
fn film_record_verifies_the_kept_bytes() {
    use sha2::{Digest, Sha256};
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("film.mp4");
    std::fs::write(&path, b"sample").unwrap();
    let digest: String = Sha256::digest(b"sample")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let record = FilmRecord {
        sha256: digest.clone(),
        bytes: 6,
        master_sha256: digest.clone(),
        map_sha256: digest,
    };
    assert!(record.verify_file(&path).is_ok());
    assert!(record.verify_file(tmp.path()).is_err());
    std::fs::write(&path, b"change").unwrap();
    assert!(record.verify_file(&path).is_err());
    let empty = FilmRecord { bytes: 0, ..record };
    std::fs::write(&path, b"").unwrap();
    assert!(empty.verify_file(&path).is_err());
}

#[cfg(unix)]
#[test]
fn film_check_cli_checks_both_modes_and_file_size() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};
    let tmp = tempfile::tempdir().unwrap();
    let media = tmp.path().join("film.mp4");
    fs::write(&media, b"sample").unwrap();
    let probe = tmp.path().join("probe");
    let output = tmp.path().join("probe.json");
    fs::write(
        &probe,
        format!(
            "#!/bin/sh\nIFS= read -r report < '{}'\nprintf '%s' \"$report\"\n",
            output.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o755)).unwrap();
    let check = |value: &Value, mode: &str| {
        fs::write(&output, serde_json::to_vec(value).unwrap()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_song-map"))
            // The package build has no installed media tools or coreutils in PATH.
            .env("PATH", "")
            .arg("film-check")
            .arg(&probe)
            .arg(&media)
            .args(["48000", "48000", mode])
            .output()
            .unwrap()
            .status
            .success()
    };
    let mut silent = report();
    silent["streams"].as_array_mut().unwrap().pop();
    assert!(check(&silent, "silent"));
    assert!(!check(&report(), "silent"));
    assert!(check(&report(), "finished"));
    assert!(!check(&report(), "invalid"));
    fs::OpenOptions::new()
        .write(true)
        .open(&media)
        .unwrap()
        .set_len(MAX_FILM_BYTES + 1)
        .unwrap();
    assert!(!check(&report(), "finished"));
}

#[test]
fn rejects_empty_finished_media() {
    assert!(check_probe(&report(), 0, 48000, 48000, true).is_err());
}

#[cfg(unix)]
#[test]
fn probe_failure_explains_the_error() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let tmp = tempfile::tempdir().unwrap();
    let media = tmp.path().join("film.mp4");
    fs::write(&media, b"sample").unwrap();
    let probe = tmp.path().join("probe");
    fs::write(&probe, "#!/bin/sh\necho 'probe detail' >&2\nexit 1\n").unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        song_map::film::check_media(&probe, &media, 48000, 48000, true)
            .unwrap_err()
            .contains("probe detail")
    );
}

#[test]
fn frame_count_covers_the_last_sample_without_starting_an_extra_frame() {
    for (samples, expected) in [(1999, "1"), (2000, "1"), (2001, "2")] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
            .args(["film-frames", &samples.to_string(), "48000"])
            .output()
            .expect("run song-map");
        assert!(
            output.status.success(),
            "frame count for {samples} samples failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    }
}

#[test]
fn master_clock_counts_frames_instead_of_interleaved_samples() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("master.wav");
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(&path, spec).unwrap();
    for _ in 0..96 {
        wav.write_sample(0i16).unwrap();
    }
    wav.finalize().unwrap();
    assert_eq!(song_map::film::master_clock(&path).unwrap(), (48, 48000));
    std::fs::write(&path, b"not a wave").unwrap();
    assert!(song_map::film::master_clock(&path).is_err());
}
