//! face-check's command line.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use face_check::{gap, personal};

const USAGE: &str = "usage:
  face-check face <the kept face's face/>
  face-check gap <the kept face's face/> <coverage.json>
  face-check coverage <commit> <wff_web src dir>";

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every file under `dir`, in order.
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(at)? {
        let path = entry.map_err(at)?.path();
        if path.is_dir() {
            out.extend(files(&path)?);
        } else {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// Every image and font the tree carries, as `image: seal`.
fn carried(tree: &Path) -> Result<std::collections::BTreeSet<String>, String> {
    let map: serde_json::Value =
        serde_json::from_str(&read(&tree.join("resources.json"))?).map_err(|e| e.to_string())?;
    let assets = map["assets"].as_array().into_iter().flatten();
    Ok(assets
        .filter_map(|a| {
            let font = a["path"].as_str()?.starts_with("assets/font/");
            let kind = if font { "font" } else { "image" };
            Some(format!("{kind}: {}", a["key"].as_str()?))
        })
        .collect())
}

/// True when nothing found holds the face back.
fn run(args: &[&str]) -> Result<bool, String> {
    match args {
        ["face", tree] => {
            let mut report = personal::Report::default();
            for path in files(Path::new(tree))? {
                // Binary XML is kept beside its decoded form, in `xml/`.
                let binary = || fs::read(&path).is_ok_and(|b| b.starts_with(&[3, 0]));
                if path.extension().is_some_and(|x| x == "xml") && !binary() {
                    let at = |e| format!("{}: {e}", path.display());
                    report.read(&read(&path)?).map_err(at)?;
                }
            }
            println!("complication slots: {}", report.complication_slots);
            for source in &report.sources {
                println!("personal source: {source}");
            }
            for text in &report.texts {
                println!("text: {text}");
            }
            Ok(report.captures_clear())
        }
        ["gap", tree, coverage] => {
            let tree = Path::new(tree);
            let coverage = serde_json::from_str(&read(Path::new(coverage))?)
                .map_err(|e| format!("{coverage}: {e}"))?;
            let xml = read(&tree.join("watchface.xml"))?;
            let report = gap::check(&xml, &coverage, &carried(tree)?)?;
            for gap in &report.gaps {
                println!("gap: {gap}");
            }
            for note in &report.notes {
                println!("{note}");
            }
            Ok(report.gaps.is_empty())
        }
        ["coverage", commit, source] => {
            let mut coverage = gap::Coverage {
                commit: (*commit).to_owned(),
                ..Default::default()
            };
            for path in files(Path::new(source))? {
                let name = path.to_string_lossy();
                if name.ends_with(".ts") && !name.contains(".test.") {
                    coverage.add_source(&read(&path)?);
                }
            }
            let json = serde_json::to_string_pretty(&coverage).map_err(|e| e.to_string())?;
            println!("{json}");
            Ok(true)
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("face-check: {e}");
            ExitCode::from(2)
        }
    }
}
