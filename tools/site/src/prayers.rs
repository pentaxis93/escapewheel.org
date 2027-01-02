//! The Escape Wheel, `wheel/`: the code of each kept face, its prayer, named by
//! its hash, and a manifest that lists them as Prayer Wheel reads it.

use std::collections::BTreeMap;
use std::fs;

use crate::entry::Entry;
use crate::tree::Tree;

/// Holds the Escape Wheel to the prayers of the entries, in their order, and to
/// nothing else.
pub fn check(tree: &mut Tree, entries: &[Entry]) {
    let faces = entries
        .iter()
        .filter_map(|entry| Some((&entry.name, entry.kept.as_ref()?)));
    let faces: Vec<_> = faces.collect();
    let lines = faces
        .iter()
        .map(|(name, face)| format!("{}  {name}\n", face.hash));
    let manifest: String = lines.collect();
    let files = faces
        .iter()
        .map(|(_, face)| (format!("{}.xml", face.hash), face.xml.as_slice()));
    let mut files: BTreeMap<String, &[u8]> = files.collect();
    files.insert("manifest".to_owned(), manifest.as_bytes());
    for (name, bytes) in &files {
        let at = format!("wheel/{name}");
        if fs::read(tree.root.join(&at)).is_ok_and(|held| held == *bytes) {
            continue;
        }
        let face = faces.iter().find(|(_, face)| name.starts_with(&face.hash));
        tree.refuse(
            at,
            match face {
                Some((_, face)) => format!("it is to be the watch face XML of faces/{}", face.name),
                None => {
                    format!("it is to list each entry's prayer in the Wheel's order:\n{manifest}")
                }
            },
        );
    }
    for name in tree.names("wheel") {
        let file = tree.root.join("wheel").join(&name).is_file();
        if file && !name.starts_with('.') && !files.contains_key(&name) {
            tree.refuse(
                format_args!("wheel/{name}"),
                "the manifest does not list it",
            );
        }
    }
}
