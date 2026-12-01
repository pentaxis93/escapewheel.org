//! A site to test on: the repository's own templates, copy, design system and
//! renderer, the kept faces Salt & Void and Panthera, an empty wheel, no
//! entries and no table of the tags' words, in a temporary directory.
#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use site::render::{Card, Cards};

/// The repository's root.
pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for item in fs::read_dir(from).unwrap() {
            let item = item.unwrap();
            copy(&item.path(), &to.join(item.file_name()));
        }
    } else {
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(from, to).unwrap();
    }
}

/// The site with no entries, in `dir`.
pub fn site_in(dir: &Path) {
    let repo = repo();
    for rel in [
        "site",
        "design",
        "vendor/wff_web/COMMIT",
        "vendor/wff_web/dist/index.js",
        "faces/salt-and-void/package.apk",
        "faces/salt-and-void/manifest.toml",
        "faces/salt-and-void/face",
        "faces/panthera/package.apk",
        "faces/panthera/manifest.toml",
        "faces/panthera/face",
    ] {
        copy(&repo.join(rel), &dir.join(rel));
    }
    // The repository's table of the tags' words names words its own tags
    // hold; a site with no entries has none.
    fs::remove_file(dir.join("site/tags.toml")).unwrap();
    // The repository's door leads to its first entry, which a site with no
    // entries does not have. A site with no door's copy has no door.
    let _ = fs::remove_file(dir.join("site/copy/door.md"));
    fs::create_dir_all(dir.join("wheel")).unwrap();
    fs::write(dir.join("wheel/manifest"), "").unwrap();
    fs::write(dir.join("wheel/.gitattributes"), "* -text\n").unwrap();
}

pub fn site() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    site_in(dir.path());
    dir
}

pub fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// The SHA-256 of a kept face's XML, its prayer's hash.
pub fn hash(root: &Path, face: &str) -> String {
    site::source::sha256(
        &fs::read(root.join("faces").join(face).join("face/watchface.xml")).unwrap(),
    )
}

/// Publishes an entry for `face` as number `n` under `name`, with a
/// formulation, and adds its prayer to the wheel's manifest's end.
pub fn entry(root: &Path, n: u32, face: &str, name: &str) {
    let dir = format!("entries/{n}-{face}");
    write(
        root,
        &format!("{dir}/entry.toml"),
        &format!("number = {n}\nname = \"{name}\"\nface = \"{face}\"\npublished = 2026-11-26\n"),
    );
    write(
        root,
        &format!("{dir}/formulation.md"),
        "Made up for the tests.\n\n> A statement\n",
    );
    let h = hash(root, face);
    fs::copy(
        root.join("faces").join(face).join("face/watchface.xml"),
        root.join(format!("wheel/{h}.xml")),
    )
    .unwrap();
    let mut manifest = fs::read_to_string(root.join("wheel/manifest")).unwrap();
    manifest.push_str(&format!("{h}  {name}\n"));
    fs::write(root.join("wheel/manifest"), manifest).unwrap();
}

/// Cards drawn as small made-up files, so tests need no browser.
pub struct FakeCards;

impl Cards for FakeCards {
    fn draw(&self, out: &Path, cards: &[Card]) -> Result<(), String> {
        for card in cards {
            fs::write(out.join(card.path()), format!("{card:?}")).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// Replaces the parts of `site/wheel/` with these, each a file stem, its
/// `.toml` and its `.md`; a part with an empty `.md` has none. The layers'
/// file goes with the rest.
pub fn parts(root: &Path, parts: &[(&str, &str, &str)]) {
    let dir = root.join("site/wheel");
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    for (stem, toml, md) in parts {
        write(root, &format!("site/wheel/{stem}.toml"), toml);
        if !md.is_empty() {
            write(root, &format!("site/wheel/{stem}.md"), md);
        }
    }
}

/// Two made-up parts: a hub whose apex names Salt & Void and Panthera, and a
/// far part with one working named alone.
pub fn two_parts(root: &Path) {
    parts(
        root,
        &[
            (
                "0-hub",
                "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[set]]\ngroup = \"The apex\"\n\n[[set.working]]\nname = \"Clearing\"\nseq = 0\nline = \"A made-up line.\"\nface = \"salt-and-void\"\n\n[[set.working]]\nname = \"Strength\"\nseq = 1\nface = \"panthera\"\n",
                "The hub's telling.\n",
            ),
            (
                "1-far",
                "label = \"Quarter I\"\nname = \"Far currents\"\ntheme = \"Made up\"\n\n[[set]]\n\n[[set.working]]\nname = \"Water\"\nseq = 2\n",
                "The far part's telling.\n",
            ),
        ],
    );
}

/// Replaces `site/glossary.toml` with `toml`, and removes the repository's
/// readings' file, which a made-up glossary does not answer; a test that
/// wants a readings' file writes one after.
pub fn glossary(root: &Path, toml: &str) {
    write(root, "site/glossary.toml", toml);
    let _ = fs::remove_file(root.join("site/glossary-readings.md"));
}

/// Writes `site/glossary-readings.md`.
pub fn readings(root: &Path, text: &str) {
    write(root, "site/glossary-readings.md", text);
}

/// A readings' file that answers `TONOS` as it stands.
pub const TONOS_READING: &str = "# Readings\n\n## Tonos (92e4626f94fa)\n\nRead.\n";

/// A made-up glossary of two terms.
pub const TWO_TERMS: &str = "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\", \"zero-point\"]\ndefinition = \"Where the Hub begins, and the Wheel returns.\"\nown = true\n\n[[term]]\nname = \"Hub\"\nforms = [\"Hub\"]\ndefinition = \"The first part, the Hub, and its zero point.\"\nown = true\n";

/// The two terms of `TWO_TERMS` with no shape, which the check refuses.
pub const SHAPELESS: &str = "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\", \"zero-point\"]\ndefinition = \"Where the Hub begins, and the Wheel returns.\"\n\n[[term]]\nname = \"Hub\"\nforms = [\"Hub\"]\ndefinition = \"The first part, the Hub, and its zero point.\"\n";

/// The spec's example term, the seal's fixed vector: it seals as
/// `92e4626f94fa`.
pub const TONOS: &str = "[[term]]\nname = \"Tonos\"\nforms = [\"tonos\"]\ndefinition = \"Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"](https://iep.utm.edu/stoicmind/)).\"\nlineage = \"stoicism\"\nsealed = \"92e4626f94fa\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"2. The Stoic Theory of the Soul\"\nrung = 2\n";

/// A term of the site's own.
pub const CARRIER_SEAL: &str = "[[term]]\nname = \"Carrier seal\"\nforms = [\"carrier seal\", \"Carrier Seal\"]\ndefinition = \"The seal at the center of a dial that carries the working's compressed statement.\"\nown = true\n";

/// An entry for a face whose code is not kept yet: its facts and one
/// section, and no prayer.
pub fn unkept_entry(root: &Path, n: u32, face: &str, name: &str) {
    let dir = format!("entries/{n}-{face}");
    write(
        root,
        &format!("{dir}/entry.toml"),
        &format!("number = {n}\nname = \"{name}\"\nface = \"{face}\"\npublished = 2026-11-26\n"),
    );
    write(
        root,
        &format!("{dir}/crafting.md"),
        "Made up for the tests.\n",
    );
}

/// Adds a line to an entry's `entry.toml`, as `tags = ["made up"]`.
pub fn fact(root: &Path, entry: &str, line: &str) {
    let p = root.join(format!("entries/{entry}/entry.toml"));
    let facts = fs::read_to_string(&p).unwrap();
    fs::write(&p, format!("{facts}{line}\n")).unwrap();
}

/// Replaces `site/tags.toml` with `toml`.
pub fn words(root: &Path, toml: &str) {
    write(root, "site/tags.toml", toml);
}
