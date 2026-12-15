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

fn build_pair(f: &Fixture, guide: &Path, pdf: &Path, out: &Path) -> Output {
    command(f)
        .arg("--audio")
        .arg(&f.audio)
        .arg("--guide")
        .arg(guide)
        .arg("--guide-pdf")
        .arg(pdf)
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

fn one_letter_page() -> Vec<u8> {
    use std::io::Write;

    let mut pdf = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>",
    ]
    .into_iter()
    .enumerate()
    {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj\n{object}\nendobj", index + 1).unwrap();
    }
    let cross_reference = pdf.len();
    write!(pdf, "xref\n0 4\n0000000000 65535 f \n").unwrap();
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{cross_reference}\n%%EOF"
    )
    .unwrap();
    pdf
}

#[test]
fn both_guide_formats_are_kept_before_the_album_without_rewriting() {
    use std::io::Read;

    let f = fixture();
    let guide = f.audio.join("private.txt");
    let guide_pdf = f.audio.join("private.pdf");
    let out = f.audio.join("The First Turn.zip");
    let pdf = one_letter_page();
    fs::write(&guide, GUIDE).unwrap();
    fs::write(&guide_pdf, &pdf).unwrap();
    let result = build_pair(&f, &guide, &guide_pdf, &out);
    assert!(result.status.success(), "{:?}", result.stderr);
    assert!(result.stderr.is_empty());
    let bytes = fs::read(&out).unwrap();
    assert_eq!(
        result.stdout,
        format!(
            "guide {}\nguide-pdf {}\narchive {}\n",
            sha256(GUIDE.as_bytes()),
            sha256(&pdf),
            sha256(&bytes)
        )
        .as_bytes()
    );

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    assert_eq!(archive.len(), 10);
    for (index, (name, expected)) in [
        ("Guide.pdf", pdf.as_slice()),
        ("Guide.txt", GUIDE.as_bytes()),
    ]
    .into_iter()
    .enumerate()
    {
        let mut member = archive.by_index(index).unwrap();
        assert_eq!(member.name().unwrap(), name);
        let mut guide_bytes = Vec::new();
        member.read_to_end(&mut guide_bytes).unwrap();
        assert_eq!(guide_bytes, expected);
    }
    let mut playlist = String::new();
    archive
        .by_index(2)
        .unwrap()
        .read_to_string(&mut playlist)
        .unwrap();
    assert_eq!(archive.by_index(2).unwrap().name().unwrap(), "Album.m3u8");
    let expected_names = common::TRACKS.map(|(_, title)| title);
    for (index, title) in expected_names.into_iter().enumerate() {
        let name = format!("{:02} {title}.mp3", index + 1);
        assert_eq!(archive.by_index(index + 3).unwrap().name().unwrap(), name);
        assert_eq!(playlist.lines().nth(index).unwrap(), name);
    }

    let second = f.audio.join("repeat.zip");
    assert!(build_pair(&f, &guide, &guide_pdf, &second).status.success());
    assert!(fs::read(second).unwrap() == bytes);
}

#[test]
fn a_mislabeled_truncated_or_oversized_pdf_leaves_no_release() {
    let f = fixture();
    let guide = f.audio.join("private.txt");
    let guide_pdf = f.audio.join("private.pdf");
    let out = f.audio.join("The First Turn.zip");
    let pdf = one_letter_page();
    fs::write(&guide, GUIDE).unwrap();
    for bytes in [GUIDE.as_bytes(), &pdf[..pdf.len() - 6]] {
        fs::write(&guide_pdf, bytes).unwrap();
        refused(build_pair(&f, &guide, &guide_pdf, &out), "PDF guide");
        assert!(!out.exists());
    }
    fs::File::create(&guide_pdf)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    refused(build_pair(&f, &guide, &guide_pdf, &out), "guide");
    assert!(!out.exists());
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
    refused(build(&f, &guide, Path::new("")), "filename");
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

#[test]
fn the_same_album_survives_a_rebuild_and_a_failed_replacement() {
    use std::{
        io::Read,
        time::{Duration, UNIX_EPOCH},
    };
    let f = fixture();
    let guide = f.audio.join("private.txt");
    let first = f.audio.join("first.zip");
    let second = f.audio.join("second.zip");
    fs::write(&guide, GUIDE).unwrap();
    let result = build(&f, &guide, &first);
    assert!(result.status.success() && result.stderr.is_empty());
    let bytes = fs::read(&first).unwrap();
    assert_eq!(result.stdout, digests(&bytes).as_bytes());

    // Recreate the seven files in reverse order, with unrelated files beside them.
    let mut files = Vec::new();
    for n in 1..=7 {
        let data = clip(n);
        let path = f.audio.join(format!("{}.mp3", sha256(&data)));
        fs::remove_file(&path).unwrap();
        files.push((path, data));
    }
    for (path, data) in files.into_iter().rev() {
        fs::write(path, data).unwrap();
    }
    fs::write(f.audio.join("unrelated.mp3"), b"unrelated file").unwrap();
    let then = UNIX_EPOCH + Duration::from_secs(900_000_000);
    for entry in fs::read_dir(&f.audio).unwrap() {
        fs::File::open(entry.unwrap().path())
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    for entry in fs::read_dir(f.root.join("entries")).unwrap() {
        fs::File::open(entry.unwrap().path().join("entry.toml"))
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    let repeat = build(&f, &guide, &second);
    assert!(repeat.status.success() && repeat.stderr.is_empty());
    assert_eq!(repeat.stdout, result.stdout);
    assert!(fs::read(&second).unwrap() == bytes);

    let mut zip = zip::ZipArchive::new(fs::File::open(&second).unwrap()).unwrap();
    assert_eq!(zip.len(), 9);
    let mut playlist = String::new();
    let mut names = String::new();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).unwrap();
        let name = file.name().unwrap().into_owned();
        assert!(!name.contains(['/', '\\']));
        let mut data = Vec::new();
        file.read_to_end(&mut data).unwrap();
        match i {
            0 => {
                assert_eq!(name, "Guide.txt");
                assert_eq!(data, GUIDE.as_bytes());
            }
            1 => {
                assert_eq!(name, "Album.m3u8");
                playlist = String::from_utf8(data).unwrap();
            }
            _ => {
                assert_eq!(
                    name,
                    format!("{:02} {}.mp3", i - 1, common::TRACKS[i - 2].1)
                );
                names.push_str(&name);
                names.push('\n');
                assert!(data == clip(i - 1));
            }
        }
    }
    assert_eq!(playlist, names);

    let at = f.root.join("entries/2-calx/entry.toml");
    let facts = fs::read_to_string(&at).unwrap();
    fs::write(at, facts.replace(&sha256(&clip(3)), &sha256(&clip(10)))).unwrap();
    let replacement = f.audio.join("replacement.zip");
    refused(build(&f, &guide, &replacement), "03 2-calx");
    assert!(!replacement.exists());
    assert!(fs::read(first).unwrap() == bytes);
}
