use serde_json::{Value, json};
use song_map::film::{FilmRecord, MAX_FILM_BYTES, check_probe, frame_count};

fn report() -> Value {
    json!({"streams":[{"index":0,"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"pix_fmt":"yuv420p","r_frame_rate":"24/1","avg_frame_rate":"24/1","start_time":"0.000000","time_base":"1/24000"},{"index":1,"codec_type":"audio","codec_name":"aac","profile":"LC","sample_rate":"48000","channels":2,"start_time":"0.000000","duration":"1.000"}],"format":{"duration":"1.000"},"frames":(0..24).map(|i|json!({"media_type":"video","stream_index":0,"best_effort_timestamp":i*1000})).collect::<Vec<_>>()})
}
fn valid(v: &Value) -> bool {
    check_probe(v, 100, 48000, 48000, true).is_ok()
}
#[test]
fn checks_profile_streams_timing_size_and_durations() {
    let good = report();
    assert!(valid(&good));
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
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(!valid(&bad), "accepted {pointer}");
    }
    let mut extra = good.clone();
    extra["streams"]
        .as_array_mut()
        .unwrap()
        .push(json!({"codec_type":"subtitle"}));
    assert!(!valid(&extra));
    let mut fewer = good.clone();
    fewer["frames"].as_array_mut().unwrap().pop();
    assert!(!valid(&fewer));
    assert!(check_probe(&good, MAX_FILM_BYTES, 48000, 48000, true).is_ok());
    assert!(check_probe(&good, MAX_FILM_BYTES + 1, 48000, 48000, true).is_err());
    let mut edge = good.clone();
    edge["streams"][1]["duration"] = json!("1.050");
    edge["format"]["duration"] = json!("0.950");
    assert!(valid(&edge));
    let mut silent = good.clone();
    silent["streams"].as_array_mut().unwrap().pop();
    assert!(check_probe(&silent, 10, 48000, 48000, false).is_ok());
    assert!(check_probe(&good, 10, 48000, 48000, false).is_err());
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

#[cfg(unix)]
#[test]
fn probe_standin_drives_public_media_checker() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let tmp = tempfile::tempdir().unwrap();
    let media = tmp.path().join("film.mp4");
    fs::write(&media, b"sample").unwrap();
    let probe = tmp.path().join("probe");
    let output = tmp.path().join("probe.json");
    fs::write(&output, serde_json::to_vec(&report()).unwrap()).unwrap();
    fs::write(&probe, format!("#!/bin/sh\ncat '{}'\n", output.display())).unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(song_map::film::check_media(&probe, &media, 48000, 48000, true).is_ok());
    for (pointer, value) in [
        ("/streams/0/codec_name", json!("hevc")),
        ("/streams/0/r_frame_rate", json!("25/1")),
        ("/streams/0/start_time", json!("0.001")),
        ("/streams/1/sample_rate", json!("44100")),
        ("/frames/12/best_effort_timestamp", json!(12001)),
        ("/format/duration", json!("1.051")),
    ] {
        let mut bad = report();
        *bad.pointer_mut(pointer).unwrap() = value;
        fs::write(&output, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(
            song_map::film::check_media(&probe, &media, 48000, 48000, true).is_err(),
            "accepted {pointer}"
        );
    }
    let mut extra = report();
    extra["streams"]
        .as_array_mut()
        .unwrap()
        .push(json!({"codec_type":"subtitle"}));
    fs::write(&output, serde_json::to_vec(&extra).unwrap()).unwrap();
    assert!(song_map::film::check_media(&probe, &media, 48000, 48000, true).is_err());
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
    std::fs::write(&path, b"change").unwrap();
    assert!(record.verify_file(&path).is_err());
}

#[test]
fn rejects_coarse_and_duplicate_frame_timestamps() {
    let mut coarse = report();
    coarse["streams"][0]["time_base"] = json!("1/12");
    for (i, frame) in coarse["frames"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        frame["best_effort_timestamp"] = json!(i / 2);
    }
    assert!(!valid(&coarse));
    let mut duplicate = report();
    duplicate["streams"][0]["time_base"] = json!("1/24");
    for (i, frame) in duplicate["frames"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        frame["best_effort_timestamp"] = json!(i);
    }
    duplicate["frames"][1]["best_effort_timestamp"] = json!(0);
    assert!(!valid(&duplicate));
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
    fs::write(&probe, format!("#!/bin/sh\ncat '{}'\n", output.display())).unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o755)).unwrap();
    let check = |value: &Value, mode: &str| {
        fs::write(&output, serde_json::to_vec(value).unwrap()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_song-map"))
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
    let mut good = report();
    good["streams"][1]["duration"] = json!("1.050");
    good["format"]["duration"] = json!("0.950");
    assert!(check(&good, "finished"));
    for (pointer, value) in [
        ("/streams/1/start_time", json!("0.001")),
        ("/streams/1/duration", json!("1.051")),
        ("/format/duration", json!("0.949")),
    ] {
        let mut bad = report();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(!check(&bad, "finished"), "accepted {pointer}");
    }
    fs::OpenOptions::new()
        .write(true)
        .open(&media)
        .unwrap()
        .set_len(MAX_FILM_BYTES + 1)
        .unwrap();
    assert!(!check(&report(), "finished"));
}
