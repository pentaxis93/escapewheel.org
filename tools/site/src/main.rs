//! `site`: escapewheel.org's own program.
//!
//! ```text
//! site check                       the sources, before anything renders
//! site seal <name>                 the seal of the glossary term <name>
//! site sources [<lineage>]         the glossary's sources, by lineage
//! site lenses [<id>]               each lens, with the term claims and the
//!                                  destinations' claims on it
//! site render --out <dir>          the site for publishing, with its cards
//! site render --preview --out <dir>
//!                                  the site as the preview renders it, with no
//!                                  cards
//! site kept <rendering>            what the rendering loses of the addresses
//!                                  last published, as rad/pages holds them
//! site links <rendering> [<page>]  the term links of a rendering, by page
//! site crossing <record> <private file>...
//!                                  each run of eight or more words that a
//!                                  record shares with a private file; what
//!                                  it prints stays on the host
//! site preview [--port <n>] [--audio <dir>]
//!                                  the working tree with the specimen, served
//!                                  on the tailnet and loopback, and a draft's
//!                                  songs from <dir> where the site serves them
//! site publish                     canonical main's rendering, to pages
//! site song <file>                 whether a song's file is one the site may
//!                                  serve, and what its entry names it by
//! site song --served <entry>       whether the live site serves the entry's
//!                                  song as the entry says, by its hash and size
//! ```
//!
//! Run from the repository's root. Exit 0 when done, 1 when the sources or
//! the publish are at fault, 2 when it cannot run.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::process::ExitCode;

use site::git::Git;
use site::publish::{Options, keeps, publish};
use site::radicle::Rad;
use site::render::{Chromium, Mode, render};
use site::settings::{self, Settings};
use site::tree::Tree;
use site::{check, entry, glossary, insight, lens, links, preview, redirects, song, voiced};

const USAGE: &str = "usage: site check | site seal <name> | site sources [<lineage>] | site lenses [<id>] | site render [--preview] --out <dir> | site kept <rendering> | site links <rendering> [<page>] | site crossing <record> <private file>... (what it prints stays on this host) | site preview [--port <n>] [--audio <dir>] | site publish | site song <file> | site song --served <entry>";

fn settings(root: &Path) -> Result<Settings, (u8, Vec<String>)> {
    let mut tree = Tree::new(root);
    let settings = settings::load(&mut tree);
    tree.sound(settings).map_err(|problems| (1, problems))
}

fn run(args: &[String]) -> Result<Vec<String>, (u8, Vec<String>)> {
    let root = Path::new(".");
    let usage = || (2, vec![USAGE.to_owned()]);
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check"] => {
            let checked = check::check(root).map_err(|p| (1, p))?;
            voiced::check(root, &checked).map_err(|p| (1, p))?;
            let notices = checked.notices.iter();
            let mut lines: Vec<String> = notices
                .map(|notice| format!("site check: notice: {notice}"))
                .collect();
            let entries = checked.entries.len();
            lines.push(format!("site check: {entries} entries, every rule holds"));
            Ok(lines)
        }
        ["seal", name] => {
            let fail = |why: String| (1, vec![format!("site seal: {why}")]);
            let mut tree = Tree::new(root);
            let (terms, lenses) = (glossary::read(&mut tree), lens::load(&mut tree));
            tree.sound(Some(())).map_err(|p| (1, p))?;
            let term = terms.iter().find(|term| term.name == *name);
            let term = term.ok_or_else(|| fail(format!("no term is named {name}")))?;
            Ok(vec![term.seal(&lenses).map_err(fail)?])
        }
        ["sources"] | ["sources", _] => {
            let lineage = args.get(1).map(String::as_str);
            let mut tree = Tree::new(root);
            let terms = glossary::read(&mut tree);
            tree.sound(Some(())).map_err(|p| (1, p))?;
            glossary::listing(&terms, lineage)
                .map_err(|why| (1, vec![format!("site sources: {why}")]))
        }
        ["lenses"] | ["lenses", _] => {
            let id = args.get(1).map(String::as_str);
            let checked = check::check(root).map_err(|p| (1, p))?;
            lens::report(&checked.lenses, &checked.terms, &checked.destinations, id)
                .map_err(|why| (1, vec![format!("site lenses: {why}")]))
        }
        ["render", "--out", out] | ["render", "--preview", "--out", out] => {
            let mode = match args.len() {
                3 => Mode::Publication(&Chromium),
                _ => Mode::Preview,
            };
            let sources = check::check(root).map_err(|p| (1, p))?;
            render(root, &sources, Path::new(out), mode).map_err(|p| (1, p))?;
            Ok(vec![format!("site render: rendered into {out}")])
        }
        ["kept", rendering] => {
            let mut tree = Tree::new(root);
            let withdrawn = redirects::read(&mut tree).withdrawn;
            tree.sound(Some(())).map_err(|p| (1, p))?;
            let (git, pages) = (Git::new(root, &[]), "refs/remotes/rad/pages");
            keeps(&git, pages, &withdrawn, Path::new(rendering)).map_err(|p| (1, p.0))?;
            Ok(vec!["site kept: every published address holds".to_owned()])
        }
        ["links", rendering] | ["links", rendering, _] => {
            let page = args.get(2).map(String::as_str);
            links::list(Path::new(rendering), page)
                .map_err(|why| (1, vec![format!("site links: {why}")]))
        }
        ["crossing", record, private @ ..] if !private.is_empty() => {
            insight::crossing(Path::new(record), private)
                .map_err(|why| (2, vec![format!("site crossing: {why}")]))
        }
        ["preview", rest @ ..] => {
            let (port, audio) = match rest {
                [] => (8460, None),
                ["--port", n] => (n.parse().map_err(|_| usage())?, None),
                ["--audio", dir] => (8460, Some(dir)),
                ["--port", n, "--audio", dir] | ["--audio", dir, "--port", n] => {
                    (n.parse().map_err(|_| usage())?, Some(dir))
                }
                _ => return Err(usage()),
            };
            let audio = match audio {
                Some(dir) => {
                    let settings = settings(root)?;
                    Some((Path::new(dir).to_owned(), settings.audio))
                }
                None => None,
            };
            let tailnet = preview::tailnet().map_err(|e| (2, vec![e]))?;
            let listen = [
                SocketAddr::new(tailnet, port),
                SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port),
            ];
            preview::serve(root, Path::new("target/preview"), &listen, audio)
                .map_err(|e| (2, vec![e]))?;
            Ok(Vec::new())
        }
        ["song", "--served", slug] => {
            let fail = |why: String| (1, vec![format!("site song: {why}")]);
            let mut tree = Tree::new(root);
            let entry = entry::read(&mut tree, slug);
            let entry = tree.sound(entry).map_err(|p| (1, p))?;
            let line = song::served(&entry, &settings(root)?, &song::Curl).map_err(fail)?;
            Ok(vec![line])
        }
        ["song", file] => {
            let fail = |why: String| (1, vec![format!("site song: {why}")]);
            let len = std::fs::metadata(file)
                .map_err(|e| fail(format!("{file}: {e}")))?
                .len();
            song::within_ceiling(len).map_err(|why| fail(format!("{file}: {why}")))?;
            let bytes = std::fs::read(file).map_err(|e| fail(format!("{file}: {e}")))?;
            song::examine(&bytes).map_err(|why| fail(format!("{file}: {why}")))?;
            let settings = settings(root)?;
            Ok(song::lines(&bytes, &settings.audio))
        }
        ["publish"] => publish(root, &Rad::new(), &Options::live()).map_err(|p| (1, p.0)),
        _ => Err(usage()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err((code, lines)) => {
            for line in lines {
                eprintln!("{line}");
            }
            ExitCode::from(code)
        }
    }
}
