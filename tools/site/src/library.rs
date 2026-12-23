//! The Wheel's library of source texts: `library/`, read and checked once for
//! the check, the render, and the report (ADR 0044). `docs/site.md` gives its
//! files and their rules.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use toml::value::Datetime;
use url::Url;

use crate::assets;
use crate::check::date;
use crate::markdown::{self, Reading};
use crate::source::{Part, Station, one_line, sha256};

/// The library's directory, from the repository's root.
pub const DIR: &str = "library";
const SHELVES: &str = "library/shelves.toml";
/// Where a rendering's manifest names the library's figures.
const FIGURES: &str = "assets/library/";
const RECORD: &str = "text.toml";
const WORDS: &str = "text.md";
/// The most a reading text's Markdown may weigh: one page.
const WORDS_LIMIT: u64 = 256 * 1024;
/// The name of the Hub's set group that holds the Apex, which is no pass.
const APEX: &str = "The apex";

/// The library as the check read it.
#[derive(Debug, Default)]
pub struct Library {
    /// The shelves, in the order their file lists them.
    pub shelves: Vec<Shelf>,
    /// Each text, by its directory's name.
    pub texts: BTreeMap<String, Text>,
    /// The pages of the site that cite each text, by the text's name, each
    /// address once. [`Library::cite`] fills it.
    pub rests: BTreeMap<String, Vec<Rest>>,
}

/// What on the site cites a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Citer {
    /// A domain's telling, or the layers on its page.
    Domain,
    Seed,
    /// A pass's own text.
    Pass,
    Station,
    Term,
    Entry,
    Essay,
    /// Another page of the site's copy.
    Page,
}

/// A place on the site that cites a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rest {
    pub citer: Citer,
    pub name: String,
    /// Its page's address, with the fragment where it has one.
    pub path: String,
}

/// A link or a recorded source in the site's sources.
#[derive(Debug, Clone)]
pub struct Citation {
    /// Where it is written, as a problem names it.
    pub at: String,
    pub url: String,
    /// A recorded source's `cite`; a link in prose has none.
    pub cite: Option<String>,
    /// What shows it, where a page does and its lists name it.
    pub shown: Option<Rest>,
}

impl Library {
    /// Whether there is no library: no shelf and no text.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.shelves.is_empty() && self.texts.is_empty()
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShelvesFile {
    #[serde(default, rename = "shelf")]
    shelves: Vec<Shelf>,
}

/// One shelf: the texts one unit rests on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelf {
    /// Its address, `/library/shelves/<id>/`.
    pub id: String,
    pub unit: Unit,
    /// A pass shelf's domain, by its slug.
    pub domain: Option<String>,
    /// A pass shelf's pass, by the name its domain's file writes.
    pub pass: Option<String>,
    /// One plain line on what it holds.
    pub line: String,
    #[serde(default, rename = "text")]
    pub texts: Vec<Listed>,
}

/// What a shelf serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Apex,
    Pass,
    /// The general reference, tied to no pass.
    Reference,
}

/// A text as a shelf lists it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listed {
    /// The text's directory.
    pub text: String,
    /// What the text gives this shelf's unit.
    pub line: String,
}

/// One text: its record and, where it is held, its words.
#[derive(Debug)]
pub struct Text {
    pub record: Record,
    /// The reading text, where the text is held.
    pub words: Option<String>,
    /// The reading text's headings and figures, as the check read them.
    pub reading: Reading,
}

/// `text.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub title: String,
    pub author: String,
    pub translator: Option<String>,
    /// The printing, stated whole.
    pub edition: String,
    /// The year the edition was published.
    pub year: u16,
    /// Anchors withdrawn, never to be used again.
    #[serde(default)]
    pub retired: Vec<String>,
    pub source: Option<Origin>,
    #[serde(default)]
    pub cited_as: Vec<CitedAs>,
    pub license: License,
    /// What the reading text is, where the text is held.
    pub text: Option<Held>,
    #[serde(default, rename = "figure")]
    pub figures: Vec<Figure>,
    #[serde(default, rename = "passage")]
    pub passages: Vec<Passage>,
}

/// Where a text's bytes came from.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    /// The page a reader opens.
    pub url: Option<String>,
    #[serde(default, rename = "file")]
    pub files: Vec<Fetched>,
}

/// One file as it was fetched, which is not kept.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetched {
    pub from: String,
    pub fetched: Datetime,
    pub sha256: String,
    pub bytes: u64,
    pub what: Option<String>,
}

/// An address at which the site cites this edition of the text.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CitedAs {
    /// An address, or the beginning of one.
    pub url: String,
    /// Words a recorded source's `cite` must contain.
    pub cite: Option<String>,
}

/// The license finding made at import.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct License {
    pub status: Status,
    pub basis: String,
    pub checked: Datetime,
    pub version: Option<String>,
    pub url: Option<String>,
    pub credit: Option<String>,
    pub until: Option<Datetime>,
}

/// The closed list of license findings: the first four open a shelf to a
/// text's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    PublicDomain,
    Cc0,
    CcBy,
    CcBySa,
    NotOpen,
}

impl Status {
    /// As a record writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Status::PublicDomain => "public-domain",
            Status::Cc0 => "cc0",
            Status::CcBy => "cc-by",
            Status::CcBySa => "cc-by-sa",
            Status::NotOpen => "not-open",
        }
    }

    /// Whether the license asks for its version, its deed, and a credit.
    #[must_use]
    pub fn attributed(self) -> bool {
        matches!(self, Status::CcBy | Status::CcBySa)
    }
}

/// `[text]`: what a held text's reading text is.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    pub file: String,
    pub sha256: String,
    pub checked: ReadAgainst,
    pub extent: String,
    pub omitted: Option<String>,
    pub note: Option<String>,
}

/// What a reading text was read against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadAgainst {
    PageImages,
    KeyedTranscription,
    Unverified,
}

impl ReadAgainst {
    /// As a record writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ReadAgainst::PageImages => "page-images",
            ReadAgainst::KeyedTranscription => "keyed-transcription",
            ReadAgainst::Unverified => "unverified",
        }
    }
}

/// A figure cut from a page image, which words cannot carry.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    pub file: String,
    pub sha256: String,
    pub alt: String,
    pub caption: String,
}

/// A place the Wheel rests on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passage {
    /// A held text's anchor.
    pub at: Option<String>,
    /// The anchor the passage ends at, where it runs on.
    pub to: Option<String>,
    pub cite: String,
    pub line: String,
    /// A locator's external address of the place.
    pub url: Option<String>,
    /// The stations it bears on, each as `<domain>#<anchor>`.
    #[serde(default)]
    pub stations: Vec<String>,
}

/// Where a passage of the text `name` is found: a held text's address on the
/// site, and a locator's reference with its external address where it has one.
fn place(name: &str, passage: &Passage) -> String {
    let cite = &passage.cite;
    match (&passage.at, &passage.url) {
        (Some(at), _) => {
            let to = passage
                .to
                .as_ref()
                .map_or_else(String::new, |to| format!(" to #{to}"));
            format!("/{DIR}/{name}/#{at}{to}  {cite}")
        }
        (None, Some(url)) => format!("{name}, {cite}  {url}"),
        (None, None) => format!("{name}, {cite}"),
    }
}

/// Reads the library under `root`, with every rule it breaks. The passes a
/// shelf may name are those of `parts`.
#[must_use]
pub fn load(root: &Path, parts: &[Part]) -> (Library, Vec<String>) {
    let mut library = Library::default();
    let mut problems = Vec::new();
    let top = root.join(DIR);
    match fs::symlink_metadata(&top).map(|meta| Kind::of(meta.file_type())) {
        Ok(Kind::Dir) => {}
        Ok(Kind::Link) => {
            problems.push(format!("{DIR}: a symbolic link is not read"));
            return (library, problems);
        }
        Ok(_) => {
            problems.push(format!("{DIR}: is not a directory"));
            return (library, problems);
        }
        Err(e) if e.kind() == ErrorKind::NotFound => return (library, problems),
        Err(e) => {
            problems.push(format!("{DIR}: {e}"));
            return (library, problems);
        }
    }

    let mut shelves = None;
    // Every text the tree holds, whether or not its record reads.
    let mut names = BTreeSet::new();
    for (name, path, kind) in children(&top, DIR, &mut problems) {
        let at = format!("{DIR}/{name}");
        match (name.as_str(), kind) {
            (_, Kind::Link) => problems.push(format!("{at}: a symbolic link is not read")),
            ("shelves.toml", Kind::File) => shelves = Some(path),
            ("texts", Kind::Dir) => {
                texts(&path, parts, &mut names, &mut library.texts, &mut problems);
            }
            ("tables", Kind::Dir) => {
                for (child, path, kind) in children(&path, &at, &mut problems) {
                    for leaf in leaves(&path, format!("{at}/{child}"), kind, &mut problems) {
                        problems.push(closed(&leaf));
                    }
                }
            }
            ("tables", _) => problems.push(closed(&at)),
            _ => {
                for leaf in leaves(&path, at, kind, &mut problems) {
                    problems.push(format!("{leaf}: the library holds no such file"));
                }
            }
        }
    }

    let file = match shelves {
        Some(path) => fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| toml::from_str::<ShelvesFile>(&t).map_err(|e| one_line(&e.to_string())))
            .map_err(|e| problems.push(format!("{SHELVES}: {e}")))
            .ok(),
        None => {
            if !names.is_empty() {
                problems.push(format!(
                    "{SHELVES}: is missing, and the library holds texts"
                ));
            }
            Some(ShelvesFile::default())
        }
    };
    // A shelves file that does not read says nothing of what is shelved.
    if let Some(file) = file {
        membership(&file.shelves, parts, &names, &mut problems);
        library.shelves = file.shelves;
    }
    (library, problems)
}

fn closed(at: &str) -> String {
    format!("{at}: the gate for a table is closed (docs/library.md)")
}

/// What stands at a path, without following a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Dir,
    File,
    Link,
    Other,
}

impl Kind {
    fn of(kind: fs::FileType) -> Kind {
        if kind.is_symlink() {
            Kind::Link
        } else if kind.is_dir() {
            Kind::Dir
        } else if kind.is_file() {
            Kind::File
        } else {
            Kind::Other
        }
    }
}

/// What the directory `dir`, named `at`, holds, in order of name.
fn children(dir: &Path, at: &str, problems: &mut Vec<String>) -> Vec<(String, PathBuf, Kind)> {
    let read = fs::read_dir(dir).and_then(|items| {
        items
            .map(|item| {
                let item = item?;
                Ok((
                    item.file_name().to_string_lossy().into_owned(),
                    item.path(),
                    Kind::of(item.file_type()?),
                ))
            })
            .collect::<std::io::Result<Vec<_>>>()
    });
    match read {
        Ok(mut found) => {
            found.sort_by(|a, b| a.0.cmp(&b.0));
            found
        }
        Err(e) => {
            problems.push(format!("{at}: {e}"));
            Vec::new()
        }
    }
}

/// Every file, link, and empty directory at or below `path`, by name, so that
/// a refusal names what stands there.
fn leaves(path: &Path, at: String, kind: Kind, problems: &mut Vec<String>) -> Vec<String> {
    if kind != Kind::Dir {
        return vec![at];
    }
    let inside = children(path, &at, problems);
    if inside.is_empty() {
        return vec![at];
    }
    inside
        .into_iter()
        .flat_map(|(name, path, kind)| leaves(&path, format!("{at}/{name}"), kind, problems))
        .collect()
}

/// Whether `value` is words joined by single hyphens, each of `letter`s.
fn hyphened(value: &str, letter: fn(&u8) -> bool) -> bool {
    value
        .split('-')
        .all(|word| !word.is_empty() && word.as_bytes().iter().all(letter))
}

fn lower_or_digit(b: &u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit()
}

/// Whether `value` is one plain line: not empty, with no control character,
/// and no space at either end.
fn plain(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn https(value: &str) -> bool {
    value.starts_with("https://")
        && !value.chars().any(|c| c.is_control() || c.is_whitespace())
        && url::Url::parse(value).is_ok_and(|url| {
            url.host().is_some() && url.username().is_empty() && url.password().is_none()
        })
}

fn hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The texts under `dir`, which is `library/texts`.
fn texts(
    dir: &Path,
    parts: &[Part],
    names: &mut BTreeSet<String>,
    texts: &mut BTreeMap<String, Text>,
    problems: &mut Vec<String>,
) {
    for (name, path, kind) in children(dir, "library/texts", problems) {
        let at = format!("library/texts/{name}");
        match kind {
            Kind::Dir => {}
            Kind::Link => {
                problems.push(format!("{at}: a symbolic link is not read"));
                names.insert(name);
                continue;
            }
            Kind::File | Kind::Other => {
                problems.push(format!(
                    "{at}: only a text's directory belongs in library/texts/"
                ));
                continue;
            }
        }
        // The library's routes, and the names whose rows on the Statistics
        // page would be theirs.
        if ["shelves", "tables"].iter().any(|route| {
            name.strip_prefix(route)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
        }) {
            problems.push(format!("{at}: the name is one of the library's own routes"));
        } else if !hyphened(&name, lower_or_digit) {
            problems.push(format!(
                "{at}: a text's name is lowercase ASCII words and digits joined by single hyphens"
            ));
        }
        if let Some(text) = text(&path, &at, parts, problems) {
            let edition = |r: &Record| {
                (
                    r.title.clone(),
                    r.author.clone(),
                    r.translator.clone(),
                    r.edition.clone(),
                    r.year,
                )
            };
            if let Some((other, _)) = texts
                .iter()
                .find(|(_, kept)| edition(&kept.record) == edition(&text.record))
            {
                problems.push(format!(
                    "{at}/{RECORD}: is the edition {other} records, and a text is kept once"
                ));
            }
            texts.insert(name.clone(), text);
        }
        names.insert(name);
    }
}

/// One text's directory: its record, and the files the record accounts for.
fn text(dir: &Path, at: &str, parts: &[Part], problems: &mut Vec<String>) -> Option<Text> {
    let mut files = BTreeMap::new();
    for (name, path, kind) in children(dir, at, problems) {
        match kind {
            Kind::File => {
                files.insert(name, path);
            }
            Kind::Link => problems.push(format!("{at}/{name}: a symbolic link is not read")),
            Kind::Dir | Kind::Other => {
                for leaf in leaves(&path, format!("{at}/{name}"), kind, problems) {
                    problems.push(format!("{leaf}: the library holds no such file"));
                }
            }
        }
    }
    let at_record = format!("{at}/{RECORD}");
    let Some(path) = files.remove(RECORD) else {
        problems.push(format!("{at_record}: is missing"));
        return None;
    };
    let record: Record = match fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|t| toml::from_str(&t).map_err(|e| one_line(&e.to_string())))
    {
        Ok(record) => record,
        Err(e) => {
            problems.push(format!("{at_record}: {e}"));
            return None;
        }
    };
    problems.extend(
        fields(&record)
            .into_iter()
            .map(|problem| format!("{at_record}: {problem}")),
    );
    let mut words = None;
    if record.text.is_some() {
        words = files
            .remove(WORDS)
            .map(|path| reading(&path, &record, &format!("{at}/{WORDS}"), problems))
            .unwrap_or_else(|| {
                problems.push(format!("{at}/{WORDS}: is missing"));
                None
            });
        for figure in &record.figures {
            let at = format!("{at}/{}", figure.file);
            match files.remove(&figure.file).map(fs::read) {
                Some(Ok(bytes)) => {
                    let hash = sha256(&bytes);
                    if hash != figure.sha256 {
                        problems.push(format!("{at}: its sha256 is {hash}, not the record's"));
                    }
                    if let Err(e) = whole_png(&bytes) {
                        problems.push(format!("{at}: is not a whole PNG: {e}"));
                    }
                }
                Some(Err(e)) => problems.push(format!("{at}: {e}")),
                None => problems.push(format!("{at}: is missing")),
            }
        }
    }
    let rule = if record.text.is_some() {
        String::new()
    } else {
        format!("; a text cited by locator holds {RECORD} alone")
    };
    for name in files.keys() {
        problems.push(format!(
            "{at}/{name}: the record accounts for no such file{rule}"
        ));
    }
    let reading = words.as_deref().map_or_else(Reading::default, |words| {
        addressed(words, &record, &format!("{at}/{WORDS}"), problems)
    });
    for (i, passage) in record.passages.iter().enumerate() {
        let at = format!("{at_record}: passage {}", i + 1);
        if words.is_some() {
            range(passage, &reading, &at, problems);
        }
        for key in &passage.stations {
            if station(parts, key).is_none() {
                problems.push(format!(
                    "{at}: {key} names no station, as <domain>#<anchor>"
                ));
            }
        }
    }
    Some(Text {
        record,
        words,
        reading,
    })
}

/// That a PNG's bytes decode to their end, and are the whole file. It is read
/// a row at a time, so that a large image takes no more memory than a row.
fn whole_png(bytes: &[u8]) -> Result<(), String> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .map_err(|e| e.to_string())?;
    while reader.next_row().map_err(|e| e.to_string())?.is_some() {}
    reader.finish().map_err(|e| e.to_string())?;
    if after_png(bytes) {
        return Err("it holds bytes after its end".to_owned());
    }
    Ok(())
}

/// Whether anything follows the `IEND` chunk of a PNG that decodes.
fn after_png(mut bytes: &[u8]) -> bool {
    // The signature, then each chunk: its length, its type, its data, and a
    // checksum of four bytes.
    bytes = bytes.get(8..).unwrap_or_default();
    while let Some((head, rest)) = bytes.split_first_chunk::<8>() {
        let [a, b, c, d, kind @ ..] = *head;
        let len = u32::from_be_bytes([a, b, c, d]) as usize;
        let Some(next) = rest.get(len.saturating_add(4)..) else {
            break;
        };
        if kind == *b"IEND" {
            return !next.is_empty();
        }
        bytes = next;
    }
    false
}

/// A reading text's headings and figures, held to the addresses' rules and
/// to the record's figures, each of which it places once.
fn addressed(words: &str, record: &Record, at: &str, problems: &mut Vec<String>) -> Reading {
    let (reading, found) = markdown::reading(words);
    problems.extend(found.into_iter().map(|problem| format!("{at}: {problem}")));
    let mut ids = BTreeSet::new();
    for heading in &reading.headings {
        let id = &heading.id;
        if !hyphened(id, lower_or_digit) {
            problems.push(format!(
                "{at}: #{id}: an id is lowercase ASCII letters and digits joined by single hyphens"
            ));
        }
        if !ids.insert(id) {
            problems.push(format!("{at}: #{id} is another heading's id"));
        }
        if record.retired.contains(id) {
            problems.push(format!("{at}: #{id} is retired, and is not used again"));
        }
    }
    let mut placed = BTreeSet::new();
    for figure in &reading.figures {
        let file = &figure.file;
        if !record.figures.iter().any(|f| f.file == *file) {
            problems.push(format!("{at}: the record declares no figure {file}"));
        }
        if !placed.insert(file) {
            problems.push(format!("{at}: {file} is placed twice"));
        }
    }
    for figure in &record.figures {
        if !placed.contains(&figure.file) {
            problems.push(format!("{at}: the figure {} is not placed", figure.file));
        }
    }
    reading
}

/// That a held passage's anchors are headings', the second after the first.
fn range(passage: &Passage, reading: &Reading, at: &str, problems: &mut Vec<String>) {
    let mut place = |id: &Option<String>| {
        let id = id.as_ref()?;
        let found = reading.headings.iter().position(|h| h.id == *id);
        if found.is_none() {
            problems.push(format!("{at}: no heading has the id {id}"));
        }
        found
    };
    if let (Some(from), Some(to)) = (place(&passage.at), place(&passage.to))
        && to <= from
    {
        problems.push(format!("{at}: `to` names a later address than `at`"));
    }
}

/// The station `key` names, as `<domain>#<anchor>`: the domain's slug and the
/// station's anchor on that domain's page.
#[must_use]
pub fn station<'a>(parts: &'a [Part], key: &str) -> Option<&'a Station> {
    let (domain, anchor) = key.split_once('#')?;
    parts
        .iter()
        .find(|part| part.slug == domain)?
        .facts
        .sets
        .iter()
        .flat_map(|set| &set.stations)
        .find(|station| station.anchor() == anchor)
}

/// A held text's reading text, held to its size, its line endings, and its
/// hash.
fn reading(path: &Path, record: &Record, at: &str, problems: &mut Vec<String>) -> Option<String> {
    match fs::metadata(path) {
        Ok(meta) if meta.len() > WORDS_LIMIT => {
            problems.push(format!("{at}: is over 256 KiB, the most one page holds"));
            return None;
        }
        Ok(_) => {}
        Err(e) => {
            problems.push(format!("{at}: {e}"));
            return None;
        }
    }
    let words = match fs::read_to_string(path) {
        Ok(words) => words,
        Err(e) => {
            problems.push(format!("{at}: {e}"));
            return None;
        }
    };
    if words.trim().is_empty() {
        problems.push(format!("{at}: holds no words"));
    }
    if words.contains('\r') {
        problems.push(format!(
            "{at}: holds a carriage return, and its lines end in LF"
        ));
    }
    let hash = sha256(words.as_bytes());
    if record.text.as_ref().is_some_and(|held| held.sha256 != hash) {
        problems.push(format!("{at}: its sha256 is {hash}, not the record's"));
    }
    Some(words)
}

/// Every rule a record breaks by its own fields.
fn fields(record: &Record) -> Vec<String> {
    let mut out = Vec::new();
    let held = record.text.is_some();
    if record
        .retired
        .iter()
        .any(|id| !hyphened(id, lower_or_digit))
    {
        out.push("retired lists ids, lowercase words and digits joined by hyphens".to_owned());
    }
    let line = |key: &str, value: Option<&str>, out: &mut Vec<String>| {
        if value.is_some_and(|value| !plain(value)) {
            out.push(format!("{key} is one plain line"));
        }
    };
    line("title", Some(&record.title), &mut out);
    line("author", Some(&record.author), &mut out);
    line("translator", record.translator.as_deref(), &mut out);
    line("edition", Some(&record.edition), &mut out);
    if !(1..=9999).contains(&record.year) {
        out.push("year is from 1 to 9999".to_owned());
    }

    let files = record.source.as_ref().map_or(&[][..], |s| &s.files);
    let url = record.source.as_ref().and_then(|s| s.url.as_deref());
    if url.is_some_and(|url| !https(url)) {
        out.push("source.url is an https address".to_owned());
    }
    for (i, file) in files.iter().enumerate() {
        let key = format!("source.file {}", i + 1);
        if !https(&file.from) {
            out.push(format!("{key}: from is an https address"));
        }
        if date(&file.fetched).is_none() {
            out.push(format!("{key}: fetched is a date alone"));
        }
        if !hex(&file.sha256) {
            out.push(format!("{key}: sha256 is 64 lowercase hexadecimal digits"));
        }
        if file.bytes == 0 {
            out.push(format!("{key}: bytes is the size of the file fetched"));
        }
        line(&format!("{key}: what"), file.what.as_deref(), &mut out);
    }
    for (i, entry) in record.cited_as.iter().enumerate() {
        if !https(&entry.url) {
            out.push(format!("cited_as {}: url is an https address", i + 1));
        }
        line(
            &format!("cited_as {}: cite", i + 1),
            entry.cite.as_deref(),
            &mut out,
        );
    }

    let license = &record.license;
    if !(plain(&license.basis) && license.basis.contains(' ') && license.basis.ends_with('.')) {
        out.push("license.basis is the finding's facts, in a sentence or more".to_owned());
    }
    if date(&license.checked).is_none() {
        out.push("license.checked is a date alone".to_owned());
    }
    for (key, value) in [
        ("license.version", &license.version),
        ("license.url", &license.url),
        ("license.credit", &license.credit),
    ] {
        match (license.status.attributed(), value) {
            (true, None) => out.push(format!("{key} is required on cc-by and cc-by-sa")),
            (false, Some(_)) => out.push(format!("{key} is for cc-by and cc-by-sa alone")),
            (true, Some(value)) => line(key, Some(value), &mut out),
            (false, None) => {}
        }
    }
    if license.status.attributed()
        && let (Some(version), Some(url)) = (&license.version, &license.url)
    {
        // The status is `cc-` and the deed's own name for the license.
        let name = license.status.name().trim_start_matches("cc-");
        let deed = format!("https://creativecommons.org/licenses/{name}/{version}/");
        if !(https(url) && url.starts_with(&deed)) {
            out.push(format!(
                "license.url is the deed of the status and version, {deed}"
            ));
        }
    }
    match &license.until {
        Some(_) if license.status != Status::NotOpen => {
            out.push("license.until is for not-open alone".to_owned());
        }
        Some(until) if date(until).is_none() => {
            out.push("license.until is a date alone".to_owned());
        }
        _ => {}
    }

    if let Some(text) = &record.text {
        if license.status == Status::NotOpen {
            out.push("a text under not-open is cited by locator alone, with no [text]".to_owned());
        }
        if url.is_none() {
            out.push("a held text gives source.url".to_owned());
        }
        if files.is_empty() {
            out.push("a held text names what was fetched in [[source.file]]".to_owned());
        }
        if text.file != WORDS {
            out.push(format!("text.file is {WORDS}"));
        }
        if !hex(&text.sha256) {
            out.push("text.sha256 is 64 lowercase hexadecimal digits".to_owned());
        }
        line("text.extent", Some(&text.extent), &mut out);
        line("text.omitted", text.omitted.as_deref(), &mut out);
        line("text.note", text.note.as_deref(), &mut out);
        if text.checked == ReadAgainst::Unverified && text.note.is_none() {
            out.push("text.note is required where checked is unverified".to_owned());
        }
    } else if !record.figures.is_empty() {
        out.push("a figure is for a held text alone".to_owned());
    }
    let mut seen = BTreeSet::new();
    for figure in &record.figures {
        let key = format!("figure {}", figure.file);
        if !figure
            .file
            .strip_suffix(".png")
            .is_some_and(|stem| hyphened(stem, lower_or_digit))
        {
            out.push(format!(
                "{key}: file is lowercase ASCII words and digits joined by single hyphens, with .png"
            ));
        }
        if !seen.insert(&figure.file) {
            out.push(format!("{key}: is declared twice"));
        }
        if !hex(&figure.sha256) {
            out.push(format!("{key}: sha256 is 64 lowercase hexadecimal digits"));
        }
        line(&format!("{key}: alt"), Some(&figure.alt), &mut out);
        line(&format!("{key}: caption"), Some(&figure.caption), &mut out);
    }

    for (i, passage) in record.passages.iter().enumerate() {
        let key = format!("passage {}", i + 1);
        line(&format!("{key}: cite"), Some(&passage.cite), &mut out);
        line(&format!("{key}: line"), Some(&passage.line), &mut out);
        if held {
            if passage.at.is_none() {
                out.push(format!(
                    "{key}: a held text's passage names its anchor in `at`"
                ));
            }
            if passage.url.is_some() {
                out.push(format!("{key}: url is for a text cited by locator alone"));
            }
        } else {
            for (anchor, value) in [("at", &passage.at), ("to", &passage.to)] {
                if value.is_some() {
                    out.push(format!("{key}: `{anchor}` is for a held text alone"));
                }
            }
            if passage.url.as_deref().is_some_and(|url| !https(url)) {
                out.push(format!("{key}: url is an https address"));
            }
        }
    }
    out
}

/// The rules on the shelves: their fields, their passes, and that every text
/// stands on a shelf and every listed text stands in the tree.
fn membership(
    shelves: &[Shelf],
    parts: &[Part],
    names: &BTreeSet<String>,
    problems: &mut Vec<String>,
) {
    let mut ids = BTreeSet::new();
    let mut units = Vec::new();
    let mut shelved = BTreeSet::new();
    for shelf in shelves {
        let at = format!("{SHELVES}: shelf {}", shelf.id);
        if !hyphened(&shelf.id, u8::is_ascii_lowercase) {
            problems.push(format!(
                "{at}: id is lowercase ASCII words joined by single hyphens, with no number"
            ));
        }
        if !ids.insert(&shelf.id) {
            problems.push(format!("{at}: another shelf has this id"));
        }
        if !plain(&shelf.line) {
            problems.push(format!("{at}: line is one plain line"));
        }
        match shelf.unit {
            Unit::Pass => pass(shelf, parts, &at, problems),
            unit @ (Unit::Apex | Unit::Reference) => {
                let name = if unit == Unit::Apex {
                    "apex"
                } else {
                    "reference"
                };
                if units.contains(&unit) {
                    problems.push(format!("{at}: there is one {name} shelf at most"));
                }
                units.push(unit);
                if shelf.domain.is_some() || shelf.pass.is_some() {
                    problems.push(format!("{at}: only a pass shelf takes domain and pass"));
                }
            }
        }
        if shelf.texts.is_empty() {
            problems.push(format!("{at}: lists no text"));
        }
        let mut listed = BTreeSet::new();
        for text in &shelf.texts {
            if !names.contains(&text.text) {
                problems.push(format!("{at}: {}: no such text", text.text));
            }
            if !listed.insert(&text.text) {
                problems.push(format!("{at}: {} is listed twice", text.text));
            }
            if !plain(&text.line) {
                problems.push(format!("{at}: {}: line is one plain line", text.text));
            }
            shelved.insert(&text.text);
        }
    }
    for name in names {
        if !shelved.contains(name) {
            problems.push(format!("library/texts/{name}/{RECORD}: on no shelf"));
        }
    }
}

/// That a pass shelf names a pass the Wheel holds. A pass is a set's group,
/// other than the Apex's. While the Hub's first pass joins the alchemy and
/// the vāyu stations, two shelves may name it.
fn pass(shelf: &Shelf, parts: &[Part], at: &str, problems: &mut Vec<String>) {
    let (Some(domain), Some(pass)) = (&shelf.domain, &shelf.pass) else {
        problems.push(format!("{at}: a pass shelf names its domain and its pass"));
        return;
    };
    let Some(part) = parts.iter().find(|part| part.slug == *domain) else {
        problems.push(format!("{at}: no domain is named {domain}"));
        return;
    };
    if pass == APEX {
        problems.push(format!(
            "{at}: the Apex is no pass, and takes the unit \"apex\""
        ));
    } else if !part
        .facts
        .sets
        .iter()
        .any(|set| set.group.as_deref() == Some(pass))
    {
        problems.push(format!("{at}: domain {domain} has no pass named {pass}"));
    }
}

/// Where a link leads, as the library answers it.
enum Address<'a> {
    /// Outside the library.
    Elsewhere,
    /// The Library's page, or a shelf's.
    Index,
    Text(&'a str),
}

/// What `site library` is asked to print.
#[derive(Debug, Clone, Copy)]
pub enum Ask<'a> {
    /// Every shelf, or the one named.
    Shelves(Option<&'a str>),
    /// The passages that bear on one station, as `<domain>#<anchor>`.
    Station(&'a str),
}

/// The report `site library` prints: the library under `root` as `ask` has it,
/// and its weight in the rendering at `rendered`, where one is given. It reads
/// and writes nothing. It holds the library to its own rules, and leaves the
/// site's links into it to `site check`.
pub fn report(root: &Path, ask: Ask, rendered: Option<&Path>) -> Result<Vec<String>, Vec<String>> {
    let (parts, mut problems) = crate::source::parts(root);
    let (library, found) = load(root, &parts);
    problems.extend(found);
    if !problems.is_empty() {
        return Err(problems);
    }
    let fail = |why: String| vec![format!("site library: {why}")];
    let mut out = match ask {
        Ask::Shelves(None) => {
            if library.shelves.is_empty() {
                vec!["site library: no shelf".to_owned()]
            } else {
                library
                    .shelves
                    .iter()
                    .flat_map(|shelf| library.shelf_lines(shelf))
                    .collect()
            }
        }
        Ask::Shelves(Some(id)) => {
            let shelf = library
                .shelves
                .iter()
                .find(|shelf| shelf.id == id)
                .ok_or_else(|| fail(format!("no shelf is named {id}")))?;
            library.shelf_lines(shelf)
        }
        Ask::Station(key) => {
            if station(&parts, key).is_none() {
                return Err(fail(format!(
                    "{key} names no station, as <domain>#<anchor>"
                )));
            }
            library.station_lines(key)
        }
    };
    out.push(match rendered {
        None => "site library: rendered size not measured".to_owned(),
        Some(dir) => {
            let (pages, figures) = weigh(dir).map_err(fail)?;
            format!(
                "site library: rendered size {} bytes ({pages} in pages and twins, {figures} in figures)",
                pages + figures
            )
        }
    });
    Ok(out)
}

/// The bytes of the library in the rendering at `dir`: of its pages and twins,
/// and of the figures that rendering's asset manifest names. A figure carried
/// from an earlier rendering stands in the directory and not in the manifest.
fn weigh(dir: &Path) -> Result<(u64, u64), String> {
    let size = |path: PathBuf| match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => Ok(meta.len()),
        Ok(_) => Err(format!("{}: is not a file", path.display())),
        Err(e) => Err(format!("{}: {e}", path.display())),
    };
    size(dir.join("index.html"))?;
    let manifest = dir.join(assets::MANIFEST);
    let addresses: assets::Addresses = fs::read_to_string(&manifest)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .map_err(|e| format!("{}: {e}", manifest.display()))?;

    let mut pages = 0;
    let top = dir.join(DIR);
    if top.exists() {
        for rel in assets::files(&top)? {
            if rel.ends_with(".html") || rel.ends_with(".md") {
                pages += size(top.join(rel))?;
            }
        }
    }

    // Two names with the same bytes may share one address.
    let current: BTreeSet<&String> = addresses
        .iter()
        .filter(|(name, _)| name.starts_with(FIGURES))
        .map(|(_, address)| address)
        .collect();
    let mut figures = 0;
    for address in current {
        let inside = address
            .strip_prefix(FIGURES)
            .is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")));
        if !inside {
            return Err(format!(
                "{}: {address} is no address below {FIGURES}",
                manifest.display()
            ));
        }
        figures += size(dir.join(address))?;
    }
    Ok((pages, figures))
}

impl Library {
    /// A shelf's lines in the report: its unit, then each text in the order
    /// it lists them.
    fn shelf_lines(&self, shelf: &Shelf) -> Vec<String> {
        let unit = match (shelf.unit, &shelf.domain, &shelf.pass) {
            (Unit::Apex, ..) => "apex".to_owned(),
            (Unit::Reference, ..) => "reference".to_owned(),
            (Unit::Pass, domain, pass) => format!(
                "pass, {}, {}",
                domain.as_deref().unwrap_or_default(),
                pass.as_deref().unwrap_or_default()
            ),
        };
        let mut out = vec![format!("{} ({unit})", shelf.id)];
        for listed in &shelf.texts {
            let Some(text) = self.texts.get(&listed.text) else {
                continue;
            };
            let record = &text.record;
            let license = &record.license;
            let held = if record.text.is_some() {
                "held"
            } else {
                "locator"
            };
            let mut line = format!(
                "  {}  {held}, {}, rights reviewed {}",
                listed.text,
                license.status.name(),
                license.checked
            );
            if let Some(until) = &license.until {
                line.push_str(&format!(", until {until}"));
            }
            if let Some(words) = &record.text {
                line.push_str(&format!(
                    ", read against {}, extent {}",
                    words.checked.name(),
                    words.extent
                ));
            }
            out.push(line);
            out.extend(record.passages.iter().map(|passage| {
                let mut line = format!("    {}", place(&listed.text, passage));
                if !passage.stations.is_empty() {
                    line.push_str(&format!("  stations: {}", passage.stations.join(", ")));
                }
                line
            }));
        }
        out
    }

    /// Each passage that bears on the station `key`, once, in the order of the
    /// shelves and their texts. A text on two shelves is read at the first.
    fn station_lines(&self, key: &str) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.shelves
            .iter()
            .flat_map(|shelf| &shelf.texts)
            .filter(|listed| seen.insert(listed.text.as_str()))
            .filter_map(|listed| Some((&listed.text, self.texts.get(&listed.text)?)))
            .flat_map(|(name, text)| {
                text.record
                    .passages
                    .iter()
                    .filter(|passage| passage.stations.iter().any(|station| station == key))
                    .map(|passage| place(name, passage))
            })
            .collect()
    }

    /// Holds every link to the library to what it holds, matches every
    /// citation to the text it cites, and lists what rests on each. A link
    /// on `origin`, the site's own, is read as one written from the root.
    pub fn cite(&mut self, citations: &[Citation], origin: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let Ok(site) = Url::parse(origin).or_else(|_| Url::parse("https://site.invalid")) else {
            return problems;
        };
        let mut rests: BTreeMap<String, Vec<Rest>> = BTreeMap::new();
        for citation in citations {
            let (at, url) = (&citation.at, &citation.url);
            let text = match self.address(url, &site) {
                Ok(Address::Text(name)) => name,
                Ok(Address::Index) => continue,
                Ok(Address::Elsewhere) => {
                    let found = self.cited(url, citation.cite.as_deref());
                    match found[..] {
                        [] => continue,
                        [name] => name,
                        _ => {
                            problems.push(format!(
                                "{at}: {url} is cited as more than one text: {}",
                                found.join(", ")
                            ));
                            continue;
                        }
                    }
                }
                Err(why) => {
                    problems.push(format!("{at}: links to {url}: {why}"));
                    continue;
                }
            };
            if let Some(shown) = &citation.shown {
                let of = rests.entry(text.to_owned()).or_default();
                if !of.iter().any(|rest| rest.path == shown.path) {
                    of.push(shown.clone());
                }
            }
        }
        self.rests = rests;
        problems
    }

    /// The texts whose `cited_as` matches `url`: by its beginning, and, where
    /// the entry gives words, by a recorded source's `cite` holding them.
    fn cited(&self, url: &str, cite: Option<&str>) -> Vec<&str> {
        let cite = cite.map(str::to_lowercase);
        self.texts
            .iter()
            .filter(|(_, text)| {
                text.record.cited_as.iter().any(|entry| {
                    url.starts_with(&entry.url)
                        && entry.cite.as_ref().is_none_or(|words| {
                            cite.as_ref()
                                .is_some_and(|cite| cite.contains(&words.to_lowercase()))
                        })
                })
            })
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// What of the library `url` leads to, or why it leads nowhere in it.
    fn address(&self, url: &str, site: &Url) -> Result<Address<'_>, String> {
        let parsed = if url.starts_with('/') {
            site.join(url)
        } else {
            Url::parse(url)
        };
        let Some(parsed) = parsed.ok().filter(|u| u.origin() == site.origin()) else {
            return Ok(Address::Elsewhere);
        };
        let path = parsed.path();
        if path == "/library/" {
            return if self.shelves.is_empty() {
                Err("the library holds no shelf, and has no page".to_owned())
            } else {
                Ok(Address::Index)
            };
        }
        let none = || Err("the library has no such page".to_owned());
        if path == "/library" {
            return none();
        }
        let Some(rest) = path.strip_prefix("/library/") else {
            return Ok(Address::Elsewhere);
        };
        let Some(rest) = rest.strip_suffix('/') else {
            return none();
        };
        if let Some(id) = rest.strip_prefix("shelves/") {
            return if self.shelves.iter().any(|shelf| shelf.id == id) {
                Ok(Address::Index)
            } else {
                none()
            };
        }
        let Some((name, text)) = self.texts.get_key_value(rest) else {
            return none();
        };
        if let Some(id) = parsed.fragment().filter(|id| !id.is_empty()) {
            if text.record.retired.iter().any(|retired| retired == id) {
                return Err(format!("the passage #{id} is retired"));
            }
            if !text.reading.headings.iter().any(|h| h.id == id) {
                return Err(format!("the text has no passage #{id}"));
            }
        }
        Ok(Address::Text(name))
    }
}
