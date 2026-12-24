//! The second casting has one chosen face per station. The archive follows
//! this order even when more faces appear at one of these stations.

use site::{
    song,
    source::{self, Song},
};
use std::{
    collections::BTreeSet,
    fs,
    io::{ErrorKind, Read},
    path::Path,
};

/// Each track by its face, its casting's name, its station, and its title, in
/// the album's order.
const TRACKS: [(&str, &str, &str, &str); 7] = [
    ("isobar", "Isobar", "banishing", "After the Squall"),
    ("marrow", "Marrow", "strength", "Sun on the Hide"),
    ("calx", "Calx", "calcination", "White in the Kiln"),
    ("diastole", "Diastole", "prana", "First Taste of Morning"),
    ("lamina", "Lamina", "dissolution", "Where the Current Turns"),
    ("efflux", "Efflux", "apana", "The Easy Drop"),
    (
        "interval",
        "Interval",
        "separation",
        "Clear Across the Room",
    ),
];

/// A track keeps the very bytes checked against its entry.
pub struct Track {
    pub title: &'static str,
    pub bytes: Vec<u8>,
}

fn selection(root: &Path) -> Result<Vec<Song>, String> {
    let (entries, mut problems) = source::entries(root);
    let (parts, unread) = source::parts(root);
    problems.extend(unread);
    let mut hashes = BTreeSet::new();
    let mut songs = Vec::new();
    for (i, (face, name, station, title)) in TRACKS.iter().copied().enumerate() {
        let at = format!("{:02} {face}", i + 1);
        let Some(entry) = entries.iter().find(|e| e.slug == face) else {
            return Err(format!("{at}: missing or unreadable entry"));
        };
        let facts = &entry.facts;
        let stands = parts
            .iter()
            .flat_map(source::Part::stations)
            .find(|s| s.faces.iter().any(|f| entry.face() == Some(f)));
        if stands.is_none_or(|s| s.slug() != station) {
            return Err(format!("{at}: wrong station"));
        }
        if facts.name != name {
            return Err(format!("{at}: wrong casting"));
        }
        let Some(song) = &facts.song else {
            return Err(format!("{at}: missing song"));
        };
        if song.title != title {
            return Err(format!("{at}: wrong song title"));
        }
        if song.sha256.len() != 64
            || !song
                .sha256
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(format!("{at}: invalid SHA-256"));
        }
        if !hashes.insert(&song.sha256) {
            return Err(format!("{at}: duplicate recording"));
        }
        songs.push(song.clone());
    }
    // Source diagnostics can contain paths and excerpts from malformed files.
    if !problems.is_empty() {
        return Err("entry errors, run site check in the source checkout".into());
    }
    Ok(songs)
}

fn recording(audio: &Path, expected: &Song) -> Result<Vec<u8>, String> {
    let path = audio.join(format!("{}.mp3", expected.sha256));
    let metadata = path.symlink_metadata().map_err(|e| match e.kind() {
        ErrorKind::NotFound => "missing recording",
        _ => "cannot inspect recording",
    })?;
    if !crate::regular_input(&metadata) {
        return Err("expected a regular MP3 file without links".into());
    }
    song::within_ceiling(metadata.len())?;
    if metadata.len() != expected.bytes {
        return Err("recording length differs from the entry".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    fs::File::open(path)
        .and_then(|f| f.take(song::CEILING + 1).read_to_end(&mut bytes))
        .map_err(|_| "cannot read recording")?;
    if bytes.len() as u64 != expected.bytes {
        return Err("recording length changed while reading".into());
    }
    if source::sha256(&bytes) != expected.sha256 {
        return Err("recording SHA-256 differs from the entry".into());
    }
    song::examine(&bytes).map_err(|why| format!("invalid bare MP3: {why}"))?;
    Ok(bytes)
}

/// Load the seven tracks from the published source and a directory of
/// hash-named MP3 files. Publication itself is checked at release.
///
/// # Errors
///
/// Refuses a broken selection or a file that differs from its entry.
pub fn load(root: &Path, audio: &Path) -> Result<Vec<Track>, String> {
    let songs = selection(root)?;
    TRACKS
        .into_iter()
        .zip(&songs)
        .enumerate()
        .map(|(i, ((face, _, _, title), song))| {
            let bytes =
                recording(audio, song).map_err(|why| format!("{:02} {face}: {why}", i + 1))?;
            Ok(Track { title, bytes })
        })
        .collect()
}

#[test]
fn the_published_entries_supply_the_seven_songs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(selection(&root).unwrap().len(), 7);
}
