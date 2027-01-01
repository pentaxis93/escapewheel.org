use crate::ledger::{Ledger, State};
use serde::Deserialize;
use std::{
    fs::OpenOptions,
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Permission {
    entry: String,
    sha256: String,
    fulfilled_video_id: Option<String>,
}

pub fn allows(config: &Path, ledger: &Ledger, entry: &str, digest: &str) -> bool {
    let read = || -> Option<Permission> {
        let mut file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(config.join("film-release.toml"))
            .ok()?;
        let meta = file.metadata().ok()?;
        if !meta.is_file()
            || meta.mode() & 0o7777 != 0o600
            || meta.uid() != unsafe { libc::geteuid() }
            || meta.len() > 16384
        {
            return None;
        }
        let mut text = String::new();
        file.read_to_string(&mut text).ok()?;
        let p: Permission = toml::from_str(&text).ok()?;
        if p.entry.is_empty()
            || p.sha256.len() != 64
            || !p
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return None;
        }
        Some(p)
    };
    let Some(p) = read() else { return false };
    match p.fulfilled_video_id {
        None => p.entry == entry && p.sha256 == digest,
        Some(id) if !id.is_empty() => ledger.songs.get(&p.entry).is_some_and(|song| {
            song.state == State::Uploaded && song.video.as_deref() == Some(id.as_str())
        }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Song;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn pending_row_with_matching_video_does_not_fulfill_permission() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("film-release.toml");
        fs::write(
            &path,
            format!(
                "entry = 'approved'\nsha256 = '{}'\nfulfilled_video_id = 'confirmed'\n",
                "a".repeat(64)
            ),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        let mut ledger = Ledger::default();
        ledger.songs.insert(
            "approved".into(),
            Song {
                state: State::Pending,
                video: Some("confirmed".into()),
                ..Default::default()
            },
        );
        assert!(!allows(dir.path(), &ledger, "next", &"b".repeat(64)));
    }
}
