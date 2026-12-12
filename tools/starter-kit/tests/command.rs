mod common;
use common::{Fixture, clip, fixture};
use site::source::sha256;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const GUIDE: &str = "Invented specimen.\n";

fn command(f: &Fixture) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_starter-kit"));
    cmd.current_dir(&f.root);
    cmd
}

fn build(f: &Fixture, guide: &Path, out: &Path) -> Output {
    command(f)
        .arg("--audio")
        .arg(&f.audio)
        .arg("--guide")
        .arg(guide)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

fn refused(output: Output, reason: &str) {
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{message}");
    assert!(output.stdout.is_empty());
    assert!(message.contains(reason), "{message}");
    assert!(!message.contains("private") && !message.contains(GUIDE.trim()));
}

fn digests(bytes: &[u8]) -> String {
    format!(
        "guide {}\narchive {}\n",
        sha256(GUIDE.as_bytes()),
        sha256(bytes)
    )
}

#[test]
fn the_only_output_is_two_digests_after_success() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    let out = f.audio.join("private.zip");
    fs::write(&guide, GUIDE).unwrap();
    let result = build(&f, &guide, &out);
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert!(result.stderr.is_empty());
    let bytes = fs::read(&out).unwrap();
    assert_eq!(result.stdout, digests(&bytes).as_bytes());
    fs::remove_file(&guide).unwrap();
    refused(build(&f, &guide, &out), "exists");
    assert!(fs::read(&out).unwrap() == bytes);
}

#[test]
fn usage_errors_are_distinct_from_release_failures() {
    let f = fixture();
    for args in [
        vec![],
        vec!["--audio", "a", "--guide", "g", "--out"],
        vec!["--unexpected", "a", "--guide", "g", "--out", "o"],
        vec!["--audio", "a", "--guide", "g", "--out", "o", "--extra"],
        vec!["--audio", "a", "--guide", "g", "--guide", "o"],
    ] {
        let result = command(&f).args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8(result.stderr).unwrap().contains("usage"));
    }
}

#[test]
fn unreadable_inputs_and_incomplete_albums_leave_no_release() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    let out = f.audio.join("private.zip");
    refused(build(&f, &guide, &out), "guide");
    refused(build(&f, &f.audio, &out), "guide");
    fs::write(&guide, vec![b'a'; 65537]).unwrap();
    refused(build(&f, &guide, &out), "guide");
    fs::write(&guide, GUIDE).unwrap();
    fs::remove_file(f.audio.join(format!("{}.mp3", sha256(&clip(3))))).unwrap();
    refused(build(&f, &guide, &out), "03 2-calx");
    fs::remove_dir_all(f.root.join("entries/6-interval")).unwrap();
    refused(build(&f, &guide, &out), "07 6-interval");
    assert!(!out.exists());
    assert_eq!(fs::read_dir(&f.audio).unwrap().count(), 8);
}

#[test]
fn keep_all_three_paths_outside_the_checkout() {
    let mut f = fixture();
    let private = f.root.parent().unwrap().join("private");
    let out = private.with_extension("zip");
    fs::write(&private, GUIDE).unwrap();
    refused(build(&f, &private, &f.root.join("private.zip")), "outside");
    let inside = f.root.join("private.txt");
    fs::write(&inside, GUIDE).unwrap();
    refused(build(&f, &inside, &out), "outside");
    let audio = f.root.join("private");
    fs::rename(&f.audio, &audio).unwrap();
    f.audio = audio;
    refused(build(&f, &private, &out), "outside");
    assert!(!out.exists());
}

#[cfg(unix)]
#[test]
fn linked_inputs_and_a_link_into_the_checkout_are_refused() {
    use std::os::unix::fs::symlink;
    let mut f = fixture();
    let guide = f.audio.join("private.txt");
    let linked = f.audio.join("private-link");
    let out = f.audio.join("private.zip");
    fs::write(&guide, GUIDE).unwrap();
    symlink(&guide, &linked).unwrap();
    refused(build(&f, &linked, &out), "guide");
    let source = f.audio.join("to-source");
    symlink(&f.root, &source).unwrap();
    refused(build(&f, &guide, &source.join("private.zip")), "outside");
    symlink("absent", &out).unwrap();
    refused(build(&f, &guide, &out), "exists");
    let audio = f.root.parent().unwrap().join("private-audio");
    symlink(&f.audio, &audio).unwrap();
    f.audio = audio;
    refused(build(&f, &guide, &guide.with_extension("new")), "audio");
}

#[test]
fn the_output_must_name_a_file_outside_the_checkout() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    fs::write(&guide, GUIDE).unwrap();
    refused(build(&f, &guide, Path::new("private.zip")), "outside");
}

#[cfg(unix)]
#[test]
fn do_not_turn_a_directory_name_into_a_file() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    fs::write(&guide, GUIDE).unwrap();
    for path in ["private/", "private/."] {
        refused(build(&f, &guide, &f.audio.join(path)), "filename");
        assert!(!f.audio.join("private").exists());
    }
}

#[cfg(unix)]
#[test]
fn the_external_files_cannot_be_hard_links_to_checked_in_files() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    let other = f.root.join("private.txt");
    let out = f.audio.join("private.zip");
    fs::write(&guide, GUIDE).unwrap();
    fs::hard_link(&guide, &other).unwrap();
    refused(build(&f, &guide, &out), "guide");
    fs::remove_file(&other).unwrap();
    fs::hard_link(f.audio.join(format!("{}.mp3", sha256(&clip(3)))), other).unwrap();
    refused(build(&f, &guide, &out), "03 2-calx");
    assert!(!out.exists());
}
