//! `site preview`: the working tree rendered with the specimen, served on
//! Babbie's tailnet address and on loopback, and rendered again on demand
//! when a source has changed. It never listens on a public interface.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::check;
use crate::render::{self, Mode};

/// The sources a preview watches: a change under any renders it again.
const WATCHED: [&str; 7] = [
    "design",
    "entries",
    "faces",
    "library",
    "site",
    "vendor/wff_web",
    "wheel",
];

/// The newest modification time at or under `path`.
fn newest(path: &Path) -> Option<SystemTime> {
    let under = fs::read_dir(path).into_iter().flatten().flatten();
    let under = under.filter_map(|item| newest(&item.path()));
    under
        .chain(fs::metadata(path).and_then(|meta| meta.modified()))
        .max()
}

/// Whether an address is one this host answers its tailnet by, in
/// 100.64.0.0/10.
fn on_tailnet(ip: IpAddr) -> bool {
    matches!(ip, IpAddr::V4(v4) if v4.octets()[0] == 100 && v4.octets()[1] & 0xC0 == 64)
}

/// The tailnet's IPv4 address of this machine, from `tailscale ip -4`.
///
/// # Errors
///
/// Why it could not be read.
pub fn tailnet() -> Result<IpAddr, String> {
    let out = Command::new("tailscale").args(["ip", "-4"]).output();
    let out = out.map_err(|e| format!("cannot run tailscale: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let ip = text
        .lines()
        .next()
        .and_then(|line| line.trim().parse().ok());
    ip.ok_or_else(|| "tailscale ip -4 printed no address".to_owned())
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

/// A preview of the sources at `root`, rendered into `out`.
struct Preview {
    root: PathBuf,
    out: PathBuf,
    /// A draft's songs: the folder they are in, and the path the site serves a
    /// song under.
    audio: Option<(PathBuf, String)>,
    /// The newest source when it was last rendered, and the problems it had.
    rendered: Mutex<(Option<SystemTime>, Vec<String>)>,
}

impl Preview {
    /// Renders again where a source has changed, and gives the problems.
    fn problems(&self) -> Vec<String> {
        let mut rendered = self.rendered.lock().unwrap_or_else(PoisonError::into_inner);
        let now = WATCHED
            .iter()
            .filter_map(|rel| newest(&self.root.join(rel)))
            .max();
        if rendered.0 < now {
            let problems = check::check(&self.root)
                .and_then(|sources| render::render(&self.root, &sources, &self.out, Mode::Preview));
            let problems = problems.err();
            *rendered = (now, problems.unwrap_or_default());
        }
        rendered.1.clone()
    }

    /// The file an address names: a page, an asset, or a draft's song. None
    /// leads out of the folder it is in.
    fn file(&self, path: &str) -> Option<PathBuf> {
        let song = self.audio.as_ref().and_then(|(dir, at)| {
            let name = path.strip_prefix(at)?.strip_prefix('/')?;
            (name.ends_with(".mp3") && !name.contains('/')).then(|| dir.join(name))
        });
        let page = || {
            let file = self.out.join(path.trim_start_matches('/'));
            if path.ends_with('/') {
                file.join("index.html")
            } else {
                file
            }
        };
        (!path.contains("..")).then(|| song.unwrap_or_else(page))
    }

    fn answer(&self, path: &str) -> (&str, &str, Vec<u8>) {
        const PLAIN: &str = "text/plain; charset=utf-8";
        let problems = self.problems();
        if !problems.is_empty() {
            let body = format!(
                "site preview: the sources have problems\n\n{}\n",
                problems.join("\n")
            );
            return ("500 Internal Server Error", PLAIN, body.into_bytes());
        }
        if let Some(file) = self.file(path)
            && let Ok(body) = fs::read(&file)
        {
            return ("200 OK", content_type(&file), body);
        }
        // The host serves the site's own page for a missing address.
        match fs::read(self.out.join("404.html")) {
            Ok(page) => ("404 Not Found", "text/html; charset=utf-8", page),
            Err(_) => ("404 Not Found", PLAIN, b"not found\n".to_vec()),
        }
    }

    fn respond(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut line = String::new();
        BufReader::new((&*stream).take(8192)).read_line(&mut line)?;
        let mut words = line.split(' ');
        let (method, target) = (
            words.next().unwrap_or_default(),
            words.next().unwrap_or("/"),
        );
        let path = target
            .split(['?', '#'])
            .next()
            .unwrap_or("/")
            .replace("%20", " ");
        let (status, kind, body) = match method {
            "GET" | "HEAD" => self.answer(&path),
            _ => ("405 Method Not Allowed", "text/plain", Vec::new()),
        };
        write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        )?;
        if method == "GET" {
            stream.write_all(&body)
        } else {
            Ok(())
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
    let mut listeners = Vec::new();
    for addr in listen {
        if !addr.ip().is_loopback() && !on_tailnet(addr.ip()) {
            return Err(format!(
                "{addr}: the preview listens only on loopback and the tailnet"
            ));
        }
        listeners.push(TcpListener::bind(addr).map_err(|e| format!("{addr}: {e}"))?);
        println!("site preview: serving http://{addr}/");
    }
    let preview = Preview {
        root: root.to_owned(),
        out: out.to_owned(),
        audio,
        rendered: Mutex::default(),
    };
    preview.problems();
    thread::scope(|scope| {
        for listener in &listeners {
            scope.spawn(|| {
                for mut stream in listener.incoming().flatten() {
                    let preview = &preview;
                    scope.spawn(move || preview.respond(&mut stream));
                }
            });
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// What a preview of a small rendering answers, with a folder of songs.
    fn answers(request: &str) -> String {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in [
            ("out/index.html", "home"),
            ("out/colophon/index.html", "colophon"),
            ("out/404.html", "not here"),
            ("out/data.csv", "a,b"),
            ("songs/x.mp3", "song"),
            ("songs/x.txt", "secret"),
            ("secret", "secret"),
        ] {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let preview = Preview {
            root: dir.path().join("none"),
            out: dir.path().join("out"),
            audio: Some((dir.path().join("songs"), "/audio".to_owned())),
            rendered: Mutex::default(),
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        write!(client, "{request} HTTP/1.1\r\n").unwrap();
        preview.respond(&mut listener.accept().unwrap().0).unwrap();
        let mut answer = String::new();
        client.read_to_string(&mut answer).unwrap();
        answer
    }

    #[test]
    fn a_reader_gets_each_file_with_its_type_and_nothing_else() {
        for (request, status, kind, body) in [
            ("GET /", "200 OK", "text/html; charset=utf-8", "home"),
            ("HEAD /", "200 OK", "text/html; charset=utf-8", ""),
            (
                "GET /colophon/?x=1",
                "200 OK",
                "text/html; charset=utf-8",
                "colophon",
            ),
            ("GET /data.csv", "200 OK", "text/csv; charset=utf-8", "a,b"),
            ("GET /audio/x.mp3", "200 OK", "audio/mpeg", "song"),
            ("POST /", "405 Method Not Allowed", "text/plain", ""),
        ] {
            let answer = answers(request);
            assert!(
                answer.starts_with(&format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\n")),
                "{answer}"
            );
            assert!(answer.ends_with(&format!("\r\n\r\n{body}")), "{answer}");
        }
        for missing in [
            "/nowhere",
            "/../secret",
            "/%2e%2e/secret",
            "//etc/passwd",
            "/audio/../secret",
            "/audio/..%2fx.txt",
            "/audio/sub/x.mp3",
            "/audio/x.txt",
        ] {
            let answer = answers(&format!("GET {missing}"));
            assert!(
                answer.starts_with("HTTP/1.1 404") && answer.ends_with("\r\n\r\nnot here"),
                "{missing}: {answer}"
            );
        }
    }

    #[test]
    fn it_listens_on_no_public_address() {
        for (ip, may) in [
            ("100.64.0.1", true),
            ("100.127.0.1", true),
            ("100.128.0.1", false),
            ("192.0.2.1", false),
        ] {
            assert_eq!(on_tailnet(ip.parse().unwrap()), may, "{ip}");
        }
        let public = ["192.0.2.1:0".parse().unwrap()];
        assert!(serve(Path::new("."), Path::new("out"), &public, None).is_err());
    }
}
