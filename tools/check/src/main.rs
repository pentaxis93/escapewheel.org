//! face-check's command line.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use face_check::{coverage::Coverage, gap, personal, roughmap};

const USAGE: &str = "usage:
  face-check coverage <commit> <wff-v4-coverage.md> <wff-v5-coverage.md> <wff_web src dir>
  face-check gap <tree dir with resources.json> <coverage.json>
  face-check rough-map <unzipped package dir>
  face-check log <sitting folder> <kept package name>...
  face-check face <tree dir with resources.json>
  face-check unresolved <tree dir with resources.json>
  face-check certificates <package.apk>";

fn read(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn json(v: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(v)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}

/// The tree's face XML and its string files, by its resources.json.
fn tree(dir: &Path) -> Result<(String, serde_json::Value, Vec<String>), String> {
    let map: serde_json::Value =
        serde_json::from_str(&read(&dir.join("resources.json"))?).map_err(|e| e.to_string())?;
    let xml = read(&dir.join(map["xml"].as_str().unwrap_or("watchface.xml")))?;
    let mut strings = Vec::new();
    for s in map["strings"].as_array().into_iter().flatten() {
        strings.push(read(&dir.join(s.as_str().unwrap_or("")))?);
    }
    Ok((xml, map, strings))
}

/// Every XML file under `dir`, in order.
fn xml_files(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut out = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            out.extend(xml_files(&p)?);
        } else if p.extension().is_some_and(|x| x == "xml") {
            out.push(p);
        }
    }
    Ok(out)
}

fn run(args: &[String]) -> Result<bool, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["coverage", commit, v4, v5, src] => {
            let mut c = Coverage {
                commit: commit.to_string(),
                ..Coverage::default()
            };
            c.add_document(&read(Path::new(v4))?);
            c.add_document(&read(Path::new(v5))?);
            let mut files: Vec<_> = fs::read_dir(src)
                .map_err(|e| e.to_string())?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .collect();
            files.sort();
            for f in files {
                let name = f
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if name.ends_with(".ts") && !name.contains(".test.") {
                    c.add_source(&read(&f)?);
                }
            }
            print!("{}", json(&c)?);
            Ok(true)
        }
        ["gap", dir, coverage] => {
            let c: Coverage =
                serde_json::from_str(&read(Path::new(coverage))?).map_err(|e| e.to_string())?;
            let (xml, map, _) = tree(Path::new(dir))?;
            let fonts: BTreeSet<String> = map["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|a| a["path"].as_str().is_some_and(|p| p.contains("/font")))
                .filter_map(|a| a["key"].as_str().map(str::to_string))
                .collect();
            let r = gap::check(&xml, &c, &fonts)?;
            print!("{}", json(&r)?);
            Ok(r.clear())
        }
        ["rough-map", dir] => {
            let m = roughmap::rough_map(Path::new(dir))?;
            fs::write(Path::new(dir).join("resources.json"), json(&m)?)
                .map_err(|e| e.to_string())?;
            println!("wrote {dir}/resources.json");
            Ok(true)
        }
        ["log", folder, kept @ ..] => {
            let path = Path::new(folder).join("log.txt");
            let log = read(&path)?;
            let kept: Vec<String> = kept.iter().map(|s| s.to_string()).collect();
            let foreign = personal::foreign_faces(&log, &kept);
            let masked = personal::mask_log(&log);
            fs::write(Path::new(folder).join("log.masked.txt"), &masked)
                .map_err(|e| e.to_string())?;
            println!("wrote {folder}/log.masked.txt");
            for f in &foreign {
                println!("a face the log names that is not kept: {f}");
            }
            Ok(foreign.is_empty())
        }
        ["face", dir] => {
            let (xml, map, _) = tree(Path::new(dir))?;
            let main_xml = map["xml"].as_str().unwrap_or("watchface.xml").to_string();
            let mut others = Vec::new();
            for f in xml_files(Path::new(dir))? {
                if f == Path::new(dir).join(&main_xml) {
                    continue;
                }
                let bytes = fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                if personal::is_binary_xml(&bytes) {
                    println!("binary XML, read after unpacking: {}", f.display());
                    continue;
                }
                others.push(read(&f)?);
            }
            let r = personal::face(&xml, &others)?;
            println!("complication slots: {}", r.complication_slots);
            for s in &r.personal_sources {
                println!("personal source: {s}");
            }
            for t in &r.texts {
                println!("text: {t}");
            }
            Ok(r.captures_clear())
        }
        ["unresolved", dir] => {
            let (xml, map, _) = tree(Path::new(dir))?;
            let keys = map["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a["key"].as_str().map(str::to_string))
                .collect();
            let names = roughmap::unresolved(&xml, &keys)?;
            for n in &names {
                println!("unresolved: {n}");
            }
            Ok(names.is_empty())
        }
        ["certificates", package] => {
            let bytes = fs::read(package).map_err(|e| format!("{package}: {e}"))?;
            for n in personal::package_certificates(&bytes)? {
                println!("{n}");
            }
            Ok(true)
        }
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("face-check: {e}");
            ExitCode::from(2)
        }
    }
}
