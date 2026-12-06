use song_release::ledger::{
    Attempt, Failing, Job, Ledger, Lock, Outcome, Song, State, state_folder,
};
use song_release::time::Moment;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn populated() -> Ledger {
    let mut songs = BTreeMap::new();
    for (place, state) in [
        None,
        Some(State::Uploaded),
        Some(State::InDoubt),
        Some(State::Parked),
    ]
    .into_iter()
    .enumerate()
    {
        songs.insert(
            format!("https://example.invalid/entries/made-up-{place}/"),
            Song {
                place,
                title: Some(format!("Made-up song {place}")),
                state,
                video: Some(format!("made-up-{place}")),
                attempts: [
                    Outcome::Open,
                    Outcome::Uploaded,
                    Outcome::Unresolved,
                    Outcome::Refused,
                ]
                .into_iter()
                .enumerate()
                .map(|(i, outcome)| Attempt {
                    at: Moment(i as u64),
                    session: Some("https://example.invalid/made-up-session".into()),
                    size: Some(123),
                    outcome,
                })
                .collect(),
                asked: Some(Moment(10)),
                liaison: Some(Moment(11)),
                told: BTreeMap::from([("package".into(), Moment(12))]),
                parked: Some("made-up reason".into()),
            },
        );
    }
    Ledger {
        version: 1,
        songs,
        job: Job {
            renewed: Some(Moment(13)),
            quota_until: Some(Moment(14)),
            upload_limit_until: Some(Moment(15)),
            upload_limit_first: Some(Moment(16)),
            upload_limits: 2,
            failing: BTreeMap::from([(
                "site".into(),
                Failing {
                    since: Moment(17),
                    told: Some(Moment(18)),
                },
            )]),
            grant_told: Some(Moment(19)),
            forbidden_told: Some(Moment(20)),
        },
    }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn whole_bytes_replace_any_named_file_at_mode_0600() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("made-up-grant.json");
    fs::write(&path, b"old bytes").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let bytes = b"made-up replacement\0without a trailing newline";
    song_release::ledger::write_whole(&path, bytes).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(mode(&path), 0o600);
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_failed_whole_write_cleans_up_for_another_filename() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("made-up-grant.json");
    fs::create_dir(&path).unwrap();
    assert!(song_release::ledger::write_whole(&path, b"made-up bytes").is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn an_absent_ledger_is_an_empty_one() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    let ledger = Ledger::read(&path).unwrap();
    assert_eq!(ledger.version, 1);
    assert!(ledger.songs.is_empty());
    assert_eq!(ledger.job, Job::default());
    assert!(!path.exists());
}

#[test]
fn a_ledger_is_written_whole_and_read_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    let ledger = populated();
    ledger.write(&path).unwrap();
    assert_eq!(Ledger::read(&path).unwrap(), ledger);
    assert_eq!(mode(&path), 0o600);
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let songs = json["songs"].as_object().unwrap();
    let states: Vec<_> = songs
        .values()
        .filter_map(|s| s.get("state").and_then(|s| s.as_str()))
        .collect();
    assert_eq!(states, ["uploaded", "in-doubt", "parked"]);
    assert_eq!(
        songs.values().next().unwrap()["attempts"][0]["at"],
        "1970-01-01T00:00:00Z"
    );
    for field in [
        "renewed",
        "quota_until",
        "upload_limit_until",
        "upload_limit_first",
        "upload_limits",
        "failing",
        "grant_told",
        "forbidden_told",
    ] {
        assert!(json["job"].get(field).is_some(), "lost {field}");
    }
    let mut minimal = Ledger::default();
    minimal
        .songs
        .insert("https://example.invalid/made-up/".into(), Song::default());
    minimal.write(&path).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        json["songs"]["https://example.invalid/made-up/"],
        serde_json::json!({"place": 0})
    );
    assert_eq!(json["job"], serde_json::json!({"upload_limits": 0}));
    assert_eq!(Ledger::read(&path).unwrap(), minimal);
    let no_session = Attempt {
        at: Moment(0),
        session: None,
        size: None,
        outcome: Outcome::Open,
    };
    assert_eq!(
        serde_json::to_value(no_session).unwrap(),
        serde_json::json!({"at": "1970-01-01T00:00:00Z", "outcome": "open"})
    );
    let untold = Failing {
        since: Moment(0),
        told: None,
    };
    assert_eq!(
        serde_json::to_value(untold).unwrap(),
        serde_json::json!({"since": "1970-01-01T00:00:00Z"})
    );
}

#[test]
fn a_write_leaves_one_file_and_no_temporary_one() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    Ledger::default().write(&path).unwrap();
    populated().write(&path).unwrap();
    let entries: Vec<_> = fs::read_dir(folder.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(entries, ["ledger.json"]);
    assert_eq!(Ledger::read(&path).unwrap(), populated());
}

#[test]
fn a_write_that_cannot_finish_leaves_the_last_ledger() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    Ledger::default().write(&path).unwrap();
    let before = fs::read(&path).unwrap();
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let result = populated().write(&path);
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        result.is_err(),
        "write unexpectedly succeeded in a read-only folder"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_failed_rename_leaves_no_temporary_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    fs::create_dir(&path).unwrap();
    assert!(populated().write(&path).is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_ledger_of_another_version_is_refused_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    let mut json = serde_json::to_value(Ledger::default()).unwrap();
    json["version"] = serde_json::json!(2);
    let bytes = serde_json::to_vec(&json).unwrap();
    fs::write(&path, &bytes).unwrap();
    assert!(Ledger::read(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn a_ledger_that_does_not_parse_is_refused_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    for bytes in [
        "not JSON",
        "{}",
        "{\"version\":1,\"songs\":{},\"job\":{\"renewed\":\"invalid\"}}",
    ] {
        fs::write(&path, bytes).unwrap();
        assert!(Ledger::read(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    }
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(Ledger::read(&path).is_err());
}

#[test]
fn the_state_folder_is_made_and_kept_at_mode_0700() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("nested/state");
    state_folder(&path).unwrap();
    assert!(path.is_dir());
    assert_eq!(mode(&path), 0o700);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    state_folder(&path).unwrap();
    assert_eq!(mode(&path), 0o700);
}

#[test]
fn a_second_lock_is_refused_while_the_first_is_held_and_given_after() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("lock");
    let first = Lock::take(&path).unwrap();
    assert!(Lock::take(&path).is_err());
    drop(first);
    assert!(Lock::take(&path).is_ok());
    assert_eq!(mode(&path), 0o600);
}
