use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::edition::{Lesson, LessonNo};
use crate::store::Release;

pub const VERSION: u32 = 1;

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub version: u32,
    pub source_revision: String,
    pub review_digest: String,
    pub lessons: Vec<Lesson>,
    pub reviewed_inputs: BTreeMap<String, String>,
    pub files: BTreeMap<String, String>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid course edition")
}

pub struct Bundle {
    root: PathBuf,
    inventory: Inventory,
    numbers: Vec<LessonNo>,
}

impl Inventory {
    pub fn digest(&self) -> Result<String, serde_json::Error> {
        // The serialized field order and the empty digest are part of version 1.
        let unsigned = Self {
            version: self.version,
            source_revision: self.source_revision.clone(),
            review_digest: String::new(),
            lessons: self.lessons.clone(),
            reviewed_inputs: self.reviewed_inputs.clone(),
            files: self.files.clone(),
        };
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&unsigned)?)
        ))
    }
}

fn hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn names(path: &Path) -> io::Result<BTreeSet<String>> {
    fs::read_dir(path)?
        .map(|entry| entry?.file_name().into_string().map_err(|_| invalid()))
        .collect()
}

fn directory(path: &Path) -> io::Result<()> {
    fs::symlink_metadata(path)?
        .is_dir()
        .then_some(())
        .ok_or_else(invalid)
}

fn regular(path: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(invalid());
    }
    File::open(path)
}

fn copy_digest(mut source: File, mut destination: impl Write) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let read = source.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
        destination.write_all(&buffer[..read])?;
    }
    Ok(format!("{:x}", hash.finalize()))
}

impl Bundle {
    pub fn active(root: &Path, digest: &str) -> io::Result<Self> {
        if !hex(digest, 64) {
            return Err(invalid());
        }
        let bundle = Self::open(&root.join(digest))?;
        if bundle.inventory.review_digest != digest {
            return Err(invalid());
        }
        Ok(bundle)
    }

    fn open(root: &Path) -> io::Result<Self> {
        directory(root)?;
        let inventory: Inventory = serde_json::from_reader(regular(&root.join("inventory.json"))?)
            .map_err(|_| invalid())?;
        let numbers: Vec<_> = inventory
            .lessons
            .iter()
            .map(|lesson| lesson.number)
            .collect();
        if inventory.version != VERSION
            || !hex(&inventory.source_revision, 40)
            || inventory.digest().map_err(|_| invalid())? != inventory.review_digest
            || Release::new(&inventory.review_digest, &numbers).is_none()
            || inventory
                .reviewed_inputs
                .values()
                .any(|digest| !hex(digest, 64))
        {
            return Err(invalid());
        }
        let mut files = BTreeSet::new();
        for number in &numbers {
            let name = number.0.to_string();
            let index = format!("{name}/index.html");
            if !inventory.files.contains_key(&index) {
                return Err(invalid());
            }
            files.insert(index);
            let video = format!("{name}/video.mp4");
            if inventory.files.contains_key(&video) {
                files.insert(video);
            }
        }
        if inventory.files.keys().ne(files.iter())
            || inventory.files.values().any(|digest| !hex(digest, 64))
        {
            return Err(invalid());
        }
        // Keep the text usable on an active edition if a video becomes unavailable.
        // Activation verifies the complete layout and every file below.
        Ok(Self {
            root: root.to_owned(),
            inventory,
            numbers,
        })
    }

    fn check_layout(&self) -> io::Result<()> {
        let mut top = BTreeSet::from(["inventory.json".to_owned()]);
        for number in &self.numbers {
            let number = number.0.to_string();
            let mut expected = BTreeSet::from(["index.html".to_owned()]);
            if self
                .inventory
                .files
                .contains_key(&format!("{number}/video.mp4"))
            {
                expected.insert("video.mp4".to_owned());
            }
            let path = self.root.join(&number);
            directory(&path)?;
            if names(&path)? != expected {
                return Err(invalid());
            }
            top.insert(number);
        }
        if names(&self.root)? != top {
            return Err(invalid());
        }
        Ok(())
    }

    pub fn numbers(&self) -> &[LessonNo] {
        &self.numbers
    }

    pub fn release(&self) -> Release<'_> {
        Release::new(&self.inventory.review_digest, &self.numbers).expect("verified inventory")
    }

    pub fn lesson_file(&self, lesson: LessonNo, video: bool) -> io::Result<Option<File>> {
        let name = if video { "video.mp4" } else { "index.html" };
        let key = format!("{}/{name}", lesson.0);
        if !self.inventory.files.contains_key(&key) {
            return Ok(None);
        }
        directory(&self.root.join(lesson.0.to_string()))?;
        regular(&self.root.join(key)).map(Some)
    }

    fn copy_verified(&self, into: &Path) -> io::Result<()> {
        self.check_layout()?;
        for number in &self.numbers {
            fs::create_dir(into.join(number.0.to_string()))?;
        }
        for (name, expected) in &self.inventory.files {
            let source = regular(&self.root.join(name))?;
            let mut dest = File::create_new(into.join(name))?;
            if copy_digest(source, &mut dest)? != *expected {
                return Err(invalid());
            }
            dest.set_permissions(fs::Permissions::from_mode(0o440))?;
            dest.sync_all()?;
        }
        let mut record = File::create_new(into.join("inventory.json"))?;
        serde_json::to_writer(&mut record, &self.inventory).map_err(|_| invalid())?;
        record.set_permissions(fs::Permissions::from_mode(0o440))?;
        record.sync_all()?;
        for number in &self.numbers {
            let dir = File::open(into.join(number.0.to_string()))?;
            dir.sync_all()?;
        }
        let dir = File::open(into)?;
        dir.sync_all()
    }

    fn promote(&self, root: &Path, stage: &Path) -> io::Result<()> {
        let digest = &self.inventory.review_digest;
        let destination = root.join(digest);
        let already_promoted = match fs::symlink_metadata(&destination) {
            Ok(_) => true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match fs::rename(stage, &destination) {
                    Ok(()) => false,
                    // Another activation can promote this digest first. Its
                    // nonempty directory cannot be replaced by this rename.
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::AlreadyExists | io::ErrorKind::DirectoryNotEmpty
                        ) =>
                    {
                        true
                    }
                    Err(error) => return Err(error),
                }
            }
            Err(error) => return Err(error),
        };
        if already_promoted {
            let existing = Self::active(root, digest)?;
            existing.check_layout()?;
            for (name, expected) in &existing.inventory.files {
                let source = regular(&destination.join(name))?;
                if copy_digest(source, io::sink())? != *expected {
                    return Err(invalid());
                }
            }
        }
        // Seal a retry as well. A previous attempt can stop after the rename
        // and before the directory's final permissions reach disk.
        for number in &self.numbers {
            let lesson = File::open(destination.join(number.0.to_string()))?;
            lesson.set_permissions(fs::Permissions::from_mode(0o550))?;
            lesson.sync_all()?;
        }
        let dir = File::open(&destination)?;
        dir.set_permissions(fs::Permissions::from_mode(0o550))?;
        dir.sync_all()?;
        File::open(root)?.sync_all()
    }

    fn compatible_with(&self, previous: &Self, high: i64) -> bool {
        self.numbers.len() as i64 >= high
            && self
                .inventory
                .lessons
                .starts_with(&previous.inventory.lessons)
    }
}

/// Stage and promote reviewed bytes before taking the pointer lock.
/// A failed transaction can leave an unused verified directory. It cannot
/// change what readers see, and the same edition can be activated again.
pub async fn activate(
    pool: &PgPool,
    source: &Path,
    root: &Path,
    approved: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let source = source.to_owned();
    let root = root.to_owned();
    let approved = approved.to_owned();
    let (candidate, root) = tokio::task::spawn_blocking(move || {
        directory(&root)?;
        let candidate = Bundle::open(&source)?;
        if candidate.inventory.review_digest != approved {
            return Err(invalid());
        }
        let stage = tempfile::Builder::new()
            .prefix(".staging-")
            .tempdir_in(&root)?;
        candidate.copy_verified(stage.path())?;
        candidate.promote(&root, stage.path())?;
        Ok::<_, io::Error>((candidate, root))
    })
    .await??;

    let mut tx = pool.begin().await?;
    let previous: Option<String> =
        sqlx::query_scalar("SELECT digest FROM active_edition WHERE singleton FOR UPDATE")
            .fetch_one(&mut *tx)
            .await?;
    let high: i64 =
        sqlx::query_scalar("SELECT number FROM course_opening_watermark WHERE singleton")
            .fetch_one(&mut *tx)
            .await?;
    if let Some(previous) = previous {
        let previous = Bundle::active(&root, &previous)?;
        if !candidate.compatible_with(&previous, high) {
            return Err(invalid().into());
        }
    } else if high > 0 {
        return Err(invalid().into());
    }
    let digest = &candidate.inventory.review_digest;
    sqlx::query("UPDATE active_edition SET digest = $1 WHERE singleton")
        .bind(digest)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
