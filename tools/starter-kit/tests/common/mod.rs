use std::{fs, path::PathBuf};

use site::{song, source::sha256};

pub struct Fixture {
    _dir: tempfile::TempDir,
    pub root: PathBuf,
    pub audio: PathBuf,
}

impl Fixture {
    pub fn recording(&self, n: usize, face: &str, title: &str, bytes: &[u8]) {
        let slug = format!("{n}-{}", face.to_ascii_lowercase());
        let entry = self.root.join("entries").join(slug);
        fs::create_dir_all(&entry).unwrap();
        let hash = sha256(bytes);
        fs::write(self.audio.join(format!("{hash}.mp3")), bytes).unwrap();
        fs::write(
            entry.join("entry.toml"),
            format!(
                r#"number = {n}
name = "{face}"
face = "{face}"
line = "A quiet moment."
published = 2026-12-12

[song]
title = "{title}"
sha256 = "{hash}"
bytes = {}
"#,
                bytes.len()
            ),
        )
        .unwrap();
    }
}

pub fn clip(n: usize) -> Vec<u8> {
    // Omit the silence fixture's leading Info frame before repeating the audio.
    let frames = &include_bytes!("../../../test/song/silence.mp3")[182..];
    song::examine(frames).unwrap();
    let bytes = frames.repeat(n);
    song::examine(&bytes).unwrap();
    bytes
}

pub const TRACKS: [(&str, &str); 7] = [
    ("Isobar", "After the Squall"),
    ("Marrow", "Sun on the Hide"),
    ("Calx", "White in the Kiln"),
    ("Diastole", "First Taste of Morning"),
    ("Lamina", "Where the Current Turns"),
    ("Efflux", "The Easy Drop"),
    ("Interval", "Clear Across the Room"),
];

pub fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    let audio = dir.path().join("audio");
    fs::create_dir(&audio).unwrap();
    let f = Fixture {
        _dir: dir,
        root,
        audio,
    };
    for (n, (name, title)) in TRACKS
        .into_iter()
        .chain([("Other", "Another song")])
        .enumerate()
    {
        let station = if name == "Other" { 2 } else { n };
        f.recording(station, name, title, &clip(n + 1));
    }
    f
}
