use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use song_map::write_map;
use std::fs;

fn fixture() -> (tempfile::TempDir, String, String, Vec<u8>, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let mut wav = Vec::new();
    let samples = 100u32;
    wav.extend(b"RIFF");
    wav.extend((36 + samples * 2).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1000u32.to_le_bytes());
    wav.extend(2000u32.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((samples * 2).to_le_bytes());
    wav.extend(vec![0; samples as usize * 2]);
    let mp3 = b"made-up bytes".to_vec();
    let digest = |v: &[u8]| {
        Sha256::digest(v)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let receipt = json!([{ "clip_id": "clip", "wav": {"sha256": digest(&wav), "bytes": wav.len()}, "mp3": {"sha256": digest(&mp3), "bytes": mp3.len()} }]).to_string();
    let hearing = json!({"clip_id":"clip", "heard_ms":100, "precision_ms":2, "parts":[{"id":"p1","letter":"A","start_ms":0,"end_ms":100,"precision_ms":2,"mood":"Still"}], "voice":[], "instruments":[], "beat":[{"time_ms":17,"downbeat":null},{"time_ms":73,"downbeat":true}]}).to_string();
    (
        dir,
        format!("# Notes\n\n## Hearing\n\n```json\n{hearing}\n```\n"),
        receipt,
        wav,
        mp3,
    )
}

#[test]
fn writes_key_and_ordered_map_for_verified_take() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map.md");
    write_map(&notes, &receipts, &wav, &mp3, &out).unwrap();
    let text = fs::read_to_string(out).unwrap();
    assert!(text.starts_with(include_str!("../key.md")));
    let body = text
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let map: Value = serde_json::from_str(body).unwrap();
    assert_eq!(map["recording"]["frames"], 100);
    assert_eq!(map["recording"]["length_s"], 0.1);
    assert_eq!(map["parts"]["values"][0]["start_s"], 0.0);
    assert_eq!(map["beat"]["values"][0]["downbeat"], Value::Null);
    for (a, b) in [
        ("\"recording\"", "\"parts\""),
        ("\"parts\"", "\"voice\""),
        ("\"voice\"", "\"instruments\""),
        ("\"instruments\"", "\"mood\""),
        ("\"mood\"", "\"beat\""),
        ("\"beat\"", "\"swell\""),
    ] {
        assert!(body.find(a).unwrap() < body.find(b).unwrap());
    }
}

#[test]
fn invalid_input_leaves_previous_map_untouched() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map.md");
    fs::write(&out, "previous").unwrap();
    for (n, r, w, m) in [
        (
            notes.replace("\"clip\"", "\"wrong\""),
            receipts.clone(),
            wav.clone(),
            mp3.clone(),
        ),
        (
            notes.clone(),
            format!(
                "[{},{}]",
                receipts.trim_matches(['[', ']']),
                receipts.trim_matches(['[', ']'])
            ),
            wav.clone(),
            mp3.clone(),
        ),
        (
            notes.replace("\"heard_ms\":100", "\"heard_ms\":200"),
            receipts.clone(),
            wav.clone(),
            mp3.clone(),
        ),
        (
            notes.replace("\"mood\":\"Still\"", "\"mood\":null"),
            receipts.clone(),
            wav.clone(),
            mp3.clone(),
        ),
        (
            notes.clone(),
            receipts.clone(),
            wav.clone(),
            b"different".to_vec(),
        ),
    ] {
        assert!(write_map(&n, &r, &w, &m, &out).is_err());
        assert_eq!(fs::read_to_string(&out).unwrap(), "previous");
    }
}

#[test]
fn malformed_observations_and_unordered_spans_are_refused() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map.md");
    let bad_notes = notes.replace("\"voice\":[]", "\"voice\":[{\"start_ms\":90,\"end_ms\":20,\"precision_ms\":3,\"count\":1,\"contour\":\"rising\"}]");
    assert!(write_map(&bad_notes, &receipts, &wav, &mp3, &out).is_err());
    let bad_notes = notes.replace(
        "\"instruments\":[]",
        "\"instruments\":[{\"start_ms\":0,\"end_ms\":101,\"precision_ms\":1,\"name\":\"piano\"}]",
    );
    assert!(write_map(&bad_notes, &receipts, &wav, &mp3, &out).is_err());
}

#[test]
fn repeated_parts_and_approximate_voice_preserve_observations() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let mut hearing: Value = serde_json::from_str(raw).unwrap();
    hearing["parts"] = json!([
        {"id":"p1", "letter":"A", "start_ms":0, "end_ms":50, "precision_ms":3, "mood":"Still"},
        {"id":"p2", "letter":"A", "start_ms":50, "end_ms":100, "precision_ms":3, "mood":"Warm"}
    ]);
    hearing["voice"] =
        json!([{"start_ms":10,"end_ms":80,"precision_ms":5,"count":1,"contour":"rising"}]);
    hearing["silences"] = json!([{"start_ms":0,"end_ms":100,"precision_ms":5}]);
    let notes = format!("## Hearing\n\n```json\n{hearing}\n```\n");
    let out = dir.path().join("map.md");
    write_map(&notes, &receipts, &wav, &mp3, &out).unwrap();
    let text = fs::read_to_string(out).unwrap();
    let body = text
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let map: Value = serde_json::from_str(body).unwrap();
    assert_eq!(map["parts"]["values"][0]["letter"], "A");
    assert_eq!(map["parts"]["values"][1]["letter"], "A");
    assert_eq!(map["voice"]["values"][0]["precision_s"], 0.005);
    assert_eq!(map["instruments"]["values"], json!([]));
    assert_eq!(map["silences"]["values"][0]["measurement_support"], true);
}

#[test]
fn command_writes_map_from_local_inputs() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let paths = ["notes.md", "receipts.json", "take.wav", "take.mp3"];
    for (name, bytes) in paths
        .iter()
        .zip([notes.as_bytes(), receipts.as_bytes(), &wav, &mp3])
    {
        fs::write(dir.path().join(name), bytes).unwrap();
    }
    let out = dir.path().join("map.md");
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
        .arg("write")
        .args(paths.iter().map(|p| dir.path().join(p)))
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        fs::read_to_string(out)
            .unwrap()
            .starts_with(include_str!("../key.md"))
    );
}

#[test]
fn eighty_seconds_is_independent_of_sample_rate() {
    for rate in [44_100u32, 48_000] {
        let seconds = 81u32;
        let mut wav = Vec::new();
        let size = rate * seconds * 2;
        wav.extend(b"RIFF");
        wav.extend((36 + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        wav.resize(wav.len() + size as usize, 0);
        let mp3 = b"made-up bytes";
        let digest = |v: &[u8]| {
            Sha256::digest(v)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        let receipt = json!([{"clip_id":"x", "wav":{"sha256":digest(&wav),"bytes":wav.len()}, "mp3":{"sha256":digest(mp3),"bytes":mp3.len()}}]).to_string();
        let hearing = json!({"clip_id":"x", "heard_ms":81000, "precision_ms":2, "parts":[{"id":"p2", "letter":"A", "start_ms":80000, "end_ms":81000, "precision_ms":5, "mood":"Still"}]});
        let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("map.md");
        write_map(&notes, &receipt, &wav, mp3, &out).unwrap();
        let text = fs::read_to_string(out).unwrap();
        let body = text
            .split("```json\n")
            .nth(1)
            .unwrap()
            .split("\n```")
            .next()
            .unwrap();
        let map: Value = serde_json::from_str(body).unwrap();
        assert!(body.contains("\"start_s\": 80.000"), "{body}");
        assert_eq!(map["parts"]["values"][1]["start_s"], 80.0);
        assert_eq!(map["recording"]["sample_rate"], rate);
        assert_eq!(map["recording"]["frames"], rate * seconds);
    }
}

#[test]
fn out_of_order_observations_are_rejected() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map.md");
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    for (field, values) in [
        (
            "voice",
            json!([{ "start_ms":50,"end_ms":90,"precision_ms":2,"count":1,"contour":"rising" }, { "start_ms":10,"end_ms":40,"precision_ms":2,"count":1,"contour":"falling" }]),
        ),
        (
            "instruments",
            json!([{ "start_ms":50,"end_ms":90,"precision_ms":2,"name":"piano" }, { "start_ms":10,"end_ms":40,"precision_ms":2,"name":"piano" }]),
        ),
        (
            "silences",
            json!([{ "start_ms":50,"end_ms":90,"precision_ms":2 }, { "start_ms":10,"end_ms":40,"precision_ms":2 }]),
        ),
        (
            "struck_notes",
            json!([{ "time_ms":50,"precision_ms":2 }, { "time_ms":10,"precision_ms":2 }]),
        ),
    ] {
        let mut hearing: Value = serde_json::from_str(raw).unwrap();
        hearing[field] = values;
        let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
        assert!(
            write_map(&notes, &receipts, &wav, &mp3, &out).is_err(),
            "{field}"
        );
    }
}

#[test]
fn free_form_labels_cannot_enter_the_map() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let out = dir.path().join("map.md");
    let mut hearing: Value = serde_json::from_str(raw).unwrap();
    hearing["instruments"] =
        json!([{ "start_ms":0,"end_ms":90,"precision_ms":2,"name":"arbitrary-private-words" }]);
    let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
    assert!(write_map(&notes, &receipts, &wav, &mp3, &out).is_err());
}

#[test]
fn either_arrival_order_waits_for_both_inputs() {
    for notes_first in [true, false] {
        let (dir, notes, receipts, wav, mp3) = fixture();
        let notes_path = dir.path().join("notes");
        let receipt_path = dir.path().join("receipt");
        let wav_path = dir.path().join("wav");
        let mp3_path = dir.path().join("mp3");
        let out = dir.path().join("map");
        fs::write(&wav_path, wav).unwrap();
        fs::write(&mp3_path, mp3).unwrap();
        if notes_first {
            fs::write(&notes_path, &notes).unwrap();
        } else {
            fs::write(&receipt_path, &receipts).unwrap();
        }
        let run = || {
            std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
                .arg("write")
                .args([&notes_path, &receipt_path, &wav_path, &mp3_path, &out])
                .output()
                .unwrap()
        };
        assert!(!run().status.success());
        assert!(!out.exists());
        if notes_first {
            fs::write(&receipt_path, &receipts).unwrap();
        } else {
            fs::write(&notes_path, &notes).unwrap();
        }
        assert!(run().status.success());
        assert!(out.exists());
    }
}

#[test]
fn duplicate_ids_and_multiple_hearings_fail() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map");
    assert!(write_map(&(notes.clone() + &notes), &receipts, &wav, &mp3, &out).is_err());
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let mut hearing: Value = serde_json::from_str(raw).unwrap();
    hearing["parts"] = json!([
        {"id":"p1","letter":"A","start_ms":0,"end_ms":50,"precision_ms":2,"mood":"Still"},
        {"id":"p1","letter":"A","start_ms":50,"end_ms":100,"precision_ms":2,"mood":"Still"}
    ]);
    let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
    assert!(write_map(&notes, &receipts, &wav, &mp3, &out).is_err());
}

#[test]
fn key_is_the_approved_bytes_and_unrecognized_fields_stay_out() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let key = include_bytes!("../key.md");
    let key_hash: String = Sha256::digest(key)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        key_hash,
        "a639da48ce5cf12faa5c7c6d8addf7948570dc691f8208f9b2611c4fabb0ccde"
    );
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let mut hearing: Value = serde_json::from_str(raw).unwrap();
    hearing["lyrics"] = json!("made-up-secret-words");
    hearing["parts"][0]["comment"] = json!("made-up-secret-comment");
    let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
    let out = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &out).unwrap();
    let text = fs::read_to_string(out).unwrap();
    assert!(text.starts_with(std::str::from_utf8(key).unwrap()));
    assert!(!text.contains("made-up-secret"));
    assert!(!text.contains("clip"));
}

#[test]
fn required_unknowns_must_be_explicit() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let raw = notes
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let hearing: Value = serde_json::from_str(raw).unwrap();
    let out = dir.path().join("map");
    for key in ["letter", "downbeat"] {
        let mut modified = hearing.clone();
        if key == "letter" {
            modified["parts"][0].as_object_mut().unwrap().remove(key);
        } else {
            modified["beat"][0].as_object_mut().unwrap().remove(key);
        }
        let notes = format!("## Hearing\n```json\n{modified}\n```\n");
        assert!(
            write_map(&notes, &receipts, &wav, &mp3, &out).is_err(),
            "missing {key}"
        );
    }
    let mut unknown = hearing;
    unknown["parts"][0]["letter"] = Value::Null;
    let notes = format!("## Hearing\n```json\n{unknown}\n```\n");
    assert!(write_map(&notes, &receipts, &wav, &mp3, &out).is_ok());
}
