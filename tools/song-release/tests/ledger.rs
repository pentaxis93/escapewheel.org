use song_release::ledger::{Ledger, write_whole};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn a_complete_ledger_replaces_the_file_privately_and_an_unknown_version_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ledger.json");
    let ledger = Ledger::read(&path).unwrap();
    ledger.write(&path).unwrap();
    assert_eq!(Ledger::read(&path).unwrap(), ledger);
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let later = br#"{"version":42,"songs":{},"job":{}}"#;
    write_whole(&path, later).unwrap();
    assert!(Ledger::read(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), later);
}
