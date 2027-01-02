//! The made-up site of `tools/test/chord/`, for the tests to edit and render.
#![allow(clippy::unwrap_used, dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use site::check::check;
use site::render::{Card, Cards, Mode, render};
use tempfile::TempDir;

/// The made-up site, in a directory of its own.
pub fn made() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test/chord-site.sh");
    let made = Command::new("sh").arg(script).arg(dir.path()).status();
    assert!(made.unwrap().success());
    dir
}

/// Puts `to` in the place of `from` in `file`, or makes the file hold `to`
/// alone where `from` is empty.
pub fn edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    if from.is_empty() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, to).unwrap();
    } else {
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "{file} holds no {from}");
        fs::write(&path, text.replacen(from, to, 1)).unwrap();
    }
}

/// Cards that hold what each was to show, as its drawer is told it.
pub struct Told;

impl Cards for Told {
    fn draw(&self, _: &Path, out: &Path, cards: &[Card]) -> Result<(), String> {
        for card in cards {
            let told = serde_json::to_vec(card).unwrap();
            fs::write(out.join(card.path()), told).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// Every file of a rendering, by its path.
pub type Files = BTreeMap<String, Vec<u8>>;

/// The site at `root` rendered: as a preview, or as it is published.
pub fn rendered(root: &Path, preview: bool) -> Result<Files, Vec<String>> {
    let out = tempfile::tempdir().unwrap();
    let mode = match preview {
        true => Mode::Preview,
        false => Mode::Publication(&Told),
    };
    render(root, &check(root)?, out.path(), mode)?;
    let files = site::assets::files(out.path()).unwrap().into_iter();
    Ok(files
        .map(|file| (file.clone(), fs::read(out.path().join(file)).unwrap()))
        .collect())
}

pub fn text<'a>(files: &'a Files, file: &str) -> &'a str {
    let bytes = files.get(file).unwrap_or_else(|| panic!("no {file}"));
    std::str::from_utf8(bytes).unwrap()
}
