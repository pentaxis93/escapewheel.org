//! The kept face's tree and manifest, made from its package.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::arsc::{Resource, Table, Value};
use crate::axml::{self, Element};
use crate::bytes::{Result, err};
use crate::facts::Facts;
use crate::watch::Watch;
use crate::zip::Zip;

pub const WFF_VERSION: &str = "com.google.wear.watchface.format.version";

/// The kinds of resource wff_web looks up by bare name.
const KEYED: [&str; 3] = ["drawable", "font", "mipmap"];

/// Every file of a kept face, by its path inside `faces/<face>/`.
pub type Files = BTreeMap<String, Vec<u8>>;

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// What the binary manifest says of the package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageInfo {
    pub package: String,
    pub version_code: String,
    pub wff_version: String,
}

fn find_property(e: &Element, name: &str) -> Option<String> {
    if (e.name == "property" || e.name == "meta-data") && e.attr("android:name") == Some(name) {
        return e.attr("android:value").map(str::to_string);
    }
    e.elements().find_map(|c| find_property(c, name))
}

pub fn package_info(manifest: &Element) -> PackageInfo {
    PackageInfo {
        package: manifest.attr("package").unwrap_or("").to_string(),
        version_code: manifest
            .attr("android:versionCode")
            .unwrap_or("")
            .to_string(),
        wff_version: find_property(manifest, WFF_VERSION).unwrap_or_default(),
    }
}

/// The extension of a file in the package, after its name's first dot
/// (`9.png` for `seal.9.png`).
fn extension(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.split_once('.').map(|(_, ext)| ext).unwrap_or("")
}

fn asset_path(r: &Resource, source: &str) -> String {
    let ext = extension(source);
    let dir = r.config.dir(&r.kind);
    if ext.is_empty() {
        format!("face/assets/{dir}/{}", r.name)
    } else {
        format!("face/assets/{dir}/{}.{ext}", r.name)
    }
}

/// Adds a file of the tree at `path`. The path is built from the package's
/// own names, so it must stay a plain relative path inside the tree, and no
/// two of the package's files may land on it.
fn put(files: &mut Files, path: String, bytes: Vec<u8>) -> Result<()> {
    if path
        .split('/')
        .any(|c| c.is_empty() || c == "." || c == ".." || c.contains(['\\', '\0']))
    {
        return err(format!(
            "a resource's name makes the path {path:?}, which leaves the tree"
        ));
    }
    if files.insert(path.clone(), bytes).is_some() {
        return err(format!(
            "two of the package's resources would both be {path}"
        ));
    }
    Ok(())
}

/// Text for an XML attribute's value.
fn attribute(text: &str) -> String {
    string_xml(text).replace('"', "&quot;")
}

/// A string resource's text in the form strings.xml holds and wff_web reads.
fn string_xml(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out
}

/// A TOML basic string.
fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The fields only a person supplies, as a new face starts them. `thread` is
/// the casting's number on the Thread. A face kept before the Map and the
/// Thread were parted (ADR 0034) has its station's old number there instead, as
/// `number`, and keeps it.
pub fn default_person() -> toml::Table {
    let mut t = toml::Table::new();
    t.insert("name".into(), toml::Value::String(String::new()));
    t.insert("thread".into(), toml::Value::Integer(-1));
    t.insert("copy".into(), toml::Value::String(String::new()));
    t.insert(
        "configuration".into(),
        toml::Value::Table(toml::Table::new()),
    );
    t.insert("licence_fonts".into(), toml::Value::Array(Vec::new()));
    t.insert("licence_pujie".into(), toml::Value::String(String::new()));
    t.insert("licence_clear".into(), toml::Value::Boolean(false));
    // Neutral sample data for each device data source the face reads, and
    // the transition into always-on once M6 has measured it (-1 until then).
    t.insert("sample_data".into(), toml::Value::Table(toml::Table::new()));
    t.insert("ambient_transition_ms".into(), toml::Value::Integer(-1));
    t
}

/// Unpacks a package into the kept face's files: its tree and its manifest.
/// The package itself is not among them: the manifest records its SHA-256
/// and `facts`, what the Installation page states of it (ADR 0043).
pub fn unpack(package: &[u8], facts: &Facts, watch: &Watch, person: &toml::Table) -> Result<Files> {
    let zip = Zip::open(package)?;
    let table = Table::parse(&zip.read_name("resources.arsc")?)?;
    let manifest = axml::decode(&zip.read_name("AndroidManifest.xml")?, Some(&table))?;
    let info = package_info(&manifest);
    let device = watch.device();

    let mut files = Files::new();
    let mut records: Vec<(Resource, Option<String>, bool, bool)> = Vec::new();
    let mut groups: BTreeMap<(String, String), Vec<&Resource>> = BTreeMap::new();
    for r in &table.resources {
        groups
            .entry((r.kind.clone(), r.name.clone()))
            .or_default()
            .push(r);
    }

    let mut watchface: Option<Vec<u8>> = None;
    let mut keyed: Vec<(String, String)> = Vec::new();
    let mut strings: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for ((kind, name), candidates) in &groups {
        let (chosen, tied) = device.choose(candidates);
        for r in candidates {
            let selected = chosen.is_some_and(|c| std::ptr::eq(c, *r));
            let mut file = None;
            if let Value::String(source) = &r.value
                && source.starts_with("res/")
            {
                let bytes = zip.read_name(source)?;
                let path = asset_path(r, source);
                if axml::is_binary_xml(&bytes) {
                    let decoded = axml::to_xml(&axml::decode(&bytes, Some(&table))?);
                    let xml_path = format!("face/xml/{}/{}.xml", r.config.dir(kind), name);
                    put(&mut files, xml_path, decoded.into_bytes())?;
                }
                if selected && kind == "raw" && name == "watchface" {
                    watchface = Some(bytes.clone());
                }
                if selected && KEYED.contains(&kind.as_str()) {
                    keyed.push((name.clone(), path.trim_start_matches("face/").to_string()));
                }
                put(&mut files, path.clone(), bytes)?;
                file = Some(path);
            }
            if kind == "string"
                && let Value::String(text) = &r.value
            {
                strings
                    .entry(r.config.dir("values"))
                    .or_default()
                    .push((name.clone(), text.clone()));
            }
            records.push(((*r).clone(), file, selected, selected && tied));
        }
    }
    let Some(watchface) = watchface else {
        return err("the package holds no res/raw/watchface resource the watch would use");
    };
    put(&mut files, "face/watchface.xml".into(), watchface)?;

    let mut string_files = Vec::new();
    for (dir, entries) in &strings {
        let mut xml = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n");
        for (name, text) in entries {
            xml.push_str(&format!(
                "  <string name=\"{}\">{}</string>\n",
                attribute(name),
                string_xml(text)
            ));
        }
        xml.push_str("</resources>\n");
        let path = format!("res/{dir}/strings.xml");
        put(&mut files, format!("face/{path}"), xml.into_bytes())?;
        string_files.push(path);
    }

    keyed.sort();
    let resources = serde_json::json!({
        "xml": "watchface.xml",
        "assets": keyed.iter().map(|(k, p)| serde_json::json!({"key": k, "path": p})).collect::<Vec<_>>(),
        "strings": string_files,
    });
    let mut json = serde_json::to_string_pretty(&resources).or_else(|e| err(e.to_string()))?;
    json.push('\n');
    files.insert("face/resources.json".into(), json.into_bytes());

    let manifest_text = write_manifest(package, &info, facts, watch, person, &files, &records)?;
    files.insert("manifest.toml".into(), manifest_text.into_bytes());
    Ok(files)
}

/// The comment that opens a manifest: what writes it, and from what.
const HEADER: &str = "# face-code's kept face. face-unpack writes this file from the face's package\n# and the log of its copy off the watch; [person] is written by hand, and\n# face-unpack keeps it. The package is not kept: [face] records its SHA-256.\n";

fn write_manifest(
    package: &[u8],
    info: &PackageInfo,
    facts: &Facts,
    watch: &Watch,
    person: &toml::Table,
    files: &Files,
    records: &[(Resource, Option<String>, bool, bool)],
) -> Result<String> {
    let mut m = String::new();
    m.push_str(HEADER);
    m.push('\n');
    m.push_str("[face]\n");
    m.push_str(&format!("package = {}\n", q(&info.package)));
    m.push_str(&format!("version_code = {}\n", q(&info.version_code)));
    m.push_str(&format!("wff_version = {}\n", q(&facts.format)));
    m.push_str(&format!("min_sdk = {}\n", q(&facts.min_sdk.to_string())));
    m.push_str(&format!("signer = {}\n", q(&facts.signer)));
    m.push_str("watchface = \"watchface.xml\"\n");
    m.push_str(&format!("sha256 = {}\n\n", q(&sha256_hex(package))));
    m.push_str("[watch]\n");
    for (key, value) in [
        ("model", &watch.model),
        ("build", &watch.build),
        ("screen", &watch.screen),
        ("hour_format", &watch.hour_format),
        ("locale", &watch.locale),
        ("config", &watch.config),
    ] {
        m.push_str(&format!("{key} = {}\n", q(value)));
    }
    m.push('\n');
    let mut wrapper = toml::Table::new();
    wrapper.insert("person".into(), toml::Value::Table(person.clone()));
    m.push_str(&toml::to_string(&wrapper).or_else(|e| err(e.to_string()))?);
    for (path, bytes) in files {
        m.push_str(&format!(
            "\n[[file]]\npath = {}\nsha256 = {}\n",
            q(path),
            q(&sha256_hex(bytes))
        ));
    }
    for (r, file, selected, tied) in records {
        m.push_str("\n[[resource]]\n");
        m.push_str(&format!(
            "type = {}\nname = {}\nconfig = {}\n",
            q(&r.kind),
            q(&r.name),
            q(&r.config.qualifier())
        ));
        m.push_str(&format!("id = \"0x{:08x}\"\n", r.id));
        match file {
            Some(f) => m.push_str(&format!("file = {}\n", q(f))),
            None => m.push_str(&format!("value = {}\n", q(&r.value.display(None)))),
        }
        m.push_str(&format!("selected = {selected}\n"));
        if *tied {
            m.push_str("tied = true\n");
        }
    }
    Ok(m)
}

/// The [watch] and [person] tables of an existing manifest, for a re-run or
/// a check.
pub fn read_manifest(text: &str) -> Result<(Watch, toml::Table)> {
    let doc: toml::Table = text
        .parse()
        .or_else(|e: toml::de::Error| err(format!("manifest.toml: {e}")))?;
    let field = |table: &toml::Table, key: &str| {
        table
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let w = doc
        .get("watch")
        .and_then(|v| v.as_table())
        .cloned()
        .unwrap_or_default();
    let watch = Watch {
        model: field(&w, "model"),
        build: field(&w, "build"),
        screen: field(&w, "screen"),
        hour_format: field(&w, "hour_format"),
        locale: field(&w, "locale"),
        config: field(&w, "config"),
    };
    let person = doc
        .get("person")
        .and_then(|v| v.as_table())
        .cloned()
        .unwrap_or_else(default_person);
    Ok((watch, person))
}

/// The hash a manifest records of each file of the tree, by its path.
pub fn read_hashes(text: &str) -> Result<BTreeMap<String, String>> {
    let doc: toml::Table = text
        .parse()
        .or_else(|e: toml::de::Error| err(format!("manifest.toml: {e}")))?;
    let Some(files) = doc
        .get("file")
        .and_then(|v| v.as_array())
        .filter(|a| !a.is_empty())
    else {
        return err("manifest.toml: it records no [[file]] of the tree");
    };
    let mut out = BTreeMap::new();
    for file in files {
        let (Some(path), Some(hash)) = (
            file.get("path").and_then(|v| v.as_str()),
            file.get("sha256").and_then(|v| v.as_str()),
        ) else {
            return err("manifest.toml: a [[file]] without its path and sha256");
        };
        if out.insert(path.to_owned(), hash.to_owned()).is_some() {
            return err(format!("manifest.toml: it records {path} twice"));
        }
    }
    Ok(out)
}
