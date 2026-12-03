//! `site song <file>`, run as the program itself.
#![allow(clippy::unwrap_used)]

use std::fs::File;
use std::process::Command;

use site::song::CEILING;

/// A file one byte over the ceiling is refused by its size, as "larger than
/// 20 MiB", in a directory that holds no site: nothing else is read.
#[test]
fn a_file_over_the_ceiling_is_refused_by_its_size() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("over.mp3");
    // A sparse file: it costs no disk, and its bytes are never read.
    File::create(&file).unwrap().set_len(CEILING + 1).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_site"))
        .args(["song", file.to_str().unwrap()])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let said =
        String::from_utf8(output.stderr).unwrap() + &String::from_utf8(output.stdout).unwrap();
    assert!(said.contains("larger than 20 MiB"), "{said}");
    assert!(said.contains("site song:"), "{said}");
}
