//! A rough resource map for the fast gate's first look, made from a plain
//! unzip before the unpacker exists: each image and font keyed by its file's
//! name, the nodpi file first, then the default, then the first in order.
//! Every face XML the package offers is listed, the default first. The
//! unpacker's map replaces it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const KEYED: [&str; 3] = ["drawable", "font", "mipmap"];

fn rank(dir: &str) -> (u8, String) {
    let r = if dir.contains("-nodpi") {
        0
    } else if !dir.contains('-') {
        1
    } else {
        2
    };
    (r, dir.to_string())
}

/// The map, as resources.json holds it, for the unzipped package at `root`.
pub fn rough_map(root: &Path) -> Result<serde_json::Value, String> {
    let res = root.join("res");
    let mut chosen: BTreeMap<String, (u8, String, String)> = BTreeMap::new();
    let mut dirs: Vec<_> = fs::read_dir(&res)
        .map_err(|e| format!("{}: {e}", res.display()))?
        .filter_map(|e| e.ok())
        .collect();
    dirs.sort_by_key(|e| e.file_name());
    for d in dirs {
        let dir = d.file_name().to_string_lossy().to_string();
        let kind = dir.split('-').next().unwrap_or("");
        if !KEYED.contains(&kind) {
            continue;
        }
        let mut files: Vec<_> = fs::read_dir(d.path())
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .collect();
        files.sort_by_key(|e| e.file_name());
        for f in files {
            let file = f.file_name().to_string_lossy().to_string();
            let key = file.split('.').next().unwrap_or(&file).to_string();
            let (r, sort) = rank(&dir);
            let path = format!("res/{dir}/{file}");
            let better = match chosen.get(&key) {
                None => true,
                Some((cr, cs, _)) => (r, &sort) < (*cr, cs),
            };
            if better {
                chosen.insert(key, (r, sort, path));
            }
        }
    }
    let assets: Vec<serde_json::Value> = chosen
        .into_iter()
        .map(|(k, (_, _, p))| serde_json::json!({"key": k, "path": p}))
        .collect();
    let mut faces: Vec<(u8, String)> = Vec::new();
    for d in fs::read_dir(&res)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
    {
        let dir = d.file_name().to_string_lossy().to_string();
        if (dir == "raw" || dir.starts_with("raw-")) && d.path().join("watchface.xml").exists() {
            faces.push((rank(&dir).0.min(1), format!("res/{dir}/watchface.xml")));
        }
    }
    faces.sort_by_key(|(r, p)| (u8::from(*r != 1), p.clone()));
    let xml = faces
        .first()
        .map(|(_, p)| p.clone())
        .ok_or("the package holds no res/raw*/watchface.xml")?;
    let candidates: Vec<String> = faces.into_iter().map(|(_, p)| p).collect();
    Ok(
        serde_json::json!({"xml": xml, "xml_candidates": candidates, "assets": assets, "strings": []}),
    )
}

/// Every image and font the face's XML names that the map's keys do not
/// resolve: before the gate clears, each must be resolved or named.
pub fn unresolved(xml: &str, keys: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| format!("the face's XML does not parse: {e}"))?;
    let mut out = BTreeSet::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        for a in node.attributes() {
            let name = match a.name() {
                "resource" | "defaultImageResource" | "thumbnail" => {
                    a.value().trim_start_matches("@drawable/")
                }
                "family" if node.has_tag_name("Font") => {
                    let f = a.value().trim_start_matches("@font/");
                    if crate::gap::system_font(f) {
                        continue;
                    }
                    f
                }
                _ => continue,
            };
            if !name.is_empty() && !name.starts_with('[') && !keys.contains(name) {
                out.insert(name.to_string());
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::rough_map;
    use std::fs;

    #[test]
    fn nodpi_wins_then_the_default() {
        let dir = tempfile::tempdir().unwrap();
        for p in [
            "res/drawable/seal.png",
            "res/drawable-nodpi-v4/seal.png",
            "res/drawable-xhdpi-v4/ink.png",
            "res/font/salt.ttf",
            "res/raw/watchface.xml",
        ] {
            let f = dir.path().join(p);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, b"x").unwrap();
        }
        let map = rough_map(dir.path()).unwrap();
        assert_eq!(
            map["assets"],
            serde_json::json!([
                {"key": "ink", "path": "res/drawable-xhdpi-v4/ink.png"},
                {"key": "salt", "path": "res/font/salt.ttf"},
                {"key": "seal", "path": "res/drawable-nodpi-v4/seal.png"},
            ])
        );
        assert_eq!(map["xml"], "res/raw/watchface.xml");
        assert_eq!(
            map["xml_candidates"],
            serde_json::json!(["res/raw/watchface.xml"])
        );
    }

    #[test]
    fn names_the_map_does_not_resolve_are_listed() {
        let keys: std::collections::BTreeSet<String> = ["seal".to_string()].into();
        let xml = r#"<WatchFace><Scene><PartImage resource="seal"/><PartImage resource="@drawable/ink"/><PartText><Font family="salt"/><Font family="sans-serif"/></PartText></Scene></WatchFace>"#;
        let names: Vec<String> = super::unresolved(xml, &keys).unwrap().into_iter().collect();
        assert_eq!(names, ["ink", "salt"]);
    }
}
