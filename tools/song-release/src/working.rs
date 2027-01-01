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
    pub master: Option<Kept>,
    pub cover: Option<Kept>,
    pub package: Option<String>,
    pub film: Option<toml::Value>,
    film_package: bool,
    youtube_present: bool,
    film_regular: bool,
}

/// Read working metadata and its release package, retaining no folder name.
pub fn workings(taken: &Path) -> Result<Vec<Working>, &'static str> {
    let unreadable = "The workings could not be read.";
    let folders = fs::read_dir(taken.join("workings")).map_err(|_| unreadable)?;
    let mut workings = Vec::new();
    for folder in folders {
        let folder = folder.map_err(|_| unreadable)?;
        let text =
            fs::read_to_string(folder.path().join("working.toml")).map_err(|_| unreadable)?;
        let document: toml::Value = toml::from_str(&text).map_err(|_| unreadable)?;
        let Some(song) = document.get("song") else {
            continue;
        };
        let mp3 = song
            .get("sha256")
            .and_then(toml::Value::as_str)
            .ok_or(unreadable)?;
        let release = folder.path().join("release");
        let film_path = release.join("film.json");
        let youtube_path = release.join("youtube.json");
        let film_meta = fs::symlink_metadata(&film_path);
        let youtube_meta = fs::symlink_metadata(&youtube_path);
        // An inaccessible package is treated as present and invalid for this
        // working, without hiding any of the other identities in the take.
        let present = |metadata: &std::io::Result<fs::Metadata>| !matches!(metadata, Err(e) if e.kind() == std::io::ErrorKind::NotFound);
        let film_package = present(&film_meta);
        let youtube_present = present(&youtube_meta);
        let film_regular = film_meta.as_ref().is_ok_and(|m| m.is_file());
        let film_contents = if film_regular {
            fs::read_to_string(&film_path).ok()
        } else {
            None
        };
        let film_readable = film_contents.is_some();
        workings.push(Working {
            mp3: mp3.into(),
            master: song.get("master").cloned().and_then(|v| v.try_into().ok()),
            cover: song.get("cover").cloned().and_then(|v| v.try_into().ok()),
            package: if document.get("film").is_some() {
                film_contents
            } else if youtube_meta.as_ref().is_ok_and(|m| m.is_file()) {
                fs::read_to_string(youtube_path).ok()
            } else {
                None
            },
            film: document.get("film").cloned(),
            film_package,
            youtube_present,
            film_regular: film_readable,
        });
    }
    Ok(workings)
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
    if let Some(film) = &working.film {
        if !working.film_package || !working.film_regular || working.youtube_present {
            return Err(Wait {
                check: "film",
                why: "The film package is missing, unreadable, or conflicts with another package."
                    .into(),
            });
        }
        if song_map::film::FilmRecord::checked(film.clone()).is_err() {
            return Err(Wait {
                check: "film",
                why: "The film is unfinished or invalid.".into(),
            });
        }
        return Ok(working);
    }
    if working.film_package || working.package.is_none() {
        return Err(Wait {
            check: "package",
            why: "The working has no readable unconflicted package.".into(),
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
    Ok((
        kept_file(store, cover, "jpeg", "cover")?,
        kept_file(
            store,
            working.master.as_ref().ok_or_else(|| Wait {
                check: "kept",
                why: "The working has no readable master.".into(),
            })?,
            "wav",
            "master",
        )?,
    ))
}

fn kept_file(store: &Path, kept: &Kept, extension: &str, name: &str) -> Result<PathBuf, Wait> {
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
}

pub fn master(store: &Path, working: &Working, digest: &str) -> Result<PathBuf, Wait> {
    let master = working
        .master
        .as_ref()
        .filter(|m| m.sha256 == digest)
        .ok_or_else(|| Wait {
            check: "kept",
            why: "The master differs from the film record.".into(),
        })?;
    kept_file(store, master, "wav", "master")
}
