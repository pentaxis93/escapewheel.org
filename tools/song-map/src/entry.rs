//! Check only sparse intake metadata and release tree entries at one commit.
use std::{path::Path, process::Command};

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let detail = stderr
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("unknown error");
        return Err(format!("git {} failed: {detail}", args[0]));
    }
    Ok(out.stdout)
}

pub fn check(repo: &Path, working: &str, revision: &str) -> Result<(), String> {
    if !working
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_lowercase)
        || !working
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        || working.starts_with('-')
        || working.ends_with('-')
        || working.contains("--")
    {
        return Err("invalid working name".into());
    }
    let commit = String::from_utf8(git(
        repo,
        &["rev-parse", "--verify", &format!("{revision}^{{commit}}")],
    )?)
    .map_err(|_| "invalid revision")?;
    let head = String::from_utf8(git(repo, &["rev-parse", "--verify", "HEAD^{commit}"])?)
        .map_err(|_| "invalid HEAD")?;
    if commit != head {
        return Err("intake revision changed".into());
    }
    let base = format!("workings/{working}");
    let metadata_path = format!("{base}/working.toml");
    let tree = git(
        repo,
        &[
            "ls-tree",
            "-z",
            "--full-tree",
            commit.trim(),
            "--",
            &metadata_path,
            &format!("{base}/release"),
        ],
    )?;
    let mut metadata_oid = None;
    let mut release_tree = None;
    for item in tree.split(|&b| b == 0).filter(|x| !x.is_empty()) {
        let line = std::str::from_utf8(item).map_err(|_| "invalid tree")?;
        let (header, path) = line.split_once('\t').ok_or("invalid tree")?;
        let fields: Vec<_> = header.split_whitespace().collect();
        if fields.len() != 3 {
            return Err("invalid tree".into());
        }
        if path == metadata_path {
            if fields[0] != "100644" && fields[0] != "100755" {
                return Err("working metadata is not regular".into());
            }
            metadata_oid = Some(fields[2].to_string());
        }
        if path == format!("{base}/release") {
            if fields[0] != "040000" || fields[1] != "tree" {
                return Err("release is not a tree".into());
            }
            release_tree = Some(fields[2].to_string());
        }
    }
    let oid = metadata_oid.ok_or("missing working metadata")?;
    let file = repo.join(&metadata_path);
    let actual = String::from_utf8(git(
        repo,
        &["hash-object", "--no-filters", "--", &metadata_path],
    )?)
    .map_err(|_| "invalid hash")?;
    if actual.trim() != oid {
        return Err("working metadata changed since intake".into());
    }
    let status = git(repo, &["status", "--porcelain", "--", &metadata_path])?;
    if !status.is_empty() {
        return Err("working metadata is staged or changed".into());
    }
    let raw = std::fs::read_to_string(file).map_err(|e| format!("working metadata: {e}"))?;
    let doc: toml::Table = toml::from_str(&raw).map_err(|e| format!("working metadata: {e}"))?;
    let film = doc.get("film");
    if let Some(value) = film {
        if !doc.get("song").is_some_and(toml::Value::is_table) {
            return Err("film without song declaration".into());
        }
        let record = crate::film::FilmRecord::checked(value.clone())?;
        let master = doc
            .get("song")
            .and_then(|song| song.get("master"))
            .and_then(|master| master.get("sha256"))
            .and_then(toml::Value::as_str);
        if master != Some(record.master_sha256.as_str()) {
            return Err("film master does not match song master".into());
        }
    }
    let mut film_package = None;
    let mut youtube_package = None;
    if let Some(tree) = release_tree {
        let entries = git(repo, &["ls-tree", "-z", &tree])?;
        for item in entries.split(|&b| b == 0).filter(|x| !x.is_empty()) {
            let line = std::str::from_utf8(item).map_err(|_| "invalid release tree")?;
            let (header, name) = line.split_once('\t').ok_or("invalid release tree")?;
            let mode = header
                .split_whitespace()
                .next()
                .ok_or("invalid release mode")?;
            match name {
                "film.json" => film_package = Some(mode.to_string()),
                "youtube.json" => youtube_package = Some(mode.to_string()),
                _ => {}
            }
        }
    }
    let regular = |mode: &Option<String>| {
        mode.as_deref()
            .is_some_and(|m| m == "100644" || m == "100755")
    };
    if film.is_some() {
        if !regular(&film_package) || youtube_package.is_some() {
            return Err("film requires only a regular film package".into());
        }
    } else if film_package.is_some() {
        return Err("film package without film declaration".into());
    }
    Ok(())
}
