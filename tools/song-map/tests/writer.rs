use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use song_map::write_map;
use std::fs;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn extract_json(text: &str) -> &str {
    text.split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap()
}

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
    let receipt = json!([{ "clip_id": "clip", "wav": {"sha256": sha256_hex(&wav), "bytes": wav.len()}, "mp3": {"sha256": sha256_hex(&mp3), "bytes": mp3.len()} }]).to_string();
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
    let body = extract_json(&text);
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
    let raw = extract_json(&notes);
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
    let body = extract_json(&text);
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
        let receipt = json!([{"clip_id":"x", "wav":{"sha256":sha256_hex(&wav),"bytes":wav.len()}, "mp3":{"sha256":sha256_hex(mp3),"bytes":mp3.len()}}]).to_string();
        let hearing = json!({"clip_id":"x", "heard_ms":81000, "precision_ms":2, "parts":[{"id":"p2", "letter":"A", "start_ms":80000, "end_ms":81000, "precision_ms":5, "mood":"Still"}], "voice":[{"start_ms":0,"end_ms":100,"precision_ms":2,"count":1,"contour":"level"}], "instruments":[{"start_ms":0,"end_ms":100,"precision_ms":2,"name":"piano"}], "silences":[{"start_ms":0,"end_ms":100,"precision_ms":0}], "struck_notes":[{"time_ms":50,"precision_ms":0}], "beat":[{"time_ms":17,"downbeat":true}]});
        let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("map.md");
        write_map(&notes, &receipt, &wav, mp3, &out).unwrap();
        let text = fs::read_to_string(out).unwrap();
        let body = extract_json(&text);
        assert!(text.starts_with(&format!("{}\n```json\n", include_str!("../key.md"))));
        let fields = [
            "recording",
            "parts",
            "voice",
            "instruments",
            "mood",
            "silences",
            "struck_notes",
            "beat",
            "swell",
        ];
        for pair in fields.windows(2) {
            assert!(
                body.find(&format!("\"{}\"", pair[0])).unwrap()
                    < body.find(&format!("\"{}\"", pair[1])).unwrap()
            );
        }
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
    let raw = extract_json(&notes);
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
    let raw = extract_json(&notes);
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
    let raw = extract_json(&notes);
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
    let raw = extract_json(&notes);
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
    let raw = extract_json(&notes);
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

#[test]
fn rejects_empty_parts_and_invalid_take_or_mood_without_replacement() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map");
    fs::write(&out, "previous").unwrap();
    let raw = extract_json(&notes);
    let hearing: Value = serde_json::from_str(raw).unwrap();
    for (field, value) in [("parts", json!([])), ("mood", json!("Not a mood"))] {
        let mut h = hearing.clone();
        if field == "parts" {
            h["parts"] = value;
        } else {
            h["parts"][0]["mood"] = value;
        }
        let n = format!("## Hearing\n```json\n{h}\n```\n");
        assert!(write_map(&n, &receipts, &wav, &mp3, &out).is_err());
        assert_eq!(fs::read_to_string(&out).unwrap(), "previous");
    }
    let mut wrong_wav = wav.clone();
    *wrong_wav.last_mut().unwrap() ^= 1;
    assert!(write_map(&notes, &receipts, &wrong_wav, &mp3, &out).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "previous");
}

#[test]
fn duration_exactly_at_precision_is_accepted() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let notes = notes.replace("\"heard_ms\":100", "\"heard_ms\":98");
    write_map(&notes, &receipts, &wav, &mp3, &dir.path().join("map")).unwrap();
}

#[test]
fn qualifies_observations_and_preserves_irregular_beats() {
    let dir = tempfile::tempdir().unwrap();
    let frames = 375u32;
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + frames * 4).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(1000u32.to_le_bytes());
    wav.extend(4000u32.to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((frames * 4).to_le_bytes());
    for i in 0..frames {
        let sample: i16 = if (200..300).contains(&i) {
            0
        } else if i == 0 || i == 300 {
            30000
        } else {
            5000
        };
        wav.extend(sample.to_le_bytes());
        wav.extend(sample.to_le_bytes());
    }
    let mp3 = b"synthetic";
    let receipt = json!([{"clip_id":"x","wav":{"sha256":sha256_hex(&wav),"bytes":wav.len()},"mp3":{"sha256":sha256_hex(mp3),"bytes":mp3.len()}}]).to_string();
    let hearing = json!({"clip_id":"x","heard_ms":375,"precision_ms":0,
      "parts":[{"id":"p1","letter":"A","start_ms":0,"end_ms":375,"precision_ms":0,"mood":"Still"}],
      "silences":[{"start_ms":50,"end_ms":150,"precision_ms":0},{"start_ms":200,"end_ms":300,"precision_ms":0}],
      "struck_notes":[{"time_ms":100,"precision_ms":0},{"time_ms":300,"precision_ms":0}],
      "beat":[{"time_ms":17,"downbeat":true},{"time_ms":73,"downbeat":false},{"time_ms":190,"downbeat":null}]});
    let notes = format!("## Hearing\n```json\n{hearing}\n```\n");
    let out = dir.path().join("map");
    write_map(&notes, &receipt, &wav, mp3, &out).unwrap();
    let text = fs::read_to_string(out).unwrap();
    let body = extract_json(&text);
    let map: Value = serde_json::from_str(body).unwrap();
    assert_eq!(map["silences"]["values"][0]["measurement_support"], false);
    assert_eq!(map["silences"]["values"][1]["measurement_support"], true);
    assert_eq!(
        map["struck_notes"]["values"][0]["measurement_support"],
        false
    );
    assert_eq!(
        map["struck_notes"]["values"][1]["measurement_support"],
        true
    );
    let beats = map["beat"]["values"].as_array().unwrap();
    assert_eq!(beats.len(), 3);
    assert_eq!(
        beats
            .iter()
            .map(|b| b["time_s"].clone())
            .collect::<Vec<_>>(),
        vec![json!(0.017), json!(0.073), json!(0.19)]
    );
    assert_eq!(
        beats
            .iter()
            .map(|b| b["downbeat"].clone())
            .collect::<Vec<_>>(),
        vec![json!(true), json!(false), Value::Null]
    );
    assert_eq!(map["swell"]["values"].as_array().unwrap().len(), 8);
}

#[test]
fn exact_recording_end_does_not_create_or_reject_a_part() {
    for ms in [1001u32, 2007] {
        let (_, notes, _, _, mp3) = fixture();
        let mut cursor = std::io::Cursor::new(Vec::new());
        let mut writer = hound::WavWriter::new(
            &mut cursor,
            hound::WavSpec {
                channels: 1,
                sample_rate: 48_000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .unwrap();
        for _ in 0..ms * 48 {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
        let wav = cursor.into_inner();
        let receipts = json!([{ "clip_id":"clip", "wav":{"sha256":sha256_hex(&wav),"bytes":wav.len()}, "mp3":{"sha256":sha256_hex(&mp3),"bytes":mp3.len()} }]).to_string();
        let notes = notes
            .replace("\"heard_ms\":100", &format!("\"heard_ms\":{ms}"))
            .replace("\"end_ms\":100", &format!("\"end_ms\":{ms}"));
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("map");
        write_map(&notes, &receipts, &wav, &mp3, &out).unwrap();
        let text = fs::read_to_string(out).unwrap();
        let body = extract_json(&text);
        let map: Value = serde_json::from_str(body).unwrap();
        assert_eq!(map["parts"]["values"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn hearing_headings_obey_fenced_blocks_and_section_boundaries() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let out = dir.path().join("map");
    let prefixed = format!("```text\n## Hearing\n```\n{notes}");
    write_map(&prefixed, &receipts, &wav, &mp3, &out).unwrap();
    let outside = notes
        .replace("## Hearing", "## Other")
        .replace("```json", "# New section\n```json");
    assert!(
        write_map(
            &outside.replace("## Other", "## Hearing"),
            &receipts,
            &wav,
            &mp3,
            &out
        )
        .is_err()
    );
}

#[test]
fn negative_zero_is_printed_as_zero() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let notes = notes.replace("\"start_ms\":0", "\"start_ms\":-0.0");
    let out = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &out).unwrap();
    assert!(!fs::read_to_string(out).unwrap().contains("-0.000"));
}

#[test]
fn clock_accepts_a_writer_map_with_an_optional_measure() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let map_path = dir.path().join("map.md");
    write_map(&notes, &receipts, &wav, &mp3, &map_path).unwrap();
    let emitted = fs::read_to_string(&map_path).unwrap();
    let mut map: Value = serde_json::from_str(extract_json(&emitted)).unwrap();
    map["optional_measure"] = json!({"basis":"measured", "values":[]});
    fs::write(
        &map_path,
        format!(
            "{}\n```json\n{}\n```\n",
            include_str!("../key.md"),
            serde_json::to_string_pretty(&map).unwrap()
        ),
    )
    .unwrap();
    let receipt_path = dir.path().join("receipts.json");
    let wav_path = dir.path().join("take.wav");
    let clock_path = dir.path().join("clock.blood");
    fs::write(&receipt_path, receipts).unwrap();
    fs::write(&wav_path, wav).unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
        .arg("clock")
        .args([&map_path, &receipt_path, &wav_path, &clock_path])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let clock = fs::read_to_string(clock_path).unwrap();
    let expected_hash = sha256_hex(&fs::read(&map_path).unwrap());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        expected_hash
    );
    assert_eq!(
        clock,
        "namespace bloodshot.song_clock\n\npub const RATE_HZ: u64 = 1000\npub const LENGTH_S: f64 = 0.1\npub const BEAT_KNOWN: bool = true\npub const BEAT_S: [f64; 2] = [0.017, 0.073]\npub const SWELL_KNOWN: bool = true\npub const SWELL_S: [f64; 2] = [0.0, 0.05]\npub const SWELL_RMS: [Option<f64>; 2] = [.Some(0.0), .Some(0.0)]\n"
    );
    let check = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
        .arg("check")
        .args([&map_path, &receipt_path, &wav_path])
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(check.stdout).unwrap().trim(),
        expected_hash
    );
    fs::write(&wav_path, b"invalid").unwrap();
    let failure = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
        .arg("check")
        .args([&map_path, &receipt_path, &wav_path])
        .output()
        .unwrap();
    assert_eq!(failure.status.code(), Some(1));
}

fn map_text(value: &Value) -> String {
    format!(
        "{}\n```json\n{}\n```\n",
        include_str!("../key.md"),
        serde_json::to_string_pretty(value).unwrap()
    )
}

#[test]
fn reader_rejects_bad_core_and_wav_and_tracks_whole_map_identity() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let path = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &path).unwrap();
    let text = fs::read_to_string(path).unwrap();
    let original: Value = serde_json::from_str(extract_json(&text)).unwrap();
    let checked = song_map::check_map(&text, &receipts, &wav).unwrap();
    assert_eq!(checked.sha256, sha256_hex(text.as_bytes()));
    assert_eq!(
        checked.rate_hz,
        original["recording"]["sample_rate"].as_u64().unwrap() as u32
    );
    assert_eq!(
        checked.length_s,
        original["recording"]["length_s"].as_f64().unwrap()
    );
    let beats: Vec<f64> = original["beat"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["time_s"].as_f64().unwrap())
        .collect();
    let swell: Vec<(f64, Option<f64>)> = original["swell"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["start_s"].as_f64().unwrap(), v["value"].as_f64()))
        .collect();
    assert_eq!(checked.beat_s, Some(beats));
    assert_eq!(checked.swell, Some(swell));
    let changed = text.replacen("\"Still\"", "\"Warm\"", 1);
    assert_ne!(text, changed);
    let new = song_map::check_map(&changed, &receipts, &wav).unwrap();
    assert_eq!(new.sha256, sha256_hex(changed.as_bytes()));
    assert_ne!(checked.sha256, new.sha256);
    let mut bad_wav = wav.clone();
    *bad_wav.last_mut().unwrap() ^= 1;
    assert!(song_map::check_map(&text, &receipts, &bad_wav).is_err());
    for case in 0..6 {
        let mut bad = original.clone();
        match case {
            0 => bad["version"] = json!(2),
            1 => {
                bad["recording"].as_object_mut().unwrap().remove("length_s");
                bad["recording"]["length_ms"] = json!(100);
            }
            2 => {
                bad.as_object_mut().unwrap().remove("beat");
            }
            3 => bad["mood"]["values"][0]["part_id"] = json!("p999"),
            4 => bad["beat"]["values"][0]["time_s"] = json!("bad"),
            _ => {
                bad["beat"]["values"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("downbeat");
            }
        }
        assert!(
            song_map::check_map(&map_text(&bad), &receipts, &wav).is_err(),
            "case {case}"
        );
    }
    let nonfinite = text.replacen("\"length_s\": 0.100", "\"length_s\": 1e999", 1);
    assert_ne!(text, nonfinite);
    assert!(song_map::check_map(&nonfinite, &receipts, &wav).is_err());
}

#[test]
fn clock_preserves_zero_unknown_and_empty_and_failed_check_keeps_output() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let path = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    let mut map: Value = serde_json::from_str(extract_json(&text)).unwrap();
    map["beat"]["values"] = json!([]);
    map["swell"]["values"][0]["value"] = json!(0.0);
    map["swell"]["values"][1]["value"] = Value::Null;
    let checked = song_map::check_map(&map_text(&map), &receipts, &wav).unwrap();
    assert_eq!(checked.beat_s, Some(vec![]));
    assert_eq!(
        checked.swell.as_ref().unwrap()[..2],
        [(0.0, Some(0.0)), (0.05, None)]
    );
    let clock = dir.path().join("clock.blood");
    song_map::write_clock(&checked, &clock).unwrap();
    let known = fs::read_to_string(&clock).unwrap();
    assert_eq!(
        known,
        "namespace bloodshot.song_clock\n\npub const RATE_HZ: u64 = 1000\npub const LENGTH_S: f64 = 0.1\npub const BEAT_KNOWN: bool = true\npub const BEAT_S: [f64; 0] = []\npub const SWELL_KNOWN: bool = true\npub const SWELL_S: [f64; 2] = [0.0, 0.05]\npub const SWELL_RMS: [Option<f64>; 2] = [.Some(0.0), .None]\n"
    );
    map["beat"]["basis"] = json!("unknown");
    map["beat"]["method"] = json!("not supplied");
    map["beat"]["values"] = Value::Null;
    map["swell"]["basis"] = json!("unknown");
    map["swell"]["method"] = json!("not supplied");
    map["swell"]["values"] = Value::Null;
    let unknown = song_map::check_map(&map_text(&map), &receipts, &wav).unwrap();
    song_map::write_clock(&unknown, &clock).unwrap();
    assert_eq!(unknown.beat_s, None);
    assert_eq!(unknown.swell, None);
    assert_eq!(
        fs::read_to_string(&clock).unwrap(),
        "namespace bloodshot.song_clock\n\npub const RATE_HZ: u64 = 1000\npub const LENGTH_S: f64 = 0.1\npub const BEAT_KNOWN: bool = false\npub const BEAT_S: [f64; 0] = []\npub const SWELL_KNOWN: bool = false\npub const SWELL_S: [f64; 0] = []\npub const SWELL_RMS: [Option<f64>; 0] = []\n"
    );
    let before = fs::read(&clock).unwrap();
    fs::write(&path, map_text(&map)).unwrap();
    let receipt_path = dir.path().join("receipts");
    let wav_path = dir.path().join("wav");
    fs::write(&receipt_path, receipts).unwrap();
    fs::write(&wav_path, b"bad").unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_song-map"))
        .arg("clock")
        .args([&path, &receipt_path, &wav_path, &clock])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read(clock).unwrap(), before);
}

#[test]
fn checked_clock_normalizes_negative_zero() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let path = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &path).unwrap();
    let text = fs::read_to_string(path).unwrap();
    let mut map: Value = serde_json::from_str(extract_json(&text)).unwrap();
    map["beat"]["values"][0]["time_s"] = json!(-0.0);
    map["swell"]["values"][0]["start_s"] = json!(-0.0);
    map["swell"]["values"][0]["value"] = json!(-0.0);
    let checked = song_map::check_map(&map_text(&map), &receipts, &wav).unwrap();
    let clock = dir.path().join("clock");
    song_map::write_clock(&checked, &clock).unwrap();
    assert!(!fs::read_to_string(clock).unwrap().contains("-0.0"));
}

#[test]
fn reader_requires_exactly_one_matching_receipt() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let path = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &path).unwrap();
    let text = fs::read_to_string(path).unwrap();
    let original: Value = serde_json::from_str(&receipts).unwrap();
    let mut mismatch = original.clone();
    mismatch[0]["wav"]["sha256"] = json!("wrong");
    let duplicate = json!([original[0].clone(), original[0].clone()]);
    for bad in [json!([]), mismatch, duplicate] {
        assert_eq!(
            song_map::check_map(&text, &bad.to_string(), &wav)
                .err()
                .unwrap(),
            "WAV or receipt does not match map"
        );
    }
}

#[test]
fn reader_rejects_bad_envelope_clock_and_line_basis() {
    let (dir, notes, receipts, wav, mp3) = fixture();
    let path = dir.path().join("map");
    write_map(&notes, &receipts, &wav, &mp3, &path).unwrap();
    let text = fs::read_to_string(path).unwrap();
    for bad in [format!("X{}", &text[1..]), text.trim_end().to_string()] {
        assert_eq!(
            song_map::check_map(&bad, &receipts, &wav).err().unwrap(),
            "invalid map envelope or key"
        );
    }
    let original: Value = serde_json::from_str(extract_json(&text)).unwrap();
    let mut bad = original.clone();
    bad["recording"]["length_s"] = json!(0.2);
    assert_eq!(
        song_map::check_map(&map_text(&bad), &receipts, &wav)
            .err()
            .unwrap(),
        "recording clock mismatch"
    );
    for (basis, values) in [
        ("unknown", json!([])),
        ("heard", Value::Null),
        ("measured", Value::Null),
    ] {
        let mut bad = original.clone();
        bad["beat"]["basis"] = json!(basis);
        bad["beat"]["values"] = values;
        assert_eq!(
            song_map::check_map(&map_text(&bad), &receipts, &wav)
                .err()
                .unwrap(),
            "invalid line basis"
        );
    }
}
