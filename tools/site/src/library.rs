//! The Wheel's library of source texts (ADR 0044).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, Tag, TagEnd};
use serde::Deserialize;
use toml::value::Datetime;

use crate::check::{date, https};
use crate::markdown;
use crate::source::{Term, anchor, one_line};

/// The Library's page and the texts it leads to.
#[derive(Debug, Default)]
pub struct Library {
    pub copy: String,
    pub html: String,
    pub(crate) shelves: Vec<Shelf>,
    pub texts: Vec<Text>,
}

#[derive(Debug, Clone)]
pub struct Shelf {
    pub id: String,
    pub name: String,
}

impl Library {
    /// The shelf of the pass or the Apex headed `group`.
    #[must_use]
    pub fn shelf(&self, group: &str) -> Option<&Shelf> {
        let id = anchor(group);
        self.shelves.iter().find(|shelf| shelf.id == id)
    }
}

impl Shelf {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/library/#{}", self.id)
    }
}

#[derive(Debug)]
pub struct Text {
    pub name: String,
    /// The first shelf that links it.
    pub shelf: Shelf,
    pub record: Record,
    pub words: String,
    pub html: String,
    pub figures: Vec<(String, Vec<u8>)>,
}

/// `text.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub title: String,
    pub author: String,
    pub translator: Option<String>,
    pub edition: String,
    pub source: String,
    /// What of the edition is held, and what it was read against.
    pub held: String,
    pub license: License,
    pub credit: Option<String>,
    /// The facts the license finding rests on, and its day.
    pub basis: String,
    pub checked: Datetime,
    /// The addresses at which the glossary cites this edition.
    #[serde(default)]
    pub cited_as: Vec<String>,
}

/// The licenses that open the library to a text's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum License {
    #[serde(rename = "public-domain")]
    PublicDomain,
    #[serde(rename = "cc0")]
    Cc0,
    #[serde(rename = "cc-by-4.0")]
    CcBy,
    #[serde(rename = "cc-by-sa-4.0")]
    CcBySa,
}

impl License {
    fn named(self) -> &'static str {
        match self {
            License::PublicDomain => "Public domain",
            License::Cc0 => "[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)",
            License::CcBy => "[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)",
            License::CcBySa => "[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)",
        }
    }
}

/// Reads the library under `root`, with every problem in it. What is
/// committed is public for good, so a file that no sound record accounts for
/// is refused, whatever it is.
#[must_use]
pub fn load(root: &Path) -> (Library, Vec<String>) {
    let mut problems = Vec::new();
    let copy = match fs::read_to_string(root.join("site/copy/library.md")) {
        Ok(copy) => copy,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            problems.push(format!("site/copy/library.md: {e}"));
            String::new()
        }
    };
    let events = markdown::reading(&copy, false).unwrap_or_else(|e| {
        problems.push(format!("site/copy/library.md: {e}"));
        Vec::new()
    });
    let (shelves, places) = shelves(&events);
    let mut texts = Vec::new();
    let mut files = BTreeSet::new();
    match inventory(&root.join("library"), &mut files, false) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => problems.push(format!("library: {e}")),
        _ => {}
    }
    let shown = |path: &Path| {
        path.strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string()
    };
    let texts_dir = root.join("library/texts");
    for (name, shelf) in places {
        let dir = texts_dir.join(name);
        match text(&dir, name, &shelves[shelf], &mut files) {
            Ok(text) => texts.push(text),
            Err(e) => problems.push(format!("{}: {e}", shown(&dir))),
        }
    }
    problems.extend(files.iter().map(|path| {
        format!(
            "{}: the library holds a listed text's record, its words, and the PNG files they place, and nothing else",
            shown(path)
        )
    }));
    let library = Library {
        html: markdown::event_html(events),
        copy,
        shelves,
        texts,
    };
    (library, problems)
}

/// The shelves of the Library's page, and each text it links under one, by
/// its address, in order.
fn shelves<'a>(events: &'a [Event<'_>]) -> (Vec<Shelf>, Vec<(&'a str, usize)>) {
    let (mut shelves, mut places) = (Vec::new(), Vec::new());
    let mut seen = BTreeSet::new();
    let mut shelf = None;
    let mut heading = false;
    for event in events {
        match event {
            Event::Start(Tag::Heading { id, .. }) => {
                heading = true;
                shelf = id.as_ref().map(|id| {
                    shelves.push(Shelf {
                        id: id.to_string(),
                        name: String::new(),
                    });
                    shelves.len() - 1
                });
            }
            Event::Text(words) | Event::Code(words) if heading => {
                if let Some(i) = shelf {
                    shelves[i].name.push_str(words);
                }
            }
            Event::End(TagEnd::Heading(_)) => heading = false,
            Event::Start(Tag::Link { dest_url, .. }) if !heading => {
                if let Some(i) = shelf
                    && let Some(name) = dest_url
                        .split('#')
                        .next()
                        .and_then(|path| path.strip_prefix("/library/")?.strip_suffix('/'))
                        .filter(|name| route_name(name))
                    && seen.insert(name)
                {
                    places.push((name, i));
                }
            }
            _ => {}
        }
    }
    (shelves, places)
}

/// Every non-directory path at or below `path`, and directories when requested. No link is followed.
pub(crate) fn inventory(
    path: &Path,
    found: &mut BTreeSet<PathBuf>,
    directories: bool,
) -> io::Result<()> {
    if !fs::symlink_metadata(path)?.is_dir() {
        found.insert(path.to_owned());
        return Ok(());
    }
    if directories {
        found.insert(path.to_owned());
    }
    for item in fs::read_dir(path)? {
        inventory(&item?.path(), found, directories)?;
    }
    Ok(())
}

/// The text in `dir`, on its shelf. Each file its record accounts for is
/// taken out of `files`.
fn text(
    dir: &Path,
    name: &str,
    shelf: &Shelf,
    files: &mut BTreeSet<PathBuf>,
) -> Result<Text, String> {
    let mut take = |name: &str| {
        let path = dir.join(name);
        if !files.contains(&path) || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return Err(format!("{name} is no file here"));
        }
        let bytes = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        files.remove(&path);
        Ok(bytes)
    };
    let utf8 = |name: &str, bytes| String::from_utf8(bytes).map_err(|e| format!("{name}: {e}"));
    let record: Record = toml::from_str(&utf8("text.toml", take("text.toml")?)?)
        .map_err(|e| format!("text.toml: {}", one_line(&e.to_string())))?;
    if [
        &record.title,
        &record.author,
        &record.edition,
        &record.source,
        &record.held,
        &record.basis,
    ]
    .into_iter()
    .chain(&record.translator)
    .chain(&record.credit)
    .any(|field| field.trim().is_empty())
    {
        return Err("text.toml: a field is blank".to_owned());
    }
    if record.credit.is_some() != matches!(record.license, License::CcBy | License::CcBySa) {
        return Err("text.toml: cc-by and cc-by-sa give a credit, and no other does".to_owned());
    }
    if date(&record.checked).is_none() || !https(&record.source) {
        return Err("text.toml: checked is a date and source is an HTTPS address".to_owned());
    }
    let words = utf8("text.md", take("text.md")?)?;
    let events = markdown::reading(&words, true).map_err(|e| format!("text.md: {e}"))?;
    let assets = format!("/assets/library/{name}/");
    let mut figures = Vec::new();
    let images: BTreeSet<&str> = events
        .iter()
        .filter_map(|event| match event {
            Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.as_ref()),
            _ => None,
        })
        .collect();
    for url in images {
        let file = url
            .strip_prefix(&assets)
            .filter(|file| file.strip_suffix(".png").is_some_and(route_name))
            .ok_or_else(|| format!("{url} is no file here"))?;
        let bytes = take(file)?;
        whole_png(&bytes).map_err(|e| format!("{file}: {e}"))?;
        figures.push((file.to_owned(), bytes));
    }
    Ok(Text {
        name: name.to_owned(),
        shelf: shelf.clone(),
        record,
        html: markdown::event_html(events),
        words,
        figures,
    })
}

fn route_name(name: &str) -> bool {
    name.is_ascii() && !name.is_empty() && anchor(name) == name
}

/// That `bytes` are one PNG with nothing after it, where a page cut down in
/// place can keep what was cut, and with nothing in it but the picture: a
/// scan's own notes can carry a name or a place.
pub(crate) fn whole_png(bytes: &[u8]) -> Result<(), String> {
    let mut at = Cursor::new(bytes);
    let mut reader = png::Decoder::new(&mut at)
        .read_info()
        .map_err(|e| e.to_string())?;
    while reader.next_row().map_err(|e| e.to_string())?.is_some() {}
    reader.finish().map_err(|e| e.to_string())?;
    drop(reader);
    if at.position() != bytes.len() as u64 {
        return Err("it holds bytes after its end".to_owned());
    }
    let mut chunk = 8;
    while let Some(&[a, b, c, d, ref kind @ ..]) = bytes.get(chunk..chunk + 8) {
        if !matches!(kind, b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND") {
            let kind = String::from_utf8_lossy(kind);
            return Err(format!("its {kind} chunk is no part of the picture"));
        }
        chunk += 12 + u32::from_be_bytes([a, b, c, d]) as usize;
    }
    Ok(())
}

impl Text {
    /// Its page's address.
    #[must_use]
    pub fn path(&self) -> String {
        format!("/library/{}/", self.name)
    }

    /// The edition and license finding that stand around its words.
    #[must_use]
    pub fn notes(&self) -> [String; 2] {
        let r = &self.record;
        let translator = r
            .translator
            .as_ref()
            .map_or_else(String::new, |name| format!(", translated by {name}"));
        let credit = r
            .credit
            .as_ref()
            .map_or_else(String::new, |credit| format!(" {credit}"));
        [
            format!(
                "{}{translator}. {}\n\n{}.{credit} {} [The source](<{}>)",
                r.author,
                r.edition,
                r.license.named(),
                r.held,
                r.source
            ),
            format!("The license was checked on {}. {}\n", r.checked, r.basis),
        ]
    }
}

/// Links to the texts that `term`'s recorded sources are, in Markdown, or
/// nothing where the library holds none.
#[must_use]
pub fn holds(library: &Library, term: &Term) -> String {
    let links: Vec<String> = library
        .texts
        .iter()
        .filter(|text| {
            let cited = &text.record.cited_as;
            term.sources
                .iter()
                .any(|source| cited.contains(&source.url))
        })
        .map(|text| format!("[{}]({})", text.record.title, text.path()))
        .collect();
    if links.is_empty() {
        String::new()
    } else {
        format!("In the library: {}\n", links.join(", "))
    }
}
