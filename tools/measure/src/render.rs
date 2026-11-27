//! Browser frames, drawn by tools/frames/render.mjs in the pinned headless
//! Chromium, one request per line.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde::Serialize;

use crate::image::Image;

/// The watch's settings a drawing needs, from the kept face's manifest: its
/// time zone, 12/24-hour setting and locale; the face's user configuration;
/// the neutral sample data for each device data source; and the measured
/// transition into always-on, when M6 has measured it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Settings {
    pub tz: String,
    pub h24: u8,
    pub locale: String,
    pub config: serde_json::Value,
    pub data: serde_json::Value,
    pub atd: Option<i64>,
}

fn is_empty(v: &serde_json::Value) -> bool {
    v.is_null() || v.as_object().is_some_and(|o| o.is_empty())
}

#[derive(Debug, Clone, Serialize)]
struct Request<'a> {
    out: &'a str,
    t: i64,
    elapsed: i64,
    ambient: u8,
    #[serde(skip_serializing_if = "String::is_empty")]
    tz: String,
    h24: u8,
    #[serde(skip_serializing_if = "String::is_empty")]
    locale: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    atd: Option<i64>,
    #[serde(skip_serializing_if = "is_empty")]
    config: &'a serde_json::Value,
    #[serde(skip_serializing_if = "is_empty")]
    data: &'a serde_json::Value,
    remove: &'a [usize],
    #[serde(rename = "onlyAnimation", skip_serializing_if = "Option::is_none")]
    only_animation: Option<usize>,
}

/// One frame to draw.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frame {
    pub t: f64,
    pub elapsed: f64,
    pub ambient: bool,
    pub remove: Vec<usize>,
    pub only_animation: Option<usize>,
}

/// Anything that draws frames: the browser, or a test's stand-in.
pub trait Draw {
    fn draw(&mut self, frame: &Frame) -> Result<Image, String>;
}

pub struct Browser {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    scratch: PathBuf,
    count: u64,
    pub settings: Settings,
    pub chromium: String,
}

impl Browser {
    /// Starts the renderer from the repository root `root` for the tree at
    /// `tree` (a path from the root), drawing at `width` × `height`.
    pub fn start(
        root: &Path,
        tree: &str,
        width: u32,
        height: u32,
        settings: Settings,
        scratch: &Path,
    ) -> Result<Browser, String> {
        let mut child = Command::new("node")
            .arg(root.join("tools/frames/render.mjs"))
            .args([tree, &width.to_string(), &height.to_string()])
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("node tools/frames/render.mjs: {e}"))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let mut stdout = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        let mut line = String::new();
        stdout.read_line(&mut line).map_err(|e| e.to_string())?;
        let ready: serde_json::Value =
            serde_json::from_str(&line).map_err(|e| format!("the renderer said {line:?}: {e}"))?;
        if ready["ready"] != true {
            return Err(format!("the renderer did not start: {line}"));
        }
        Ok(Browser {
            child,
            stdin,
            stdout,
            scratch: scratch.to_path_buf(),
            count: 0,
            settings,
            chromium: ready["chromium"].as_str().unwrap_or("").to_string(),
        })
    }

    /// Draws a frame into `out` and reads it back.
    pub fn draw_to(&mut self, frame: &Frame, out: &Path) -> Result<Image, String> {
        let out_str = out.to_string_lossy();
        let req = Request {
            out: &out_str,
            t: frame.t.round() as i64,
            elapsed: frame.elapsed.round() as i64,
            ambient: frame.ambient as u8,
            tz: self.settings.tz.clone(),
            h24: self.settings.h24,
            locale: self.settings.locale.clone(),
            atd: self.settings.atd,
            config: &self.settings.config,
            data: &self.settings.data,
            remove: &frame.remove,
            only_animation: frame.only_animation,
        };
        let mut line = serde_json::to_string(&req).map_err(|e| e.to_string())?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .map_err(|e| e.to_string())?;
        self.stdin.flush().map_err(|e| e.to_string())?;
        let mut answer = String::new();
        self.stdout
            .read_line(&mut answer)
            .map_err(|e| e.to_string())?;
        let a: serde_json::Value = serde_json::from_str(&answer)
            .map_err(|e| format!("the renderer said {answer:?}: {e}"))?;
        if a["ok"] != true {
            return Err(format!("the renderer failed: {}", a["error"]));
        }
        Image::read(out)
    }
}

impl Draw for Browser {
    fn draw(&mut self, frame: &Frame) -> Result<Image, String> {
        self.count += 1;
        let out = self.scratch.join(format!("frame-{}.png", self.count % 4));
        self.draw_to(frame, &out)
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
