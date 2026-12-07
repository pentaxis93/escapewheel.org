use crate::time::Moment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Uploaded,
    InDoubt,
    Parked,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Open,
    Uploaded,
    Unresolved,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub at: Moment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    pub outcome: Outcome,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    pub place: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attempts: Vec<Attempt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liaison: Option<Moment>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub told: BTreeMap<String, Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parked: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failing {
    pub since: Moment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<Moment>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renewed: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_until: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_limit_until: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_limit_first: Option<Moment>,
    #[serde(default)]
    pub upload_limits: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub failing: BTreeMap<String, Failing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_told: Option<Moment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forbidden_told: Option<Moment>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    pub version: u32,
    pub songs: BTreeMap<String, Song>,
    pub job: Job,
}
impl Default for Ledger {
    fn default() -> Self {
        Self {
            version: 1,
            songs: BTreeMap::new(),
            job: Job::default(),
        }
    }
}

#[derive(Debug)]
pub struct Unreadable(pub String);
#[derive(Debug)]
pub struct Held(pub String);
#[derive(Debug)]
pub struct Lock {
    _file: File,
}

impl Drop for Lock {
    fn drop(&mut self) {
        // A concurrently spawned child can briefly inherit this open file
        // before exec closes it. Closing our descriptor alone would leave
        // that child holding a completed operation's lock.
        let _ = self._file.unlock();
    }
}

impl Ledger {
    /// A missing ledger is new; an unreadable one is never repaired in place.
    pub fn read(path: &Path) -> Result<Self, Unreadable> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(Unreadable(format!("{}: {error}", path.display()))),
        };
        let ledger: Self = serde_json::from_slice(&bytes)
            .map_err(|_| Unreadable(format!("{}: invalid ledger", path.display())))?;
        if ledger.version != 1 {
            return Err(Unreadable(format!(
                "{}: unsupported ledger version {}",
                path.display(),
                ledger.version
            )));
        }
        Ok(ledger)
    }

    /// Replace the ledger only after its complete new contents are on disk.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        bytes.push(b'\n');
        write_whole(path, &bytes)
    }
}

/// Atomically replace a file with these exact bytes at mode 0600.
/// A directory-sync error can be returned after the replacement has succeeded.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stem = path.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "destination needs a file name")
    })?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let (mut file, mut temporary) = loop {
        let mut name = std::ffi::OsString::from(".");
        name.push(stem);
        name.push(format!(
            ".{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let candidate = parent.join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&candidate)
        {
            Ok(file) => break (file, Temporary(Some(candidate))),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    file.write_all(bytes)?;
    file.sync_all()?;
    // The guard owns this path until the rename succeeds, so any earlier
    // failure removes the temporary file without touching the old destination.
    fs::rename(temporary.0.as_ref().unwrap(), path)?;
    temporary.0 = None;
    File::open(parent)?.sync_all()
}

struct Temporary(Option<PathBuf>);
impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn state_folder(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

impl Lock {
    pub fn take(path: &Path) -> Result<Self, Held> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path)
            .map_err(|error| Held(format!("{}: {error}", path.display())))?;
        file.try_lock()
            .map_err(|error| Held(format!("{}: {error}", path.display())))?;
        Ok(Self { _file: file })
    }
}

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Unreadable {}
impl std::fmt::Display for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Held {}
