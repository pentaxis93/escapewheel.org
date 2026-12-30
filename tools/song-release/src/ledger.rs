use crate::time::Moment;
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    #[default]
    Waiting,
    Pending,
    Parked,
    Uploaded,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    pub state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub notified: bool,
    #[serde(default)]
    pub notice_revision: u64,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renewed: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_until: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    pub version: u32,
    pub songs: BTreeMap<String, Song>,
    pub job: Job,
}

impl Default for Ledger {
    fn default() -> Self {
        Self {
            version: 2,
            songs: BTreeMap::new(),
            job: Job::default(),
        }
    }
}

impl Ledger {
    /// An unreadable or unfamiliar ledger stops the job before any upload.
    pub fn read(path: &Path) -> io::Result<Self> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let invalid = |_| io::Error::new(io::ErrorKind::InvalidData, "invalid ledger");
        let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(invalid)?;
        match value.get("version").and_then(serde_json::Value::as_u64) {
            Some(1) => serde_json::from_value::<Legacy>(value)
                .map(Into::into)
                .map_err(invalid),
            Some(2) => serde_json::from_value(value).map_err(invalid),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported ledger version",
            )),
        }
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        bytes.push(b'\n');
        if fs::read(path).is_ok_and(|on_disk| on_disk == bytes) {
            return Ok(());
        }
        write_whole(path, &bytes)
    }
}

#[derive(Deserialize)]
struct Legacy {
    songs: BTreeMap<String, LegacySong>,
    job: LegacyJob,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum LegacyState {
    Uploaded,
    InDoubt,
    Parked,
}

#[derive(Deserialize)]
struct LegacySong {
    state: Option<LegacyState>,
    title: Option<String>,
    video: Option<String>,
    parked: Option<String>,
    liaison: Option<IgnoredAny>,
    #[serde(default)]
    told: BTreeMap<String, Moment>,
}

#[derive(Deserialize)]
struct LegacyJob {
    renewed: Option<Moment>,
    quota_until: Option<Moment>,
    upload_limit_until: Option<Moment>,
}

impl From<Legacy> for Ledger {
    fn from(legacy: Legacy) -> Self {
        let songs = legacy
            .songs
            .into_iter()
            .map(|(entry, old)| {
                let (state, reason, notified) = match old.state {
                    Some(LegacyState::Uploaded) => (State::Uploaded, None, old.liaison.is_some()),
                    Some(LegacyState::InDoubt) => (State::Pending, None, false),
                    Some(LegacyState::Parked) => {
                        (State::Parked, old.parked, old.told.contains_key("parked"))
                    }
                    None => {
                        let last = old.told.iter().max_by_key(|(_, sent)| *sent);
                        (
                            State::Waiting,
                            last.map(|(check, _)| format!("{check}: ")),
                            last.is_some(),
                        )
                    }
                };
                let title = old
                    .title
                    .or_else(|| (state == State::Uploaded).then(|| entry.clone()));
                (
                    entry,
                    Song {
                        state,
                        title,
                        video: old.video,
                        reason,
                        notified,
                        ..Song::default()
                    },
                )
            })
            .collect();
        Self {
            songs,
            job: Job {
                renewed: legacy.job.renewed,
                blocked_until: legacy.job.quota_until.max(legacy.job.upload_limit_until),
                notified: None,
            },
            ..Self::default()
        }
    }
}

pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    File::open(parent)?.sync_all()
}

pub fn state_folder(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

pub struct Lock(File);

impl Lock {
    pub fn take(path: &Path) -> io::Result<Option<Self>> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // A child spawning concurrently may briefly inherit the descriptor.
        let _ = self.0.unlock();
    }
}
