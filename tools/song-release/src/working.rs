use crate::Wait;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct Kept {
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug)]
pub struct Working {
    pub mp3: String,
    pub master: Kept,
    pub cover: Option<Kept>,
    pub package: Option<String>,
}

#[derive(Deserialize)]
struct Document {
    song: Option<RecordedSong>,
}

#[derive(Deserialize)]
struct RecordedSong {
    sha256: String,
    master: Kept,
    cover: Option<Kept>,
}

/// Read only working.toml and release/youtube.json, retaining no folder name.
pub fn workings(taken: &Path) -> Vec<Working> {
    let Ok(folders) = fs::read_dir(taken.join("workings")) else {
        return Vec::new();
    };
    folders
        .flatten()
        .filter_map(|folder| {
            let text = fs::read_to_string(folder.path().join("working.toml")).ok()?;
            let document: Document = toml::from_str(&text).ok()?;
            let song = document.song?;
            Some(Working {
                mp3: song.sha256,
                master: song.master,
                cover: song.cover,
                package: fs::read_to_string(folder.path().join("release/youtube.json")).ok(),
            })
        })
        .collect()
}

pub fn matching<'a>(workings: &'a [Working], mp3: &str) -> Result<&'a Working, Wait> {
    let mut matches = workings.iter().filter(|working| working.mp3 == mp3);
    let working = matches.next().ok_or_else(|| Wait {
        check: "working",
        why: "No working matches the live song.".into(),
    })?;
    if matches.next().is_some() {
        return Err(Wait {
            check: "working",
            why: "More than one working matches the live song.".into(),
        });
    }
    if working.package.is_none() {
        return Err(Wait {
            check: "package",
            why: "The working has no readable package.".into(),
        });
    }
    Ok(working)
}

/// The cover and master in the keepers' store, verified against the record.
pub fn kept(store: &Path, working: &Working) -> Result<(PathBuf, PathBuf), Wait> {
    let cover = working.cover.as_ref().ok_or_else(|| Wait {
        check: "kept",
        why: "The working has no cover.".into(),
    })?;
    let file = |kept: &Kept, extension: &str, name: &str| -> Result<PathBuf, Wait> {
        let missing = || Wait {
            check: "kept",
            why: format!("The {name} is missing or differs from its record."),
        };
        if kept.sha256.len() != 64 || !kept.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(missing());
        }
        let path = store.join(format!("{}.{extension}", kept.sha256));
        let metadata = fs::metadata(&path).map_err(|_| missing())?;
        if !metadata.is_file() || metadata.len() != kept.bytes {
            return Err(missing());
        }
        let file = File::open(&path).map_err(|_| missing())?;
        let mut reader = BufReader::new(file);
        let mut hash = Sha256::new();
        loop {
            let bytes = reader.fill_buf().map_err(|_| missing())?;
            if bytes.is_empty() {
                break;
            }
            hash.update(bytes);
            let consumed = bytes.len();
            reader.consume(consumed);
        }
        let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if !digest.eq_ignore_ascii_case(&kept.sha256) {
            return Err(missing());
        }
        Ok(path)
    };
    Ok((
        file(cover, "jpeg", "cover")?,
        file(&working.master, "wav", "master")?,
    ))
}
