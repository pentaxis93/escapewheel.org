//! face-measure's command line. Paths are from the repository's root, which
//! is the working directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use face_measure::compare::{Comparer, TOLERANCE};
use face_measure::face::FaceXml;
use face_measure::measures::{self, Capture};
use face_measure::render::Browser;
use face_measure::{image::Image, sitting};

const USAGE: &str = "usage (from the repository's root):
  face-measure stills <tree> <manifest.toml> <sitting folder> <out dir>
  face-measure recording <tree> <manifest.toml> <frames dir> <fps> <sitting folder> <out dir>

The recording's browser frames go into <out dir>/recording-frames/, for the
side-by-side clip.";

fn read(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn size(manifest: &str, face: &FaceXml) -> (u32, u32) {
    let doc: toml::Table = manifest.parse().unwrap_or_default();
    let screen = doc
        .get("watch")
        .and_then(|w| w.get("screen"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let parsed = screen.split_whitespace().find_map(|w| {
        w.trim_end_matches(';')
            .split_once('x')
            .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
    });
    parsed.unwrap_or((face.width, face.height))
}

struct Setup {
    face: FaceXml,
    browser: Browser,
    cmp: Comparer,
    width: u32,
    height: u32,
}

fn setup(tree: &str, manifest_path: &str, folder: &Path, out: &Path) -> Result<Setup, String> {
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let map: serde_json::Value =
        serde_json::from_str(&read(&Path::new(tree).join("resources.json"))?)
            .map_err(|e| e.to_string())?;
    let xml = read(&Path::new(tree).join(map["xml"].as_str().unwrap_or("watchface.xml")))?;
    let face = FaceXml::parse(&xml)?;
    let manifest = read(Path::new(manifest_path))?;
    let log_path = folder.join("log.txt");
    let log = if log_path.exists() {
        read(&log_path)?
    } else {
        String::new()
    };
    let settings = sitting::settings(&manifest, &log)?;
    let (width, height) = size(&manifest, &face);
    let scratch = out.join("scratch");
    fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let browser = Browser::start(&root, tree, width, height, settings, &scratch)?;
    Ok(Setup {
        face,
        browser,
        cmp: Comparer::new(width as usize, height as usize),
        width,
        height,
    })
}

fn write_json(path: &Path, v: &serde_json::Value) -> Result<(), String> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    s.push('\n');
    fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

fn finish(out: &Path) {
    let _ = fs::remove_dir_all(out.join("scratch"));
}

fn run(args: &[String]) -> Result<bool, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["stills", tree, manifest, folder, out] => {
            let out = Path::new(out);
            let folder = Path::new(folder);
            let mut s = setup(tree, manifest, folder, out)?;
            let events_path = folder.join("stills/events.txt");
            let events = if events_path.exists() {
                sitting::events(&read(&events_path)?)
            } else {
                Default::default()
            };
            // A dense still is in always-on between the dense run's two moves.
            let dense_ambient = |t: f64| {
                events.get("dense-sleep-after").is_some_and(|&a| t >= a)
                    && events.get("dense-wakeup-before").is_none_or(|&w| t < w)
            };
            let mut captures = Vec::new();
            for (name, before, after) in sitting::stamps(&read(&folder.join("stills/stamps.txt"))?)
            {
                let path = folder.join(format!("stills/{name}.png"));
                if !path.exists() {
                    continue;
                }
                let image = Image::read(&path)?;
                if (image.width as u32, image.height as u32) != (s.width, s.height) {
                    return Err(format!(
                        "{name} is {}x{}, not the watch's {}x{}",
                        image.width, image.height, s.width, s.height
                    ));
                }
                let ambient = name.starts_with("ambient-")
                    || (name.starts_with("dense-") && dense_ambient((before + after) / 2.0));
                captures.push(Capture {
                    ambient,
                    name,
                    image,
                    bracket: (before, after),
                });
            }
            let result =
                measures::stills(&mut s.browser, &mut s.cmp, &s.face, &captures, &events, out)?;
            write_json(
                &out.join("measures-stills.json"),
                &serde_json::json!({
                    "chromium": s.browser.chromium,
                    "tolerance_delta_e": TOLERANCE,
                    "moving": s.face.moving,
                    "animations": s.face.animations,
                    "palette": s.face.palette,
                    "settings": s.browser.settings,
                    "measures": result,
                }),
            )?;
            finish(out);
            Ok(true)
        }
        ["recording", tree, manifest, frames_dir, fps, folder, out] => {
            let out = Path::new(out);
            let mut s = setup(tree, manifest, Path::new(folder), out)?;
            let fps: f64 = fps
                .parse()
                .map_err(|_| format!("not a frame rate: {fps}"))?;
            let mut frames: Vec<PathBuf> = fs::read_dir(frames_dir)
                .map_err(|e| format!("{frames_dir}: {e}"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "png"))
                .collect();
            frames.sort();
            let events = sitting::events(&read(&Path::new(folder).join("stills/events.txt"))?);
            let browser_frames = out.join("recording-frames");
            fs::create_dir_all(&browser_frames).map_err(|e| e.to_string())?;
            let result = measures::recording(
                &mut s.browser,
                &mut s.cmp,
                &s.face,
                &frames,
                fps,
                &events,
                &browser_frames,
            )?;
            write_json(
                &out.join("measures-recording.json"),
                &serde_json::json!({"chromium": s.browser.chromium, "recording": result}),
            )?;
            finish(out);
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
            eprintln!("face-measure: {e}");
            ExitCode::from(2)
        }
    }
}
