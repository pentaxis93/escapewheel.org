//! The kept face's tree and manifest, made from its package.

use std::collections::BTreeMap;
use std::io::{Cursor, Read as _};

use sha2::{Digest, Sha256};
use toml::{Table, Value};

use crate::axml::{self, escape};
use crate::{arsc, facts};

/// The kinds of resource wff_web looks up by bare name.
const KEYED: [&str; 3] = ["drawable", "font", "mipmap"];

/// Files by their paths: a kept face's, inside `faces/<face>/`, or a
/// package's.
pub type Files = BTreeMap<String, Vec<u8>>;

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Every file a package holds, each whole by its checksum and no longer than
/// the package says.
fn held(package: &[u8]) -> Result<Files, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(package)).map_err(|e| e.to_string())?;
    // The reader shows one of two files with the same name. This finds both.
    zip.validate_header_consistency()
        .map_err(|e| e.to_string())?;
    let mut files = Files::new();
    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().map_err(|e| e.to_string())?.into_owned();
        // A directory's own entry holds nothing.
        if name.ends_with('/') {
            continue;
        }
        let size = file.size();
        let mut bytes = Vec::new();
        file.take(size + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{name}: {e}"))?;
        if bytes.len() as u64 != size {
            return Err(format!("{name} has the wrong size"));
        }
        files.insert(name, bytes);
    }
    Ok(files)
}

fn file<'a>(held: &'a Files, name: &str) -> Result<&'a [u8], String> {
    held.get(name)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("the package holds no {name}"))
}

/// Adds a file of the tree at `path`. The path is built from the package's
/// own names, so it must stay a plain relative path inside the tree, and no
/// two of the package's files may land on it.
fn put(files: &mut Files, path: String, bytes: Vec<u8>) -> Result<(), String> {
    if path
        .split('/')
        .any(|c| matches!(c, "" | "." | "..") || c.contains(['\\', '\0']))
    {
        return Err(format!(
            "a resource's name makes the path {path:?}, which leaves the tree"
        ));
    }
    if files.contains_key(&path) {
        return Err(format!(
            "two of the package's resources would both be {path}"
        ));
    }
    files.insert(path, bytes);
    Ok(())
}

/// Text as strings.xml holds it and wff_web reads it.
fn string_xml(text: &str) -> String {
    escape(&text.replace('\'', "\\'").replace('\n', "\\n"))
}

/// A TOML string.
fn q(s: &str) -> String {
    Value::from(s).to_string()
}

/// What the manifest records of the watch: each key, and the words that open
/// its line in the sitting's log. The log's times and the watch's time zone
/// stay in the log.
const WATCH: [(&str, &str); 6] = [
    ("model", "model: "),
    ("build", "build: "),
    ("screen", "screen: "),
    ("hour_format", "12/24-hour setting: "),
    ("locale", "locale: "),
    ("config", "config: "),
];

/// The watch as the sitting's log records it, for the manifest's `[watch]`.
pub fn watch(log: &str) -> Table {
    let lines = || log.lines().filter_map(|l| Some(l.split_once(' ')?.1));
    WATCH
        .iter()
        .map(|(key, opening)| {
            let text = lines().find_map(|l| l.strip_prefix(opening));
            ((*key).to_owned(), Value::from(text.unwrap_or("")))
        })
        .collect()
}

/// The fields only a person supplies, as a new face starts them. `thread` is
/// the casting's number on the Thread. A face kept before the Map and the
/// Thread were parted (ADR 0034) has its station's old number there instead, as
/// `number`, and keeps it.
pub fn new_person() -> Table {
    toml::toml! {
        name = ""
        thread = -1
        copy = ""
        configuration = {}
        licence_fonts = []
        licence_pujie = ""
        licence_clear = false
        sample_data = {}
        ambient_transition_ms = -1
    }
}

/// Unpacks a package into its name and the kept face's files: its tree and its
/// manifest.
/// The package itself is not among them: the manifest records its SHA-256
/// and what the Installation page states of it (ADR 0043).
pub fn unpack(package: &[u8], watch: &Table, person: &Table) -> Result<(String, Files), String> {
    let held = held(package)?;
    let resources = arsc::resources(file(&held, "resources.arsc")?)
        .map_err(|e| format!("resources.arsc: {e}"))?;
    let declared = axml::decode(file(&held, "AndroidManifest.xml")?, &resources)
        .map_err(|e| format!("AndroidManifest.xml: {e}"))?;
    let facts = facts::read(package, &held, &declared)?;
    let name = declared.attr("package").unwrap_or("").to_owned();

    let mut files = Files::new();
    let mut assets = Vec::new();
    let mut strings = String::new();
    let mut records = String::new();
    for r in &resources {
        let (kind, name) = (&r.kind, &r.name);
        let record = if r.value.starts_with("res/") {
            let bytes = file(&held, &r.value)?;
            if axml::is_binary_xml(bytes) {
                let root = axml::decode(bytes, &resources).map_err(|e| format!("{name}: {e}"))?;
                let path = format!("face/xml/{kind}/{name}.xml");
                put(&mut files, path, axml::to_xml(&root).into_bytes())?;
            }
            // The name's extension starts at its first dot, as `9.png`.
            let source = r.value.rsplit('/').next().unwrap_or_default();
            let extension = source.find('.').map_or("", |dot| &source[dot..]);
            let path = format!("assets/{kind}/{name}{extension}");
            if KEYED.contains(&kind.as_str()) {
                assets.push((name, path.clone()));
            }
            let path = format!("face/{path}");
            put(&mut files, path.clone(), bytes.to_vec())?;
            format!("file = {}", q(&path))
        } else {
            if kind == "string" {
                strings.push_str(&format!(
                    "  <string name=\"{}\">{}</string>\n",
                    string_xml(name),
                    string_xml(&r.value)
                ));
            }
            format!("value = {}", q(&r.value))
        };
        // Every resource stands in the default configuration, which the watch
        // selects; the manifests kept before this was the rule say so too.
        records.push_str(&format!(
            "\n[[resource]]\ntype = {}\nname = {}\nconfig = \"\"\nid = \"0x{:08x}\"\n{record}\nselected = true\n",
            q(kind),
            q(name),
            r.id
        ));
    }
    let xml = files
        .get("face/assets/raw/watchface.xml")
        .ok_or("the package holds no res/raw/watchface.xml")?
        .clone();
    put(&mut files, "face/watchface.xml".into(), xml)?;
    let strings =
        format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n{strings}</resources>\n");
    let path = "face/res/values/strings.xml";
    put(&mut files, path.into(), strings.into_bytes())?;
    assets.sort();
    let assets: Vec<_> = assets
        .iter()
        .map(|(key, path)| serde_json::json!({"key": key, "path": path}))
        .collect();
    let map = serde_json::json!({
        "xml": "watchface.xml",
        "assets": assets,
        "strings": ["res/values/strings.xml"],
    });
    let map = format!("{map:#}\n");
    put(&mut files, "face/resources.json".into(), map.into_bytes())?;

    let mut manifest = format!(
        "\
# face-code's kept face. face-unpack writes this file from the face's package
# and the log of its copy off the watch; [person] is written by hand, and
# face-unpack keeps it. The package is not kept: [face] records its SHA-256.

[face]
package = {}
version_code = {}
wff_version = {}
min_sdk = \"{}\"
signer = {}
watchface = \"watchface.xml\"
sha256 = \"{}\"

[watch]
",
        q(&name),
        q(declared.attr("android:versionCode").unwrap_or("")),
        q(&facts.format),
        facts.min_sdk,
        q(&facts.signer),
        sha256_hex(package),
    );
    for (key, _) in WATCH {
        let text = watch.get(key).and_then(Value::as_str).unwrap_or("");
        manifest.push_str(&format!("{key} = {}\n", q(text)));
    }
    let person = Table::from_iter([("person".to_owned(), Value::Table(person.clone()))]);
    manifest.push_str(&format!("\n{person}"));
    for (path, bytes) in &files {
        let hash = sha256_hex(bytes);
        manifest.push_str(&format!(
            "\n[[file]]\npath = {}\nsha256 = \"{hash}\"\n",
            q(path)
        ));
    }
    manifest.push_str(&records);
    files.insert("manifest.toml".into(), manifest.into_bytes());
    Ok((name, files))
}
