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
fn no_argument_is_usage_with_status_2_and_nothing_is_read_or_made() {
    let home = tempfile::tempdir().unwrap();
    // Missing and malformed settings must both be irrelevant to a bare invocation.
    for malformed in [false, true] {
        if malformed {
            let config = home.path().join(".config/song-release");
            fs::create_dir_all(&config).unwrap();
            fs::write(config.join("config.toml"), "not valid TOML = [").unwrap();
        }
        let before = contents(home.path());
        let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
            .env("HOME", home.path())
            .current_dir(home.path())
            .output()
            .unwrap();

        assert_eq!(
            contents(home.path()),
            before,
            "bare invocation changed HOME"
        );
        assert_eq!(
            output.status.code(),
            Some(2),
            "bare invocation must be usage"
        );
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(printed.contains("usage:"), "missing usage: {printed}");
        assert!(
            printed.contains("song-release"),
            "missing tool name: {printed}"
        );
        assert!(!printed.contains("config.toml"), "read settings: {printed}");
    }
}

#[test]
fn an_unknown_argument_is_usage_with_status_2() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_song-release"))
        .arg("not-a-command")
        .env("HOME", home.path())
        .current_dir(home.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(printed.contains("usage:"));
    assert!(printed.contains("song-release"));
    assert!(contents(home.path()).is_empty());
}
