//! face-unpack: a Watch Face Push package unpacked into face-code's kept-face
//! tree and manifest, the same way every time, with a check that a tree is the
//! one its manifest records and, given the package, faithful to it.

mod arsc;
mod axml;
mod bytes;
pub mod facts;
mod tree;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use toml::Table;
use tree::{Files, sha256_hex};

const MANIFEST: &str = "manifest.toml";

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Adds every file under `dir`, by its path after `base`.
fn walk(base: &Path, dir: &Path, files: &mut Files) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    for entry in fs::read_dir(dir).map_err(at)? {
        let path = entry.map_err(at)?.path();
        let name = path.strip_prefix(base).unwrap_or(&path).to_string_lossy();
        if !path.is_dir() {
            files.insert(name.into_owned(), read(&path)?);
        // A face's evidence is read by no check here.
        } else if name != "evidence" {
            walk(base, &path, files)?;
        }
    }
    Ok(())
}

/// The manifest of the face kept in `dir`, and every other file there but its
/// evidence.
fn kept(dir: &Path) -> Result<(Table, Files), String> {
    let mut files = Files::new();
    walk(dir, dir, &mut files)?;
    let manifest = files
        .remove(MANIFEST)
        .ok_or_else(|| format!("{} holds no {MANIFEST}", dir.display()))?;
    let manifest = String::from_utf8_lossy(&manifest)
        .parse()
        .map_err(|e| format!("{MANIFEST}: {e}"))?;
    Ok((manifest, files))
}

/// A table of a manifest, empty where the manifest has none.
fn table(manifest: &Table, name: &str) -> Table {
    manifest
        .get(name)
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default()
}

/// Unpacks `package` into `dir`, with the watch read from the sitting's log,
/// and gives the number of files written. The `[person]` table of a manifest
/// already there is kept.
pub fn unpack_into(package: &Path, log: &Path, dir: &Path) -> Result<usize, String> {
    let log = String::from_utf8_lossy(&read(log)?).into_owned();
    let person = if dir.join(MANIFEST).exists() {
        table(&kept(dir)?.0, "person")
    } else {
        tree::new_person()
    };
    let files = tree::unpack(&read(package)?, &tree::watch(&log), &person)?;
    let own = package_name(&files)?;
    if let Some(other) = faces_named(&log).find(|name| *name != own) {
        return Err(format!(
            "the log names {other}, a face's package other than {own}"
        ));
    }
    if let Some(other) = kept_as(&files, dir)? {
        return Err(format!(
            "the face in {} is the one kept as {other}: its code is the same, whatever its \
             images are named, so the face on the watch is still that one. Nothing is kept; \
             put the day's face on the watch and seal again",
            package.display()
        ));
    }
    let face = dir.join("face");
    if face.exists() {
        fs::remove_dir_all(&face).map_err(|e| format!("{}: {e}", face.display()))?;
    }
    for (name, bytes) in &files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap_or(dir))
            .and_then(|()| fs::write(&path, bytes))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(files.len())
}

/// The name of the package the manifest among `files` records.
fn package_name(files: &Files) -> Result<String, String> {
    let manifest: Table = String::from_utf8_lossy(&files[MANIFEST])
        .parse()
        .map_err(|e| format!("{MANIFEST}: {e}"))?;
    let name = table(&manifest, "face").remove("package");
    Ok(name
        .and_then(|n| n.as_str().map(str::to_owned))
        .unwrap_or_default())
}

/// Every Watch Face Push package a sitting's log names.
fn faces_named(log: &str) -> impl Iterator<Item = &str> {
    log.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
        .map(|name| name.trim_end_matches('.'))
        .filter(|name| name.contains(".watchfacepush."))
}

/// A face's identity, which is its code: its WFF XML with each image's and
/// font's name replaced by the hash of its file. Pujie gives a face's images
/// new names each time it builds the face's package, so a re-send of a face
/// has the identity of the face it re-sends.
fn identity(files: &Files) -> Option<String> {
    let map: serde_json::Value = serde_json::from_slice(files.get("face/resources.json")?).ok()?;
    let mut xml = String::from_utf8_lossy(files.get("face/watchface.xml")?).into_owned();
    for asset in map["assets"].as_array()? {
        let bytes = files.get(&format!("face/{}", asset["path"].as_str()?))?;
        let name = format!("\"{}\"", asset["key"].as_str()?);
        xml = xml.replace(&name, &format!("\"sha256:{}\"", sha256_hex(bytes)));
    }
    Some(xml)
}

/// Another face kept beside `dir` whose identity is that of `files`, if there
/// is one.
fn kept_as(files: &Files, dir: &Path) -> Result<Option<String>, String> {
    let mine = identity(files);
    for entry in dir
        .parent()
        .and_then(|p| fs::read_dir(p).ok())
        .into_iter()
        .flatten()
    {
        let other = entry.map_err(|e| e.to_string())?.path();
        if other.file_name() != dir.file_name()
            && other.join(MANIFEST).is_file()
            && identity(&kept(&other)?.1) == mine
        {
            return Ok(Some(other.display().to_string()));
        }
    }
    Ok(None)
}

/// Every file of the folder's tree that differs from the hash its manifest
/// records or is missing, and anything else in the folder, but its evidence,
/// as extra: a package above all, which the repository does not keep (ADR
/// 0043). None means the tree is the one the manifest records.
pub fn check(dir: &Path) -> Result<Vec<String>, String> {
    let (manifest, files) = kept(dir)?;
    let mut recorded = BTreeMap::new();
    let list = manifest.get("file").and_then(toml::Value::as_array);
    for file in list.into_iter().flatten() {
        let field = |name| file.get(name).and_then(toml::Value::as_str);
        let (Some(path), Some(hash)) = (field("path"), field("sha256")) else {
            return Err(format!(
                "{MANIFEST}: a [[file]] without its path and sha256"
            ));
        };
        if recorded.insert(path.to_owned(), hash.to_owned()).is_some() {
            return Err(format!("{MANIFEST}: it records {path} twice"));
        }
    }
    if recorded.is_empty() {
        return Err(format!("{MANIFEST}: it records no [[file]] of the tree"));
    }
    Ok(differences(&files, &recorded))
}

/// Makes the tree and its manifest again from `package`, and lists what
/// `check` does against them. None means the folder is faithful to the
/// package: the manifest records its SHA-256, and the tree is the one it
/// unpacks to.
pub fn check_package(dir: &Path, package: &Path) -> Result<Vec<String>, String> {
    let (manifest, mut files) = kept(dir)?;
    files.insert(MANIFEST.to_owned(), read(&dir.join(MANIFEST))?);
    let made = tree::unpack(
        &read(package)?,
        &table(&manifest, "watch"),
        &table(&manifest, "person"),
    )?;
    let made = made.into_iter().map(|(path, b)| (path, sha256_hex(&b)));
    Ok(differences(&files, &made.collect()))
}

fn differences(files: &Files, expected: &BTreeMap<String, String>) -> Vec<String> {
    let wrong = expected
        .iter()
        .filter_map(|(path, hash)| match files.get(path) {
            None => Some(format!("missing: {path}")),
            Some(bytes) if sha256_hex(bytes) != *hash => Some(format!("differs: {path}")),
            Some(_) => None,
        });
    let extra = files
        .keys()
        .filter(|path| !expected.contains_key(*path))
        .map(|path| format!("extra: {path}"));
    wrong.chain(extra).collect()
}
