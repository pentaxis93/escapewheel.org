//! `site preview`: the working tree rendered with the specimen, served on
//! Babbie's tailnet address and on loopback, and rendered again on demand
//! when a source has changed. It never listens on a public interface.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::render::{self, Cards, Mode, NoCards};

/// The sources a preview watches: a change under any renders it again.
pub const WATCHED: [&str; 6] = [
    "entries",
    "design",
    "site",
    "wheel",
    "faces",
    "vendor/wff_web",
];

/// The newest modification time under the watched sources.
#[must_use]
pub fn newest(root: &Path) -> SystemTime {
    fn walk(path: &Path, newest: &mut SystemTime) {
        if let Ok(meta) = fs::metadata(path) {
            if let Ok(time) = meta.modified() {
                *newest = (*newest).max(time);
            }
            if meta.is_dir() {
                for item in fs::read_dir(path).into_iter().flatten().flatten() {
                    walk(&item.path(), newest);
                }
            }
        }
    }
    let mut time = SystemTime::UNIX_EPOCH;
    for rel in WATCHED {
        walk(&root.join(rel), &mut time);
    }
    time
}

/// The tailnet's IPv4 address of this machine, from `tailscale ip -4`.
///
/// # Errors
///
/// Why it could not be read.
pub fn tailnet() -> Result<IpAddr, String> {
    let out = Command::new("tailscale")
        .args(["ip", "-4"])
        .output()
        .map_err(|e| format!("cannot run tailscale: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let addr: IpAddr = text
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .parse()
        .map_err(|_| "tailscale ip -4 printed no address".to_owned())?;
    let IpAddr::V4(v4) = addr else {
        return Err("tailscale ip -4 printed no IPv4 address".to_owned());
    };
    // A tailnet address is in 100.64.0.0/10; anything else is refused, so the
    // preview never listens on a public interface by mistake.
    let [a, b, ..] = v4.octets();
    if a == 100 && (64..128).contains(&b) {
        Ok(addr)
    } else {
        Err(format!(
            "{addr} is not a tailnet address; the preview listens only on the tailnet and loopback"
        ))
    }
}

/// The content type of a file, by its extension.
#[must_use]
pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("csv") => "text/csv; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("xml") => "application/xml",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("mp3") => "audio/mpeg",
        Some("woff2") => "font/woff2",
        Some("md") => "text/markdown; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

struct State {
    root: PathBuf,
    out: PathBuf,
    /// A draft's songs, as the folder they are in and the path they are
    /// served under, which the site's settings give.
    audio: Option<(PathBuf, String)>,
    rendered: Option<SystemTime>,
    problems: Vec<String>,
}

impl State {
    fn refresh(&mut self, cards: &dyn Cards) {
        let now = newest(&self.root);
        if self.rendered.is_some_and(|t| t >= now) {
            return;
        }
        self.problems = match render::render(
            &self.root,
            &self.out,
            &Mode {
                preview: true,
                cards,
            },
        ) {
            Ok(()) => Vec::new(),
            Err(p) => p,
        };
        self.rendered = Some(now);
    }
}

/// The rendered page for an address that is not kept, served with status
/// 404 for any such address, as WeForge Pages serves it.
const MISSING: &str = "404.html";

/// How long a connection has to send its request line, in all.
const WAIT: Duration = Duration::from_secs(5);
/// The longest request line read.
const LONGEST: usize = 8192;

/// The request line, read within [`WAIT`] of the connection's start; `None`
/// when the client closes, sends more than [`LONGEST`] bytes without a line
/// feed, or is still sending when the time is up.
fn request_line(stream: &mut TcpStream) -> std::io::Result<Option<String>> {
    let deadline = Instant::now() + WAIT;
    let mut line = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        stream.set_read_timeout(Some(left))?;
        let n = match stream.read(&mut chunk) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Ok(None);
            }
            Err(e) => return Err(e),
        };
        line.extend_from_slice(&chunk[..n]);
        if let Some(end) = line.iter().position(|&b| b == b'\n') {
            if end > LONGEST {
                return Ok(None);
            }
            line.truncate(end);
            return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
        }
        if line.len() > LONGEST {
            return Ok(None);
        }
    }
}

/// The file in `dir` that `path` names, where `path` is under `at` and
/// names one `.mp3` by a name of its own: none with a `/` or `..` in it.
fn song_file(dir: &Path, at: &str, path: &str) -> Option<PathBuf> {
    let name = path.strip_prefix(at)?.strip_prefix('/')?;
    if name.contains(['/', '\\']) || name.contains("..") || !name.ends_with(".mp3") {
        return None;
    }
    Some(dir.join(name))
}

fn respond(stream: &mut TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
    // A connection that sends no request line within five seconds, or one
    // past 8 KiB, gets no answer. Each has a thread of its own.
    let Some(line) = request_line(stream)? else {
        return Ok(());
    };
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        return stream.write_all(
            b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
    }
    let path = target
        .split(['?', '#'])
        .next()
        .unwrap_or("/")
        .replace("%20", " ");
    let (out, audio, problems) = {
        let mut state = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if path.ends_with('/') || path.ends_with(".html") {
            state.refresh(&NoCards);
        }
        (
            state.out.clone(),
            state.audio.clone(),
            state.problems.clone(),
        )
    };
    if !problems.is_empty() {
        let body = format!(
            "site preview: the sources have problems\n\n{}\n",
            problems.join("\n")
        );
        let head = format!(
            "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes())?;
        return if method == "GET" {
            stream.write_all(body.as_bytes())
        } else {
            Ok(())
        };
    }
    let rel = path.trim_start_matches('/');
    let mut file = out.join(rel);
    if let Some(song) = audio
        .as_ref()
        .and_then(|(dir, at)| song_file(dir, at, &path))
    {
        file = song;
    } else if rel.contains("..") {
        file = out.join("does-not-exist");
    } else if path.ends_with('/') {
        file = file.join("index.html");
    }
    match fs::read(&file) {
        Ok(body) => {
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                content_type(&file),
                body.len()
            );
            stream.write_all(head.as_bytes())?;
            if method == "GET" {
                stream.write_all(&body)
            } else {
                Ok(())
            }
        }
        // A missing address gets the site's own page for one, as the host
        // serves it, or a bare word where the render holds none.
        Err(_) => {
            let (kind, body) = match fs::read(out.join(MISSING)) {
                Ok(page) => (content_type(Path::new(MISSING)), page),
                Err(_) => ("text/plain; charset=utf-8", b"not found\n".to_vec()),
            };
            let head = format!(
                "HTTP/1.1 404 Not Found\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes())?;
            if method == "GET" {
                stream.write_all(&body)
            } else {
                Ok(())
            }
        }
    }
}

/// Serves the preview of `root`, rendered into `out`, on every address in
/// `listen` until the process is stopped. Each address must be loopback or
/// on the tailnet. With `audio`, a folder and the path under which the
/// site serves a song, a `.mp3` of the folder is served there.
///
/// # Errors
///
/// An address it may not or cannot listen on.
pub fn serve(
    root: &Path,
    out: &Path,
    listen: &[SocketAddr],
    audio: Option<(PathBuf, String)>,
) -> Result<(), String> {
    for addr in listen {
        let ip = addr.ip();
        let tailnet = matches!(ip, IpAddr::V4(v4) if v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1]));
        if !(ip.is_loopback() || tailnet) {
            return Err(format!(
                "{addr}: the preview listens only on loopback and the tailnet"
            ));
        }
    }
    let state = Arc::new(Mutex::new(State {
        root: root.to_owned(),
        out: out.to_owned(),
        audio,
        rendered: None,
        problems: Vec::new(),
    }));
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .refresh(&NoCards);
    let mut handles = Vec::new();
    for addr in listen {
        let listener = TcpListener::bind(addr).map_err(|e| format!("{addr}: {e}"))?;
        println!("site preview: serving http://{addr}/");
        let state = Arc::clone(&state);
        handles.push(thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let state = Arc::clone(&state);
                thread::spawn(move || {
                    let mut stream = stream;
                    let _ = respond(&mut stream, &state);
                });
            }
        }));
    }
    for handle in handles {
        let _ = handle.join();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// A preview of an already rendered `out`, for an empty `root`, served on
    /// a loopback port of its own; its address.
    fn served(root: &Path, out: &Path) -> SocketAddr {
        served_with(root, out, None)
    }

    /// The same, with the draft's audio folder and the setting's path, as
    /// `--audio <dir>` gives them.
    fn served_with(root: &Path, out: &Path, audio: Option<(PathBuf, String)>) -> SocketAddr {
        let state = Arc::new(Mutex::new(State {
            root: root.to_owned(),
            out: out.to_owned(),
            audio,
            // Newer than any source of an empty root, so nothing renders.
            rendered: Some(SystemTime::now()),
            problems: Vec::new(),
        }));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let state = Arc::clone(&state);
                thread::spawn(move || {
                    let mut stream = stream;
                    let _ = respond(&mut stream, &state);
                });
            }
        });
        addr
    }

    fn ask(addr: SocketAddr, request: &[u8]) -> String {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.write_all(request).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        String::from_utf8_lossy(&answer).into_owned()
    }

    fn site() -> (tempfile::TempDir, SocketAddr) {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        fs::create_dir_all(out.join("colophon")).unwrap();
        fs::write(out.join("index.html"), "home").unwrap();
        fs::write(out.join("colophon/index.html"), "colophon").unwrap();
        fs::write(dir.path().join("secret"), "secret").unwrap();
        fs::create_dir(dir.path().join("root")).unwrap();
        let addr = served(&dir.path().join("root"), &out);
        (dir, addr)
    }

    #[test]
    fn csv_is_served_with_its_media_type() {
        let (dir, addr) = site();
        fs::write(dir.path().join("out/data.csv"), "a,b\n").unwrap();
        let answer = ask(addr, b"GET /data.csv HTTP/1.1\r\n\r\n");
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(
            answer.contains("Content-Type: text/csv; charset=utf-8\r\n"),
            "{answer}"
        );
    }

    #[test]
    fn pages_are_served() {
        let (_dir, addr) = site();
        let home = ask(addr, b"GET / HTTP/1.1\r\n\r\n");
        assert!(
            home.starts_with("HTTP/1.1 200") && home.ends_with("home"),
            "{home}"
        );
        let colophon = ask(addr, b"GET /colophon/?x=1 HTTP/1.1\r\n\r\n");
        assert!(colophon.ends_with("colophon"), "{colophon}");
    }

    #[test]
    fn a_missing_address_gets_the_sites_own_page_with_status_404() {
        let (dir, addr) = site();
        // With no such page in the render, a bare word.
        let bare = ask(addr, b"GET /nowhere/ HTTP/1.1\r\n\r\n");
        assert!(
            bare.starts_with("HTTP/1.1 404") && bare.ends_with("\r\n\r\nnot found\n"),
            "{bare}"
        );
        fs::write(dir.path().join("out/404.html"), "<h1>Not here</h1>").unwrap();
        for target in ["/nowhere/", "/nowhere", "/colophon/none.png", "/../secret"] {
            let answer = ask(addr, format!("GET {target} HTTP/1.1\r\n\r\n").as_bytes());
            assert!(
                answer.starts_with("HTTP/1.1 404 Not Found\r\n")
                    && answer.contains("Content-Type: text/html; charset=utf-8\r\n")
                    && answer.contains("Content-Length: 17\r\n")
                    && answer.ends_with("\r\n\r\n<h1>Not here</h1>"),
                "{target}: {answer}"
            );
        }
        let head = ask(addr, b"HEAD /nowhere/ HTTP/1.1\r\n\r\n");
        assert!(
            head.starts_with("HTTP/1.1 404") && head.ends_with("\r\n\r\n"),
            "{head}"
        );
        // The page itself, asked for by name, is a page like any other.
        assert!(ask(addr, b"GET /404.html HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 200"));
    }

    #[test]
    fn only_reads_are_answered() {
        let (_dir, addr) = site();
        assert!(ask(addr, b"POST / HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
        let head = ask(addr, b"HEAD / HTTP/1.1\r\n\r\n");
        assert!(
            head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"),
            "{head}"
        );
    }

    #[test]
    fn nothing_outside_the_render_is_served() {
        let (_dir, addr) = site();
        for target in [
            "/../secret",
            "/%2e%2e/secret",
            "//etc/passwd",
            "/..%2fsecret",
        ] {
            let answer = ask(addr, format!("GET {target} HTTP/1.1\r\n\r\n").as_bytes());
            assert!(answer.starts_with("HTTP/1.1 404"), "{target}: {answer}");
        }
    }

    #[test]
    fn a_line_past_8_kib_gets_no_answer() {
        let (_dir, addr) = site();
        let long = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(LONGEST));
        assert_eq!(ask(addr, long.as_bytes()), "");
    }

    #[test]
    fn a_client_that_trickles_is_cut_off_at_five_seconds() {
        let (_dir, addr) = site();
        let mut stream = TcpStream::connect(addr).unwrap();
        let start = Instant::now();
        let mut answer = Vec::new();
        for byte in b"GET / HTTP/1.1" {
            if stream.write_all(&[*byte]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(500));
            if start.elapsed() > WAIT + Duration::from_secs(2) {
                break;
            }
        }
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let _ = stream.read_to_end(&mut answer);
        assert!(answer.is_empty(), "{}", String::from_utf8_lossy(&answer));
        assert!(start.elapsed() < WAIT + Duration::from_secs(4));
    }

    /// A site with a folder of audio beside it, holding `x.mp3`; the
    /// preview's address with `--audio` given, and without.
    fn songful() -> (tempfile::TempDir, SocketAddr, SocketAddr) {
        let (dir, without) = site();
        let audio = dir.path().join("songs");
        fs::create_dir(&audio).unwrap();
        fs::write(audio.join("x.mp3"), b"song bytes").unwrap();
        fs::write(dir.path().join("site.toml"), "secret").unwrap();
        let with = served_with(
            &dir.path().join("root"),
            &dir.path().join("out"),
            Some((audio, "/audio".to_owned())),
        );
        (dir, with, without)
    }

    #[test]
    fn a_drafts_song_is_served_from_the_audio_folder() {
        let (_dir, with, _without) = songful();
        let answer = ask(with, b"GET /audio/x.mp3 HTTP/1.1\r\n\r\n");
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(answer.contains("Content-Type: audio/mpeg\r\n"), "{answer}");
        assert!(answer.ends_with("\r\n\r\nsong bytes"), "{answer:?}");
        assert_eq!(content_type(Path::new("x.mp3")), "audio/mpeg");
        assert_eq!(
            content_type(Path::new("data.csv")),
            "text/csv; charset=utf-8"
        );
    }

    #[test]
    fn the_audio_folder_serves_no_name_that_leaves_it() {
        let (_dir, with, _without) = songful();
        for target in [
            "/audio/../site.toml",
            "/audio/..%2fsite.toml",
            "/audio/%2e%2e/site.toml",
            "/audio/sub/x.mp3",
            "/audio/x.txt",
            "/audio/missing.mp3",
        ] {
            let answer = ask(with, format!("GET {target} HTTP/1.1\r\n\r\n").as_bytes());
            assert!(answer.starts_with("HTTP/1.1 404"), "{target}: {answer}");
            assert!(!answer.contains("secret"), "{target}: {answer}");
        }
    }

    #[test]
    fn without_an_audio_folder_the_audio_path_is_the_sites_404() {
        let (_dir, _with, without) = songful();
        let answer = ask(without, b"GET /audio/x.mp3 HTTP/1.1\r\n\r\n");
        assert!(answer.starts_with("HTTP/1.1 404"), "{answer}");
    }
}
