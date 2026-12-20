//! face-unpack: a Watch Face Push package unpacked into face-code's kept-face
//! tree and manifest, deterministically, with a check that a tree is the one
//! its manifest records and, given the package, faithful to it.

pub mod arsc;
pub mod axml;
pub mod bytes;
pub mod cert;
pub mod config;
pub mod facts;
pub mod strpool;
pub mod tree;
pub mod watch;
pub mod zip;

use std::fs;
use std::path::Path;

use bytes::{Result, err};
use tree::Files;

fn io<T>(r: std::io::Result<T>, what: &Path) -> Result<T> {
    r.or_else(|e| err(format!("{}: {e}", what.display())))
}

/// What a face's folder holds beside `manifest.toml` and `face/`: its
/// evidence, which no check here reads. Anything else is extra, a package
/// above all, which the repository does not keep (ADR 0043).
const BESIDE: [&str; 3] = ["manifest.toml", "face", "evidence"];

/// The files a face's folder holds, by path inside it: `manifest.toml` and
/// everything under `face/`.
pub fn read_folder(dir: &Path) -> Result<Files> {
    let mut files = Files::new();
    let p = dir.join("manifest.toml");
    if p.exists() {
        files.insert("manifest.toml".to_string(), io(fs::read(&p), &p)?);
    }
    let face = dir.join("face");
    if face.exists() {
        walk(dir, &face, &mut files)?;
    }
    Ok(files)
}

fn walk(base: &Path, dir: &Path, files: &mut Files) -> Result<()> {
    let mut entries: Vec<_> = io(fs::read_dir(dir), dir)?
        .collect::<std::io::Result<_>>()
        .or_else(|e| err(e.to_string()))?;
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            walk(base, &p, files)?;
        } else {
            let rel = p
                .strip_prefix(base)
                .or_else(|_| err("path outside the face"))?;
            let rel = rel.to_string_lossy().replace('\\', "/");
            files.insert(rel, io(fs::read(&p), &p)?);
        }
    }
    Ok(())
}

/// Writes a face's files into its folder, replacing `face/` whole.
pub fn write_folder(dir: &Path, files: &Files) -> Result<()> {
    let face = dir.join("face");
    if face.exists() {
        io(fs::remove_dir_all(&face), &face)?;
    }
    for (rel, bytes) in files {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            io(fs::create_dir_all(parent), parent)?;
        }
        io(fs::write(&p, bytes), &p)?;
    }
    Ok(())
}

/// Unpacks `package` into `dir`, with the watch read from the sitting's log.
/// An existing manifest's [person] table is kept.
pub fn unpack_into(package: &Path, log: &Path, dir: &Path) -> Result<Files> {
    let bytes = io(fs::read(package), package)?;
    let log_text = io(fs::read_to_string(log), log)?;
    let watch = watch::Watch::from_log(&log_text);
    let manifest = dir.join("manifest.toml");
    let person = if manifest.exists() {
        tree::read_manifest(&io(fs::read_to_string(&manifest), &manifest)?)?.1
    } else {
        tree::default_person()
    };
    let facts = facts(&bytes)?;
    let files = tree::unpack(&bytes, &facts, &watch, &person)?;
    if let Some(kept) = kept_as(&files, dir)? {
        return err(format!(
            "the face in {} is the one kept as faces/{kept}: its code is the same, whatever \
             its images are named, so the face on the watch is still that one. Nothing is \
             kept; put the day's face on the watch and sit again",
            package.display()
        ));
    }
    write_folder(dir, &files)?;
    Ok(files)
}

/// The facts of a package the Installation page states, or the refusal of a
/// package that would make the page untrue: no face is kept from one.
fn facts(package: &[u8]) -> Result<facts::Facts> {
    facts::read(package).or_else(|problems| {
        err(format!(
            "the package is not what the Installation page says of every face's package: {}",
            problems.join("; ")
        ))
    })
}

/// A face's identity, which is its code: its WFF XML with each resource's
/// name replaced by the hash of the file it names. Pujie gives a face's
/// images new names each time it builds the face's package, so a re-send of
/// a face has the identity of the face it re-sends.
pub fn identity(files: &Files) -> Result<Option<String>> {
    let Some(map) = files.get("face/resources.json") else {
        return Ok(None);
    };
    let map: serde_json::Value = serde_json::from_slice(map).or_else(|e| err(e.to_string()))?;
    let xml_path = format!("face/{}", map["xml"].as_str().unwrap_or("watchface.xml"));
    let Some(xml) = files.get(&xml_path) else {
        return Ok(None);
    };
    let mut xml = String::from_utf8_lossy(xml).into_owned();
    for asset in map["assets"].as_array().into_iter().flatten() {
        let (Some(key), Some(path)) = (asset["key"].as_str(), asset["path"].as_str()) else {
            continue;
        };
        if let Some(bytes) = files.get(&format!("face/{path}")) {
            let hash = tree::sha256_hex(bytes);
            xml = xml.replace(&format!("\"{key}\""), &format!("\"sha256:{hash}\""));
        }
    }
    Ok(Some(tree::sha256_hex(xml.as_bytes())))
}

/// The name of another kept face beside `dir` whose identity is that of
/// `files`, if there is one.
fn kept_as(files: &Files, dir: &Path) -> Result<Option<String>> {
    let Some(mine) = identity(files)? else {
        return Ok(None);
    };
    let Some(faces) = dir.parent().filter(|p| p.is_dir()) else {
        return Ok(None);
    };
    let me = dir.file_name();
    let mut others: Vec<_> = io(fs::read_dir(faces), faces)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("face/resources.json").is_file() && p.file_name() != me)
        .collect();
    others.sort();
    for other in others {
        if identity(&read_folder(&other)?)?.as_deref() == Some(mine.as_str()) {
            let name = other.file_name().unwrap_or_default().to_string_lossy();
            return Ok(Some(name.into_owned()));
        }
    }
    Ok(None)
}

/// Lists every file of the folder's tree that differs from the hash its
/// manifest records, is missing or is extra, and anything in the folder
/// beside the manifest, the tree and the evidence. Empty means the tree is
/// the one the manifest records.
pub fn check(dir: &Path) -> Result<Vec<String>> {
    let on_disk = read_folder(dir)?;
    let Some(manifest) = on_disk.get("manifest.toml") else {
        return err(format!("{} holds no manifest.toml", dir.display()));
    };
    let recorded = tree::read_hashes(&String::from_utf8_lossy(manifest))?;
    let mut problems = beside(dir)?;
    for (path, hash) in &recorded {
        match on_disk.get(path) {
            None => problems.push(format!("missing: {path}")),
            Some(b) if tree::sha256_hex(b) != *hash => problems.push(format!("differs: {path}")),
            Some(_) => {}
        }
    }
    for path in on_disk.keys() {
        if path != "manifest.toml" && !recorded.contains_key(path) {
            problems.push(format!("extra: {path}"));
        }
    }
    Ok(problems)
}

/// Makes the tree and its manifest again from `package`, and lists every
/// file that differs, is missing or is extra, with anything in the folder
/// beside them. Empty means the folder is faithful to the package: the
/// manifest records its SHA-256, and the tree is the one it unpacks to.
pub fn check_package(dir: &Path, package: &Path) -> Result<Vec<String>> {
    let on_disk = read_folder(dir)?;
    let Some(manifest) = on_disk.get("manifest.toml") else {
        return err(format!("{} holds no manifest.toml", dir.display()));
    };
    let package = io(fs::read(package), package)?;
    let (watch, person) = tree::read_manifest(&String::from_utf8_lossy(manifest))?;
    let facts = facts(&package)?;
    let made = tree::unpack(&package, &facts, &watch, &person)?;
    let mut problems = beside(dir)?;
    for (path, bytes) in &made {
        match on_disk.get(path) {
            None => problems.push(format!("missing: {path}")),
            Some(b) if b != bytes => problems.push(format!("differs: {path}")),
            Some(_) => {}
        }
    }
    for path in on_disk.keys() {
        if !made.contains_key(path) {
            problems.push(format!("extra: {path}"));
        }
    }
    Ok(problems)
}

/// Whatever the folder holds beside its manifest, its tree and its evidence.
fn beside(dir: &Path) -> Result<Vec<String>> {
    let mut names: Vec<String> = io(fs::read_dir(dir), dir)?
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| !BESIDE.contains(&n.as_str()))
        .collect();
    names.sort();
    Ok(names.into_iter().map(|n| format!("extra: {n}")).collect())
}
