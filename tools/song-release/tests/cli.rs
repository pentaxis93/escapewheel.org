use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn contents(home: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, path: &Path, found: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() {
                found.insert(relative, None);
                visit(root, &path, found);
            } else {
                found.insert(relative, Some(fs::read(path).unwrap()));
            }
        }
    }
    let mut found = BTreeMap::new();
    visit(home, home, &mut found);
    found
}

#[test]
fn missing_and_unknown_commands_print_usage_without_reading_settings() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".config/song-release");
    for malformed in [false, true] {
        if malformed {
            fs::create_dir_all(&config).unwrap();
            fs::write(config.join("config.toml"), "not valid TOML = [").unwrap();
        }
        let before = contents(home.path());
        for argument in [None, Some("not-a-command")] {
            let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
                .args(argument)
                .env("HOME", home.path())
                .current_dir(home.path())
                .output()
                .unwrap();
            assert_eq!(contents(home.path()), before);
            assert_eq!(output.status.code(), Some(2));
            let printed = String::from_utf8_lossy(&output.stderr);
            assert!(printed.contains("usage: song-release"));
            assert!(!printed.contains("config.toml"));
        }
    }
}

#[test]
fn run_without_settings_names_the_file_with_status_2() {
    let home = tempfile::tempdir().unwrap();
    let before = contents(home.path());
    let settings = home.path().join(".config/song-release/config.toml");
    let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .arg("run")
        .env("HOME", home.path())
        .current_dir(home.path())
        .output()
        .unwrap();

    assert_eq!(contents(home.path()), before, "failed run changed HOME");
    assert_eq!(output.status.code(), Some(2));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(
        diagnostic.contains(settings.to_str().unwrap()),
        "missing settings file was not named: {diagnostic}"
    );
    assert!(output.stdout.is_empty());
}

#[test]
fn an_idle_cli_run_does_not_read_the_grant_or_call_the_take_tool() {
    #[allow(dead_code)]
    #[path = "common/standin.rs"]
    mod wire;
    let server = wire::Standin::start();
    server.answer(
        "GET",
        "/feed",
        wire::Answer::json(200, "<feed xmlns=\"http://www.w3.org/2005/Atom\"/>"),
    );
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".config/song-release");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"),format!("fill='black'\nliaison='made-up-liaison'\nmayor='made-up-mayor'\ncity='/made-up/city'\nfrom='song-release'\n[endpoints]\nfeed='{}/feed'\n",server.address())).unwrap();
    // A recent renewal makes this an idle run; a first run renews even
    // without songs, as the grant's six-day rule requires.
    let places = song_release::settings::Places::read(home.path()).unwrap();
    song_release::ledger::state_folder(&places.state).unwrap();
    let mut ledger = song_release::ledger::Ledger::default();
    ledger.job.renewed = Some(song_release::time::Moment::now());
    ledger.write(&places.ledger()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .arg("run")
        .env("HOME", home.path())
        .env_remove("SONG_RELEASE_TAKE")
        .current_dir(home.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(server.requests().len(), 1);
    assert!(
        output.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(!config.join("grant.json").exists());
    server.finish();
}
