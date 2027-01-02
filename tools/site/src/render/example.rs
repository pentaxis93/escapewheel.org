//! A small site for the tests of the render's parts: this repository's own
//! templates and settings, with the workings a test gives it.

use std::path::Path;

use face_unpack::facts::Facts;

use super::Site;
use crate::check::check;
use crate::entry::Entry;
use crate::face::Face;
use crate::wheel::{ApartFace, Part};

/// A face of the Wheel, cast at `thread`.
pub(super) fn face(thread: u32, name: &str) -> Entry {
    let mut entry = entry(thread, name, &format!("face = \"{name}\""));
    entry.kept = Some(Face {
        name: name.to_owned(),
        watchface: "watchface.xml".to_owned(),
        size: (450, 450),
        sample: serde_json::Value::Null,
        hash: String::new(),
        xml: Vec::new(),
        package: Facts {
            min_sdk: 36,
            format: "4".to_owned(),
            signer: String::new(),
        },
        reads: Vec::new(),
    });
    entry
}

/// A song cast at `thread` that answers the face cast at `of`.
pub(super) fn answer(thread: u32, name: &str, of: u32, face: &str) -> Entry {
    let mut entry = entry(thread, name, &format!("answers = \"{face}\""));
    entry.answered = Some(Box::new(self::face(of, face)));
    entry
}

fn entry(thread: u32, name: &str, kind: &str) -> Entry {
    let written = format!(
        "thread = {thread}\nname = \"{name}\"\n{kind}\nline = \"A quiet moment.\"\npublished = 2026-11-26\n"
    );
    let mut entry: Entry = toml::from_str(&written).unwrap();
    name.clone_into(&mut entry.slug);
    entry
}

/// The site of these workings, with the made-up Hub, and its faces with no
/// station under `heading`. `active` is whether the first sequence has its page.
pub(super) fn site(mut entries: Vec<Entry>, heading: &str, active: bool) -> Site<'static> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut checked = check(root).unwrap();
    checked.first_sequence = active.then(String::new);
    checked.apart =
        toml::from_str(include_str!("../../../test/chord/site/wheel/apart.toml")).unwrap();
    heading.clone_into(&mut checked.apart.heading);
    for entry in &mut entries {
        let of = |apart: &&ApartFace| entry.face() == Some(apart.face.as_str());
        entry.apart = checked.apart.faces.iter().find(of).cloned();
    }
    entries.sort_by_key(|entry| entry.apart.is_some());
    checked.entries = entries;
    let hub = include_str!("../../../test/chord/site/wheel/0-hub.toml");
    let mut hub: Part = toml::from_str(hub).unwrap();
    "hub".clone_into(&mut hub.slug);
    checked.parts = vec![hub];
    Site::new(root, Box::leak(Box::new(checked))).unwrap()
}
