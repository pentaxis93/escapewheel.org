//! face-unpack: a Watch Face Push package unpacked into face-code's kept-face
//! tree and manifest, deterministically, with a check that a tree is faithful
//! to its package.

pub mod arsc;
pub mod axml;
pub mod bytes;
pub mod config;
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

/// The files a face's folder holds, by path inside it: `package.apk`,
/// `manifest.toml` and everything under `face/`.
pub fn read_folder(dir: &Path) -> Result<Files> {
    let mut files = Files::new();
    for name in ["package.apk", "manifest.toml"] {
        let p = dir.join(name);
        if p.exists() {
            files.insert(name.to_string(), io(fs::read(&p), &p)?);
        }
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
    let files = tree::unpack(&bytes, &watch, &person)?;
    write_folder(dir, &files)?;
    Ok(files)
}

/// Makes the tree again from the folder's package and manifest, and lists
/// every file that differs, is missing or is extra. Empty means faithful.
pub fn check(dir: &Path) -> Result<Vec<String>> {
    let on_disk = read_folder(dir)?;
    let Some(package) = on_disk.get("package.apk") else {
        return err(format!("{} holds no package.apk", dir.display()));
    };
    let Some(manifest) = on_disk.get("manifest.toml") else {
        return err(format!("{} holds no manifest.toml", dir.display()));
    };
    let (watch, person) = tree::read_manifest(&String::from_utf8_lossy(manifest))?;
    let made = tree::unpack(package, &watch, &person)?;
    let mut problems = Vec::new();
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
