//! `site`: escapewheel.org's own program.
//!
//! ```text
//! site check                       the sources, before anything renders
//! site seal <name>                 the seal of the glossary term <name>
//! site sources [<lineage>]         the glossary's sources, by lineage
//! site lenses [<id>]               each lens, with the term claims and the
//!                                  destinations' claims on it
//! site library [<shelf>] [--rendered <dir>]
//! site library --station <domain>#<anchor> [--rendered <dir>]
//!                                  the library's shelves, or one station's
//!                                  passages, and the library's weight in a
//!                                  rendering
//! site render --out <dir>          the site for publishing, with its cards
//! site render --preview --out <dir>
//!                                  the site as the preview renders it, with no
//!                                  cards
//! site links <rendering> [<page>]  the term links of a rendering, by page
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

use site::publish::{Options, publish};
use site::radicle::Rad;
use site::render::{Chromium, Mode, NoCards, render};
use site::{check, destination, glossary, library, links, preview, song, source};

const USAGE: &str = "usage: site check | site seal <name> | site sources [<lineage>] | site lenses [<id>] | site library [<shelf>] [--rendered <dir>] | site library --station <domain>#<anchor> [--rendered <dir>] | site render [--preview] --out <dir> | site links <rendering> [<page>] | site preview [--port <n>] [--audio <dir>] | site publish | site song <file> | site song --served <entry>";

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
            let checked = check::check(root);
            let mut problems = check::voice(root);
            match checked {
                Ok(checked) if problems.is_empty() => {
                    let mut lines: Vec<_> = checked
                        .notices
                        .iter()
                        .map(|notice| format!("site check: notice: {notice}"))
                        .collect();
                    lines.push(format!(
                        "site check: {} entries, every rule holds",
                        checked.entries.len()
                    ));
                    Ok(lines)
                }
                Ok(_) => Err((1, problems)),
                Err(mut found) => {
                    found.append(&mut problems);
                    Err((1, found))
                }
            }
        }
        ["seal", name] => {
            let terms = source::glossary(root).map_err(|e| (1, vec![e]))?;
            let fail = |why: String| (1, vec![format!("site seal: {why}")]);
            let term = terms
                .iter()
                .find(|term| term.name == *name)
                .ok_or_else(|| fail(format!("no term is named {name}")))?;
            if term.own == Some(true) {
                return Err(fail(format!("{name} is the site's own and takes no seal")));
            }
            let lenses = match check::vocabulary(root) {
                (Some(lenses), problems) if problems.is_empty() => lenses,
                (_, problems) => return Err((1, problems)),
            };
            let seal = glossary::seal(term, &lenses)
                .map_err(fail)?
                .ok_or_else(|| fail(format!("{name} has no lineage")))?;
            Ok(vec![seal])
        }
        ["sources"] | ["sources", _] => {
            let lineage = args.get(1).map(String::as_str);
            let terms = source::glossary(root).map_err(|e| (1, vec![e]))?;
            glossary::sources(&terms, lineage)
                .map_err(|why| (1, vec![format!("site sources: {why}")]))
        }
        ["lenses"] | ["lenses", _] => {
            let id = args.get(1).map(String::as_str);
            let checked = check::check(root).map_err(|problems| (1, problems))?;
            destination::lens_report(&checked.lenses, &checked.terms, &checked.destinations, id)
                .map_err(|why| (1, vec![format!("site lenses: {why}")]))
        }
        ["library", rest @ ..] => {
            // A word that begins with a hyphen is a flag, never a value.
            let value = |word: &str| !word.starts_with('-');
            let (filter, rendered) = match rest {
                [filter @ .., "--rendered", dir] if value(dir) => (filter, Some(Path::new(*dir))),
                _ => (rest, None),
            };
            let ask = match filter {
                [] => library::Ask::Shelves(None),
                [shelf] if value(shelf) => library::Ask::Shelves(Some(shelf)),
                ["--station", key] if value(key) => library::Ask::Station(key),
                _ => return Err(usage()),
            };
            library::report(root, ask, rendered).map_err(|p| (1, p))
        }
        ["render", "--out", out] => {
            let cards = Chromium {
                root: root.to_owned(),
            };
            render(
                root,
                Path::new(out),
                &Mode {
                    preview: false,
                    cards: &cards,
                },
            )
            .map_err(|p| (1, p))?;
            Ok(vec![format!("site render: rendered into {out}")])
        }
        ["render", "--preview", "--out", out] => {
            render(
                root,
                Path::new(out),
                &Mode {
                    preview: true,
                    cards: &NoCards,
                },
            )
            .map_err(|p| (1, p))?;
            Ok(vec![format!("site render: rendered into {out}")])
        }
        ["links", rendering] | ["links", rendering, _] => {
            let page = args.get(2).map(String::as_str);
            links::list(Path::new(rendering), page)
                .map_err(|why| (1, vec![format!("site links: {why}")]))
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
                    let settings = source::settings(root).map_err(|e| (1, vec![e]))?;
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
            let settings = source::settings(root).map_err(|e| (1, vec![e]))?;
            let (entries, _) = source::entries(root);
            let entry = entries
                .iter()
                .find(|entry| entry.slug == *slug)
                .ok_or_else(|| fail(format!("entries/{slug}: no such entry")))?;
            let line = song::served(entry, &settings, &song::Curl).map_err(fail)?;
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
            let settings = source::settings(root).map_err(|e| (1, vec![e]))?;
            Ok(song::lines(&bytes, &settings.audio))
        }
        ["publish"] => {
            let lines = publish(root, &Rad::new(), &Options::live(root)).map_err(|p| (1, p.0))?;
            Ok(lines)
        }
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
