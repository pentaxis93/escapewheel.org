//! `site render`: the site, from the checked sources, into a directory.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml::value::Datetime;
use unicase::UniCase;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::check::{self, Checked, date};
use crate::destination::{
    Destination, DestinationId, DestinationKind, Destinations, STATION_INDEX, compose, entry_path,
    part_path, station_path,
};
use crate::dial;
use crate::door::{Block, RowKind, Welcome};
use crate::html::{escape, fill};
use crate::insight::Home;
use crate::insight_page;
use crate::library;
use crate::markdown::{self, Links};
use crate::output;
use crate::package;
use crate::redirects::{MovedEntry, MovedStation, Redirects};
use crate::served;
use crate::source::{
    self, Apart, Entry, Essay, Face, Facet, Kind, Layers, Part, Pass, Settings, Song, Stance,
    Station, Term, Words, json_escape,
};
use crate::study::{self, Study};

/// The file that marks a directory as one `site render` made.
pub const MARK: &str = ".site-render";

/// A face as a card draws it: from its code, at 10:09:15 UTC on the day its
/// entry was published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The face's tree in the output, as `faces/salt-and-void`.
    pub tree: String,
    pub width: u32,
    pub height: u32,
    pub name: String,
    /// `2026-11-26T10:09:15Z`.
    pub instant: String,
    /// The sample data, as JSON.
    pub sample: String,
}

/// One social preview card to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card {
    /// The home card, drawn at `card.png`: the mark in a dial, over the hook.
    Home {
        /// The door's first paragraph, as `Three ancient ideas. One escape
        /// wheel.`, or the home copy's where the site has no door.
        hook: String,
    },
    /// An entry's card: its face in a dial, over its name and its sign.
    Entry {
        /// The path it is drawn at in the output, as
        /// `entries/0-salt-and-void/card.png`.
        path: String,
        face: Drawn,
        /// What it names under the name: the station's lineage and
        /// operation, as `Solve · Calcination`.
        sign: Option<String>,
    },
}

impl Card {
    /// The path it is drawn at in the output. The render then names it by
    /// its bytes, as `card-<hash>.png` in the same directory.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Home { .. } => "card.png",
            Self::Entry { path, .. } => path,
        }
    }
}

/// What draws the cards into the output.
pub trait Cards {
    /// Draws every card into `out`, each at its path.
    ///
    /// # Errors
    ///
    /// Why the cards could not be drawn.
    fn draw(&self, out: &Path, cards: &[Card]) -> Result<(), String>;
}

/// No cards: draws nothing, for a rendering that has none.
pub struct NoCards;

impl Cards for NoCards {
    fn draw(&self, _: &Path, _: &[Card]) -> Result<(), String> {
        Ok(())
    }
}

/// The cards drawn by `node tools/frames/cards.mjs` in the pinned Chromium.
pub struct Chromium {
    /// The repository's root, where `tools/frames/` is.
    pub root: PathBuf,
}

impl Cards for Chromium {
    fn draw(&self, out: &Path, cards: &[Card]) -> Result<(), String> {
        let mut jobs = String::from("[");
        for (i, card) in cards.iter().enumerate() {
            if i > 0 {
                jobs.push(',');
            }
            match card {
                Card::Home { hook } => {
                    let _ = write!(
                        jobs,
                        r#"{{"kind":"home","path":"{}","hook":"{}"}}"#,
                        json_escape(card.path()),
                        json_escape(hook)
                    );
                }
                Card::Entry { path, face, sign } => {
                    let sign = sign
                        .as_ref()
                        .map(|s| format!(r#""sign":"{}","#, json_escape(s)))
                        .unwrap_or_default();
                    // The face's fields, flat beside the card's own.
                    let _ = write!(
                        jobs,
                        r#"{{"kind":"entry","path":"{}",{sign}{}"#,
                        json_escape(path),
                        &drawn_json(face)[1..]
                    );
                }
            }
        }
        jobs.push(']');
        let file = out.join(".cards.json");
        fs::write(&file, jobs).map_err(|e| format!("{}: {e}", file.display()))?;
        let status = Command::new("node")
            .arg(self.root.join("tools/frames/cards.mjs"))
            .arg(out)
            .arg(&file)
            .status();
        let _ = fs::remove_file(&file);
        let status = status.map_err(|e| format!("cannot run node: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("tools/frames/cards.mjs failed: {status}"))
        }
    }
}

/// A drawn face as the card driver reads it.
fn drawn_json(face: &Drawn) -> String {
    format!(
        r#"{{"tree":"{}","width":{},"height":{},"name":"{}","instant":"{}","sample":{}}}"#,
        json_escape(&face.tree),
        face.width,
        face.height,
        json_escape(&face.name),
        json_escape(&face.instant),
        face.sample
    )
}

/// How many hex digits of a card's SHA-256 its name carries.
const CARD_HASH: usize = 12;

/// Names a drawn card by its bytes, moving it from its path to
/// `card-<hash>.png` in the same directory, and gives its address, as
/// `/entries/0-salt-and-void/card-<hash>.png`. A card that changes takes a
/// new address of its own, while its page's address stays as it is. An app
/// that keeps a shared page's preview image by the image's address, as
/// WhatsApp does, so fetches the changed card again.
fn named_card(out: &Path, path: &str) -> Result<String, String> {
    let from = out.join(path);
    let bytes = fs::read(&from).map_err(|e| format!("{path}: {e}"))?;
    let hash = &source::sha256(&bytes)[..CARD_HASH];
    let named = match path.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/card-{hash}.png"),
        None => format!("card-{hash}.png"),
    };
    fs::rename(&from, out.join(&named)).map_err(|e| format!("{path}: {e}"))?;
    Ok(format!("/{named}"))
}

/// What to render.
pub struct Mode<'a> {
    /// The preview: with the specimen, and with no cards.
    pub preview: bool,
    /// What draws the cards, when not a preview.
    pub cards: &'a dyn Cards,
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))
}

fn write(out: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    let path = out.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Copies of a kept face what drawing it needs: its XML, its images and
/// fonts, and its strings, with a `resources.json` that lists just those. The
/// preview still bundled in every package, the resource `preview`, is
/// left out unless the XML itself names it. Every other resource is kept,
/// since the XML may name one by an expression. Its images and the fonts
/// its texts are set in are served lighter, drawing the same (see
/// [`served`]).
fn copy_face(root: &Path, name: &str, out: &Path) -> Result<(), String> {
    let tree = root.join("faces").join(name).join("face");
    let target = out.join("faces").join(name);
    let map_text = read(root, &format!("faces/{name}/face/resources.json"))?;
    let map: serde_json::Value = serde_json::from_str(&map_text)
        .map_err(|e| format!("faces/{name}/face/resources.json: {e}"))?;
    let xml_rel = map["xml"]
        .as_str()
        .ok_or_else(|| format!("faces/{name}/face/resources.json names no xml"))?;
    let xml = read(root, &format!("faces/{name}/face/{xml_rel}"))?;
    let named = |key: &str| {
        key != "preview"
            || xml.contains(&format!("\"{key}\""))
            || xml.contains(&format!("/{key}\""))
    };
    let assets: Vec<&serde_json::Value> = map["assets"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|x| x["key"].as_str().is_some_and(named))
                .collect()
        })
        .unwrap_or_default();
    let strings: Vec<&serde_json::Value> = map["strings"]
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    // The fonts the face carries, by the family its texts name them by.
    let fonts: BTreeSet<&str> = assets
        .iter()
        .filter(|a| a["path"].as_str().is_some_and(|p| p.ends_with(".ttf")))
        .filter_map(|a| a["key"].as_str())
        .collect();
    // The names of its strings, and the sources its sample data sets.
    let mut names = BTreeSet::new();
    for rel in strings.iter().filter_map(|s| s.as_str()) {
        let text = read(root, &format!("faces/{name}/face/{rel}"))?;
        let doc = roxmltree::Document::parse(&text)
            .map_err(|e| format!("faces/{name}/face/{rel}: {e}"))?;
        names.extend(
            doc.descendants()
                .filter(|n| n.has_tag_name("string"))
                .filter_map(|n| n.attribute("name").map(str::to_owned)),
        );
    }
    let (manifest, _) = source::face(root, name)?;
    let sample: BTreeSet<String> =
        serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&manifest.sample)
            .map_err(|e| format!("faces/{name}: its sample data: {e}"))?
            .keys()
            .cloned()
            .collect();
    let texts = served::texts(
        &xml,
        &served::Face {
            families: &fonts,
            strings: &names,
            sample: &sample,
        },
    )
    .map_err(|e| format!("faces/{name}/face/{xml_rel}: {e}"))?;
    // Each file, with the family its texts are set in where it is a font.
    let mut files: Vec<(&str, Option<&str>)> = vec![(xml_rel, None)];
    files.extend(
        assets
            .iter()
            .filter_map(|a| Some((a["path"].as_str()?, a["key"].as_str()))),
    );
    files.extend(strings.iter().filter_map(|s| Some((s.as_str()?, None))));
    for (rel, key) in files {
        if rel.contains("..") || Path::new(rel).has_root() {
            return Err(format!("faces/{name}: {rel} leaves the tree"));
        }
        let kept = fs::read(tree.join(rel)).map_err(|e| format!("faces/{name}/face/{rel}: {e}"))?;
        let set = key.and_then(|k| texts.get(k));
        let bytes = if rel.ends_with(".png") {
            served::png(&kept)
        } else if let (Some(strings), true) = (set, rel.ends_with(".ttf")) {
            served::font(&kept, strings)
        } else {
            Ok(kept)
        }
        .map_err(|e| format!("faces/{name}/face/{rel}: {e}"))?;
        write(&target, rel, &bytes)?;
    }
    let kept = serde_json::json!({ "xml": xml_rel, "assets": assets, "strings": strings });
    let text = serde_json::to_string_pretty(&kept).map_err(|e| e.to_string())?;
    write(&target, "resources.json", format!("{text}\n").as_bytes())
}

/// Makes `out` ready: refuses one holding files `site render` did not make.
fn prepare(out: &Path) -> Result<(), String> {
    if out.exists() {
        let holds = fs::read_dir(out)
            .map_err(|e| format!("{}: {e}", out.display()))?
            .next()
            .is_some();
        if holds && !out.join(MARK).exists() {
            return Err(format!(
                "{} holds files site render did not make; render into an empty or new directory",
                out.display()
            ));
        }
        fs::remove_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    fs::write(out.join(MARK), "").map_err(|e| format!("{}: {e}", out.display()))
}

/// The site's stylesheet: the tokens, then every component in name order.
fn stylesheet(root: &Path) -> Result<String, String> {
    let load = |rel: &str| -> Result<tokens::Tokens, String> {
        tokens::parse(&read(root, rel)?).map_err(|p| format!("{rel}: {}", p.join("; ")))
    };
    let base = load("design/tokens.json")?;
    let dark = load("design/tokens.dark.json")?;
    let mut css = tokens::css(
        &base,
        &[tokens::Theme {
            name: "dark",
            media: "(prefers-color-scheme: dark)",
            tokens: &dark,
        }],
    )
    .map_err(|p| p.join("; "))?;
    for (name, path) in source::listing(&root.join("design/components"))? {
        if name.ends_with(".css") {
            css.push_str(&fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?);
        }
    }
    Ok(css)
}

/// A page's metadata.
#[derive(Default)]
struct Page<'a> {
    /// Its path, as `/` or `/entries/salt-and-void/`.
    path: &'a str,
    title: &'a str,
    description: &'a str,
    /// Its card's address under the origin, as `/card-<hash>.png`.
    card: &'a str,
    /// Its title where it is shared, when that is not its title: an
    /// entry's, which a feed shows with none of the site around it.
    shared: Option<&'a str>,
    /// What its card shows, for a reader who cannot see it, when it is not
    /// the home card.
    card_alt: Option<&'a str>,
    /// Whether it has a Markdown twin, `index.md`, beside it.
    twin: bool,
    /// Whether this Research page offers its own feed.
    research_feed: bool,
    /// The path of the part it is, or is in: a part's page, or an entry's.
    part: Option<&'a str>,
    /// The day it was published, when it is an entry.
    published: Option<&'a str>,
    /// Whether it is kept out of search results, as the page for a missing
    /// address is.
    hidden: bool,
    /// The destination of a former address, including any section.
    redirect: Option<&'a str>,
    /// Whether a former address leads on with the bookmark it was opened at.
    bookmarked: bool,
    /// The address its page had before, whose counts are this page's.
    former: Option<&'a str>,
    /// Whether this page has no row on the Statistics page.
    uncounted: bool,
    /// The kept face's own address, for an entry.
    face_path: Option<&'a str>,
}

impl Page<'_> {
    /// The addresses whose counts are this page's.
    fn counted_addresses(&self) -> String {
        self.face_path.map_or_else(
            || self.path.to_owned(),
            |face| format!("{} {face}", self.path),
        )
    }
}

/// What every page is set in: the template, the settings, the mark, the
/// Wheel's parts, each by its path and label, and the paths of the pages
/// that have a Markdown twin.
struct Frame {
    template: String,
    settings: Settings,
    mark: String,
    /// What the home card shows, for a reader who cannot see it.
    card_alt: String,
    parts: Vec<(String, String)>,
    twins: BTreeSet<String>,
    /// The title of the offer page, where the site has it, for the footer of
    /// every page but the home page.
    first_turn: Option<String>,
}

/// The small mark's images, kept in `design/` and served at the site's root.
const ICONS: [&str; 2] = ["favicon.ico", "apple-touch-icon.png"];

/// The method's page.
const METHOD: (&str, &str) = ("/method/", "The method");

/// The Philosophy page: the ideas the Wheel rests on, and magic as
/// technique.
const PHILOSOPHY: (&str, &str) = ("/philosophy/", "Philosophy");

/// What the colophon says of the Philosophy page, where it leads to it.
const PHILOSOPHY_LEADS: &str = "The ideas the Wheel rests on, and magic as technique";

/// The Installation page.
const INSTALL: (&str, &str) = ("/install/", "Installation");

/// The page that gathers the ways to have a face.
const APPROACHES: (&str, &str) = ("/approaches/", "Approaches");

/// The offer page of The First Turn; its title is in `site/site.toml`.
pub(crate) const FIRST_TURN: &str = "/first-turn/";

/// What the colophon says of the Approaches page, where it leads to it.
const APPROACHES_LEADS: &str = "Each face on any screen, as a prayer wheel, and on a watch";

/// The Statistics page's address.
const STATISTICS: &str = "/statistics/";

/// Its words. Drafts until the operator approves them.
struct StatisticsWords {
    label: &'static str,
    title: &'static str,
    description: &'static str,
    listed: &'static str,
    counts_listed: &'static str,
    rotations: &'static str,
    witnesses: &'static str,
    by_day: &'static str,
    pages: &'static str,
    visitors: &'static str,
    sources: &'static str,
    countries: &'static str,
    languages: &'static str,
    devices: &'static str,
    none_yet: &'static str,
    as_text: &'static str,
    not_known: &'static str,
    face: &'static str,
    credit: &'static str,
    credit_address: &'static str,
}

const STATISTICS_WORDS: StatisticsWords = StatisticsWords {
    label: "Statistics",
    title: "Statistics",
    description: "What the server counts for each page of the site: its rotations and its witnesses.",
    listed: "what the server counts for each page, and where the counts are",
    counts_listed: "every count of the site and of each page, as Markdown tables",
    rotations: "Rotations",
    witnesses: "Witnesses",
    by_day: "By day",
    pages: "Pages",
    visitors: "Visitors",
    sources: "Sources",
    countries: "Countries",
    languages: "Languages",
    devices: "Devices",
    none_yet: "No counts yet.",
    as_text: "The counts as text",
    not_known: "Not known",
    face: "face",
    credit: "IP geolocation by DB-IP",
    credit_address: "https://db-ip.com",
};

/// The Wheel's own page: its dial, its domains with their faces, and the
/// faces with no station, which the home page held until the operator's
/// welcome took its place (their decision of 2026-12-06).
const WHEEL: (&str, &str) = ("/wheel/", "The Wheel");
const STATIONS: (&str, &str) = (STATION_INDEX, "Stations");
const STATIONS_DESCRIPTION: &str = "The Wheel's stations in sequence.";

const FIRST_SEQUENCE: (&str, &str) = ("/wheel/first-sequence/", "The first sequence");
/// The workings in the order they were cast.
const THREAD: (&str, &str) = ("/wheel/thread/", "The Thread");
const THREAD_DESCRIPTION: &str = "Every published working of the Wheel in casting order.";

/// The Glossary's address and name.
const GLOSSARY: (&str, &str) = ("/glossary/", "Glossary");

/// The Library's page, over its texts' own.
const LIBRARY: (&str, &str) = ("/library/", "Library");
const LIBRARY_DESCRIPTION: &str = "Source texts the Wheel rests on, each in a named edition.";
/// What leads from a pass to its shelf.
const SHELF: &str = "Its source texts";

/// The main navigation's pages.
const NAV: [(&str, &str); 4] = [
    (WHEEL.0, WHEEL.1),
    GLOSSARY,
    (STATISTICS, STATISTICS_WORDS.label),
    (SEARCH, "Search"),
];

/// The search page.
const SEARCH: &str = "/search/";

/// One record of the search index: a page, or a place on one, with its
/// title and its text, and an entry's tags, each as its facet's label, its
/// value as shown and its value as written.
struct Record {
    path: String,
    title: String,
    text: String,
    tags: Vec<(&'static str, String, String)>,
}

/// `html` without each span that opens with `open` and ends at the next
/// `close`.
fn without(html: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(open) {
        out.push_str(&rest[..at]);
        out.push(' ');
        let tail = &rest[at..];
        rest = tail
            .find(close)
            .map_or("", |end| &tail[end + close.len()..]);
    }
    out.push_str(rest);
    out
}

/// Whether the tag whose text follows its `<` sets its words within a line of
/// text, so that the search record joins what stands on either side of it.
fn is_inline_tag(after_open: &str) -> bool {
    let name: String = after_open
        .trim_start_matches('/')
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    matches!(
        name.as_str(),
        "a" | "em" | "strong" | "code" | "time" | "cite" | "sup"
    )
}

/// `html` without the tags that set words within a line of text, so that a
/// word the page's markup splits stands whole, as the search record reads it,
/// and with a hard line break a space.
fn without_inline_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let end = tail.find('>').map_or(tail.len(), |c| c + 1);
        if is_line_break(&tail[1..]) {
            out.push(' ');
        } else if !is_inline_tag(&tail[1..]) {
            out.push_str(&tail[..end]);
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Whether the tag whose text follows its `<` is a hard line break, which the
/// search record reads as the space it sets between words.
fn is_line_break(after_open: &str) -> bool {
    let name: String = after_open
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    name == "br"
}

/// `html` with each run of white space in its text a single space, as the
/// search record reads it; its tags are left as they stand.
fn with_single_spaces(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let (text, tail) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
        let mut spaced = false;
        for c in text.chars() {
            if c.is_whitespace() {
                if !spaced {
                    out.push(' ');
                }
                spaced = true;
            } else {
                out.push(c);
                spaced = false;
            }
        }
        let tag = tail.find('>').map_or(tail.len(), |c| c + 1);
        out.push_str(&tail[..tag]);
        rest = &tail[tag..];
    }
    out
}

/// A letter without its marks and in lowercase, as the search reads the text
/// and what is asked of it (`site/search.js`), so that a name the record
/// leaves is left in any case and with or without its marks.
fn folded(c: char) -> char {
    let c = std::iter::once(c).nfd().next().unwrap_or(c);
    c.to_lowercase().next().unwrap_or(c)
}

/// `text` with the entities the page's markup sets for its own characters
/// read as those characters, once, as the search record reads them.
fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#47;", "/")
        .replace("&amp;", "&")
}

/// `html` without each use of `name` in its text as a word of its own, not
/// a part of a longer word, whatever its case and marks, with the marks it is
/// set with, and whether the marks stand in its letters or apart from them;
/// its tags are left as they stand. The text is read as the record reads it,
/// its entities as the characters they stand for, so that the syntax of an
/// entity is never part of a word, and `name` is such text too. The text and
/// the name are read with one space between words, so `html` is one that
/// `with_single_spaces` has set.
fn without_word(html: &str, name: &str) -> String {
    // A mark belongs to the letter it follows, so it is part of its word.
    let word = |c: char| c.is_alphanumeric() || is_combining_mark(c);
    let name: Vec<char> = name
        .chars()
        .filter(|&c| !is_combining_mark(c))
        .map(folded)
        .collect();
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let (text, tail) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
        let text: Vec<char> = unescaped(text).chars().collect();
        // Each letter that is not a mark, with where it stands in the text.
        let letters: Vec<(usize, char)> = text
            .iter()
            .enumerate()
            .filter(|&(_, &c)| !is_combining_mark(c))
            .map(|(at, &c)| (at, folded(c)))
            .collect();
        let mut last = 0;
        let mut next = 0;
        while !name.is_empty() && next + name.len() <= letters.len() {
            let found = &letters[next..next + name.len()];
            let from = found[0].0;
            // The marks that stand after the name's last letter leave with it.
            let mut to = found[found.len() - 1].0 + 1;
            while text.get(to).is_some_and(|&c| is_combining_mark(c)) {
                to += 1;
            }
            let before = from > 0 && word(text[from - 1]);
            let after = text.get(to).is_some_and(|&c| word(c));
            if found.iter().map(|&(_, c)| c).eq(name.iter().copied()) && !before && !after {
                out.push_str(&escape(&text[last..from].iter().collect::<String>()));
                out.push(' ');
                last = to;
                next += name.len();
            } else {
                next += 1;
            }
        }
        out.push_str(&escape(&text[last..].iter().collect::<String>()));
        let tag = tail.find('>').map_or(tail.len(), |c| c + 1);
        out.push_str(&tail[..tag]);
        rest = &tail[tag..];
    }
    out
}

/// The text of a page's HTML, for the search index: the words of its body
/// alone, with one space between them. The page's title is left out, since
/// its record carries it apart, as it carries an entry's tags; so are an
/// entry's numbers and the day it was published, and the labels over a
/// page's sections, which every entry shares, the Lyrics heading, which the
/// lyrics under it already name. The page's navigation, the
/// control of a face's forms, the data list and each heading's link to
/// itself are left out too, since none is what a reader searches for; so
/// is the Wheel's page's figure, whose words its directory under it holds,
/// the line that gives a zone's latest working, whose names other pages
/// hold, and the arrow of each zone's link. The names of the faces with no
/// station leave the Wheel's page's record, which
/// keeps the directory's words, the heading of those faces and each face's
/// sentence without the face's name and without the name of any station or
/// face, which `known` lists, wherever the sentence sets it, linked or not,
/// in any case, across a line break, and with or without its marks.
fn text_of(html: &str, known: &[String]) -> String {
    let mut html = html.to_owned();
    // The heading of the faces with no station yet is a label, but it is the
    // words of the Wheel's page, which no other section's label is: it keeps
    // its place in the record.
    if let Some(at) = html.find("<section class=\"apart\"") {
        if let Some(head) = html[at..].find("<h2 class=\"label\"") {
            let head = at + head;
            html.replace_range(head..head + "<h2 class=\"label\"".len(), "<h2");
        }
        // Each face's sentence keeps its words, and its name leaves them: the
        // name stands in the caption under the face's small dial, which names
        // the face to the record that leaves it out.
        let end = html[at..].find("</section>").map_or(html.len(), |e| at + e);
        let mut names = Vec::new();
        let mut rest = &html[at..end];
        while let Some(from) = rest.find("<figcaption>") {
            let tail = &rest[from..];
            let Some(close) = tail.find("</figcaption>") else {
                break;
            };
            let link = &tail["<figcaption>".len()..close];
            if let (Some(open), Some(end)) = (link.find('>'), link.rfind("</a>"))
                && open < end
            {
                names.push(unescaped(link[open + 1..end].trim()));
            }
            rest = &tail[close..];
        }
        let mut section = without(&html[at..end], "<figure class=\"map-face\"", "</figure>");
        // The longest names go first, so a name that holds another leaves
        // whole.
        let mut leaving: Vec<String> = names
            .iter()
            .chain(known)
            .filter(|n| !n.is_empty())
            .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        leaving.sort_by_key(|n| std::cmp::Reverse(n.len()));
        leaving.dedup();
        // A name leaves wherever the sentence sets it, in a link's label or
        // out of one: the page links only a name's first use, and the
        // sentence's own formatting may split it across tags, as the record
        // reads it whole. A link's other words, its authored label, stay.
        // The section's heading is the Wheel's page's own words, not a
        // sentence: it stays out of the filter, so a name it holds stays too.
        let (head, prose) =
            section.split_at(section.find("</h2>").map_or(0, |h| h + "</h2>".len()));
        let mut prose = with_single_spaces(&without_inline_tags(prose));
        for name in &leaving {
            prose = without_word(&prose, name);
        }
        section = format!("{head}{prose}");
        html.replace_range(at..end, &section);
    }
    for (open, close) in [
        ("<h1", "</h1>"),
        ("<h2 class=\"label\"", "</h2>"),
        ("<h2 class=\"label lyrics-label\"", "</h2>"),
        ("<section class=\"package\"", "</section>"),
        ("<div class=\"station-id\"", "</div>"),
        ("<div class=\"working-id\"", "</div>"),
        ("<div class=\"published\"", "</div>"),
        ("<div class=\"part-label\"", "</div>"),
        ("<nav", "</nav>"),
        ("<script", "</script>"),
        ("<noscript", "</noscript>"),
        ("<div class=\"forms\"", "</div>"),
        ("<dl class=\"data\"", "</dl>"),
        ("<dl class=\"tags\"", "</dl>"),
        ("<p class=\"share\"", "</p>"),
        ("<div class=\"reading\"", "</div>"),
        ("<a class=\"anchor\"", "</a>"),
        ("<a class=\"up\"", "</a>"),
        ("<p class=\"standing\"", "</p>"),
        ("<figure class=\"wheel-figure\"", "</figure>"),
        ("<span class=\"zone-arrow\"", "</span>"),
        ("<figure class=\"map-face\"", "</figure>"),
    ] {
        html = without(&html, open, close);
    }
    // Generated note marks are navigation, not words. Remove them without
    // adding a space, so punctuation remains next to its preceding word.
    for class in ["footnote-reference", "footnote-definition-label"] {
        let open = format!("<sup class=\"{class}\"");
        while let Some(start) = html.find(&open) {
            let Some(end) = html[start..].find("</sup>") else {
                break;
            };
            html.replace_range(start..start + end + "</sup>".len(), "");
        }
    }
    // A tag within a line of text leaves its words joined; any other parts
    // them.
    let mut bare = String::with_capacity(html.len());
    let mut rest = html.as_str();
    while let Some(at) = rest.find('<') {
        bare.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        if !is_inline_tag(tail) {
            bare.push(' ');
        }
        rest = tail.find('>').map_or("", |end| &tail[end + 1..]);
    }
    bare.push_str(rest);
    let text = unescaped(&bare);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `/assets/search.json`: the records, one to a line, in the order the pages
/// are written, so that the same sources give the same bytes. A record with
/// tags lists them last, each as its facet's label, its value as shown and
/// its value as written: `["Lineage","five vāyus","five-vayus"]`.
fn search_index(records: &[Record]) -> String {
    let lines: Vec<String> = records
        .iter()
        .map(|r| {
            let tags = if r.tags.is_empty() {
                String::new()
            } else {
                let pairs: Vec<String> = r
                    .tags
                    .iter()
                    .map(|(label, shown, written)| {
                        format!(
                            "[\"{}\",\"{}\",\"{}\"]",
                            json_escape(label),
                            json_escape(shown),
                            json_escape(written)
                        )
                    })
                    .collect();
                format!(",\"tags\":[{}]", pairs.join(","))
            };
            format!(
                "{{\"path\":\"{}\",\"title\":\"{}\",\"text\":\"{}\"{tags}}}",
                json_escape(&r.path),
                json_escape(&r.title),
                json_escape(&r.text).replace("/assets/", r"\u002fassets\u002f")
            )
        })
        .collect();
    format!("[\n{}\n]\n", lines.join(",\n"))
}

/// The search page: a field its title labels, a line that says what was
/// found, and the results' place. The script searches the site's own index
/// in the reader's browser. Where the entries carry tags, the page names
/// their index.
fn search_page(tags: bool, studies: bool) -> String {
    // A study about no pass is reached from neither the Wheel nor the
    // glossary.
    let leads = if studies {
        let (path, name) = study::LIST;
        format!(
            "<a href=\"/wheel/\">the Wheel</a>, <a href=\"/glossary/\">the glossary</a>, and <a href=\"{path}\">{name}</a>"
        )
    } else {
        "<a href=\"/wheel/\">the Wheel</a> and <a href=\"/glossary/\">the glossary</a>".to_owned()
    };
    let tags = if tags {
        format!("<p class=\"search-tags\"><a href=\"{TAGS}\">Tags</a></p>\n")
    } else {
        String::new()
    };
    format!(
        "<article class=\"search\">\n<form class=\"search-form\" role=\"search\" action=\"{SEARCH}\" method=\"get\">\n<h1><label for=\"q\">Search</label></h1>\n<input id=\"q\" name=\"q\" type=\"search\" autocomplete=\"off\" autocapitalize=\"off\" spellcheck=\"false\" enterkeyhint=\"search\">\n</form>\n<p class=\"search-status\" role=\"status\"></p>\n<ol class=\"search-results\"></ol>\n<noscript><p class=\"search-note\">Search runs by script. Without it, {leads} lead to every page.</p></noscript>\n{tags}</article>\n<script type=\"module\" src=\"/assets/search.js\"></script>\n"
    )
}

/// A page and the addresses counted together in its Statistics row.
struct StatisticsRow {
    path: String,
    title: String,
    addresses: String,
    /// The address the page had before, which its counts take in.
    former: Option<String>,
}

impl From<&Page<'_>> for StatisticsRow {
    fn from(page: &Page<'_>) -> Self {
        Self {
            path: page.path.to_owned(),
            title: page.title.trim_end_matches(" · escapewheel.org").to_owned(),
            addresses: page.counted_addresses(),
            former: page.former.map(str::to_owned),
        }
    }
}

/// The fragment of a page's row on Statistics.
fn statistics_row_id(path: &str) -> String {
    if path == "/" {
        "page-home".to_owned()
    } else {
        format!("page-{}", path.trim_matches('/').replace('/', "-"))
    }
}

/// The heading shared by the counts tables, with a column for the row's label.
fn statistics_table_head(out: &mut String, columns: &[&str]) {
    out.push_str("<thead><tr><td></td>");
    for column in columns {
        let _ = write!(out, "<th scope=\"col\">{}</th>", escape(column));
    }
    out.push_str("</tr></thead>\n");
}

fn statistics_table(out: &mut String, list: &str, columns: &[&str]) {
    let _ = writeln!(out, "<table data-list=\"{list}\">");
    statistics_table_head(out, columns);
    out.push_str("<tbody></tbody>\n</table>\n");
}

fn statistics_rows(out: &mut String, pages: &[StatisticsRow]) -> Result<(), String> {
    let mut ids = BTreeMap::new();
    for row in pages {
        let id = statistics_row_id(&row.path);
        let old = row.former.as_deref().map(statistics_row_id);
        for id in std::iter::once(&id).chain(&old) {
            if let Some(first) = ids.insert(id.clone(), &row.path) {
                return Err(format!(
                    "Statistics: {first} and {} have the same row id {id}",
                    row.path
                ));
            }
        }
        let former = row.former.as_ref().map_or_else(String::new, |path| {
            format!(" data-former=\"{}\"", escape(path))
        });
        // A bookmark to the row under the page's former address finds it.
        let old = old.map_or_else(String::new, |id| {
            format!("<span id=\"{}\"></span>", escape(&id))
        });
        let _ = writeln!(
            out,
            "<tr id=\"{}\" data-addresses=\"{}\"{former}><th scope=\"row\">{old}<a href=\"{}\">{}</a></th><td data-count=\"rotations\"></td><td data-count=\"witnesses\"></td></tr>",
            escape(&id),
            escape(&row.addresses),
            escape(&row.path),
            escape(&row.title),
        );
    }
    Ok(())
}

fn statistics_page(
    copy: &str,
    settings: &Settings,
    pages: &[StatisticsRow],
) -> Result<String, String> {
    let words = &STATISTICS_WORDS;
    let counts = escape(&settings.counts);
    let mut out = format!(
        "<article class=\"statistics\" data-counts=\"{counts}\" data-word-not-known=\"{}\" data-word-face=\"{}\">\n<h1>{}</h1>\n{copy}<div class=\"statistics-totals\">\n",
        escape(words.not_known),
        escape(words.face),
        escape(words.title),
    );
    for (count, label) in [
        ("rotations", words.rotations),
        ("witnesses", words.witnesses),
    ] {
        let _ = writeln!(
            out,
            "<div class=\"statistics-total\">{} <span data-count=\"{count}\"></span></div>",
            escape(label)
        );
    }
    out.push_str("</div>\n");

    let rotations = [words.rotations];
    let witnesses = [words.witnesses];
    let both = [words.rotations, words.witnesses];
    statistics_table(&mut out, "kinds", &rotations);
    statistics_table(&mut out, "forms", &both);
    let _ = writeln!(out, "<h2>{}</h2>", escape(words.by_day));
    statistics_table(&mut out, "days", &both);

    let _ = writeln!(
        out,
        "<h2 id=\"pages\">{}</h2>\n<table data-list=\"pages\">",
        escape(words.pages)
    );
    statistics_table_head(&mut out, &both);
    out.push_str("<tbody>\n");
    statistics_rows(&mut out, pages)?;
    out.push_str("</tbody>\n</table>\n");

    for (list, heading, columns) in [
        ("names", words.visitors, rotations.as_slice()),
        ("sources", words.sources, both.as_slice()),
        ("countries", words.countries, both.as_slice()),
        ("languages", words.languages, both.as_slice()),
        ("devices", words.devices, witnesses.as_slice()),
    ] {
        let _ = writeln!(out, "<section>\n<h2>{}</h2>", escape(heading));
        statistics_table(&mut out, list, columns);
        if list == "countries" {
            let _ = writeln!(
                out,
                "<p><a href=\"{}\">{}</a></p>",
                escape(words.credit_address),
                escape(words.credit)
            );
        }
        out.push_str("</section>\n");
    }
    let _ = writeln!(
        out,
        "<p><a href=\"{counts}/index.md\">{}</a></p>\n<p data-no-counts hidden>{}</p>\n</article>\n<script type=\"module\" src=\"/assets/statistics.js\"></script>",
        escape(words.as_text),
        escape(words.none_yet)
    );
    Ok(out)
}

/// Leads a former address on with its bookmark, before the refresh, which
/// drops it, can. It runs where it stands, so that it runs first.
const REDIRECT: &str = "<script src=\"/assets/redirect.js\"></script>\n";

fn page(frame: &Frame, meta: &Page, content: &str) -> Result<String, String> {
    let settings = &frame.settings;
    let canonical_path = meta
        .redirect
        .unwrap_or(meta.path)
        .split('#')
        .next()
        .unwrap_or(meta.path);
    let canonical = format!("{}{}", settings.origin, canonical_path);
    let card = format!("{}{}", settings.origin, meta.card);
    let twin = if meta.twin {
        format!(
            "<link rel=\"alternate\" type=\"text/markdown\" href=\"{}index.md\">\n",
            escape(meta.path)
        )
    } else {
        String::new()
    };
    let og = match meta.published {
        Some(day) => format!(
            "<meta property=\"og:type\" content=\"article\">\n<meta property=\"article:published_time\" content=\"{day}\">\n"
        ),
        None => "<meta property=\"og:type\" content=\"website\">\n".to_owned(),
    };
    let og = if meta.hidden {
        format!("<meta name=\"robots\" content=\"noindex\">\n{og}")
    } else {
        og
    };
    let og = if let Some(to) = meta.redirect {
        let script = if meta.bookmarked { REDIRECT } else { "" };
        format!(
            "<meta http-equiv=\"refresh\" content=\"0; url={}\">\n{script}{og}",
            escape(to)
        )
    } else {
        og
    };
    // The navigation marks the page one is on, or the Wheel for its pages.
    let in_wheel = meta.part.is_some() || [STATIONS.0, THREAD.0].contains(&meta.path);
    let mut nav = if frame.twins.contains(FIRST_SEQUENCE.0) {
        String::from("<nav class=\"archive-menu\" aria-label=\"Site\">")
    } else {
        String::from("<nav aria-label=\"Site\">")
    };
    for (href, name) in NAV {
        let current = if meta.path == href {
            " aria-current=\"page\""
        } else if href == WHEEL.0 && in_wheel {
            " aria-current=\"true\""
        } else {
            ""
        };
        let _ = write!(nav, "<a href=\"{href}\"{current}>{name}</a>");
        if href == WHEEL.0 && frame.twins.contains(FIRST_SEQUENCE.0) {
            let current = if meta.path == FIRST_SEQUENCE.0 {
                " aria-current=\"page\""
            } else {
                ""
            };
            let _ = write!(
                nav,
                "<a href=\"{}\"{current}>{}</a>",
                FIRST_SEQUENCE.0, FIRST_SEQUENCE.1
            );
        }
    }
    nav.push_str("</nav>");
    // The footer maps the site in headed groups, the header's pages among
    // them. The Wheel's group comes first. The template adds the license
    // and the feed.
    let mut foot = String::from("<nav class=\"foot-path\" aria-label=\"Site map\">");
    foot.push_str("<section aria-labelledby=\"foot-wheel\"><h2 id=\"foot-wheel\">Wheel</h2><ul>");
    for (href, name) in NAV {
        if href != WHEEL.0 {
            continue;
        }
        let current = if meta.path == href {
            " aria-current=\"page\""
        } else if meta.part.is_some() {
            " aria-current=\"true\""
        } else {
            ""
        };
        let _ = write!(foot, "<li><a href=\"{href}\"{current}>{name}</a></li>");
    }
    for (path, name) in [STATIONS, THREAD, FIRST_SEQUENCE] {
        if !frame.twins.contains(path) {
            continue;
        }
        let current = if meta.path == path {
            " aria-current=\"page\""
        } else {
            ""
        };
        let _ = write!(foot, "<li><a href=\"{path}\"{current}>{name}</a></li>");
    }
    for (path, label) in &frame.parts {
        let current = match meta.part {
            Some(p) if p == path && meta.path == path => " aria-current=\"page\"",
            Some(p) if p == path => " aria-current=\"true\"",
            _ => "",
        };
        let _ = write!(
            foot,
            "<li><a href=\"{path}\"{current}>{}</a></li>",
            escape(label)
        );
    }
    foot.push_str("</ul></section>");
    // The other groups follow what a reader is after: the reading that
    // explains the Wheel, having a face, the instruments for finding a page,
    // and the site's own record.
    let item = |foot: &mut String, href: &str, name: &str| {
        let current = if meta.path == href {
            " aria-current=\"page\""
        } else {
            ""
        };
        let _ = write!(foot, "<li><a href=\"{href}\"{current}>{name}</a></li>");
    };
    let group = |foot: &mut String, id: &str, name: &str| {
        let _ = write!(
            foot,
            "<section aria-labelledby=\"foot-{id}\"><h2 id=\"foot-{id}\">{name}</h2><ul>"
        );
    };
    group(&mut foot, "learn", "Learn");
    for (href, name) in [PHILOSOPHY, METHOD, GLOSSARY] {
        item(&mut foot, href, name);
    }
    if frame.twins.contains(LIBRARY.0) {
        item(&mut foot, LIBRARY.0, LIBRARY.1);
    }
    if frame.twins.contains(study::LIST.0) {
        item(&mut foot, study::LIST.0, study::LIST.1);
    }
    foot.push_str("</ul></section>");
    group(&mut foot, "use", "Use");
    for (href, name) in [APPROACHES, INSTALL] {
        item(&mut foot, href, name);
    }
    foot.push_str("</ul></section>");
    group(&mut foot, "explore", "Explore");
    item(&mut foot, SEARCH, "Search");
    if frame.twins.contains(TAGS) {
        item(&mut foot, TAGS, "Tags");
    }
    foot.push_str("</ul></section>");
    group(&mut foot, "site", "Site");
    item(&mut foot, "/colophon/", "Colophon");
    item(&mut foot, STATISTICS, STATISTICS_WORDS.label);
    // The home page stays the operator's, with no link to an offer.
    if let Some(title) = &frame.first_turn
        && meta.path != "/"
    {
        item(&mut foot, FIRST_TURN, &escape(title));
    }
    // The site's source, where a visitor takes the faces and the craft the
    // license line offers.
    let _ = write!(
        foot,
        "<li><a href=\"{}\">Source</a></li>",
        escape(&settings.repository)
    );
    foot.push_str("</ul></section>");
    foot.push_str("</nav>\n");
    fill(
        &frame.template,
        &[
            ("title", &escape(meta.title)),
            ("shared", &escape(meta.shared.unwrap_or(meta.title))),
            ("description", &escape(meta.description)),
            (
                "card_alt",
                &escape(meta.card_alt.unwrap_or(&frame.card_alt)),
            ),
            ("canonical", &escape(&canonical)),
            ("card", &escape(&card)),
            ("twin", &twin),
            (
                "research_feed",
                if meta.research_feed {
                    "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"Research · escapewheel.org\" href=\"/research/feed.xml\">\n"
                } else {
                    ""
                },
            ),
            ("og", &og),
            ("mark", &frame.mark),
            ("nav", &nav),
            ("content", content),
            ("foot", &foot),
        ],
    )
}

/// The address under which a face's code is served, and its page.
const FACES: &str = "/faces/";

/// A face's address, as `/faces/<name>/`.
fn face_path(face: &Face) -> String {
    format!("{FACES}{}/", face.name)
}

/// An address as a reader types it: the origin's host, then the path, as
/// `escapewheel.org/faces/x/`.
fn as_typed(settings: &Settings, path: &str) -> String {
    let host = settings
        .origin
        .split_once("://")
        .map_or(settings.origin.as_str(), |(_, host)| host);
    format!("{host}{path}")
}

/// A face's dial, with the canvas the face is drawn on, as every page that
/// draws a face sets it.
fn canvas(face: &Face) -> String {
    let (w, h) = face.size;
    format!(
        "<div class=\"dial\"><canvas data-face=\"{}\" data-width=\"{w}\" data-height=\"{h}\" data-sample=\"{}\"></canvas></div>\n",
        escape(&face_path(face)),
        escape(&face.sample),
    )
}

/// A face's well: its dial, with the canvas the face is drawn on. A large
/// well also holds the control of the face's two forms, the active and the
/// ambient, which names both and shows which is chosen; it is hidden until
/// the face is drawn. The well holds no caption: a face that is not drawn
/// leaves it an empty instrument.
fn dial(face: &Face, large: bool) -> String {
    let mut out = format!(
        "<div class=\"well{}\">\n{}",
        if large { " well-large" } else { "" },
        canvas(face),
    );
    if large {
        out.push_str(FORMS);
    }
    out.push_str("</div>\n");
    out
}

/// What an entry's card shows, for a reader who cannot see it.
fn face_alt(entry: &Entry) -> String {
    match &entry.answered {
        Some(answered) => format!(
            "The watch face {} on a dark ground, over the name {}",
            answered.name, entry.facts.name
        ),
        None => format!(
            "The watch face {} on a dark ground, over its name",
            entry.facts.name
        ),
    }
}

/// What a working that answers is, in a line, where it is described and
/// shared: the face it answers, and its own line.
fn answering_description(entry: &Entry, answered: &source::Answered) -> String {
    format!("A song cast for {}. {}", answered.name, entry.facts.line)
}

/// The address of the entry a working answers.
fn answered_path(answered: &source::Answered) -> String {
    format!("/entries/{}/", answered.slug)
}

/// The working that answers `face`, where one does.
fn answer_to<'a>(entries: &'a [Kept], face: &str) -> Option<&'a Entry> {
    entries
        .iter()
        .map(|(e, _)| e)
        .find(|e| matches!(&e.facts.kind, Kind::Answers(f) if f == face))
}

/// A working that answers, as a listing gives it under the face it answers:
/// the mark of a song and its number and name, leading to its entry.
fn answer_link(answer: &Entry) -> String {
    format!(
        "<span class=\"song-mark\" role=\"img\" aria-label=\"Song\">♪</span> {}",
        entry_linked(answer)
    )
}

/// The block on a working that answers, under its song: the face it
/// answers, small, by the dial a chord draws, with its name, leading to
/// its entry, and the line that says what this working is.
fn answers_block(entry: &Entry) -> String {
    let Some(answered) = &entry.answered else {
        return String::new();
    };
    let path = answered_path(answered);
    format!(
        "<section class=\"section answers\" aria-labelledby=\"answers\"><h2 class=\"label\" id=\"answers\">Answers <a class=\"anchor\" href=\"#answers\" aria-label=\"Link to Answers\">#</a></h2>\n<ul class=\"chord-faces\">\n<li><a class=\"face-link\" href=\"{path}\" tabindex=\"-1\" aria-hidden=\"true\">{}</a><a class=\"name\" href=\"{path}\">{}</a></li>\n</ul>\n<p>This working is a song cast for {}.</p>\n</section>\n",
        small(answered.face.as_ref()).trim_end(),
        escape(&answered.name),
        escape(&answered.name),
    )
}

/// A face's own page: the face alone and live, its line, and a head that
/// points to its entry, where its text is. Its well has no `well-large`, so
/// that no track is drawn, and holds the line after the dial, since the
/// script finds the control of the forms within the well. `card` is the
/// entry's card's address under the origin, and `shared` its entry's title
/// where it is shared, which the page shares as its own.
fn alone_page(
    template: &str,
    entry: &Entry,
    face: &Face,
    parts: &[Part],
    settings: &Settings,
    (card, shared): (&str, &str),
) -> Result<String, String> {
    let path = entry_path(entry);
    let title = format!("{} · escapewheel.org", named(entry, parts).1);
    let description = format!("{}, alone and live, drawn from its code.", entry.facts.name);
    let content = format!(
        "<div class=\"well\">\n{}<div class=\"alone-line\"><h1 class=\"alone-name\"><a href=\"{}\">{}</a></h1>{FORMS}<button type=\"button\" class=\"full\" hidden>Full screen</button></div>\n</div>\n",
        canvas(face),
        escape(&path),
        named(entry, parts).0,
    );
    let twin = format!(
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"{}index.md\">\n",
        escape(&path)
    );
    let og = format!(
        "<meta property=\"og:type\" content=\"article\">\n<meta property=\"article:published_time\" content=\"{}\">\n",
        day(&entry.facts.published)
    );
    fill(
        template,
        &[
            ("title", &escape(&title)),
            ("shared", &escape(shared)),
            ("description", &escape(&description)),
            ("canonical", &escape(&format!("{}{path}", settings.origin))),
            ("card", &escape(&format!("{}{card}", settings.origin))),
            ("card_alt", &escape(&face_alt(entry))),
            ("twin", &twin),
            ("og", &og),
            ("content", &content),
        ],
    )
}

/// The control of a face's two forms. A face starts in its active form.
const FORMS: &str = "<div class=\"forms\" role=\"group\" aria-label=\"Form\" hidden><button type=\"button\" data-form=\"active\" aria-pressed=\"true\">Active</button><button type=\"button\" data-form=\"ambient\" aria-pressed=\"false\">Ambient</button></div>\n";

fn day(value: &toml::value::Datetime) -> String {
    date(value).unwrap_or_default()
}

/// A working's number in the Thread, as `#12`.
fn casting(entry: &Entry) -> String {
    format!("#{}", entry.facts.thread)
}

/// A working by its number in the Thread and its name, as `#12 Perfusion`.
fn titled(entry: &Entry) -> String {
    format!("{} {}", casting(entry), entry.facts.name)
}

/// The same as HTML, the number in its own span.
fn titled_html(entry: &Entry) -> String {
    format!(
        "<span class=\"number\">{}</span> {}",
        casting(entry),
        escape(&entry.facts.name)
    )
}

/// A link to a working by its number and name.
fn entry_linked(entry: &Entry) -> String {
    format!(
        "<a href=\"{}\">{}</a>",
        entry_path(entry),
        escape(&titled(entry))
    )
}

/// The same, to its Markdown twin.
fn entry_linked_md(entry: &Entry) -> String {
    format!("[{}]({}index.md)", titled(entry), entry_path(entry))
}

/// The entries of the faces a station lists, in casting order. The check
/// holds every listed face to an entry, so a station with faces has all
/// their entries.
fn entries_of<'a>(station: &Station, entries: &'a [Kept]) -> Vec<&'a Kept> {
    station
        .faces
        .iter()
        .filter_map(|face| {
            entries
                .iter()
                .find(|(e, _)| e.face() == Some(face.as_str()))
        })
        .collect()
}

/// A station by its number and name, linked to its place on its part's page,
/// as `№ 14 Suññatā`.
fn station_linked(place: &Place) -> String {
    format!(
        "<a href=\"{}\">{}</a>",
        place.href(),
        escape(&place.title())
    )
}

/// Where a station stands in the Wheel.
#[derive(Clone, Copy)]
struct Place<'a> {
    part: &'a Part,
    pass: &'a Pass,
    /// Its number in the Map.
    seq: u32,
    station: &'a Station,
}

impl Place<'_> {
    /// The place by name, as a page's foot gives it: the part and the pass
    /// by its short name, as `The Hub · Pass 1`.
    fn name(&self) -> String {
        format!("{} · {}", self.part.facts.label, self.pass.short())
    }

    /// The station by its number and name, as `№ 14 Suññatā`.
    fn title(&self) -> String {
        station_title(self.seq, &self.station.name)
    }

    /// The station's own place on its part's page.
    fn href(&self) -> String {
        format!("{}#{}", part_path(self.part), self.station.slug())
    }

    /// The station's page, or, where it has none, its place on its part's.
    fn page(&self) -> String {
        station_path(self.station).unwrap_or_else(|| self.href())
    }
}

/// The place of the station whose face is `face`.
fn place<'a>(parts: &'a [Part], face: &str) -> Option<Place<'a>> {
    places(parts).find(|place| place.station.faces.iter().any(|f| f == face))
}

/// Every station's place, in the Map's order, from № 0.
fn places(parts: &[Part]) -> impl Iterator<Item = Place<'_>> {
    let held = parts.iter().flat_map(|part| {
        part.facts.passes.iter().flat_map(move |pass| {
            pass.stations
                .iter()
                .map(move |station| (part, pass, station))
        })
    });
    (0..).zip(held).map(|(seq, (part, pass, station))| Place {
        part,
        pass,
        seq,
        station,
    })
}

/// One step along the path: where it leads, and its name, as HTML.
struct Step {
    href: String,
    name: String,
}

/// The path's navigation at a page's foot: its neighbours by name, each
/// with an arrow, and between them the page's place. A side with no
/// neighbour keeps its place, empty, so the middle stays centred.
fn path_nav(before: Option<Step>, place: Option<Step>, after: Option<Step>) -> String {
    let mut out = String::from("<nav class=\"path-nav\" aria-label=\"The path\">");
    for (rel, step) in [("prev", before), ("up", place), ("next", after)] {
        match (rel, step) {
            ("prev", Some(s)) => {
                let _ = write!(
                    out,
                    "<a rel=\"prev\" href=\"{}\"><span class=\"dir\">←</span> {}</a>",
                    s.href, s.name
                );
            }
            ("next", Some(s)) => {
                let _ = write!(
                    out,
                    "<a rel=\"next\" href=\"{}\">{} <span class=\"dir\">→</span></a>",
                    s.href, s.name
                );
            }
            (_, Some(s)) => {
                let _ = write!(out, "<a rel=\"up\" href=\"{}\">{}</a>", s.href, s.name);
            }
            ("up", None) => {}
            (_, None) => out.push_str("<span></span>"),
        }
    }
    out.push_str("</nav>\n");
    out
}

/// The method's copy with each letter of a code block held to its number by
/// a no-break space, as `T 19`, so that a row too long for a phone turns
/// between two pairs and never inside one, and each dot between pairs held to
/// the pair before it. The twin keeps the plain spaces.
fn pairs_kept(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_pre = false;
    let mut chars = html.char_indices();
    while let Some((at, c)) = chars.next() {
        let rest = &html[at..];
        if rest.starts_with("<pre") {
            in_pre = true;
        } else if rest.starts_with("</pre>") {
            in_pre = false;
        }
        out.push(c);
        let alone = !html[..at].ends_with(char::is_alphanumeric);
        let mut next = rest.chars().skip(1);
        if in_pre
            && c.is_ascii_uppercase()
            && alone
            && next.next() == Some(' ')
            && next.next().is_some_and(|n| n.is_ascii_digit())
        {
            chars.next();
            out.push('\u{a0}');
        }
        if in_pre && c.is_ascii_digit() && rest[1..].starts_with(" ·") {
            chars.next();
            out.push('\u{a0}');
        }
    }
    out
}

/// The method as a step on the path.
fn method_step() -> Step {
    Step {
        href: METHOD.0.to_owned(),
        name: METHOD.1.to_owned(),
    }
}

/// A part as a step on the path, by its label, as `Quarter II`.
fn part_step(part: &Part) -> Step {
    Step {
        href: part_path(part),
        name: escape(&part.facts.label),
    }
}

/// The Wheel's page's section of the faces with no station, as the step up
/// from the entry of one: the Wheel, at that section.
fn apart_step(entry: &Entry, apart: Option<&Apart>) -> Option<Step> {
    let heading = apart.and_then(|a| a.heading.as_deref())?;
    entry.apart.is_some().then(|| Step {
        href: format!("{}#{}", WHEEL.0, source::anchor(heading)),
        name: "The Wheel".to_owned(),
    })
}

/// The Wheel's page as a step on the path.
fn home_step() -> Step {
    Step {
        href: WHEEL.0.to_owned(),
        name: WHEEL.1.to_owned(),
    }
}

type StationPages<'a> = BTreeMap<u32, &'a Destination>;

fn station_title(seq: u32, title: &str) -> String {
    format!("№ {seq} {title}")
}

/// The names an entry's sections link, each with its page: every station's
/// name as the Wheel writes it, to its place on its part's page, and every
/// entry's name, to the entry. A name two stations bear leads to neither.
fn wheel_names(parts: &[Part], entries: &[(Entry, Option<Face>)]) -> Vec<(String, String)> {
    let stations: Vec<(&str, String)> = places(parts)
        .map(|place| (place.station.name.as_str(), place.href()))
        .collect();
    let mut names: Vec<(String, String)> = stations
        .iter()
        .filter(|(name, _)| stations.iter().filter(|(n, _)| n == name).count() == 1)
        .map(|(name, href)| ((*name).to_owned(), href.clone()))
        .collect();
    // A working that answers gives no name the site links: its title may be
    // a phrase another page holds, and that page does not change.
    names.extend(
        entries
            .iter()
            .filter(|(e, _)| e.face().is_some())
            .map(|(e, _)| (e.facts.name.clone(), entry_path(e))),
    );
    names
}

/// The links of `entry`'s sections: the glossary's terms and the Wheel's
/// names, but none to the entry itself or to its own station.
fn section_links(
    links: &Links,
    names: &[(String, String)],
    parts: &[Part],
    entry: &Entry,
) -> Links {
    let own = links.with_names(names).except(&entry_path(entry));
    match place(parts, entry.pictured()) {
        Some(p) => own.except(&p.href()),
        None => own,
    }
}

/// The tags' index.
const TAGS: &str = "/tags/";

/// A facet's page, as `/tags/condition/`.
fn facet_path(facet: &Facet) -> String {
    format!("{TAGS}{}/", facet.key)
}

/// A tag's page, under its facet's, as `/tags/condition/rumination/`.
fn tag_path(facet: &Facet, value: &str) -> String {
    format!("{TAGS}{}/{}/", facet.key, source::anchor(value))
}

/// Whether `path` is a page of the tags: their index, a facet's page or a
/// tag's own. The search index leaves them out, since each entry's record
/// carries its tags.
fn of_tags(path: &str) -> bool {
    path.starts_with(TAGS)
}

/// An entry with its face, once the face's code is kept.
type Kept = (Entry, Option<Face>);

/// A tag's value with its entries, in the Wheel's order.
type Tagged<'a> = (&'a str, Vec<&'a Kept>);

/// A facet in use, with its values.
type Faceted<'a> = (&'static Facet, Vec<Tagged<'a>>);

/// The tags in use, by facet in the facets' order. A closed facet's values
/// stand in the facet's own order and any other's in alphabetical order,
/// each with its entries in the Wheel's order.
fn tags(entries: &[Kept]) -> Vec<Faceted<'_>> {
    let mut found: Vec<Faceted> = Vec::new();
    for facet in &source::FACETS {
        let mut values: Vec<Tagged> = Vec::new();
        for pair in entries {
            for (f, of) in pair.0.facts.facets() {
                if f != facet {
                    continue;
                }
                for value in of {
                    match values.iter_mut().find(|(v, _)| *v == value) {
                        Some((_, of)) => of.push(pair),
                        None => values.push((value, vec![pair])),
                    }
                }
            }
        }
        values.sort_by_key(|(v, _)| {
            let place = facet.closed.and_then(|set| set.iter().position(|c| c == v));
            (place, alphabetical(v), (*v).to_owned())
        });
        if !values.is_empty() {
            found.push((facet, values));
        }
    }
    found
}

/// An entry's tags, set apart by facet in the facets' order: each facet's
/// label, then its values, each a link to the tag's page.
fn tag_list(entry: &Entry, words: &Words) -> String {
    let facets = entry.facts.facets();
    if facets.is_empty() {
        return String::new();
    }
    let mut out = String::from("<dl class=\"tags\" aria-label=\"Tags\">\n");
    for (facet, values) in facets {
        let links: Vec<String> = values
            .iter()
            .map(|v| {
                format!(
                    "<a rel=\"tag\" href=\"{}\">{}</a>",
                    tag_path(facet, v),
                    escape(&words.shown(v))
                )
            })
            .collect();
        let _ = writeln!(
            out,
            "<div><dt>{}</dt><dd>{}</dd></div>",
            facet.label,
            links.join(", ")
        );
    }
    out.push_str("</dl>\n");
    out
}

/// A tag's page: its facet over its value, and its entries, each as a
/// station stands on its part's page, with its face, its station's name and
/// line, and its own name.
fn tag_page(facet: &Facet, value: &str, of: &[&Kept], parts: &[Part], words: &Words) -> String {
    let mut out = format!(
        "<article class=\"tag-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{}\">{}</a><h1>{}</h1></header>\n<ol class=\"stations\">\n",
        facet_path(facet),
        facet.label,
        escape(&words.shown(value))
    );
    for (entry, face) in of {
        // A face with no station stands under its own name and line, where
        // another stands under its station's; the check hands it last.
        if let Some(line) = entry.apart_line() {
            let _ = writeln!(
                out,
                "<li class=\"station made\">\n{}<div class=\"what\"><a class=\"entry-link name\" href=\"{}\">{}</a><span class=\"line\">{}</span></div>\n</li>",
                small_linked(entry.dial(face.as_ref()), entry),
                entry_path(entry),
                titled_html(entry),
                escape(line),
            );
            continue;
        }
        let place = place(parts, entry.pictured());
        let name = place.map_or_else(String::new, |p| {
            format!(
                "<span class=\"name\"><span class=\"number\">№ {}</span> {}</span>",
                p.seq,
                escape(&p.station.name)
            )
        });
        let line = place
            .and_then(|p| p.station.line.as_deref())
            .map(|l| format!("<span class=\"line\">{}</span>", escape(l)))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "<li class=\"station made\">\n{}<div class=\"what\">{name}{line}<a class=\"entry-link\" href=\"{}\">{}</a></div>\n</li>",
            small_linked(entry.dial(face.as_ref()), entry),
            entry_path(entry),
            titled_html(entry),
        );
    }
    out.push_str("</ol>\n</article>\n");
    out
}

/// What a facet is, and its values in use, as one flowing list.
fn facet_values(facet: &Facet, values: &[Tagged], words: &Words) -> String {
    let mut out = format!(
        "<p class=\"facet-note\">{}</p>\n<ul class=\"tag-index\">",
        escape(facet.note)
    );
    for (value, _) in values {
        let _ = write!(
            out,
            "<li><a href=\"{}\">{}</a></li>",
            tag_path(facet, value),
            escape(&words.shown(value)),
        );
    }
    out.push_str("</ul>\n");
    out
}

/// A facet's page: what it is, and its values.
fn facet_page(facet: &Facet, values: &[Tagged], words: &Words) -> String {
    format!(
        "<article class=\"tag-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{TAGS}\">Tags</a><h1>{}</h1></header>\n{}</article>\n",
        facet.heading,
        facet_values(facet, values, words)
    )
}

/// The tags' index: each facet in use under its name, which leads to its
/// page, with what it is and its values.
fn tags_page(tags: &[Faceted], words: &Words) -> String {
    let mut out = String::from("<article class=\"tag-page\">\n<h1>Tags</h1>\n");
    for (facet, values) in tags {
        let _ = writeln!(
            out,
            "<section class=\"facet\" aria-labelledby=\"{key}\"><h2 class=\"label\" id=\"{key}\"><a href=\"{}\">{}</a></h2>\n{}</section>",
            facet_path(facet),
            facet.heading,
            facet_values(facet, values, words),
            key = facet.key,
        );
    }
    out.push_str("</article>\n");
    out
}

/// The words of an entry's link to its face's place on the Installation
/// page, which says both.
const INSTALLED: &str = "What it reads, and how it reaches a watch";

/// A face's place on the Installation page.
fn installed(face: &Face) -> String {
    format!("{}#{}", INSTALL.0, face.name)
}

/// The Installation page under its copy: what every package declares, then
/// each kept face in the entries' order with what its code reads. The
/// package's facts are read from the record face-unpack wrote of it and what
/// the code reads from the code (`package.rs`), so the page says nothing a
/// check has not proven. It offers no package: the repository keeps none
/// (ADR 0043).
fn install_page(copy: &str, (parts, entries): (&[Part], &[(Entry, Option<Face>)])) -> String {
    let kept: Vec<(&Entry, &Face)> = entries
        .iter()
        .filter_map(|(e, f)| f.as_ref().map(|f| (e, f)))
        .collect();
    let (requires, format) = common(&kept);
    let mut out = format!(
        "<article class=\"colophon install\">\n<h1>{}</h1>\n{copy}",
        INSTALL.1
    );
    if kept.is_empty() {
        out.push_str("</article>\n");
        return out;
    }
    // The labels' ids hold an underscore, which no face's name can, so that
    // none is ever a face's anchor.
    out.push_str("<section aria-labelledby=\"every_package\"><h2 class=\"label\" id=\"every_package\">Every package</h2>\n<dl class=\"data\">\n");
    if let Some(requires) = &requires {
        let _ = writeln!(out, "<dt>Requires</dt><dd>{}</dd>", escape(requires));
    }
    if let Some(format) = &format {
        let _ = writeln!(out, "<dt>Format</dt><dd>{}</dd>", escape(format));
    }
    let _ = write!(
        out,
        "<dt>Code</dt><dd>None</dd>\n<dt>Permissions</dt><dd>None declared</dd>\n<dt>Signed by</dt><dd>{}</dd>\n</dl>\n</section>\n<section aria-labelledby=\"the_faces\"><h2 class=\"label\" id=\"the_faces\">The faces</h2>\n",
        package::SIGNER
    );
    for (entry, face) in kept {
        let _ = write!(
            out,
            "<section class=\"package\" id=\"{}\"><h3><a href=\"{}\">{}</a></h3>\n<dl class=\"data\">\n<dt>Reads</dt><dd>{}</dd>\n",
            escape(&face.name),
            escape(&entry_path(entry)),
            named(entry, parts).0,
            escape(&package::reads_line(&face.reads)),
        );
        if requires.is_none() {
            let _ = writeln!(
                out,
                "<dt>Requires</dt><dd>{}</dd>",
                escape(&package::requires(face.package.min_sdk))
            );
        }
        if format.is_none() {
            let _ = writeln!(
                out,
                "<dt>Format</dt><dd>{}</dd>",
                escape(&format_words(&face.package.format))
            );
        }
        out.push_str("</dl>\n</section>\n");
    }
    out.push_str("</section>\n</article>\n");
    out
}

/// The offer page of The First Turn: its copy under its title, the copy's
/// checkout link leading to the merchant while buying is open and set as its
/// words while it is paused. The HTML and the twin read the same links.
fn first_turn_page(
    offer: &check::FirstTurnOffer,
    links: &markdown::Links,
) -> Result<(String, String), String> {
    let checkout = offer.checkout.as_ref().map(url::Url::as_str);
    let copy = markdown::resolve(&offer.copy, check::CHECKOUT_LINK, checkout);
    // The copy holds no other link off the site, so each one is the checkout.
    let body = markdown::render_linked(&copy, links)?.replace(
        "<a href=\"https://",
        "<a rel=\"noreferrer\" href=\"https://",
    );
    let html = format!(
        "<article class=\"first-turn\">\n<h1>{}</h1>\n{body}</article>\n",
        escape(&offer.title)
    );
    Ok((html, twin::page(&offer.title, &copy)))
}

/// Approaches: its copy, then every published face's own address, in the
/// Wheel's order, computed so that a new entry joins it unasked.
fn approaches_page(copy: &str, parts: &[Part], entries: &[Kept]) -> String {
    let mut out = format!(
        "<article class=\"approaches\">\n<h1>{}</h1>\n{copy}",
        APPROACHES.1
    );
    let kept: Vec<(&Entry, &Face)> = entries
        .iter()
        .filter_map(|(e, f)| f.as_ref().map(|f| (e, f)))
        .collect();
    if !kept.is_empty() {
        out.push_str("<h2 class=\"label\">The faces</h2>\n<ul class=\"approach-faces\">\n");
        for (entry, face) in kept {
            let _ = writeln!(
                out,
                "<li><a href=\"{}\">{}</a></li>",
                escape(&face_path(face)),
                named(entry, parts).0
            );
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</article>\n");
    out
}

/// What the kept faces' packages all declare: what they require of a watch
/// and their format, each in words, or none where two packages differ. A
/// line that all share stands once for every package, and one that differs
/// stands with each face.
fn common(kept: &[(&Entry, &Face)]) -> (Option<String>, Option<String>) {
    let shared = |of: &dyn Fn(&Face) -> String| {
        let mut values = kept.iter().map(|(_, f)| of(f));
        let first = values.next()?;
        values.all(|v| v == first).then_some(first)
    };
    (
        shared(&|f| package::requires(f.package.min_sdk)),
        shared(&|f| format_words(&f.package.format)),
    )
}

/// A package's format, in words.
fn format_words(version: &str) -> String {
    format!("Watch Face Format, version {version}")
}

/// The share action, under an entry's data: one button, which
/// `site/share.js` shows where the device can share or copy a link, and a
/// place for its quiet word that the link was copied. The paragraph keeps
/// its height while the button is hidden, so nothing moves when it shows.
const SHARE: &str = "<p class=\"share\"><button type=\"button\" hidden>Share this entry</button><span role=\"status\"></span></p>\n<script type=\"module\" src=\"/assets/share.js\"></script>\n";

/// The face's code, as served beside the pages.
fn code(face: &Face) -> String {
    format!("/faces/{}/{}", face.name, face.watchface)
}

/// An entry's name as a listing in the Wheel's order gives it: its station
/// and then the working, each with its number, as `№ 1 Strength · #14 Marrow`;
/// a face with no station by its own alone, as `#10 Unison`. As HTML, each
/// number in its own span, and as Markdown.
fn named(entry: &Entry, parts: &[Part]) -> (String, String) {
    match place(parts, entry.pictured()) {
        Some(p) => (
            format!(
                "<span class=\"number\">№ {}</span> {} · {}",
                p.seq,
                escape(&p.station.name),
                titled_html(entry)
            ),
            format!("{} · {}", p.title(), titled(entry)),
        ),
        None => (titled_html(entry), titled(entry)),
    }
}

/// A mark of one of the Braid's strands, named by its class: an open circle
/// for the clearing, a closed one for the charging, and a ringed dot for the
/// third force.
fn strand_mark(strand: &str) -> String {
    format!("<span class=\"strand-mark {strand}\" aria-hidden=\"true\"></span>")
}

/// An anchor seed's mark, which is no strand's: a lozenge.
const SEED: &str = "<span class=\"seed-mark\" aria-hidden=\"true\"></span>";

const MAGIC: &str = "magic-as-technique";
const PHILOSOPHY_ALIASES: [(&str, &str); 3] = [
    ("clarke-read-backwards", ""),
    ("engineering", "an-idea-met-again"),
    ("one-mind", "one-mind"),
];

fn index_bookmarks(essay: &Essay, essays: &[Essay]) -> String {
    let mut anchors = String::new();
    for (old, section) in PHILOSOPHY_ALIASES {
        let matches = if section.is_empty() {
            essay.id == MAGIC
        } else {
            essay.parent() == Some(MAGIC) && essay.fragment() == section
        };
        if matches
            && !essays
                .iter()
                .any(|e| e.fragment() == old || e.sections.iter().any(|(id, _)| id == old))
        {
            let _ = write!(anchors, "<span id=\"{old}\" data-moved-fragment></span>");
        }
    }
    anchors
}

/// The old fragments still identify the corresponding links in the index.
fn contents(essays: &[Essay]) -> (String, String) {
    let mut html = String::from("<ol class=\"essays\">\n");
    let mut md = String::new();
    for essay in essays.iter().filter(|e| e.parent().is_none()) {
        let path = &essay.path;
        let aliases = index_bookmarks(essay, essays);
        let _ = writeln!(
            html,
            "<li><a id=\"{}\" href=\"{path}\"><span>{aliases}{}</span><span class=\"zone-arrow\" aria-hidden=\"true\">→</span></a>",
            essay.fragment(),
            escape(&essay.title)
        );
        md.push_str("1. ");
        if essay.explicit_id {
            let _ = write!(md, "<a id=\"{}\"></a>", essay.fragment());
        }
        md.push_str(&aliases);
        let _ = writeln!(md, "[{}]({path})", essay.title);
        for (id, name) in &essay.sections {
            let _ = writeln!(
                html,
                "<a class=\"essay-section\" id=\"{id}\" href=\"{path}#{id}\">{}</a>",
                escape(name)
            );
            let _ = writeln!(md, "   - <a id=\"{id}\"></a>[{name}]({path}#{id})");
        }
        chapter_links(essay, essays, &mut html, &mut md, "   ");
        html.push_str("</li>\n");
    }
    html.push_str("</ol>\n");
    if essays.iter().any(|e| e.parent().is_some()) {
        html.push_str(PHILOSOPHY_BOOKMARKS);
    }
    (html, md)
}

const PHILOSOPHY_BOOKMARKS: &str =
    "<script type=\"module\" src=\"/assets/philosophy-bookmarks.js\"></script>\n";

fn chapter_links(
    essay: &Essay,
    essays: &[Essay],
    html: &mut String,
    md: &mut String,
    indent: &str,
) {
    for chapter in essays.iter().filter(|e| e.parent() == Some(&essay.id)) {
        let id = chapter.fragment();
        let aliases = index_bookmarks(chapter, essays);
        let _ = writeln!(
            html,
            "<a class=\"essay-section\" id=\"{id}\" href=\"{}\" data-moved-fragment><span>{aliases}{}</span></a>",
            chapter.path,
            escape(&chapter.title)
        );
        let _ = writeln!(
            md,
            "{indent}- <a id=\"{id}\"></a>{aliases}[{}]({})",
            chapter.title, chapter.path
        );
    }
}

fn essay_page(
    essays: &[Essay],
    i: usize,
    compact: &str,
    links: &Links,
    mark: &str,
    dial: &str,
) -> Result<(String, String), String> {
    let essay = &essays[i];
    let (before, after) = (essays[..i].last(), essays.get(i + 1));
    let step = |e: &Essay| Step {
        href: e.path.clone(),
        name: escape(&e.title),
    };
    let up = Step {
        href: PHILOSOPHY.0.to_owned(),
        name: PHILOSOPHY.1.to_owned(),
    };
    let nav = path_nav(before.map(step), Some(up), after.map(step));
    let body = if essay.body.starts_with("**") || !dial.is_empty() {
        format!(
            "<section class=\"lead\">\n{}</section>\n",
            lead(&essay.body, links, mark)?
        )
    } else {
        markdown::render_linked(&essay.body, links)?
    };
    let mut chapters = String::new();
    let mut chapters_md = String::new();
    chapter_links(essay, essays, &mut chapters, &mut chapters_md, "");
    if !chapters.is_empty() {
        chapters = format!(
            "<nav class=\"essays\" aria-label=\"In this argument\">\n{chapters}</nav>\n{PHILOSOPHY_BOOKMARKS}"
        );
    }
    let line = format!("<p class=\"theme\">{}</p>\n", escape(compact));
    let html = format!(
        "<article class=\"philosophy\">\n<a class=\"up\" href=\"/philosophy/\">Philosophy</a>\n<h1 id=\"{}\">{}</h1>\n{line}{dial}{}{chapters}{nav}</article>\n",
        essay.fragment(),
        escape(&essay.title),
        headings_anchored(&body, &essay.body)
    );
    let link = |e: &Essay| format!("[{}]({})", e.title, e.path);
    let copy = format!("{compact}\n\n{}", essay.body);
    let mut md = twin::page(&essay.title, &copy);
    if !chapters_md.is_empty() {
        let _ = write!(md, "\n{chapters_md}");
    }
    md.push_str(&twin::path_line(
        before.map(link),
        Some("[Philosophy](/philosophy/)".into()),
        after.map(link),
    ));
    Ok((html, md))
}

/// The Philosophy page: its title, then the essay that opens its copy, set
/// in the lead's type as the home page set it until the operator's welcome
/// took its place (their decision of 2026-12-06), and then the rest of the
/// copy, from its first heading, as a page of copy is set.
fn philosophy_page(copy: &str, links: &Links, mark: &str) -> Result<String, String> {
    let at = if copy.starts_with('#') {
        0
    } else {
        copy.find("\n#").map_or(copy.len(), |i| i + 1)
    };
    let (essay, rest) = copy.split_at(at);
    let essay = if essay.trim().is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"lead\">\n{}</section>\n",
            lead(essay, links, mark)?
        )
    };
    Ok(format!(
        "<article class=\"philosophy\">\n<h1>{}</h1>\n{essay}{}</article>\n",
        PHILOSOPHY.1,
        headings_anchored(&markdown::render_linked(rest, links)?, rest)
    ))
}

/// `html`, rendered from the Markdown `text`, with each `<h2>` and `<h3>`
/// given an id made from its words, so that a link can land on a section of
/// the Method or Philosophy page. Lowercase the words and turn each run of
/// characters other than letters and digits into one hyphen. The welcome's
/// "practical magic" thus links to `Magic as technique` at
/// `#magic-as-technique`. An id that the page's `main` or an earlier heading
/// has taken takes a number after it, so that each heading's id is its own,
/// and a heading with no letter or digit is a `section`.
fn headings_anchored(html: &str, text: &str) -> String {
    let mut taken: BTreeSet<String> = BTreeSet::from(["main".to_owned()]);
    let ids = markdown::headings(text)
        .into_iter()
        .filter(|(level, _)| matches!(level, 2 | 3))
        .map(|(_, words)| {
            let id = source::heading_anchor(&words);
            let id = if id.is_empty() {
                "section".to_owned()
            } else {
                id
            };
            let id = (1..)
                .map(|n| {
                    if n == 1 {
                        id.clone()
                    } else {
                        format!("{id}-{n}")
                    }
                })
                .find(|id| !taken.contains(id))
                .unwrap_or_default();
            taken.insert(id.clone());
            id
        });
    with_ids(html, &HEADINGS, ids.map(Some))
}

/// The headings that take an id.
const HEADINGS: [&str; 2] = ["<h2>", "<h3>"];

/// `html` with each element that opens with one of `tags` given the next of
/// `ids`, where that is one.
fn with_ids(html: &str, tags: &[&str], mut ids: impl Iterator<Item = Option<String>>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((at, tag)) = tags
        .iter()
        .filter_map(|tag| rest.find(tag).map(|at| (at, tag)))
        .min()
    {
        let Some(id) = ids.next() else {
            break;
        };
        // Up to the `>` that closes the opening tag.
        let end = at + tag.len() - 1;
        out.push_str(&rest[..end]);
        if let Some(id) = id {
            out.push_str(&format!(" id=\"{id}\""));
        }
        out.push('>');
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The essay that opens the Philosophy page. Where it opens with its ideas, they and the
/// paragraph on what comes of them stand as one figure, drawn beside them:
/// one rule down the gutter; the first idea's mark, open, on one side of it, and the
/// second's, closed, on the other; beside the third, their alternation, the
/// two marks taking turns down the rule, each on its side; and at the rule's
/// end, beside what comes of them, the mark. Nothing in it crosses. `mark`
/// is the small mark, which takes the figure's ink.
fn lead(copy: &str, links: &Links, mark: &str) -> Result<String, String> {
    let blocks = markdown::render_linked_blocks(copy, links)?;
    if !source::opening(&markdown::named(copy))? {
        return Ok(blocks.iter().map(|block| markdown::lines(block)).collect());
    }
    let mark = without(mark, "<style>", "</style>");
    let [clearing, charging, third] = ["clearing", "charging", "third-force"].map(strand_mark);
    Ok(format!(
        "<div class=\"genesis\">\n<div class=\"pole clearing\">\n{clearing}{}</div>\n<div class=\"pole charging\">\n{charging}{}</div>\n<div class=\"alternation\">\n<span class=\"braid\">{clearing}{charging}{third}</span>\n{}</div>\n<div class=\"issue\">\n<span class=\"issue-mark\" aria-hidden=\"true\">{}</span>\n{}</div>\n</div>\n{}",
        blocks[0],
        blocks[1],
        blocks[2],
        mark.trim(),
        blocks[3],
        blocks[4..]
            .iter()
            .map(|block| markdown::lines(block))
            .collect::<String>(),
    ))
}

/// Publication order for the feed and the home page: the newest day first,
/// and on one day the later casting first.
fn publication_order(entries: &[Kept]) -> impl Iterator<Item = &Kept> {
    let mut by_day: Vec<_> = entries.iter().collect();
    by_day.sort_by_key(|(e, _)| (day(&e.facts.published), e.facts.thread));
    by_day.into_iter().rev()
}

fn home_song(settings: &Settings, song: &Song) -> String {
    let title = escape(&song.title);
    format!(
        r#"<audio controls preload="none" src="{}" aria-label="{title}"></audio>"#,
        escape(&song_path(settings, song)),
    )
}

fn door_destination(
    destinations: &Destinations,
    id: DestinationId,
) -> Result<&Destination, String> {
    destinations
        .get(&id)
        .ok_or_else(|| format!("site/copy/door.md: no destination for {id:?}"))
}

/// Escape a plain label or description for the Markdown twin.
fn door_text(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>')
            || (c == '&'
                && chars
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '#'))
        {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A description may begin with punctuation that starts a Markdown block.
fn door_line(text: &str) -> String {
    let after_digits = text.trim_start_matches(|c: char| c.is_ascii_digit());
    if let Some(marker) = after_digits.chars().next()
        && ((after_digits.len() == text.len() && matches!(marker, '#' | '-' | '+' | '='))
            || (after_digits.len() < text.len() && matches!(marker, '.' | ')')))
    {
        let start = text.len() - after_digits.len();
        return format!("{}\\{}", &text[..start], door_text(after_digits));
    }
    door_text(text)
}

/// Follow former bookmarks to the essay that now holds them.
fn door_links(copy: &str, essays: &[Essay]) -> String {
    let mut copy = copy.to_owned();
    for essay in essays {
        let old = format!("](/philosophy/#{})", essay.fragment());
        copy = copy.replace(&old, &format!("]({})", essay.path));
    }
    copy
}

struct HomeCard<'a> {
    title: &'a str,
    path: &'a str,
    dial: Option<(&'a Entry, &'a Face)>,
    kicker: Option<String>,
    theme: Option<&'a str>,
    /// The compact phrase and the lead claim, as one paragraph.
    body: Option<String>,
    footing: Vec<String>,
    song: Option<HomeCardSong>,
    archived: bool,
}

struct HomeCardSong {
    label: String,
    path: String,
}

struct HomeCards<'a> {
    settings: &'a Settings,
    destinations: &'a Destinations,
    faces: BTreeMap<&'a str, (&'a Entry, &'a Face)>,
}

fn folded_name(text: &str) -> String {
    let unmarked: String = text.nfd().filter(|&ch| !is_combining_mark(ch)).collect();
    UniCase::unicode(unmarked).to_folded_case()
}

/// Whether `shown` already says `name`, as a word or a run of words.
fn says(shown: &str, name: &str) -> bool {
    let words = |text: &str| {
        let folded = folded_name(text);
        let words: Vec<_> = folded
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        format!(" {} ", words.join(" "))
    };
    words(shown).contains(&words(name))
}

fn home_touchstones(page: &Destination) -> Option<String> {
    let mut shown = vec![page.title.as_str()];
    if let DestinationKind::Domain(domain) = &page.kind {
        shown.extend(domain.seeds.iter().map(|seed| seed.name.as_str()));
    }
    let touchstones: Vec<_> = page
        .claims
        .iter()
        .filter(|claim| claim.stance == Stance::Figures)
        .map(|claim| claim.text.as_str())
        .chain(
            page.concepts()
                .iter()
                .map(|term| term.name.as_str())
                .filter(|name| !shown.iter().any(|said| says(said, name))),
        )
        .take(3)
        .collect();
    (!touchstones.is_empty()).then(|| touchstones.join(" · "))
}

fn home_count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

impl<'a> HomeCards<'a> {
    fn card(&self, id: &DestinationId, mixed: bool, mark_archived: bool) -> HomeCard<'a> {
        let pages = &self.destinations.pages;
        let page = &pages[id];
        let mut card = HomeCard {
            title: &page.title,
            path: &page.path,
            dial: None,
            kicker: None,
            theme: None,
            body: Some(page.description()).filter(|body| !body.is_empty()),
            footing: Vec::new(),
            song: None,
            archived: false,
        };
        let touchstones = home_touchstones(page);
        match (id, &page.kind) {
            (
                DestinationId::Working(slug),
                DestinationKind::Working {
                    thread,
                    song,
                    station,
                    ..
                },
            ) => {
                card.archived = mark_archived && thread_in_first_sequence(*thread);
                card.dial = self.faces.get(slug.as_str()).copied();
                let mut kicker = Vec::new();
                if mixed {
                    kicker.push("Working".to_owned());
                }
                kicker.push(format!("#{thread}"));
                if let Some(slug) = station {
                    let facts = &self.destinations.stations[slug];
                    kicker.push(station_title(facts.seq, &facts.name));
                }
                card.kicker = Some(kicker.join(" · "));
                card.footing.extend(touchstones);
                card.song = song.as_ref().map(|song| HomeCardSong {
                    label: match &song.style {
                        Some(style) => format!("{} · {style}", song.title),
                        None => song.title.clone(),
                    },
                    path: song_path(self.settings, song),
                });
            }
            (DestinationId::Station(_), DestinationKind::Station(slug)) => {
                let facts = &self.destinations.stations[slug];
                let kind = if mixed { "Station · " } else { "" };
                card.kicker = Some(format!(
                    "{kind}№ {} · {}",
                    facts.seq, self.destinations.passes[&facts.pass].short
                ));
                card.footing.extend(touchstones);
                let names: Vec<_> = facts
                    .faces
                    .iter()
                    .filter_map(|id| match id {
                        DestinationId::Working(slug) if self.faces.contains_key(slug.as_str()) => {
                            Some(pages[id].title.as_str())
                        }
                        _ => None,
                    })
                    .collect();
                if !names.is_empty() {
                    card.footing.push(format!(
                        "{} · {}",
                        home_count(names.len(), "face"),
                        names.join(", ")
                    ));
                }
            }
            (DestinationId::Quarter(_), DestinationKind::Domain(domain)) => {
                card.kicker = Some(match &domain.aspect {
                    Some(aspect) => format!("{} · {aspect}", domain.label),
                    None => domain.label.clone(),
                });
                card.theme = Some(&domain.theme);
                // The theme stands above in italic, so a compact phrase
                // that only repeats it is left out.
                let compact = Some(page.compact.as_str()).filter(|line| *line != domain.theme);
                card.body = Some(compose(compact.unwrap_or_default(), page.lead()))
                    .filter(|body| !body.is_empty());
                card.footing.push(if domain.seeds.is_empty() {
                    format!(
                        "{} · {}",
                        home_count(domain.station_count, "station"),
                        home_count(domain.published_face_count, "published face"),
                    )
                } else {
                    domain
                        .seeds
                        .iter()
                        .map(|seed| seed.name.as_str())
                        .collect::<Vec<_>>()
                        .join(" · ")
                });
                card.footing.extend(touchstones);
            }
            (
                DestinationId::Philosophy(essay),
                DestinationKind::Philosophy { parent, position },
            ) => {
                let parent_id = parent.as_ref().unwrap_or(essay);
                let mut count = 0;
                let mut before = 0;
                for child in pages.values() {
                    if let DestinationKind::Philosophy {
                        parent: Some(parent),
                        position: child_position,
                    } = &child.kind
                        && parent == parent_id
                    {
                        count += 1;
                        before += usize::from(child_position < position);
                    }
                }
                card.kicker = Some(if let Some(parent) = parent {
                    let title = &pages[&DestinationId::Philosophy(parent.clone())].title;
                    let kind = if mixed { "Philosophy · " } else { "" };
                    let place = before + 1;
                    format!("{kind}{title} · {place} of {count}")
                } else if count == 0 {
                    "Essay".to_owned()
                } else {
                    format!("Essay · {}", home_count(count, "page"))
                });
                card.footing.extend(touchstones);
            }
            _ => unreachable!("a projected destination has an identity of its own kind"),
        }
        card
    }

    fn row<'id>(
        &self,
        ids: impl IntoIterator<Item = &'id DestinationId>,
        class: &str,
        mixed: bool,
        mark_archived: bool,
        html: &mut String,
        md: &mut String,
    ) -> bool {
        let mut has_audio = false;
        let _ = writeln!(html, "<ul class=\"card-row {class}\">");
        for id in ids {
            let card = self.card(id, mixed, mark_archived);
            has_audio |= card.song.is_some();
            card.write(matches!(id, DestinationId::Working(_)), html, md);
        }
        html.push_str("</ul>\n");
        has_audio
    }
}

impl HomeCard<'_> {
    fn write(&self, working: bool, html: &mut String, md: &mut String) {
        let class = if working {
            "home-card home-card--working"
        } else {
            "home-card"
        };
        let _ = writeln!(html, "<li class=\"{class}\">");
        if let Some((entry, face)) = self.dial {
            html.push_str(&small_linked(Some(face), entry));
        }
        if working {
            html.push_str("<div class=\"home-card-copy\">\n");
        }
        let mut lines = Vec::new();
        if let Some(kicker) = &self.kicker {
            let _ = writeln!(html, "<p class=\"home-card-kicker\">{}</p>", escape(kicker));
            lines.push(door_line(kicker));
        }
        let _ = writeln!(
            html,
            "<h3><a href=\"{}\">{}</a></h3>",
            escape(self.path),
            escape(self.title),
        );
        lines.push(format!("[{}]({})", door_text(self.title), self.path));
        if let Some(theme) = self.theme {
            let _ = writeln!(
                html,
                "<p class=\"home-card-theme\"><em>{}</em></p>",
                escape(theme)
            );
            lines.push(format!("*{}*", door_text(theme)));
        }
        if let Some(body) = &self.body {
            let _ = writeln!(html, "<p class=\"home-card-summary\">{}</p>", escape(body));
            lines.push(door_line(body));
        }
        if self.archived {
            html.push_str(
                "<p>From <a href=\"/wheel/first-sequence/\">the first sequence</a>.</p>\n",
            );
            lines.push("From [the first sequence](/wheel/first-sequence/index.md).".to_owned());
        }
        if working {
            html.push_str("</div>\n");
        }
        if !self.footing.is_empty() {
            html.push_str("<div class=\"home-card-footing\">\n");
            for line in &self.footing {
                let _ = writeln!(html, "<p>{}</p>", escape(line));
                lines.push(door_line(line));
            }
            html.push_str("</div>\n");
        }
        if let Some(song) = &self.song {
            let label = escape(&song.label);
            let _ = writeln!(
                html,
                "<div class=\"home-card-song\">\n<p>{label}</p>\n<audio controls preload=\"none\" src=\"{}\" aria-label=\"{label}\"></audio>\n</div>",
                escape(&song.path),
            );
            lines.push(format!("[Play {}]({})", door_text(&song.label), song.path));
        }
        html.push_str("</li>\n");
        let _ = writeln!(md, "- {}", lines.join("\\\n  "));
    }
}

/// The first part of the welcome stands beside the latest working. The
/// second rule places up to three earlier workings with songs.
fn door(
    copy: &Welcome,
    essays: &[Essay],
    settings: &Settings,
    entries: &[Kept],
    destinations: &Destinations,
    active: bool,
) -> Result<(String, String), String> {
    let greeting = door_links(copy.source[copy.greeting.clone()].trim(), essays);
    let welcome = markdown::render(&greeting)?;
    let mut html = format!("<div class=\"door\">\n<div class=\"door-copy\">\n{welcome}</div>\n");
    let mut md = format!("{greeting}\n");
    let candidates: Vec<_> = publication_order(entries).collect();
    let feature = if active {
        candidates
            .iter()
            .copied()
            .find(|(e, _)| !in_first_sequence(e))
            .or_else(|| {
                candidates
                    .iter()
                    .copied()
                    .find(|(e, _)| e.face().is_some() && e.facts.song.is_some())
            })
    } else {
        candidates.first().copied()
    };
    let mut has_audio = false;
    if let Some((entry, face)) = feature {
        let page = door_destination(destinations, DestinationId::Working(entry.slug.clone()))?;
        let path = &page.path;
        let name = &page.title;
        let _ = writeln!(
            html,
            r#"<section class="latest" aria-labelledby="latest">
{}<h2 id="latest"><a href="{path}">{}</a> {}</h2>
<p>{}</p>"#,
            small_linked(entry.dial(face.as_ref()), entry),
            escape(name),
            time(&entry.facts.published),
            escape(&page.compact),
        );
        let _ = writeln!(
            md,
            "\n## [{}]({path}) · {}\n\n{}",
            door_text(name),
            day(&entry.facts.published),
            door_line(&page.compact),
        );
        if let Some(song) = &entry.facts.song {
            has_audio = true;
            let _ = writeln!(
                html,
                "<p>Press play for <cite>{}</cite>.</p>",
                escape(&song.title)
            );
            let _ = writeln!(html, "{}", home_song(settings, song));
            let _ = writeln!(
                md,
                "\n[Play {}]({})",
                door_text(&song.title),
                song_path(settings, song)
            );
        }
        if active && in_first_sequence(entry) {
            html.push_str(
                "<p>From <a href=\"/wheel/first-sequence/\">the first sequence</a>.</p>\n",
            );
            md.push_str("\nFrom [the first sequence](/wheel/first-sequence/index.md).\n");
        }
        html.push_str("</section>\n");
    }
    html.push_str("</div>\n");
    if let Some(intro) = &copy.intro {
        let intro = door_links(&copy.source[intro.clone()], essays);
        html.push_str("<div class=\"home-rows\">\n");
        html.push_str(&markdown::render(&intro)?);
        let _ = writeln!(md, "\n{}", intro.trim());
        if let Some(directory) = &copy.directory {
            let cards = HomeCards {
                settings,
                destinations,
                faces: entries
                    .iter()
                    .filter_map(|(entry, face)| {
                        entry
                            .dial(face.as_ref())
                            .map(|face| (entry.slug.as_str(), (entry, face)))
                    })
                    .collect(),
            };
            let earlier: Vec<_> = candidates
                .into_iter()
                .filter(|(entry, _)| {
                    feature.is_none_or(|(featured, _)| entry.slug != featured.slug)
                })
                .filter(|(entry, _)| entry.facts.song.is_some())
                .take(3)
                .map(|(entry, _)| DestinationId::Working(entry.slug.clone()))
                .collect();
            if !earlier.is_empty() {
                md.push('\n');
                has_audio |= cards.row(&earlier, "workings", false, active, &mut html, &mut md);
            }
            for block in directory {
                match block {
                    Block::Prose(span) => {
                        let prose = door_links(&copy.source[span.clone()], essays);
                        html.push_str(&markdown::render(&prose)?);
                        md.push_str(&prose);
                    }
                    Block::Cards(row) => {
                        has_audio |= cards.row(
                            row.ids(),
                            &format!("{}-cards", row.kind.name()),
                            row.kind == RowKind::Mix,
                            false,
                            &mut html,
                            &mut md,
                        )
                    }
                }
            }
        }
        html.push_str("</div>\n");
    }
    if has_audio {
        html.push_str("<script type=\"module\" src=\"/assets/songs.js\"></script>\n");
    }
    Ok((html, md))
}

/// The Wheel's faces that have no station, under the Wheel's page's directory and
/// outside its count of the domains: the heading, and for each face its
/// sentence and its small face over its number in the Thread and its name,
/// leading to its entry. Nothing here says where such a face belongs (the operator's decisions of 2 December 2026). With no such face
/// there is no section.
///
/// Each sentence links as the page's own copy does, once at a term's or a
/// name's first use on the page, but it also knows the Wheel's names, which
/// the page's own copy does not, and not the face's own name, which its
/// figure links: what the page linked above, or in a sentence before, it does
/// not link again, and what it links the glossary's locators count. Each
/// face stands in a figure of its own, never gathered with another cast for
/// the same station into that station's unit.
fn apart_section(
    apart: Option<&Apart>,
    parts: &[Part],
    entries: &[Kept],
    links: &Links,
) -> Result<String, String> {
    let faces: Vec<(&source::ApartFace, &Kept)> = apart
        .iter()
        .flat_map(|a| &a.faces)
        .filter_map(|f| {
            entries
                .iter()
                .find(|(e, _)| e.face() == Some(f.face.as_str()))
                .map(|kept| (f, kept))
        })
        .collect();
    let (Some(apart), false) = (apart, faces.is_empty()) else {
        return Ok(String::new());
    };
    let heading = apart.heading.as_deref().unwrap_or_default();
    let id = source::anchor(heading);
    let mut out = format!(
        "<section class=\"apart\" aria-labelledby=\"{id}\">\n<h2 class=\"label\" id=\"{id}\">{}</h2>\n",
        escape(heading)
    );
    let names = wheel_names(parts, entries);
    for (face, (entry, kept)) in faces {
        let part = links.within(links.with_names(&names).except(&entry_path(entry)));
        out.push_str(&markdown::render_linked(&face.text, &part)?);
        links.close(part);
        let answer = answer_to(entries, &face.face).map_or_else(String::new, |a| {
            format!("<p class=\"answer\">{}</p>\n", answer_link(a))
        });
        let _ = writeln!(
            out,
            "<figure class=\"map-face\">\n{}<figcaption><a href=\"{}\">{}</a></figcaption>\n{answer}</figure>",
            small_linked(kept.as_ref(), entry),
            entry_path(entry),
            escape(&titled(entry)),
        );
    }
    out.push_str("</section>\n");
    Ok(out)
}

/// A small count in words, as a heading gives it; a larger one in figures.
fn count_word(count: usize) -> String {
    const WORDS: [&str; 13] = [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    WORDS
        .get(count)
        .map_or_else(|| count.to_string(), |w| (*w).to_owned())
}

/// The heading over the Wheel's domains, which says how many there are.
fn domains_heading(parts: &[Part]) -> String {
    format!("The {} domains", count_word(parts.len()))
}

/// The entries whose faces have stations: those before the first face with
/// none, since the check hands the entries in the Wheel's order with those
/// faces last. The path reads these alone: a face with no station is at no
/// place.
fn stationed(entries: &[Kept]) -> &[Kept] {
    &entries[..entries.partition_point(|(e, _)| e.apart.is_none())]
}

/// The path and the walk of songs: the stationed faces. A working that
/// answers stands on neither, so that no page of the face it answers, or of
/// another, changes by its coming.
fn walked(entries: &[Kept]) -> Vec<&Kept> {
    stationed(entries)
        .iter()
        .filter(|(e, _)| e.face().is_some())
        .collect()
}

fn current_entries(entries: &[Kept], end: Option<u32>) -> Vec<Kept> {
    let current_faces: std::collections::BTreeSet<_> = entries
        .iter()
        .filter(|(entry, _)| crate::check::current_thread(entry.facts.thread, end))
        .filter_map(|(entry, _)| entry.face())
        .collect();
    entries
        .iter()
        .filter(|(entry, _)| {
            crate::check::current_thread(entry.facts.thread, end)
                && (entry.face().is_some() || current_faces.contains(entry.pictured()))
        })
        .cloned()
        .collect()
}

/// The label for a working with no station.
fn apart_heading(apart: Option<&Apart>, active: bool) -> &str {
    match apart.and_then(|a| a.heading.as_deref()) {
        Some("Station not yet known") if !active => "station not yet known",
        Some(heading) => heading,
        None => "station not yet known",
    }
}

/// The last cast of these workings.
fn latest(entries: &[Kept]) -> Option<&Entry> {
    entries
        .iter()
        .map(|(entry, _)| entry)
        .max_by_key(|entry| entry.facts.thread)
}

/// The last cast of the workings that have a station, with its place: where
/// the dial's hand stands.
fn stands<'a>(parts: &'a [Part], entries: &'a [Kept]) -> Option<(&'a Entry, Place<'a>)> {
    let entry = latest(stationed(entries))?;
    Some((entry, place(parts, entry.pictured())?))
}

/// The latest working and the place named in both editions of the Wheel.
enum LatestPlace<'a> {
    Station(Place<'a>),
    Apart(&'a str),
    Unnamed,
}

fn latest_working<'a>(
    parts: &'a [Part],
    current: &[Kept],
    all: &'a [Kept],
    apart: Option<&'a Apart>,
    active: bool,
    has_standing: bool,
) -> Option<(&'a Entry, LatestPlace<'a>)> {
    let entry = latest(all).filter(|_| !active || has_standing)?;
    let old_answer =
        active && entry.face().is_none() && !current.iter().any(|(e, _)| e.slug == entry.slug);
    let location = if old_answer {
        LatestPlace::Unnamed
    } else if let Some(place) = place(parts, entry.pictured()) {
        LatestPlace::Station(place)
    } else {
        LatestPlace::Apart(apart_heading(apart, active))
    };
    Some((entry, location))
}

/// A part's stations by pass: what each one's tick shows.
fn made(part: &Part, entries: &[(Entry, Option<Face>)]) -> Vec<Vec<dial::Tick>> {
    part.facts
        .passes
        .iter()
        .map(|pass| {
            pass.stations
                .iter()
                .map(|station| match entries_of(station, entries).len() {
                    0 => dial::Tick::Coming,
                    1 => dial::Tick::Made,
                    _ => dial::Tick::Chord,
                })
                .collect()
        })
        .collect()
}

/// Where a station stands on the figure: its part, its pass in the part, and
/// its place in the pass.
fn on_dial(parts: &[Part], slug: &str) -> Option<dial::Hand> {
    parts.iter().enumerate().find_map(|(domain, part)| {
        part.facts
            .passes
            .iter()
            .enumerate()
            .find_map(|(pass, held)| {
                let station = held.stations.iter().position(|s| s.slug() == slug)?;
                Some(dial::Hand {
                    domain,
                    pass,
                    station,
                })
            })
    })
}

/// A part as the figure draws it.
fn drawn_domain<'a>(part: &'a Part, entries: &[(Entry, Option<Face>)]) -> dial::Domain<'a> {
    dial::Domain {
        href: part_path(part),
        label: &part.facts.label,
        name: &part.facts.name,
        aspect: part.facts.aspect(),
        passes: made(part, entries),
        seeds: part.facts.seeds.len(),
    }
}

/// The Wheel's page's figure: the Wheel's domains as one dial (see [`dial`]),
/// and under it a key to its marks, which names the latest working.
fn figure(
    parts: &[Part],
    current: &[Kept],
    all: &[Kept],
    apart: Option<&Apart>,
    active: bool,
) -> String {
    let Some((center, ring)) = parts.split_first() else {
        return String::new();
    };
    let domain = |part| drawn_domain(part, current);
    let title = format!(
        "The Wheel's {} domains: {}",
        count_word(parts.len()),
        parts
            .iter()
            .map(|p| if p.center() {
                p.facts.label.clone()
            } else {
                format!("{} · {}", p.facts.label, p.facts.name)
            })
            .collect::<Vec<_>>()
            .join("; ")
    );
    let standing = stands(parts, current);
    let drawn = dial::draw(&dial::Dial {
        center: domain(center),
        ring: ring.iter().map(domain).collect(),
        hand: standing.and_then(|(_, place)| on_dial(parts, &place.station.slug())),
        title: &title,
    });
    let key = |mark: &str, what: &str| {
        format!(
            "<li><svg class=\"key-mark\" viewBox=\"0 0 20 14\" aria-hidden=\"true\" focusable=\"false\">{mark}</svg><span>{what}</span></li>\n"
        )
    };
    let ticks: Vec<dial::Tick> = parts
        .iter()
        .flat_map(|p| made(p, current))
        .flatten()
        .collect();
    let mut keys = String::new();
    if ticks.iter().any(|t| *t != dial::Tick::Coming) {
        keys.push_str(&key(
            "<line class=\"tick made\" x1=\"10\" y1=\"1\" x2=\"10\" y2=\"13\"/>",
            "A station with a face",
        ));
    }
    if ticks.contains(&dial::Tick::Chord) {
        keys.push_str(&key(
            "<line class=\"tick made\" x1=\"10\" y1=\"5\" x2=\"10\" y2=\"13\"/><line class=\"chord-mark\" x1=\"10\" y1=\"0\" x2=\"10\" y2=\"3\"/>",
            "A station holding a chord",
        ));
    }
    if ticks.contains(&dial::Tick::Coming) {
        keys.push_str(&key(
            "<line class=\"tick\" x1=\"10\" y1=\"3\" x2=\"10\" y2=\"13\"/>",
            "A station still to come",
        ));
    }
    if parts
        .iter()
        .any(|p| !p.facts.seeds.is_empty() && !p.worked())
    {
        keys.push_str(&key(
            "<path class=\"seed\" d=\"M10 1L14 7L10 13L6 7Z\"/>",
            "An anchor seed",
        ));
    }
    if let Some((entry, location)) =
        latest_working(parts, current, all, apart, active, standing.is_some())
    {
        let at = match location {
            LatestPlace::Unnamed => String::new(),
            LatestPlace::Apart(heading) => format!(" ({})", escape(heading)),
            LatestPlace::Station(place) => format!(
                ", at {} (in {})",
                station_linked(&place),
                escape(&place.name())
            ),
        };
        keys.push_str(&key(
            "<line class=\"hand\" x1=\"1\" y1=\"7\" x2=\"19\" y2=\"7\"/>",
            &format!("Latest working: {}{at}", entry_linked(entry)),
        ));
    }
    format!(
        "<figure class=\"wheel-figure\">\n{drawn}\n<figcaption><ul class=\"dial-key\">\n{keys}</ul></figcaption>\n</figure>\n"
    )
}

/// The Wheel's page's directory of its five zones, under its figure: the
/// Hub in a row of its own, and under it the four Quarters in the Wheel's
/// order. Each zone's heading is one link to its page, and holds its kicker
/// (label and aspect), its name and an arrow; under it stand its theme and,
/// in the zone of the last cast stationed working, one line that links the
/// working, its station and its pass; then, while its sources still list them, its anchor seeds.
/// No zone's passes, stations or faces are set here: each zone's page holds
/// them.
fn zones(parts: &[Part], current: &[Kept], all: &[Kept]) -> String {
    let standing = stands(parts, current);
    let zone = |part: &Part, class: &str| -> String {
        let f = &part.facts;
        let path = part_path(part);
        let kicker = match f.aspect() {
            Some(aspect) => format!("{} · {aspect}", f.label),
            None => f.label.clone(),
        };
        let mut out = format!(
            "<div class=\"{class}\">\n<h2 class=\"zone-head\"><a href=\"{path}\"><span class=\"zone-kicker\">{}</span><span class=\"zone-name\">{}</span><span class=\"zone-arrow\" aria-hidden=\"true\">→</span></a></h2>\n<p class=\"theme\">{}</p>\n",
            escape(&kicker),
            escape(&f.name),
            escape(&f.theme),
        );
        if let Some((entry, place)) = standing
            .as_ref()
            .filter(|(_, place)| place.part.slug == part.slug)
        {
            // A later working with no station is named in the figure's key.
            let said = if latest(all).is_some_and(|last| last.slug == entry.slug) {
                "Latest working"
            } else {
                "Latest working at a station"
            };
            let _ = writeln!(
                out,
                "<p class=\"standing\">{said}: {} at {} · <a href=\"{path}#{}\">{}</a></p>",
                entry_linked(entry),
                station_linked(place),
                place.pass.anchor(),
                escape(&place.pass.name)
            );
        }
        if !f.seeds.is_empty() {
            out.push_str("<ul class=\"seeds\">");
            for seed in &f.seeds {
                let _ = write!(
                    out,
                    "<li>{SEED}<a href=\"{path}#{}\">{}</a></li>",
                    source::anchor(&seed.name),
                    escape(&seed.name)
                );
            }
            out.push_str("</ul>\n");
        }
        out.push_str("</div>\n");
        out
    };
    let mut out = String::from("<section class=\"zones\">\n");
    for part in parts.iter().filter(|p| p.center()) {
        out.push_str(&zone(part, "zone-hub"));
    }
    let mut quarters = parts.iter().filter(|p| !p.center()).peekable();
    if quarters.peek().is_some() {
        out.push_str("<div class=\"quarters\">\n");
        for part in quarters {
            out.push_str(&zone(part, "zone"));
        }
        out.push_str("</div>\n");
    }
    out.push_str("</section>\n");
    out
}

/// A pass as its stations, one list in the Map's order.
fn ledger(places: &[Place<'_>], entries: &[(Entry, Option<Face>)], links: &Links) -> String {
    if places.is_empty() {
        return String::new();
    }
    let turns: String = places
        .iter()
        .map(|place| cell(place, entries, links))
        .collect();
    format!("<ol class=\"turns\">\n{turns}</ol>\n")
}

/// A station of a domain's page as one cell, whether it holds no face, one,
/// or a chord, under its slug. Its head holds its number and its name. Then
/// its line, and where it is made, each
/// of its faces in casting order: the dial, linked for a pointer, over the
/// face's own number and name, which is the link a keyboard meets.
fn cell(place: &Place<'_>, entries: &[Kept], links: &Links) -> String {
    let station = place.station;
    let of = entries_of(station, entries);
    let class = match of.len() {
        0 => "",
        1 => " made",
        _ => " made chord",
    };
    let line = station.line.as_deref().map_or_else(String::new, |l| {
        format!(
            "<span class=\"line\">{}</span>",
            markdown::link_plain(l, links)
        )
    });
    let faces = if of.is_empty() {
        String::new()
    } else {
        let items: String = of
            .iter()
            .map(|(entry, face)| {
                let answer = answer_to(entries, entry.pictured()).map_or_else(String::new, |a| {
                    format!("<span class=\"answer\">{}</span>", answer_link(a))
                });
                format!(
                    "<li>{}<a class=\"face-name\" href=\"{}\">{}</a>{answer}</li>",
                    small_linked(face.as_ref(), entry).trim_end(),
                    entry_path(entry),
                    titled_html(entry)
                )
            })
            .collect();
        format!("<ul class=\"station-faces\">{items}</ul>")
    };
    let name = escape(&station.name);
    let name = station_path(station).map_or_else(
        || format!("<span class=\"name\">{name}</span>"),
        |path| format!("<a class=\"name\" href=\"{path}\">{name}</a>"),
    );
    format!(
        "<li class=\"turn{class}\" id=\"{slug}\"><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ {seq}</span> {name}</div>{line}{faces}</div></li>\n",
        slug = station.slug(),
        seq = place.seq,
    )
}

/// A part's anchor seeds on its page, each under its anchor, with its line.
fn seeds_of(part: &Part, links: &Links) -> String {
    if part.facts.seeds.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "<section class=\"seeds-of\">\n<h2 class=\"label\">Anchor seeds</h2>\n<ul class=\"seed-list\">\n",
    );
    for seed in &part.facts.seeds {
        let line = seed.line.as_deref().map_or_else(String::new, |l| {
            let source = seed.source.as_ref().map_or_else(String::new, |source| {
                format!(
                    " (<a href=\"{}\">{}</a>)",
                    escape(&source.url),
                    escape(&source.cite)
                )
            });
            format!(
                "<span class=\"line\">{}{source}</span>",
                markdown::link_plain(l, links)
            )
        });
        let _ = writeln!(
            out,
            "<li id=\"{}\">{SEED}<div class=\"what\"><span class=\"name\">{}</span>{line}</div></li>",
            source::anchor(&seed.name),
            escape(&seed.name)
        );
    }
    out.push_str("</ul>\n</section>\n");
    out
}

/// The layers a part round the center is worked out in, on its page: their
/// heading and text, the line that stands with them while the part has no
/// pass, and each layer in order.
fn layers_of(part: &Part, layers: &Layers, links: &Links) -> Result<String, String> {
    let at = |e: String| format!("site/wheel/{}: {e}", source::LAYERS);
    let mut out = format!(
        "<section class=\"layers-of\">\n<h2 class=\"label\">{}</h2>\n",
        escape(&layers.title)
    );
    if let Some(text) = &layers.text {
        let _ = writeln!(
            out,
            "<div class=\"layers-text\">{}</div>",
            markdown::render_linked(text, links).map_err(at)?
        );
    }
    if let Some(pending) = layers.pending.as_deref().filter(|_| !part.worked()) {
        let _ = writeln!(
            out,
            "<p class=\"pending\">{}</p>",
            markdown::link_plain(pending, links)
        );
    }
    out.push_str("<ol class=\"layers\">\n");
    for layer in &layers.layers {
        let _ = writeln!(
            out,
            "<li><div class=\"what\"><span class=\"name\">{}</span><span class=\"line\">{}</span></div></li>",
            escape(&layer.name),
            markdown::link_plain(&layer.line, links)
        );
    }
    out.push_str("</ol>\n</section>\n");
    Ok(out)
}

/// A part's page, with the parts before and after it: its head, with its
/// aspect; its telling, where it has one; its anchor seeds; the layers,
/// for a part round the center; and its passes, each with its stations.
fn part_page(
    checked: &Checked,
    current: &[Kept],
    part: &Part,
    held: &[Place<'_>],
    (before, after): (Option<&Part>, Option<&Part>),
    links: &Links,
) -> Result<(String, String), String> {
    let f = &part.facts;
    let aspect = f
        .aspect()
        .map_or_else(String::new, |s| format!(" · {}", escape(&s)));
    let mut out = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\"><div class=\"part-label\">{}{aspect}</div><h1>{}</h1>\n<p class=\"theme\">{}</p></header>\n",
        escape(&f.label),
        escape(&f.name),
        escape(&f.theme),
    );
    if !part.telling.trim().is_empty() {
        let telling = markdown::render_linked(&part.telling, links)
            .map_err(|e| format!("site/wheel/{}.md: {e}", part.stem))?;
        let _ = writeln!(out, "<div class=\"telling\">\n{telling}</div>");
    }
    out.push_str(&seeds_of(part, links));
    if let Some(layers) = checked.layers.as_ref().filter(|_| !part.center()) {
        out.push_str(&layers_of(part, layers, links)?);
    }
    let current_insights = sequence_insights(checked, false);
    let told =
        |home: Home| insight_page::section(&home, &current_insights, &checked.entries, links);
    let domain = told(Home::Domain(part.slug.clone()))?;
    out.push_str(&domain.html);
    let mut passes = Vec::new();
    // A part of several passes, as the Hub is, opens with their index.
    if f.passes.len() > 1 {
        out.push_str("<nav class=\"passes\" aria-label=\"On this page\"><ol>");
        for pass in &f.passes {
            let _ = write!(
                out,
                "<li><a href=\"#{}\">{}</a></li>",
                pass.anchor(),
                escape(&pass.name)
            );
        }
        out.push_str("</ol></nav>\n");
    }
    for pass in &f.passes {
        let id = pass.anchor();
        // An old bookmark on this page still leads to the pass that took
        // its place.
        let former: String = checked
            .redirects
            .bookmarks(&part.slug, &id)
            .map(|old| format!("<span id=\"{old}\"></span>"))
            .collect();
        let _ = writeln!(
            out,
            "<section class=\"pass\" id=\"{id}\">\n{former}<h2 class=\"group\">{}</h2>",
            escape(&pass.name)
        );
        if let Some(shelf) = checked.library.shelf(&pass.name) {
            let _ = writeln!(out, "<p><a href=\"{}\">{SHELF}</a></p>", shelf.path());
        }
        for study in study::about(&checked.studies, part, pass) {
            let _ = writeln!(
                out,
                "<p>{}: <a href=\"{}\">{}</a></p>",
                study::AT_PASS,
                study.path(),
                escape(&study.record.title)
            );
        }
        if let Some(tradition) = &pass.tradition {
            let _ = writeln!(
                out,
                "<p class=\"tradition\">{}</p>",
                markdown::link_plain(tradition, links)
            );
        }
        if let Some(text) = &pass.text {
            let _ = writeln!(
                out,
                "<div class=\"pass-theme\">{}</div>",
                markdown::render_linked(text, links)
                    .map_err(|e| format!("site/wheel/{}.toml: {e}", part.stem))?
            );
        }
        let stations: Vec<Place<'_>> = held
            .iter()
            .filter(|place| std::ptr::eq(place.pass, pass))
            .copied()
            .collect();
        out.push_str(&ledger(&stations, current, links));
        let section = told(Home::Pass {
            domain: part.slug.clone(),
            pass: id,
        })?;
        out.push_str(&section.html);
        passes.push(section);
        out.push_str("</section>\n");
    }
    // A part's neighbours are the parts beside it, and its place is the
    // Wheel. The path ends at the method.
    out.push_str(&path_nav(
        before.map(part_step),
        Some(home_step()),
        Some(after.map_or_else(method_step, part_step)),
    ));
    out.push_str("</article>\n");
    let md = twin::part(
        checked,
        current,
        part,
        held,
        (before, after),
        (&domain, &passes),
    );
    Ok((out, md))
}

fn thread_in_first_sequence(thread: u32) -> bool {
    thread > 0 && !crate::check::current_thread(thread, Some(crate::check::FIRST_SEQUENCE_END))
}

fn in_first_sequence(entry: &Entry) -> bool {
    thread_in_first_sequence(entry.facts.thread)
}

fn sequence_insights(checked: &Checked, archived: bool) -> Vec<crate::insight::Insight> {
    checked
        .insights
        .iter()
        .filter(|insight| {
            let old = checked.first_sequence.is_some()
                && checked.entries.iter().any(|(entry, _)| {
                    entry.face() == Some(insight.record.raised.as_str()) && in_first_sequence(entry)
                });
            old == archived
        })
        .cloned()
        .collect()
}

fn first_sequence_page(
    copy: &str,
    introduction: &str,
    entries: &[Kept],
    apart: Option<&Apart>,
    settings: &Settings,
    insights: &insight_page::Section,
) -> (String, String, String) {
    let description = text_of(introduction, &[]);
    let mut html = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{}\">{}</a><h1>{}</h1></header>\n<div class=\"telling\">{introduction}</div>\n<nav aria-label=\"{}\"><ol class=\"archive-list\">\n",
        WHEEL.0, WHEEL.1, FIRST_SEQUENCE.1, FIRST_SEQUENCE.1
    );
    let mut md = twin::page(
        FIRST_SEQUENCE.1,
        &format!("[{}]({}index.md)\n\n{copy}", WHEEL.1, WHEEL.0),
    );
    md.push('\n');
    let mut selected: Vec<_> = entries
        .iter()
        .filter(|(entry, _)| in_first_sequence(entry))
        .collect();
    selected.sort_by_key(|(entry, _)| entry.facts.thread);
    let mut has_audio = false;
    for (entry, face) in selected {
        let dial = entry.dial(face.as_ref());
        let _ = write!(
            html,
            "<li class=\"archive-row\">{}<div>{}",
            small_linked(dial, entry),
            entry_linked(entry)
        );
        let _ = write!(md, "- {}", entry_linked_md(entry));
        if let Some(face) = dial {
            let _ = write!(md, " · [Full screen](/faces/{}/)", face.name);
        }
        if entry.apart.is_some()
            && let Some(heading) = apart.and_then(|a| a.heading.as_deref())
        {
            let path = format!("{}#{}", WHEEL.0, source::anchor(heading));
            let _ = write!(
                html,
                " · <a href=\"{}\">{}</a>",
                escape(&path),
                escape(heading)
            );
            let _ = write!(md, " · {}", station_md(heading, &path));
        }
        html.push_str("</div>");
        if let Some(song) = &entry.facts.song {
            has_audio = true;
            let _ = write!(
                html,
                "<div class=\"archive-song\"><span>{}</span>{}</div>",
                escape(&song.title),
                home_song(settings, song)
            );
            let _ = write!(
                md,
                " · {}",
                station_md(&song.title, &song_path(settings, song))
            );
        }
        html.push_str("</li>\n");
        md.push('\n');
    }
    html.push_str("</ol></nav>\n");
    html.push_str(&insights.html);
    insights.after(&mut md);
    let _ = writeln!(
        html,
        "<nav><p><a href=\"{}\">{}</a></p></nav></article>",
        THREAD.0, THREAD.1
    );
    let _ = writeln!(md, "\n[{}]({}index.md)", THREAD.1, THREAD.0);
    if has_audio {
        html.push_str("<script type=\"module\" src=\"/assets/songs.js\"></script>\n");
    }
    (description, html, md)
}

fn station_index(stations: &StationPages<'_>) -> (String, String) {
    let (wheel, parent) = WHEEL;
    let title = STATIONS.1;
    let mut html = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{wheel}\">{parent}</a><h1>{title}</h1><p class=\"theme\">{STATIONS_DESCRIPTION}</p></header>\n<nav aria-label=\"{title}\"><ol class=\"stations telling\" role=\"list\">\n",
    );
    let mut md = twin::page(
        title,
        &format!("[{parent}]({wheel})\n\n{STATIONS_DESCRIPTION}"),
    );
    md.push('\n');
    for (&seq, page) in stations {
        let label = station_title(seq, &page.title);
        let path = &page.path;
        let _ = writeln!(
            html,
            "<li class=\"station\"><a href=\"{path}\">{}</a></li>",
            escape(&label)
        );
        let _ = writeln!(md, "- {}", station_md(&label, path));
    }
    html.push_str("</ol></nav>\n</article>\n");
    (html, md)
}

/// The Thread: every working in the order it was cast, each with its station
/// and the day it was published, and its Markdown twin.
fn thread_page(parts: &[Part], entries: &[Kept], apart: Option<&Apart>) -> (String, String) {
    let (wheel, parent) = WHEEL;
    let title = THREAD.1;
    let mut html = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{wheel}\">{parent}</a><h1>{title}</h1><p class=\"theme\">{THREAD_DESCRIPTION}</p></header>\n<nav aria-label=\"{title}\"><ol class=\"stations telling\" role=\"list\">\n",
    );
    let mut md = twin::page(
        title,
        &format!("[{parent}]({wheel})\n\n{THREAD_DESCRIPTION}"),
    );
    md.push('\n');
    let mut cast: Vec<&Entry> = entries.iter().map(|(entry, _)| entry).collect();
    cast.sort_by_key(|entry| entry.facts.thread);
    for entry in cast {
        let (label, path) = place(parts, entry.pictured()).map_or_else(
            || {
                let heading = apart.and_then(|a| a.heading.as_deref()).unwrap_or_default();
                let path = format!("{wheel}#{}", source::anchor(heading));
                (heading.to_owned(), path)
            },
            |place| (place.title(), place.page()),
        );
        let _ = writeln!(
            html,
            "<li class=\"station\"><span>{} · <a href=\"{path}\">{}</a> · {}</span></li>",
            entry_linked(entry),
            escape(&label),
            time(&entry.facts.published)
        );
        let _ = writeln!(
            md,
            "- {} · {} · {}",
            station_md(&titled(entry), &entry_path(entry)),
            station_md(&label, &path),
            day(&entry.facts.published)
        );
    }
    html.push_str("</ol></nav>\n</article>\n");
    (html, md)
}

pub(crate) fn station_md(label: &str, path: &str) -> String {
    format!("[{}]({path})", md_text(label))
}

/// `text`, a plain line, as Markdown that reads as it.
pub(crate) fn md_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '&' | '~'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A station's page and its twin. A primer brings its own title, its line of
/// place, which leads to that place, its links, and its list of workings; any
/// other text stands under the site's own head and links the glossary. `url`
/// is the page's whole address, which the twin gives with each section's, so
/// that a copy of it says where a harmonic stands.
fn station_page(
    place: &Place<'_>,
    destination: &Destination,
    (text, url): (&str, &str),
    checked: &Checked,
    entries: &[Kept],
    links: &Links,
    stations: &StationPages<'_>,
) -> Result<(String, String), String> {
    let seq = place.seq;
    let up = place.href();
    let label = place.name();
    let title = &destination.title;
    let line = &destination.compact;
    let h1 = escape(title);
    let wrong = |e: String| format!("site/wheel/{}.toml: {title}: {e}", place.part.stem);
    let (head, lead, text, body) = match place.station.primer() {
        Some((own, rest)) => {
            let lead = format!("[{own}]({up})");
            let place = markdown::render(&lead).map_err(wrong)?;
            (
                format!(
                    "<h1>{h1}</h1>\n{}",
                    place.replacen("<a ", "<a class=\"up\" ", 1)
                ),
                lead,
                rest,
                markdown::render(rest),
            )
        }
        None => (
            format!(
                "<a class=\"up\" href=\"{up}\">{}</a><h1>{h1}</h1>\n<p class=\"theme\">{}</p>",
                escape(&label),
                escape(line)
            ),
            format!("[{label}]({up})\n\n{line}"),
            text,
            markdown::render_linked(text, links),
        ),
    };
    let body = body.map_err(wrong)?;
    let wishes = source::wishes(text);
    let kept = markdown::kept(text);
    let section = |words: &str| source::section_address(words, &wishes, &kept);
    let heading_ids: Vec<_> = markdown::headings(text)
        .iter()
        .filter(|(level, _)| matches!(level, 2 | 3))
        .map(|(_, words)| section(words))
        .collect();
    let body = with_ids(&body, &HEADINGS, heading_ids.iter().cloned().map(Some));
    let wish_ids = wishes.iter().map(|w| w.as_ref().map(|(_, id)| id.clone()));
    let mut body = with_ids(&body, &["<blockquote>"], wish_ids);
    // A line that keeps an address is not shown. A heading below it has the
    // address already; a paragraph takes it here.
    for kept in &kept {
        let line = format!("<p>{{#{}}}</p>\n", kept.address);
        if let Some(at) = body.find(&line) {
            body.replace_range(at..at + line.len(), "");
            if body[at..].starts_with("<p>") {
                body.insert_str(at + "<p".len(), &format!(" id=\"{}\"", kept.address));
            }
        }
    }
    let mut html = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\">{head}</header>\n<div class=\"telling\">\n{body}</div>\n",
    );
    // The twin gives each address whole, over what it leads to: in place of
    // each line that keeps one, and over each wish's line and each other
    // section's heading.
    let anchor = |id: &str| format!("<a id=\"{id}\" href=\"{url}#{id}\"></a>");
    let mut set: Vec<_> = kept
        .iter()
        .map(|kept| {
            let end = kept.line.start + text[kept.line.clone()].trim_end().len();
            (kept.line.start..end, anchor(kept.address))
        })
        .chain(
            wishes
                .iter()
                .flatten()
                .map(|(at, id)| (*at..*at, format!("{}\n\n", anchor(id)))),
        )
        .collect();
    set.sort_by_key(|(range, _)| range.start);
    let mut addressed = text.to_owned();
    for (range, anchor) in set.into_iter().rev() {
        addressed.replace_range(range, &anchor);
    }
    let addressed = markdown::over_headings(&addressed, |words| {
        if kept.iter().any(|k| k.heading.as_deref() == Some(words)) {
            String::new()
        } else {
            format!("{}\n\n", anchor(&section(words)))
        }
    });
    let mut md = twin::page(title, &format!("{lead}\n\n{addressed}"));
    // The workings that the text does not list itself.
    let linked = markdown::links(text);
    let told = |entry: &Entry| linked.contains(&entry_path(entry));
    let mut workings = entries_of(place.station, entries);
    workings.retain(|(entry, _)| {
        !told(entry) || !answer_to(entries, entry.pictured()).is_none_or(told)
    });
    let active = checked.first_sequence.is_some();
    let authored_workings = heading_ids.iter().any(|id| id == "workings");
    let has_workings = !workings.is_empty();
    if has_workings {
        if active && !authored_workings {
            html.push_str("<section class=\"telling\"><h2 id=\"workings\">Workings</h2>\n<ul>\n");
            md.push_str("\n<a id=\"workings\"></a>\n\n## Workings\n\n");
        } else {
            html.push_str("<section class=\"telling\"><h2>Workings</h2>\n<ul>\n");
            md.push_str("\n## Workings\n\n");
        }
        for (entry, _) in workings {
            let answer = answer_to(entries, entry.pictured());
            let under = answer.map_or_else(String::new, |a| {
                format!("<ul>\n<li>{}</li>\n</ul>", answer_link(a))
            });
            let _ = writeln!(html, "<li>{}{under}</li>", entry_linked(entry));
            let _ = writeln!(md, "- [{}]({})", titled(entry), entry_path(entry));
            if let Some(a) = answer {
                let _ = writeln!(md, "  - ♪ [{}]({})", titled(a), entry_path(a));
            }
        }
        html.push_str("</ul></section>\n");
    }
    let home = Home::Station(place.station.slug());
    let told = insight_page::section(
        &home,
        &sequence_insights(checked, false),
        &checked.entries,
        links,
    )?;
    html.push_str(&told.html);
    told.after(&mut md);
    if active {
        let mut former = entries_of(place.station, &checked.entries);
        former
            .retain(|(entry, _)| in_first_sequence(entry) && !linked.contains(&entry_path(entry)));
        former.sort_by_key(|(entry, _)| entry.facts.thread);
        if !former.is_empty() {
            let html_names = former
                .iter()
                .map(|(entry, _)| {
                    format!(
                        "<a href=\"{}\">{}</a>",
                        entry_path(entry),
                        escape(&entry.facts.name)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let md_names = former
                .iter()
                .map(|(entry, _)| station_md(&entry.facts.name, &entry_path(entry)))
                .collect::<Vec<_>>()
                .join(", ");
            let id = if !authored_workings && !has_workings {
                " id=\"workings\""
            } else {
                ""
            };
            let _ = writeln!(
                html,
                "<p class=\"telling\"{id}>From <a href=\"{}\">the first sequence</a>: {html_names}.</p>",
                FIRST_SEQUENCE.0
            );
            if !authored_workings && !has_workings {
                md.push_str("\n<a id=\"workings\"></a>\n");
            }
            let _ = writeln!(
                md,
                "\nFrom [the first sequence]({}): {md_names}.",
                FIRST_SEQUENCE.0
            );
        }
    }
    let before = stations.range(..seq).next_back();
    let after = stations.range(seq..).nth(1);
    let step = |(&seq, &page): (&u32, &&Destination)| Step {
        href: page.path.clone(),
        name: escape(&station_title(seq, &page.title)),
    };
    let (index, label) = STATIONS;
    html.push_str(&path_nav(
        before.map(step),
        Some(Step {
            href: index.to_owned(),
            name: label.to_owned(),
        }),
        after.map(step),
    ));
    let link = |(&seq, &page): (&u32, &&Destination)| {
        station_md(&station_title(seq, &page.title), &page.path)
    };
    md.push_str(&twin::path_line(
        before.map(link),
        Some(format!("[{label}]({index})")),
        after.map(link),
    ));
    html.push_str("</article>\n");
    Ok((html, md))
}

/// An empty dial: a face whose code is not kept yet, with no picture in its
/// place.
const EMPTY: &str =
    "<div class=\"dial dial-empty\" role=\"img\" aria-label=\"Face not kept yet\"></div>";

/// A small dial: the face drawn live, or, while its code is not kept, an
/// empty well.
fn small(face: Option<&Face>) -> String {
    match face {
        Some(face) => dial(face, false),
        None => format!("<div class=\"well\">{EMPTY}</div>\n"),
    }
}

/// A small dial that leads to its entry, as the entry's name beside it
/// does. The name is the link a keyboard and a screen reader meet; the dial
/// is the same link for a pointer, so it is kept out of both.
fn small_linked(face: Option<&Face>, entry: &Entry) -> String {
    format!(
        "<a class=\"face-link\" href=\"{}\" tabindex=\"-1\" aria-hidden=\"true\">{}</a>\n",
        entry_path(entry),
        small(face).trim_end()
    )
}

/// A day, as the page marks it.
fn time(value: &toml::value::Datetime) -> String {
    let day = day(value);
    format!("<time datetime=\"{day}\">{day}</time>")
}

/// A section's anchor on its entry's page: its file's stem, as `crafting`.
pub(crate) fn section_anchor(label: &str) -> &'static str {
    source::SECTIONS
        .iter()
        .find(|(_, l)| *l == label)
        .map_or("", |(file, _)| file.trim_end_matches(".md"))
}

/// An entry as a step on the path, by its name.
fn entry_step(entry: &Entry) -> Step {
    Step {
        href: entry_path(entry),
        name: escape(&entry.facts.name),
    }
}

/// The chord on a face's page: its station's faces, small and live, in
/// casting order, each over its name. The page's own face stands in its
/// place among them, drawn as the others are; it alone is no link, and a
/// screen reader hears that it is the current page. The others lead to
/// their entries. A station's only face has no chord. Its heading names
/// this navigation alone: the lists that follow have their own Metadata
/// heading, so they do not fall under the chord in the page's outline.
fn chord_nav(entry: &Entry, of: &[&Kept], links: &Links) -> String {
    if of.len() < 2 {
        return String::new();
    }
    let mut out = format!(
        "<nav class=\"section chord\" aria-labelledby=\"chord\"><h2 class=\"label\" id=\"chord\">{} <a class=\"anchor\" href=\"#chord\" aria-label=\"Link to Chord\">#</a></h2>\n<ol class=\"chord-faces\">\n",
        links.named("chord", "Chord")
    );
    for (e, face) in of {
        if e.slug == entry.slug {
            let _ = writeln!(
                out,
                "<li aria-current=\"page\">{}<span class=\"name\">{}</span></li>",
                small(face.as_ref()).trim_end(),
                escape(&e.facts.name)
            );
        } else {
            let _ = writeln!(
                out,
                "<li>{}<a class=\"name\" href=\"{}\">{}</a></li>",
                small_linked(face.as_ref(), e).trim_end(),
                entry_path(e),
                escape(&e.facts.name)
            );
        }
    }
    out.push_str("</ol></nav>\n");
    out
}

/// One section of an entry, under its heading and anchor.
fn section(entry: &Entry, label: &str, text: &str, links: &Links) -> Result<String, String> {
    // A section's heading is its anchor, and carries a quiet link to
    // itself, so the section can be linked. A label the glossary
    // defines links to its term, unless its region has already linked it.
    let named = links.named(&source::anchor(label), label);
    let anchor = section_anchor(label);
    let body = markdown::render_linked(text, links)
        .map_err(|e| format!("entries/{}: {label}: {e}", entry.slug))?;
    Ok(format!(
        "<section class=\"section\" aria-labelledby=\"{anchor}\"><h2 class=\"label\" id=\"{anchor}\">{named} <a class=\"anchor\" href=\"#{anchor}\" aria-label=\"Link to {}\">#</a></h2>\n{body}</section>\n",
        escape(label),
    ))
}

/// The statement under the art, where the entry has one: its quote, set as
/// capitals, with the section's usual heading and no term linked.
fn statement(entry: &Entry) -> Result<Option<String>, String> {
    let Some(quote) = entry.statement() else {
        return Ok(None);
    };
    let html =
        markdown::render(quote).map_err(|e| format!("entries/{}: statement: {e}", entry.slug))?;
    let quote = html.replacen("<blockquote>", "<blockquote class=\"statement\">", 1);
    Ok(Some(format!(
        "<section class=\"section\" aria-labelledby=\"statement-of-intent\"><h2 class=\"label\" id=\"statement-of-intent\">Statement of intent <a class=\"anchor\" href=\"#statement-of-intent\" aria-label=\"Link to Statement of intent\">#</a></h2>\n{quote}</section>\n"
    )))
}

/// A song's address under the origin: the audio path, its hash, `.mp3`.
fn song_path(settings: &Settings, song: &Song) -> String {
    format!("{}/{}.mp3", settings.audio, song.sha256)
}

/// A song's lyrics as HTML, stanza by stanza: each stanza's lines joined
/// with two spaces and a newline, a hard break, and each stanza rendered by
/// `markdown::render`, which links nothing.
fn lyrics_html(lyrics: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut stanza: Vec<&str> = Vec::new();
    for line in lyrics.lines().map(str::trim_end).chain(std::iter::once("")) {
        if line.is_empty() {
            if !stanza.is_empty() {
                out.push_str(&markdown::render(&stanza.join("  \n"))?);
                stanza.clear();
            }
        } else {
            stanza.push(line);
        }
    }
    Ok(out)
}

/// The song's block, under the dial: a region named Song, headed by the
/// song's title at `#song`, with the audio's plain control, named by the
/// title, and the credit. The heading is no section's label, which the
/// search text leaves out: a song's title is searched for.
///
/// Under them stands the way to the next song in the Wheel's order, so that
/// a listener goes from song to song without the path at the page's foot,
/// whose next face may have none. It is navigation, which the search text
/// leaves out.
fn song_block(settings: &Settings, song: &Song, next: Option<(&Entry, &Song)>) -> String {
    let title = escape(&song.title);
    let mut out = format!(
        "<section class=\"song\" aria-label=\"Song\">\n<h2 class=\"song-title\" id=\"song\">{title} <a class=\"anchor\" href=\"#song\" aria-label=\"Link to the song\">#</a></h2>\n<audio controls preload=\"none\" src=\"{}\" aria-label=\"{title}\"></audio>\n",
        escape(&song_path(settings, song)),
    );
    if let Some(credit) = &song.credit {
        let _ = writeln!(out, "<p class=\"song-credit\">{}</p>", escape(credit));
    }
    if let Some((entry, song)) = next {
        let _ = writeln!(
            out,
            "<nav class=\"song-next\" aria-label=\"Next song\">Next song <a href=\"{}#song\">{} <span class=\"dir\">→</span></a></nav>",
            entry_path(entry),
            escape(&song.title)
        );
    }
    out.push_str("</section>\n");
    out
}

/// The Lyrics section, under the song with its heading out of sight: each line a
/// line and each blank line a stanza, linking no term.
fn lyrics_section(lyrics: &str) -> Result<String, String> {
    Ok(format!(
        "<section class=\"section\" aria-labelledby=\"lyrics\"><h2 class=\"label lyrics-label\" id=\"lyrics\">Lyrics</h2>\n<div class=\"lyrics\">\n{}</div>\n</section>\n",
        lyrics_html(lyrics)?
    ))
}

/// The face's data list: its code, its own page, its prayer, and its place
/// on the Installation page. The way to put the face on one's own watch is
/// that page's to say: a search of Pujie's library, in its app, finds every
/// face (ADR 0042). No package is offered: the repository keeps none
/// (ADR 0043).
fn data_list(face: &Face, settings: &Settings, links: &Links) -> String {
    let repo_face = format!("{}/tree/faces/{}", settings.repository, face.name);
    let repo_prayer = format!("{}/tree/wheel/{}.xml", settings.repository, face.hash);
    format!(
        "<dl class=\"data\">\n<dt>Code</dt><dd><a href=\"{}\">{}</a> · <a href=\"{}\">faces/{}/</a> in the repository</dd>\n<dt>Full screen</dt><dd><a href=\"{}\">{}</a></dd>\n<dt>{}</dt><dd><a href=\"{}\">{}</a> in the {}</dd>\n<dt>{}</dt><dd><a href=\"{}\">{}</a></dd>\n</dl>\n",
        escape(&code(face)),
        escape(&face.watchface),
        escape(&repo_face),
        escape(&face.name),
        escape(&face_path(face)),
        escape(&as_typed(settings, &face_path(face))),
        links.named("prayer", "Prayer"),
        escape(&repo_prayer),
        escape(&face.hash),
        links.named("escape-wheel", "Escape Wheel"),
        INSTALL.1,
        escape(&installed(face)),
        INSTALLED,
    )
}

/// An entry's way on: the faces before and after it on the path, and the
/// next song in the Wheel's order, with its entry.
type EntryPath<'a> = (
    Option<&'a Entry>,
    Option<&'a Entry>,
    Option<(&'a Entry, &'a Song)>,
);

fn entry_page(
    entry: &Entry,
    face: Option<&Face>,
    settings: &Settings,
    (parts, chord, apart, archived): (&[Part], &[&Kept], Option<&Apart>, bool),
    (before, after, next_song): EntryPath,
    links: &Links,
    words: &Words,
) -> Result<String, String> {
    let place = place(parts, entry.pictured());
    // The head says where the station stands and links to its page;
    // a face with no station's says it has none, and links to the Wheel's
    // section of such faces.
    let mut head = String::new();
    let heading = apart.and_then(|a| a.heading.as_deref());
    if let (Some(heading), Some(_)) = (heading, &entry.apart) {
        let _ = write!(
            head,
            "<nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/#{}\">{}</a></nav>",
            source::anchor(heading),
            escape(heading)
        );
    }
    if let Some(p) = &place {
        let path = part_path(p.part);
        let _ = write!(
            head,
            "<nav class=\"place\" aria-label=\"Place\"><a href=\"{path}\">{}</a>",
            escape(&p.part.facts.label)
        );
        let _ = write!(
            head,
            " / <a href=\"{path}#{}\">{}</a>",
            p.pass.anchor(),
            escape(&p.pass.name)
        );
        head.push_str("</nav>");
        let _ = write!(
            head,
            "<div class=\"station-id\"><span class=\"number\">№ {}</span> · <a href=\"{}\">{}</a></div>",
            p.seq,
            p.page(),
            escape(&p.station.name)
        );
    }
    let _ = write!(head, "<div class=\"working-id\">{}</div>", casting(entry));
    let _ = writeln!(head, "<h1>{}</h1>", escape(&entry.facts.name));
    if archived {
        head.push_str("<p>From <a href=\"/wheel/first-sequence/\">the first sequence</a>.</p>\n");
    }
    // What the station is: its line, from the site's own telling of its part;
    // or, for a face with no station, its own line.
    let line = match entry.apart_line() {
        Some(line) => Some(line),
        None => place.as_ref().and_then(|p| p.station.line.as_deref()),
    };
    let mut intro = String::new();
    if let Some(line) = line {
        let _ = writeln!(
            intro,
            "<p class=\"standfirst\">{}</p>",
            markdown::link_plain(line, links)
        );
    }
    // A face with no station keeps its note beside its line, before the
    // sections, so that its terms and names are the page's first uses. The
    // note tells of the face, so a working that answers it has none.
    if let Some(a) = entry.apart.as_ref().filter(|_| entry.face().is_some()) {
        let _ = write!(
            intro,
            "<div class=\"apart-note\">\n{}</div>",
            markdown::render_linked(&a.note, links)
                .map_err(|e| format!("entries/{}: apart note: {e}", entry.slug))?
        );
    }
    // The source follows the one-column reading order: the head, the face,
    // the song and lyrics, the statement, the prose, the facts and date,
    // and the path. On a wide screen the prose stands to the right.
    // A working that answers is a song alone: it draws no dial of its own.
    let mut art = match face {
        Some(face) => dial(face, true),
        // The note says it once; a data list would only say it again.
        None if entry.face().is_some() => format!(
            "<div class=\"well well-unkept\">\n{EMPTY}\n<p class=\"dial-note\">This face's code is not kept yet, so it is not drawn.</p>\n</div>\n"
        ),
        None => String::new(),
    };
    if let Some(song) = &entry.facts.song {
        art.push_str(&song_block(settings, song, next_song));
    }
    art.push_str(&answers_block(entry));
    // The lyrics follow the song, and link nothing.
    let lyrics = match (&entry.facts.song, &entry.lyrics) {
        (Some(_), Some(lyrics)) => {
            lyrics_section(lyrics).map_err(|e| format!("entries/{}: song: {e}", entry.slug))?
        }
        _ => String::new(),
    };
    art.push_str(&lyrics);
    if let Some(quote) = statement(entry)? {
        art.push_str(&quote);
    }
    // The facts keep their order. Render them before the sections
    // as before, preserving both blocks' glossary links as they move.
    let chord = chord_nav(entry, chord, links);
    let data = face.map_or_else(String::new, |face| data_list(face, settings, links));
    let tags = tag_list(entry, words);
    // A working that answers keeps its Share key where it has no tag.
    let metadata = if data.is_empty() && tags.is_empty() && entry.answered.is_none() {
        String::new()
    } else {
        format!(
            "<section class=\"section\" aria-labelledby=\"metadata\"><h2 class=\"label\" id=\"metadata\">Metadata <a class=\"anchor\" href=\"#metadata\" aria-label=\"Link to Metadata\">#</a></h2>\n<div class=\"facts\">\n{data}{tags}{}</div></section>\n",
            if face.is_some() || entry.answered.is_some() {
                SHARE
            } else {
                ""
            },
        )
    };
    // Then the sections it shows, in their files' order.
    let mut sections = String::new();
    for (label, text) in entry.shown() {
        let text = if *label == "Formulation" {
            let Some(text) = entry.commentary().filter(|text| !text.is_empty()) else {
                continue;
            };
            text
        } else {
            text.as_str()
        };
        sections.push_str(&section(entry, label, text, links)?);
    }
    let up = match &place {
        Some(p) => Some(Step {
            href: p.page(),
            name: escape(&if p.station.text.is_some() {
                p.title()
            } else {
                p.name()
            }),
        }),
        None => apart_step(entry, apart),
    };
    Ok(format!(
        "<article class=\"entry\">\n<div class=\"entry-opening\">\n<header class=\"entry-head\">{head}</header>\n<div class=\"entry-face\">\n{art}</div>\n</div>\n<div class=\"entry-body\">\n{intro}{sections}</div>\n<div class=\"entry-end\">\n{chord}{metadata}<div class=\"section\"><div class=\"published\">Published {}</div></div>\n</div>\n{}</article>\n",
        time(&entry.facts.published),
        path_nav(before.map(entry_step), up, after.map(entry_step)),
    ))
}

/// The list of the studies, the newest first, and its Markdown twin.
fn study_list(studies: &[Study]) -> (String, String) {
    let name = study::LIST.1;
    let mut html = format!(
        "<article class=\"method library\">\n<h1>{name}</h1>\n<p>{}</p>\n",
        study::DESCRIPTION
    );
    let mut md = twin::page(name, study::DESCRIPTION);
    html.push_str(
        "<p>Follow new research by <a href=\"/research/feed.xml\">its own feed</a>.</p>\n",
    );
    md.push_str("\nFollow new research by [its own feed](/research/feed.xml).\n");
    for study in studies {
        let (path, title) = (study.path(), &study.record.title);
        let _ = writeln!(
            html,
            "<h2 class=\"study\"><a href=\"{path}\">{}</a></h2>\n<p>{}</p>\n<div class=\"published\">{}</div>",
            escape(title),
            escape(&study.opening),
            time(&study.record.published)
        );
        let _ = write!(
            md,
            "\n## {}\n\n{}\n\n{}\n",
            station_md(title, &path),
            study.opening,
            day(&study.record.published)
        );
    }
    html.push_str("</article>\n");
    (html, md)
}

/// A study's line of facts: the day it was published and its passes. `time` sets a day,
/// and `link` a pass's address and name.
fn study_facts(
    study: &Study,
    time: fn(&Datetime) -> String,
    link: impl Fn(&str, &str) -> String,
) -> String {
    let mut out = format!("Published {}", time(&study.record.published));
    let about: Vec<String> = study
        .passes
        .iter()
        .map(|(path, name)| link(path, name))
        .collect();
    if !about.is_empty() {
        let _ = write!(out, " · About {}", about.join(", "));
    }
    out
}

/// A study's page and its Markdown twin. The path leads to the studies before
/// and after it in the list, and to the list.
fn study_page(
    study: &Study,
    (before, after): (Option<&Study>, Option<&Study>),
) -> (String, String) {
    let (list, name) = study::LIST;
    let title = &study.record.title;
    let step = |study: &Study| Step {
        href: study.path(),
        name: escape(&study.record.title),
    };
    let corrections_html: String = study
        .record
        .corrections
        .iter()
        .zip(&study.corrections_html)
        .map(|(correction, text)| format!("<p>Corrected {}: {}</p>\n", time(&correction.day), text))
        .collect();
    let html = format!(
        "<article class=\"method library\">\n<h1>{}</h1>\n<div class=\"published\">{}</div>\n{}<div class=\"research-body\">{}</div></article>\n{}",
        escape(title),
        study_facts(study, time, |path, name| format!(
            "<a href=\"{path}\">{}</a>",
            escape(name)
        )),
        corrections_html,
        study.html,
        path_nav(
            before.map(step),
            Some(Step {
                href: list.to_owned(),
                name: name.to_owned(),
            }),
            after.map(step)
        )
    );
    let link = |study: &Study| station_md(&study.record.title, &study.path());
    let corrections_md: String = study
        .record
        .corrections
        .iter()
        .map(|correction| {
            format!(
                "Corrected {}: {}\n\n",
                day(&correction.day),
                correction.changed.trim()
            )
        })
        .collect();
    let md = twin::page(
        title,
        &format!(
            "{}\n\n{}{}\n{}",
            study_facts(study, day, |path, name| station_md(name, path)),
            corrections_md,
            study.record.text.trim_end(),
            twin::path_line(
                before.map(link),
                Some(station_md(name, list)),
                after.map(link),
            )
        ),
    );
    (html, md)
}

/// The Library's page, where each shelf answers the old bookmarks of its
/// pass, as that pass's place on the Hub does.
fn library_bookmarks(library: &library::Library, redirects: &Redirects) -> String {
    let mut html = library.html.clone();
    for shelf in &library.shelves {
        let heading = format!("<h2 id=\"{}\">", shelf.id);
        for old in redirects.bookmarks("hub", &shelf.id) {
            html = html.replacen(&heading, &format!("<span id=\"{old}\"></span>{heading}"), 1);
        }
    }
    html
}

/// The Markdown twins: each page's text as Markdown, linking to the other
/// twins.
mod twin {
    use std::fmt::Write as _;

    use super::{
        APPROACHES, Apart, Checked, DestinationId, Destinations, Entry, EntryPath, FIRST_SEQUENCE,
        Face, Facet, Faceted, INSTALL, INSTALLED, Kept, LIBRARY_DESCRIPTION, METHOD, Part, Place,
        Redirects, SHELF, STATIONS, STATISTICS, STATISTICS_WORDS, Settings, TAGS, THREAD, Tagged,
        Term, Use, Words, answer_to, answered_path, apart_step, as_typed, casting, code, common,
        count_word, day, describe, domains_heading, entries_of, entry_linked_md, entry_path,
        face_path, facet_path, format_words, named, part_path, place, song_path, stands,
        station_md, station_path, station_title, tag_path,
    };
    use crate::insight_page::Section;
    use crate::library::{Library, holds};
    use crate::package;
    use crate::study::{self, Study};

    fn ensure_newline(text: &str) -> String {
        let mut out = text.trim_end().to_owned();
        out.push('\n');
        out
    }

    /// The path at a twin's foot, as the page's own: the neighbours by name,
    /// each a link with an arrow, and between them the page's place.
    pub(super) fn path_line(
        before: Option<String>,
        place: Option<String>,
        after: Option<String>,
    ) -> String {
        let steps: Vec<String> = [
            before.map(|s| format!("← {s}")),
            place,
            after.map(|s| format!("{s} →")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if steps.is_empty() {
            String::new()
        } else {
            format!("\n{}\n", steps.join(" · "))
        }
    }

    /// The Wheel as the place of a part or the method.
    fn wheel() -> String {
        "[The Wheel](/wheel/index.md)".to_owned()
    }

    /// The method's twin: its copy, then the path.
    pub fn method(copy: &str, last: Option<&Part>) -> String {
        format!(
            "{}{}",
            page(METHOD.1, copy),
            path_line(last.map(part_link), Some(wheel()), None)
        )
    }

    /// A part as a step on the path, by its label, as the page's own row.
    fn part_link(p: &Part) -> String {
        format!("[{}]({}index.md)", p.facts.label, part_path(p))
    }

    /// A part's aspect and theme, as one line: `Air · Dawn. Lucidity…`.
    fn aspected(part: &Part) -> String {
        match part.facts.aspect() {
            Some(aspect) => format!("{aspect}. {}", part.facts.theme),
            None => part.facts.theme.clone(),
        }
    }

    /// The Wheel's page's twin: the latest working, the five domains with
    /// their links, aspects, themes and anchor seeds, and the faces with no
    /// station. Each domain's twin holds its stations and faces.
    pub fn wheel_page(
        parts: &[Part],
        all: &[Kept],
        apart: Option<&Apart>,
        has_stations: bool,
        insights: &Section,
        current: &[Kept],
        active: bool,
    ) -> String {
        let mut out = format!("# The Wheel\n\n## {}\n\n", domains_heading(parts));
        // What the page's figure points at.
        if let Some((entry, location)) = super::latest_working(
            parts,
            current,
            all,
            apart,
            active,
            stands(parts, current).is_some(),
        ) {
            let at = match location {
                super::LatestPlace::Unnamed => String::new(),
                super::LatestPlace::Apart(heading) => format!(" ({heading})"),
                super::LatestPlace::Station(place) => format!(
                    ", at № {} **{}** (in {})",
                    place.seq,
                    place.station.name,
                    place.name()
                ),
            };
            let _ = writeln!(out, "Latest working: {}{at}.\n", entry_linked_md(entry));
        }
        for part in parts {
            let f = &part.facts;
            let _ = writeln!(
                out,
                "- [{} · {}]({}index.md): {}",
                f.label,
                f.name,
                part_path(part),
                aspected(part)
            );
            if !f.seeds.is_empty() {
                let names: Vec<&str> = f.seeds.iter().map(|s| s.name.as_str()).collect();
                let _ = writeln!(out, "  - Anchor seeds: {}", names.join("; "));
            }
        }
        let indexes: Vec<String> = [
            (STATIONS, has_stations),
            (THREAD, !all.is_empty()),
            (FIRST_SEQUENCE, active),
        ]
        .into_iter()
        .filter(|(_, held)| *held)
        .map(|((path, label), _)| format!("[{label}]({path})"))
        .collect();
        if !indexes.is_empty() {
            let _ = writeln!(out, "\n{}", indexes.join(" · "));
        }
        out.push_str(&apart_section(apart, all));
        insights.after(&mut out);
        out
    }

    /// The faces with no station, after the domains, as the page gives
    /// them under its map: the heading, and for each face its sentence and
    /// its entry. With no such face there is none.
    fn apart_section(apart: Option<&Apart>, entries: &[(Entry, Option<Face>)]) -> String {
        let Some(apart) = apart else {
            return String::new();
        };
        let mut out = String::new();
        for face in &apart.faces {
            let Some((entry, _)) = entries
                .iter()
                .find(|(e, _)| e.face() == Some(face.face.as_str()))
            else {
                continue;
            };
            let _ = write!(
                out,
                "\n{}\n- {}\n",
                ensure_newline(&face.text),
                entry_linked_md(entry)
            );
            if let Some(a) = answer_to(entries, &face.face) {
                let _ = writeln!(out, "  - ♪ {}", entry_linked_md(a));
            }
        }
        match (&apart.heading, out.is_empty()) {
            (Some(heading), false) => format!("\n## {heading}\n{out}"),
            _ => String::new(),
        }
    }

    pub fn part(
        checked: &Checked,
        entries: &[Kept],
        part: &Part,
        held: &[Place<'_>],
        (before, after): (Option<&Part>, Option<&Part>),
        (domain, passes): (&Section, &[Section]),
    ) -> String {
        let Checked {
            redirects, library, ..
        } = checked;
        let layers = checked.layers.as_ref();
        let f = &part.facts;
        let mut out = format!("# {} · {}\n\n{}\n", f.label, f.name, aspected(part));
        if !part.telling.trim().is_empty() {
            let _ = write!(out, "\n{}", ensure_newline(&part.telling));
        }
        if !f.seeds.is_empty() {
            out.push_str("\n## Anchor seeds\n\n");
            for seed in &f.seeds {
                out.push_str("- ");
                let _ = write!(out, "<a id=\"{}\"></a>", crate::source::anchor(&seed.name));
                let _ = write!(out, "**{}**", seed.name);
                if let Some(line) = &seed.line {
                    let _ = write!(out, ": {line}");
                }
                if let Some(source) = &seed.source {
                    let _ = write!(out, " ([{}](<{}>))", source.cite, source.url);
                }
                out.push('\n');
            }
        }
        if let Some(layers) = layers.filter(|_| !part.center()) {
            let _ = write!(out, "\n## {}\n", layers.title);
            if let Some(text) = &layers.text {
                let _ = write!(out, "\n{}", ensure_newline(text));
            }
            if let Some(pending) = layers.pending.as_deref().filter(|_| !part.worked()) {
                let _ = write!(out, "\n{pending}\n");
            }
            out.push('\n');
            for (n, layer) in (1..).zip(&layers.layers) {
                let _ = writeln!(out, "{n}. **{}**: {}", layer.name, layer.line);
            }
        }
        // A station's line, under the bookmark its page's cell has: its number,
        // and its name, then, where it holds a face, its faces, each a link to its entry, and its line
        // after them.
        let station_line = |place: &Place<'_>| {
            let station = place.station;
            let name = station_path(station).map_or_else(
                || format!("**{}**", station.name),
                |path| format!("[{}]({path})", station.name),
            );
            let mut out = format!("<a id=\"{}\"></a>№ {} {name}", station.slug(), place.seq);
            let of = entries_of(station, entries);
            if of.is_empty() {
                if let Some(line) = &station.line {
                    let _ = write!(out, ": {line}");
                }
            } else {
                // Each face, and beside it the song that answers it.
                let faces: Vec<String> = of
                    .iter()
                    .map(|(e, _)| {
                        let face = entry_linked_md(e);
                        answer_to(entries, e.pictured()).map_or_else(
                            || face.clone(),
                            |a| format!("{face} (♪ {})", entry_linked_md(a)),
                        )
                    })
                    .collect();
                let _ = write!(out, ": {}", faces.join(", "));
                if let Some(line) = &station.line {
                    let _ = write!(out, " — {line}");
                }
            }
            out
        };
        domain.after(&mut out);
        for (pass, section) in f.passes.iter().zip(passes) {
            let former: String = redirects
                .bookmarks(&part.slug, &pass.anchor())
                .map(|old| format!("<a id=\"{old}\"></a>\n\n"))
                .collect();
            let _ = write!(out, "\n{former}## {}\n", pass.name);
            if let Some(shelf) = library.shelf(&pass.name) {
                let _ = write!(out, "\n[{SHELF}]({})\n", shelf.path());
            }
            for study in study::about(&checked.studies, part, pass) {
                let link = station_md(&study.record.title, &study.path());
                let _ = write!(out, "\n{}: {link}\n", study::AT_PASS);
            }
            if let Some(tradition) = &pass.tradition {
                let _ = write!(out, "\n{tradition}\n");
            }
            if let Some(text) = &pass.text {
                let _ = write!(out, "\n{}", ensure_newline(text));
            }
            if !pass.stations.is_empty() {
                out.push('\n');
            }
            for place in held.iter().filter(|place| std::ptr::eq(place.pass, pass)) {
                let _ = writeln!(out, "- {}", station_line(place));
            }
            section.after(&mut out);
        }
        let on = after.map_or_else(
            || format!("[{}]({}index.md)", METHOD.1, METHOD.0),
            part_link,
        );
        out.push_str(&path_line(before.map(part_link), Some(wheel()), Some(on)));
        out
    }

    pub fn entry(
        entry: &Entry,
        face: Option<&Face>,
        settings: &Settings,
        (parts, chord, apart): (&[Part], &[&Kept], Option<&Apart>),
        (before, after, next_song): EntryPath,
        words: &Words,
        archived: bool,
    ) -> String {
        let place = place(parts, entry.pictured());
        let mut out = format!("# {}\n", entry.facts.name);
        if archived {
            out.push_str("\nFrom [the first sequence](/wheel/first-sequence/index.md).\n");
        }
        // A face with no station's own line and note, as its page's head
        // gives them, and its place: the Wheel's section of such faces.
        if let (Some(a), Some(line)) = (&entry.apart, entry.apart_line()) {
            let _ = write!(out, "\n{line}\n");
            if entry.face().is_some() {
                let _ = write!(out, "\n{}", ensure_newline(&a.note));
            }
        }
        if let Some(line) = place.as_ref().and_then(|p| p.station.line.as_deref()) {
            let _ = write!(out, "\n{line}\n");
        }
        let _ = writeln!(out, "\n- Thread: {}", casting(entry));
        if let (Some(heading), Some(_)) = (apart.and_then(|a| a.heading.as_deref()), &entry.apart) {
            let _ = writeln!(out, "- Place: [{heading}](/wheel/index.md)");
        }
        if let Some(p) = &place {
            let name = match station_path(p.station) {
                Some(path) => station_md(&p.title(), &path),
                None => p.title(),
            };
            let _ = writeln!(
                out,
                "- Place: [{}]({}index.md) / {}: {name}",
                p.part.facts.label,
                part_path(p.part),
                p.pass.name,
            );
        }
        // Its chord, where its station holds one: the faces in casting
        // order, each but its own a link to its entry's twin.
        if chord.len() > 1 {
            let faces: Vec<String> = chord
                .iter()
                .map(|(e, _)| {
                    if e.slug == entry.slug {
                        e.facts.name.clone()
                    } else {
                        format!("[{}]({}index.md)", e.facts.name, entry_path(e))
                    }
                })
                .collect();
            let _ = writeln!(out, "- Chord: {}", faces.join(", "));
        }
        if let Some(answered) = &entry.answered {
            let _ = writeln!(
                out,
                "- Answers: [{}]({}index.md)",
                answered.name,
                answered_path(answered)
            );
        }
        let _ = writeln!(out, "- Published: {}", day(&entry.facts.published));
        for (facet, values) in entry.facts.facets() {
            let tags: Vec<String> = values
                .iter()
                .map(|v| format!("[{}]({}index.md)", words.shown(v), tag_path(facet, v)))
                .collect();
            let _ = writeln!(out, "- {}: {}", facet.label, tags.join(", "));
        }
        match face {
            Some(face) => {
                let _ = write!(
                    out,
                    "- Code: [{}]({}) · [faces/{}/]({}/tree/faces/{}) in the repository\n- Full screen: [{}]({})\n- Prayer: [{}]({}/tree/wheel/{}.xml) in the Escape Wheel\n- {}: [{}]({}index.md)\n",
                    face.watchface,
                    code(face),
                    face.name,
                    settings.repository,
                    face.name,
                    as_typed(settings, &face_path(face)),
                    face_path(face),
                    face.hash,
                    settings.repository,
                    face.hash,
                    INSTALL.1,
                    INSTALLED,
                    INSTALL.0,
                );
            }
            None if entry.face().is_some() => out.push_str("- Code: not kept yet\n"),
            None => {}
        }
        // The statement, song, lyrics, and sections as the
        // entry holds them. The Song's heading is the word, with the title
        // under it: a reader of Markdown has no dial above the title to say
        // what it is the title of.
        if let Some(quote) = entry.statement() {
            let _ = write!(out, "\n## Statement of intent\n\n{}", ensure_newline(quote));
        }
        if let Some(song) = &entry.facts.song {
            let _ = write!(out, "\n## Song\n\n{}\n", song.title);
            if let Some(credit) = &song.credit {
                let _ = write!(out, "\n{credit}\n");
            }
            let _ = write!(
                out,
                "\n[The audio, as MP3]({})\n",
                song_path(settings, song)
            );
            if let Some((entry, song)) = next_song {
                let _ = write!(
                    out,
                    "\nNext song: [{}]({}index.md#song)\n",
                    song.title,
                    entry_path(entry)
                );
            }
            if let Some(lyrics) = &entry.lyrics {
                let _ = write!(out, "\n## Lyrics\n\n{}", ensure_newline(lyrics));
            }
        }
        for (label, text) in entry.shown() {
            let text = if *label == "Formulation" {
                let Some(text) = entry.commentary().filter(|text| !text.is_empty()) else {
                    continue;
                };
                text
            } else {
                text.as_str()
            };
            let id = super::section_anchor(label);
            if crate::source::heading_anchor(label) != id {
                let _ = write!(out, "\n<a id=\"{id}\"></a>\n");
            }
            let _ = write!(out, "\n## {label}\n\n{}", ensure_newline(text));
        }
        let link = |e: &Entry| format!("[{}]({}index.md)", e.facts.name, entry_path(e));
        // A face with no station goes up to the Wheel, whose twin gives the
        // faces with none.
        let up = match &place {
            Some(p) => Some(match station_path(p.station) {
                Some(path) => station_md(&p.title(), &path),
                None => format!("[{}]({}index.md)", p.name(), part_path(p.part)),
            }),
            None => apart_step(entry, apart).map(|_| "[The Wheel](/wheel/index.md)".to_owned()),
        };
        out.push_str(&path_line(before.map(link), up, after.map(link)));
        out
    }

    pub fn glossary(terms: &[&Term], uses: &[Use], library: &Library) -> String {
        let mut out = String::from("# Glossary\n");
        for term in terms {
            let _ = write!(
                out,
                "\n## {}\n\n{}",
                term.name,
                ensure_newline(&term.definition)
            );
            let anchor = term.anchor();
            let used: Vec<String> = uses
                .iter()
                .filter(|u| u.terms.contains(&anchor))
                .map(|u| format!("[{}]({}index.md)", u.name, u.path))
                .collect();
            if !used.is_empty() {
                let _ = write!(out, "\n{}\n", used.join(", "));
            }
            let held = holds(library, term);
            if !held.is_empty() {
                let _ = write!(out, "\n{held}");
            }
        }
        out
    }

    /// A tag's twin: its facet, and its entries, each with what it is in a
    /// line.
    pub fn tag(facet: &Facet, value: &str, of: &[&Kept], parts: &[Part], words: &Words) -> String {
        let mut out = format!(
            "# {}\n\n[{}]({}index.md)\n\n",
            words.shown(value),
            facet.label,
            facet_path(facet)
        );
        for (entry, _) in of {
            let _ = writeln!(
                out,
                "- [{}]({}index.md): {}",
                named(entry, parts).1,
                entry_path(entry),
                describe(entry, parts)
            );
        }
        out
    }

    /// What a facet is, and its values.
    fn values(facet: &Facet, values: &[Tagged], words: &Words) -> String {
        let mut out = format!("{}\n\n", facet.note);
        for (value, _) in values {
            let _ = writeln!(
                out,
                "- [{}]({}index.md)",
                words.shown(value),
                tag_path(facet, value),
            );
        }
        out
    }

    /// A facet's twin.
    pub fn facet(facet: &Facet, of: &[Tagged], words: &Words) -> String {
        format!(
            "# {}\n\n[Tags]({TAGS}index.md)\n\n{}",
            facet.heading,
            values(facet, of, words)
        )
    }

    /// The tags' index's twin: each facet in use, with its values.
    pub fn tags(tags: &[Faceted], words: &Words) -> String {
        let sections: Vec<String> = tags
            .iter()
            .map(|(facet, of)| format!("## {}\n\n{}", facet.heading, values(facet, of, words)))
            .collect();
        format!("# Tags\n\n{}", sections.join("\n"))
    }

    pub fn page(title: &str, copy: &str) -> String {
        format!("# {title}\n\n{}", ensure_newline(copy))
    }

    /// The Library's twin, its shelves with the bookmarks of their passes.
    pub fn library(library: &Library, redirects: &Redirects) -> String {
        let mut text = page(super::LIBRARY.1, &library.copy);
        for shelf in &library.shelves {
            let heading = format!("{{#{}}}", shelf.id);
            for old in redirects.bookmarks("hub", &shelf.id) {
                let at = text
                    .lines()
                    .find(|line| line.starts_with('#') && line.ends_with(&heading))
                    .and_then(|line| text.find(line));
                if let Some(at) = at {
                    text.insert_str(at, &format!("<a id=\"{old}\"></a>\n\n"));
                }
            }
        }
        text
    }

    /// The Installation page's twin: its copy, then its two lists as the
    /// page has them, a label and its value to an item.
    pub fn install(copy: &str, (parts, entries): (&[Part], &[(Entry, Option<Face>)])) -> String {
        let kept: Vec<(&Entry, &Face)> = entries
            .iter()
            .filter_map(|(e, f)| f.as_ref().map(|f| (e, f)))
            .collect();
        let mut out = page(INSTALL.1, copy);
        if kept.is_empty() {
            return out;
        }
        let (requires, format) = common(&kept);
        out.push_str("\n## Every package\n\n");
        if let Some(requires) = &requires {
            let _ = writeln!(out, "- Requires: {requires}");
        }
        if let Some(format) = &format {
            let _ = writeln!(out, "- Format: {format}");
        }
        let _ = write!(
            out,
            "- Code: None\n- Permissions: None declared\n- Signed by: {}\n\n## The faces\n",
            package::SIGNER
        );
        for (entry, face) in kept {
            let _ = write!(
                out,
                "\n### [{}]({}index.md)\n\n- Reads: {}\n",
                named(entry, parts).1,
                entry_path(entry),
                package::reads_line(&face.reads),
            );
            if requires.is_none() {
                let _ = writeln!(
                    out,
                    "- Requires: {}",
                    package::requires(face.package.min_sdk)
                );
            }
            if format.is_none() {
                let _ = writeln!(out, "- Format: {}", format_words(&face.package.format));
            }
        }
        out
    }

    /// The Approaches page's twin: its copy, then each face as an item
    /// linked to its own address.
    pub fn approaches(copy: &str, parts: &[Part], entries: &[Kept]) -> String {
        let mut out = page(APPROACHES.1, copy);
        let kept: Vec<(&Entry, &Face)> = entries
            .iter()
            .filter_map(|(e, f)| f.as_ref().map(|f| (e, f)))
            .collect();
        if kept.is_empty() {
            return out;
        }
        out.push_str("\n## The faces\n\n");
        for (entry, face) in kept {
            let _ = writeln!(out, "- [{}]({})", named(entry, parts).1, face_path(face));
        }
        out
    }

    pub fn statistics(copy: &str, settings: &Settings) -> String {
        let words = &STATISTICS_WORDS;
        let counts = &settings.counts;
        let mut out = page(words.title, copy);
        let _ = write!(
            out,
            "\n[{}]({counts}/index.md)\n\n- [{counts}/pages.json]({counts}/pages.json)\n- [{counts}/site.json]({counts}/site.json)\n\n[{}]({})\n",
            words.as_text, words.credit, words.credit_address,
        );
        out
    }

    /// `/llms.txt`: the site's own line, then the twins, in the path's order.
    pub fn llms(
        settings: &Settings,
        parts: &[Part],
        entries: &[(Entry, Option<Face>)],
        essays: &[super::Essay],
        destinations: &Destinations,
        (first_turn, first_sequence): (Option<&super::check::FirstTurnOffer>, Option<&str>),
        (library, studies): (&Library, &[Study]),
    ) -> String {
        let origin = &settings.origin;
        let mut out = format!(
            "# escapewheel.org\n\n> {}. Each link below is a page's Markdown twin.\n\n## The Wheel\n\n- [Welcome]({origin}/index.md): the latest working and ways into the collection\n- [The Wheel]({origin}/wheel/index.md): a map of the Wheel's {} domains, each leading to its page of stations and faces\n",
            settings.description,
            count_word(parts.len())
        );
        if !entries.is_empty() {
            let (path, label) = THREAD;
            let _ = writeln!(
                out,
                "- [{label}]({origin}{path}index.md): every published working in casting order"
            );
        }
        if let Some(description) = first_sequence {
            let _ = writeln!(
                out,
                "- [{}]({origin}{}index.md): {description}",
                FIRST_SEQUENCE.1, FIRST_SEQUENCE.0
            );
        }
        for part in parts {
            let page = &destinations.pages[&DestinationId::Quarter(part.slug.clone())];
            let _ = writeln!(
                out,
                "- [{} · {}]({origin}{}index.md): {}",
                part.facts.label,
                page.title,
                page.path,
                page.description()
            );
        }
        let _ = writeln!(
            out,
            "- [The method]({origin}/method/index.md): the rule, finding the harmonics, the two operations, Spare Direct, the letter wheel, and the two renderings"
        );
        let _ = writeln!(
            out,
            "- [Philosophy]({origin}/philosophy/index.md): Chora, Zoe, and the Braid, the Wheel's five domains, what stays when the forms change, and magic as technique"
        );
        for essay in essays {
            let page = &destinations.pages[&DestinationId::Philosophy(essay.id.clone())];
            let _ = writeln!(
                out,
                "- [{}]({origin}{}index.md): {}",
                page.title,
                page.path,
                page.description()
            );
        }
        let stations = destinations.station_pages();
        if !stations.is_empty() {
            let (path, label) = STATIONS;
            let _ = writeln!(
                out,
                "\n## Stations\n\n- [{label}]({origin}{path}index.md): station pages in the Wheel's sequence"
            );
            for (seq, page) in stations {
                let path = format!("{origin}{}index.md", page.path);
                let link = station_md(&station_title(seq, &page.title), &path);
                let _ = writeln!(out, "- {link}: {}", page.description());
            }
        }
        if !entries.is_empty() {
            out.push_str("\n## Entries\n\n");
            for (entry, _) in entries {
                let page = &destinations.pages[&DestinationId::Working(entry.slug.clone())];
                let _ = writeln!(
                    out,
                    "- [{}]({origin}{}index.md): {}",
                    named(entry, parts).1,
                    page.path,
                    page.description()
                );
            }
        }
        if !library.copy.is_empty() {
            let _ = writeln!(
                out,
                "\n## Library\n\n- [Library]({origin}/library/index.md): {LIBRARY_DESCRIPTION}"
            );
        }
        for text in &library.texts {
            let _ = writeln!(
                out,
                "- [{}]({origin}{}index.md): {}",
                text.record.title,
                text.path(),
                text.record.edition
            );
        }
        if !studies.is_empty() {
            let (path, name) = study::LIST;
            let _ = writeln!(
                out,
                "\n## {name}\n\n- [{name}]({origin}{path}index.md): {}",
                study::DESCRIPTION
            );
            let _ = writeln!(
                out,
                "- [Research feed]({origin}/research/feed.xml): new research, as an Atom feed"
            );
        }
        for study in studies {
            let link = station_md(
                &study.record.title,
                &format!("{origin}{}index.md", study.path()),
            );
            let _ = writeln!(out, "- {link}: {}", study.opening);
        }
        let _ = write!(
            out,
            "\n## Optional\n\n- [Glossary]({origin}/glossary/index.md): the technical vocabulary, with its sources in the traditions\n- [Colophon]({origin}/colophon/index.md): how the faces are kept and drawn\n- [Installation]({origin}/install/index.md): how a face reaches a watch, and what each face reads\n- [Approaches]({origin}/approaches/index.md): each face's own address, the prayer wheel, and the route to a watch\n"
        );
        if let Some(offer) = first_turn {
            let _ = writeln!(
                out,
                "- [{}]({origin}{}index.md): {}",
                offer.title,
                super::FIRST_TURN,
                offer.description
            );
        }
        let words = &STATISTICS_WORDS;
        let counts = &settings.counts;
        let _ = writeln!(
            out,
            "- [{}]({origin}{STATISTICS}index.md): {}\n- [{}]({origin}{counts}/index.md): {}",
            words.title, words.listed, words.as_text, words.counts_listed,
        );
        if entries.iter().any(|(e, _)| !e.facts.tags.is_empty()) {
            let _ = writeln!(
                out,
                "- [Tags]({origin}{TAGS}index.md): the entries by tag, in five facets: condition, state, lineage, element, and body"
            );
        }
        let _ = writeln!(
            out,
            "- [Feed]({origin}/feed.xml): the entries, as an Atom feed\n- [Search index]({origin}/assets/search.json): the path, title, and text of the pages and the glossary's terms, and each entry's tags, as JSON"
        );
        out
    }
}

/// An instant of `day` for an entry's `n`: the day, with the number counted
/// as seconds from midnight, so that it is a valid date for every number the
/// Wheel can reach and never comes from the time of the build.
fn instant_of(day: &str, n: u32) -> String {
    format!(
        "{day}T{:02}:{:02}:{:02}Z",
        (n / 3600) % 24,
        (n / 60) % 60,
        n % 60
    )
}

/// The second of its day an entry's feed item carries: its number in the
/// Thread, or, for one first published under its station's number, that
/// number, so that an item already read keeps its instant (ADR 0014).
fn second(entry: &Entry, redirects: &Redirects) -> u32 {
    redirects
        .entry(&entry.slug)
        .map_or(entry.facts.thread, |moved| moved.legacy_seq)
}

/// The instant an entry was published.
fn instant(entry: &Entry, redirects: &Redirects) -> String {
    instant_of(&day(&entry.facts.published), second(entry, redirects))
}

/// The later of the publication and correction dates.
fn changed_day(entry: &Entry) -> String {
    let f = &entry.facts;
    f.corrected
        .iter()
        .map(day)
        .fold(day(&f.published), String::max)
}

fn updated(entry: &Entry, redirects: &Redirects) -> String {
    instant_of(&changed_day(entry), second(entry, redirects))
}

/// The correction count is seconds from the last change day.
fn study_updated(study: &Study) -> String {
    instant_of(
        &day(study.record.last_change()),
        u32::try_from(study.record.corrections.len()).unwrap_or(u32::MAX),
    )
}

/// The Research feed is separate from the feed of the Wheel's entries.
fn research_feed(settings: &Settings, studies: &[Study]) -> String {
    let origin = escape(&settings.origin);
    let latest = studies
        .iter()
        .map(study_updated)
        .max()
        .expect("nonempty studies");
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n<title>Research · escapewheel.org</title>\n<subtitle>{}</subtitle>\n<id>{origin}/research/</id>\n<link rel=\"alternate\" href=\"{origin}/research/\"/>\n<link rel=\"self\" href=\"{origin}/research/feed.xml\"/>\n<updated>{latest}</updated>\n<author><name>escapewheel.org</name></author>\n",
        escape(study::DESCRIPTION)
    );
    for study in studies {
        let url = escape(&format!("{}{}", settings.origin, study.path()));
        let published = instant_of(&day(&study.record.published), 0);
        let updated = study_updated(study);
        let _ = writeln!(
            out,
            "<entry>\n<title>{}</title>\n<id>{url}</id>\n<link rel=\"alternate\" href=\"{url}\"/>\n<link rel=\"alternate\" type=\"text/markdown\" href=\"{url}index.md\"/>\n<published>{published}</published>\n<updated>{updated}</updated>\n<summary>{}</summary>\n</entry>",
            escape(&study.record.title),
            escape(&study.opening)
        );
    }
    out.push_str("</feed>\n");
    out
}

/// An entry as the feed carries it: its statement, then its sections in the
/// page's order, each under its label, as HTML, the terms linked as on its
/// page. A feed is read
/// away from the site, so every link within the site is given its whole
/// address, and a link within the page its entry's.
fn feed_content(entry: &Entry, settings: &Settings, links: &Links) -> Result<String, String> {
    let origin = settings.origin.as_str();
    let page = format!("{origin}{}", entry_path(entry));
    // An entry in the feed stands as on a page of its own.
    let links = &links.page();
    let mut out = String::new();
    // The statement, song, lyrics, and sections as the
    // entry holds them.
    if let Some(quote) = entry.statement() {
        out.push_str("<h2>Statement of intent</h2>\n");
        out.push_str(
            &markdown::render(quote)
                .map_err(|e| format!("entries/{}: statement: {e}", entry.slug))?,
        );
    }
    let section = |out: &mut String, label: &str, text: &str| -> Result<(), String> {
        let body = markdown::render_linked(text, links)
            .map_err(|e| format!("entries/{}: {label}: {e}", entry.slug))?;
        let _ = write!(out, "<h2>{}</h2>\n{body}", escape(label));
        Ok(())
    };
    // The song, whole and open, its audio at its whole address, since a feed
    // is read away from the site; then its lyrics.
    if let Some(song) = &entry.facts.song {
        let _ = write!(
            out,
            "<h2>Song</h2>\n<p>{}</p>\n<audio controls preload=\"none\" src=\"{}{}\"></audio>\n",
            escape(&song.title),
            escape(origin),
            escape(&song_path(settings, song)),
        );
        if let Some(credit) = &song.credit {
            let _ = writeln!(out, "<p>{}</p>", escape(credit));
        }
        if let Some(lyrics) = &entry.lyrics {
            out.push_str("<h2>Lyrics</h2>\n");
            out.push_str(
                &lyrics_html(lyrics).map_err(|e| format!("entries/{}: song: {e}", entry.slug))?,
            );
        }
    }
    for (label, text) in entry.shown() {
        let text = if *label == "Formulation" {
            let Some(text) = entry.commentary().filter(|text| !text.is_empty()) else {
                continue;
            };
            text
        } else {
            text.as_str()
        };
        section(&mut out, label, text)?;
    }
    Ok(out
        .replace("<a class=\"term\" href=\"/", "<a href=\"/")
        .replace(" href=\"/", &format!(" href=\"{}/", escape(origin)))
        .replace(" href=\"#", &format!(" href=\"{}#", escape(&page))))
}

/// The line that opens the feed's item of a face published at a station
/// that already held a face: the station, linked to its place, and the
/// faces published there on earlier days with the item's own, in casting
/// order, each linked to its entry. A face published later is never added,
/// so an item, once it has gone out, does not change; the item of a
/// station's first face has no line.
fn chord_line(
    entry: &Entry,
    parts: &[Part],
    entries: &[Kept],
    origin: &str,
    active: bool,
) -> String {
    if let Some(answered) = &entry.answered {
        return format!(
            "<p>Answers <a href=\"{}{}\">{}</a></p>\n",
            escape(origin),
            answered_path(answered),
            escape(&answered.name)
        );
    }
    let Some(place) = place(parts, entry.pictured()) else {
        return String::new();
    };
    let published = day(&entry.facts.published);
    let of: Vec<&Kept> = entries_of(place.station, entries)
        .into_iter()
        .filter(|(e, _)| !active || in_first_sequence(e) == in_first_sequence(entry))
        .filter(|(e, _)| e.slug == entry.slug || day(&e.facts.published) < published)
        .collect();
    if of.len() < 2 {
        return String::new();
    }
    let faces: Vec<String> = of
        .iter()
        .map(|(e, _)| {
            format!(
                "<a href=\"{}{}\">{}</a>",
                escape(origin),
                entry_path(e),
                escape(&e.facts.name)
            )
        })
        .collect();
    format!(
        "<p>Chord at <a href=\"{}{}\">{}</a>: {}</p>\n",
        escape(origin),
        place.href(),
        escape(&place.station.name),
        faces.join(" · ")
    )
}

/// `/feed.xml`: the entries, the newest first, each with what it is in a
/// line and its sections in full. An item keeps the ID it was first published
/// under, and links the entry where it is now.
fn feed(
    settings: &Settings,
    redirects: &Redirects,
    parts: &[Part],
    entries: &[(Entry, Option<Face>)],
    links: &Links,
    words: &Words,
    active: bool,
) -> Result<String, String> {
    let latest = entries
        .iter()
        .map(|(e, _)| updated(e, redirects))
        .max()
        .unwrap_or_else(|| format!("{}T00:00:00Z", day(&settings.founded)));
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n<title>escapewheel.org</title>\n<subtitle>{}</subtitle>\n<id>{origin}/</id>\n<link rel=\"alternate\" href=\"{origin}/\"/>\n<link rel=\"self\" href=\"{origin}/feed.xml\"/>\n<updated>{latest}</updated>\n<author><name>escapewheel.org</name></author>\n",
        escape(&settings.description),
        origin = escape(&settings.origin)
    );
    let names = wheel_names(parts, entries);
    for (entry, _) in publication_order(entries) {
        let url = escape(&format!("{}{}", settings.origin, entry_path(entry)));
        let id = redirects.entry(&entry.slug).map_or_else(
            || url.clone(),
            |moved| escape(&format!("{}{}", settings.origin, moved.path())),
        );
        let (at, changed) = (instant(entry, redirects), updated(entry, redirects));
        // A song's audio is the item's enclosure, at its whole address.
        let enclosure = entry.facts.song.as_ref().map_or_else(String::new, |song| {
            format!(
                "<link rel=\"enclosure\" type=\"audio/mpeg\" length=\"{}\" href=\"{}\"/>\n",
                song.bytes,
                escape(&format!("{}{}", settings.origin, song_path(settings, song)))
            )
        });
        let _ = write!(
            out,
            "<entry>\n<title>{}</title>\n<id>{id}</id>\n<link rel=\"alternate\" href=\"{url}\"/>\n<link rel=\"alternate\" type=\"text/markdown\" href=\"{url}index.md\"/>\n{enclosure}<published>{at}</published>\n<updated>{changed}</updated>\n",
            escape(&named(entry, parts).1),
        );
        if let Some(p) = place(parts, entry.pictured()) {
            let _ = writeln!(out, "<category term=\"{}\"/>", escape(&p.part.facts.label));
        }
        // A tag's category is the tag as written, under a label to read,
        // which gives the value as the site shows it.
        for (facet, values) in entry.facts.facets() {
            for value in values {
                let _ = writeln!(
                    out,
                    "<category term=\"{}:{}\" label=\"{}: {}\"/>",
                    facet.key,
                    escape(value),
                    facet.label,
                    escape(&words.shown(value))
                );
            }
        }
        let _ = writeln!(
            out,
            "<summary>{}</summary>",
            escape(&describe(entry, parts))
        );
        let content = format!(
            "{}{}",
            chord_line(entry, parts, entries, &settings.origin, active),
            feed_content(entry, settings, &section_links(links, &names, parts, entry),)?
        );
        if !content.is_empty() {
            let _ = writeln!(out, "<content type=\"html\">{}</content>", escape(&content));
        }
        out.push_str("</entry>\n");
    }
    out.push_str("</feed>\n");
    Ok(out)
}

/// `/robots.txt`: every crawler is admitted to the whole site and shown the
/// sitemap. A page that is not to be listed says so itself.
fn robots(settings: &Settings) -> String {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        settings.origin
    )
}

/// `/.well-known/security.txt`, by RFC 9116: whom to tell of a problem with
/// the site, until when the file holds, and its own address. Its date comes
/// from the settings, never from the time of the build.
fn security_txt(settings: &Settings, security: &source::Security) -> String {
    format!(
        "Contact: {}\nExpires: {}\nPreferred-Languages: en\nCanonical: {}/.well-known/security.txt\n",
        security.contact, security.expires, settings.origin
    )
}

/// `/sitemap.xml`: every page's address, in the path's order, with an
/// entry's latest publication or correction as its last change.
/// Nothing in it comes from the time of the build.
/// The published addresses in sitemap order, with the days the entries changed.
fn sitemap_pages(
    parts: &[Part],
    entries: &[(Entry, Option<Face>)],
    essays: &[Essay],
    stations: &StationPages<'_>,
    active: bool,
) -> Vec<(String, Option<String>)> {
    let mut pages = Vec::new();
    let mut url = |path: &str, changed| pages.push((path.to_owned(), changed));
    url("/", None);
    url(WHEEL.0, None);
    if !stations.is_empty() {
        url(STATIONS.0, None);
    }
    if !entries.is_empty() {
        url(THREAD.0, None);
    }
    if active {
        url(FIRST_SEQUENCE.0, None);
    }
    for part in parts {
        url(&part_path(part), None);
    }
    for page in stations.values() {
        url(&page.path, None);
    }
    url(METHOD.0, None);
    url(PHILOSOPHY.0, None);
    for essay in essays {
        url(&essay.path, None);
    }
    for (entry, _) in entries {
        url(&entry_path(entry), Some(changed_day(entry)));
    }
    let tags = tags(entries);
    if !tags.is_empty() {
        url(TAGS, None);
    }
    for (facet, values) in tags {
        url(&facet_path(facet), None);
        for (value, _) in values {
            url(&tag_path(facet, value), None);
        }
    }
    url("/glossary/", None);
    url("/colophon/", None);
    url(INSTALL.0, None);
    url(APPROACHES.0, None);
    url(STATISTICS, None);
    pages
}

fn sitemap(settings: &Settings, pages: &[(String, Option<String>)]) -> String {
    let origin = escape(&settings.origin);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for (path, changed) in pages {
        let _ = write!(out, "<url><loc>{origin}{}</loc>", escape(path));
        if let Some(day) = changed {
            let _ = write!(out, "<lastmod>{day}</lastmod>");
        }
        out.push_str("</url>\n");
    }
    out.push_str("</urlset>\n");
    out
}

/// A page that uses terms of the glossary: its path, its name as a locator
/// in the glossary, and its terms' anchors.
struct Use {
    path: String,
    name: String,
    terms: std::collections::BTreeSet<String>,
}

/// A term's name as the alphabet orders it: in lowercase, without a
/// transliteration's marks and without a leading "The", so that "The Braid"
/// stands under B.
fn alphabetical(name: &str) -> String {
    let lower = source::unmarked(name);
    lower.strip_prefix("the ").unwrap_or(&lower).to_owned()
}

/// A twin's text, with each link to a page that has a twin led to that twin:
/// `](/method/)` becomes `](/method/index.md)`, and a fragment stays. Copy
/// and entries link to pages; their twins link to twins.
fn to_twins(text: &str, twins: &BTreeSet<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let (head, tail) = rest.split_at(at + 2);
        out.push_str(head);
        let end = tail.find([')', '#', '?', ' ', '\n']).unwrap_or(tail.len());
        out.push_str(&tail[..end]);
        if twins.contains(&tail[..end]) {
            out.push_str("index.md");
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Writes a page and, when it has one, its twin.
fn write_page_and_twin(
    out: &Path,
    frame: &Frame,
    meta: &Page,
    content: &str,
    twin: Option<&str>,
) -> Result<(), String> {
    let rel = meta.path.trim_start_matches('/');
    write(
        out,
        &format!("{rel}index.html"),
        page(frame, meta, content)?.as_bytes(),
    )?;
    if let Some(twin) = twin {
        write(
            out,
            &format!("{rel}index.md"),
            to_twins(twin, &frame.twins).as_bytes(),
        )?;
    }
    Ok(())
}

/// What an entry is, in a line: its place in the Wheel, its station, and
/// the station's line, when it has one; or, for a face with no station,
/// its own line.
fn describe(entry: &Entry, parts: &[Part]) -> String {
    if let Some(answered) = &entry.answered {
        return answering_description(entry, answered);
    }
    if let Some(a) = &entry.apart {
        return a.line.clone();
    }
    let Some(p) = place(parts, entry.pictured()) else {
        return format!("{}.", entry.facts.name);
    };
    let mut out = format!(
        "{}, {}: {}.",
        p.part.facts.label, p.pass.name, p.station.name
    );
    if let Some(line) = &p.station.line {
        let _ = write!(out, " {line}");
    }
    out
}

/// An entry's page's description, for a search result or a shared link:
/// its station's own line, as the page gives it under its title, or, for a
/// station with no line, what the site holds, so as not to repeat its title.
/// A face with no station is described by its own line.
fn introduce(entry: &Entry, parts: &[Part], settings: &Settings) -> String {
    if let Some(answered) = &entry.answered {
        return answering_description(entry, answered);
    }
    if let Some(a) = &entry.apart {
        return a.line.clone();
    }
    place(parts, entry.pictured())
        .and_then(|p| p.station.line.clone())
        .unwrap_or_else(|| settings.summary.clone())
}

/// An entry's title where it is shared: its name, what it is, and what it
/// is for, the first state among its tags, as a page shows it.
fn share_title(entry: &Entry, words: &Words) -> String {
    if let Some(answered) = &entry.answered {
        return format!("{}, a song cast for {}", entry.facts.name, answered.name);
    }
    let state = entry
        .facts
        .tags
        .iter()
        .filter_map(|t| source::faceted(t))
        .find(|(facet, _)| facet.key == "state")
        .map(|(_, value)| words.shown(value));
    match state {
        Some(state) => format!("{}, a horological sigil for {state}", entry.facts.name),
        None => format!("{}, a horological sigil", entry.facts.name),
    }
}

/// What an entry's card names under its name: its station's lineage and
/// operation: the station's sign or else its pass's, with the station's name
/// for `{}`; or, where neither has one, the pass's tradition or else the
/// entry's first lineage, then the station's name.
fn sign(entry: &Entry, place: &Place, words: &Words) -> String {
    let name = &place.station.name;
    if let Some(form) = place.station.sign.as_ref().or(place.pass.sign.as_ref()) {
        return form.replace("{}", name);
    }
    let tradition = place.pass.tradition.clone().or_else(|| {
        entry
            .facts
            .tags
            .iter()
            .filter_map(|t| source::faceted(t))
            .find(|(facet, _)| facet.key == "lineage")
            .map(|(_, value)| words.shown(value))
    });
    match tradition {
        Some(t) if !t.eq_ignore_ascii_case(name) => {
            let mut chars = t.chars();
            let first = chars.next().map(char::to_uppercase).into_iter().flatten();
            format!("{}{} · {name}", first.collect::<String>(), chars.as_str())
        }
        _ => name.clone(),
    }
}

/// The home card's hook: the door's heading, where the door opens with one,
/// as the operator's welcome does, and otherwise its first paragraph. A
/// site with no door has the site's description. `file` names the copy.
fn hook(copy: &str, file: &str) -> Result<String, String> {
    let hook = match markdown::headings(copy).into_iter().next() {
        Some((_, heading)) if copy.trim_start().starts_with('#') => heading.trim().to_owned(),
        _ => markdown::first_paragraph(copy),
    };
    if hook.trim().is_empty() {
        return Err(format!(
            "{file}: its heading, or its first paragraph, is the home card's words, and it has neither"
        ));
    }
    Ok(hook)
}

/// The most the published site may weigh: WeForge Pages refuses a site
/// above 128 MiB, and this meets that at home, with a message.
pub const CEILING: u64 = 112 * 1024 * 1024;

/// Refuses a rendering at `out` above `ceiling` bytes, naming its five
/// heaviest files.
///
/// # Errors
///
/// The weight and the five heaviest files, by size and then by path, when
/// the files of `out` come to more than `ceiling` bytes; or why `out` could
/// not be read.
pub fn weigh(out: &Path, ceiling: u64) -> Result<(), String> {
    fn walk(dir: &Path, out: &Path, files: &mut Vec<(u64, String)>) -> Result<(), String> {
        let read = |why: std::io::Error| format!("{}: {why}", dir.display());
        for item in fs::read_dir(dir).map_err(read)? {
            let path = item.map_err(read)?.path();
            let meta =
                fs::symlink_metadata(&path).map_err(|why| format!("{}: {why}", path.display()))?;
            if meta.is_dir() {
                walk(&path, out, files)?;
            } else if meta.is_file() {
                let name = path.strip_prefix(out).unwrap_or(&path);
                files.push((meta.len(), name.to_string_lossy().into_owned()));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(out, out, &mut files)?;
    let total: u64 = files.iter().map(|(bytes, _)| bytes).sum();
    if total <= ceiling {
        return Ok(());
    }
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let heaviest: Vec<String> = files
        .iter()
        .take(5)
        .map(|(bytes, name)| format!("{name} ({bytes})"))
        .collect();
    Err(format!(
        "the site comes to {total} bytes, above its ceiling of {ceiling}; its heaviest files: {}",
        heaviest.join(", ")
    ))
}

/// Renders the site from `root` into `out`, then checks the output, and
/// weighs it unless it is a preview.
///
/// # Errors
///
/// Every problem with the sources or the output, or why it could not be
/// written.
pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
    let checked = check::check(root)?;
    if !mode.preview {
        let unkept: Vec<String> = checked
            .entries
            .iter()
            // A working that answers keeps no face's code.
            .filter(|(e, face)| face.is_none() && e.face().is_some())
            .map(|(e, _)| {
                format!(
                    "entries/{}: its face's code is not kept yet, so it cannot be published",
                    e.slug
                )
            })
            .collect();
        if !unkept.is_empty() {
            return Err(unkept);
        }
    }
    let one = |e: String| vec![e];
    let settings = source::settings(root).map_err(one)?;
    let renderer: String = read(root, "vendor/wff_web/COMMIT")
        .map_err(one)?
        .trim()
        .chars()
        .take(7)
        .collect();
    let template = read(root, "site/templates/page.html").map_err(one)?;
    let face_template = read(root, "site/templates/face.html").map_err(one)?;
    let mark = read(root, "design/mark.svg").map_err(one)?;
    // The page's head and the browser's tab take the mark's small drawing.
    let small_mark = read(root, "design/mark-small.svg").map_err(one)?;
    prepare(out).map_err(one)?;

    write(
        out,
        "assets/site.css",
        stylesheet(root).map_err(one)?.as_bytes(),
    )
    .map_err(one)?;
    for script in [
        "face.js",
        "alone.js",
        "search.js",
        "share.js",
        "songs.js",
        "statistics.js",
    ] {
        write(
            out,
            &format!("assets/{script}"),
            read(root, &format!("site/{script}"))
                .map_err(one)?
                .as_bytes(),
        )
        .map_err(one)?;
    }
    let bundle = fs::read(root.join("vendor/wff_web/dist/index.js"))
        .map_err(|e| vec![format!("vendor/wff_web/dist/index.js: {e}")])?;
    write(out, "assets/wff_web.js", &bundle).map_err(one)?;
    write(out, "assets/mark.svg", mark.as_bytes()).map_err(one)?;
    write(out, "assets/mark-small.svg", small_mark.as_bytes()).map_err(one)?;
    // The small mark as the two images a browser asks for by name: the tab's
    // icon for one that reads no SVG, and the icon of a home screen. Both
    // are kept in the design system, drawn from the small mark.
    for icon in ICONS {
        let bytes = fs::read(root.join("design").join(icon))
            .map_err(|e| vec![format!("design/{icon}: {e}")])?;
        write(out, icon, &bytes).map_err(one)?;
    }
    for (name, path) in source::listing(&root.join("design/fonts")).map_err(one)? {
        if name.ends_with(".woff2") {
            fs::create_dir_all(out.join("assets/fonts")).map_err(|e| vec![e.to_string()])?;
            fs::copy(&path, out.join("assets/fonts").join(&name))
                .map_err(|e| vec![format!("{name}: {e}")])?;
        }
    }

    let library = &checked.library;
    let studies = &checked.studies;
    for study in studies {
        for (file, bytes) in &study.record.evidence {
            write(
                out,
                &format!("assets/research/{}/{file}", study.name),
                bytes,
            )
            .map_err(one)?;
        }
    }
    let entries = &checked.entries;
    let active = checked.first_sequence.is_some();
    let current = current_entries(entries, active.then_some(crate::check::FIRST_SEQUENCE_END));
    let parts = &checked.parts;
    let words = &checked.words;
    let forms: Vec<(String, String)> = checked
        .terms
        .iter()
        .flat_map(|t| t.forms.iter().map(|f| (f.clone(), t.anchor())))
        .collect();
    let links = Links::new(&forms);
    let philosophy = &checked.philosophy;
    let intro = &philosophy.manuscript.intro;
    let essays = philosophy.manuscript.essays.as_slice();
    let destinations = &checked.destinations;
    let stations: StationPages<'_> = destinations.station_pages();
    let redirects = &checked.redirects;
    if !redirects.entries.is_empty() || !redirects.stations.is_empty() {
        let script = "redirect.js";
        write(
            out,
            &format!("assets/{script}"),
            read(root, &format!("site/{script}"))
                .map_err(one)?
                .as_bytes(),
        )
        .map_err(one)?;
    }
    if essays.iter().any(|e| e.parent().is_some()) {
        let script = "philosophy-bookmarks.js";
        write(
            out,
            &format!("assets/{script}"),
            read(root, &format!("site/{script}"))
                .map_err(one)?
                .as_bytes(),
        )
        .map_err(one)?;
    }
    let hook = match &checked.welcome {
        Some(copy) => hook(&door_links(&copy.source, essays), "site/copy/door.md").map_err(one)?,
        None => settings.description.clone(),
    };
    // The home page is searched under the words its card carries.
    let home_title = hook.clone();
    let first_turn = checked.first_turn.as_ref();
    let frame = Frame {
        template,
        settings,
        mark: small_mark,
        card_alt: format!(
            "The mark of escapewheel.org, an escape wheel, in a watch dial on a dark ground, over the words “{hook}” and the site's name"
        ),
        parts: parts
            .iter()
            .map(|p| (part_path(p), p.facts.label.clone()))
            .collect(),
        twins: [
            "/",
            WHEEL.0,
            METHOD.0,
            PHILOSOPHY.0,
            "/colophon/",
            INSTALL.0,
            APPROACHES.0,
            STATISTICS,
            "/glossary/",
        ]
        .into_iter()
        .map(str::to_owned)
        .chain(first_turn.map(|_| FIRST_TURN.to_owned()))
        .chain((!stations.is_empty()).then(|| STATIONS.0.to_owned()))
        .chain((!library.copy.is_empty()).then(|| LIBRARY.0.to_owned()))
        .chain(library.texts.iter().map(library::Text::path))
        .chain((!studies.is_empty()).then(|| study::LIST.0.to_owned()))
        .chain(studies.iter().map(Study::path))
        .chain((!entries.is_empty()).then(|| THREAD.0.to_owned()))
        .chain(active.then(|| FIRST_SEQUENCE.0.to_owned()))
        .chain(essays.iter().map(|e| e.path.clone()))
        .chain(
            PHILOSOPHY_ALIASES
                .into_iter()
                .filter(|_| essays.iter().any(|e| e.id == MAGIC))
                .map(|(alias, _)| format!("/philosophy/{alias}/")),
        )
        .chain(stations.values().map(|page| page.path.clone()))
        .chain(parts.iter().map(part_path))
        .chain(entries.iter().map(|(e, _)| entry_path(e)))
        .chain(tags(entries).iter().flat_map(|(facet, values)| {
            std::iter::once(facet_path(facet))
                .chain(values.iter().map(|(v, _)| tag_path(facet, v)))
                .collect::<Vec<_>>()
        }))
        .chain((!tags(entries).is_empty()).then(|| TAGS.to_owned()))
        .collect(),
        first_turn: first_turn.map(|offer| offer.title.clone()),
    };
    let settings = &frame.settings;
    // The search index gathers each page as it is written: its path, its
    // title without the site's name, and its body's text, and an entry's
    // tags. The tags' pages, the specimen and a page kept out of search
    // results are not searched.
    let records: RefCell<Vec<Record>> = RefCell::new(Vec::new());
    let statistics_rows = RefCell::new(Vec::new());
    // The names of every station and every face, which the Wheel's page's
    // record leaves to the pages that hold them. A working that answers is
    // none of these, and its title may be a word of a face's sentence.
    let known: Vec<String> = parts
        .iter()
        .flat_map(Part::stations)
        .map(|station| station.name.clone())
        .chain(
            entries
                .iter()
                .filter(|(e, _)| e.face().is_some())
                .map(|(e, _)| e.facts.name.clone()),
        )
        .collect();
    let emit = |meta: &Page, content: &str, twin: Option<&str>| {
        if !meta.uncounted {
            statistics_rows.borrow_mut().push(StatisticsRow::from(meta));
        }
        if !meta.hidden && !of_tags(meta.path) && meta.path != "/design/" {
            let title = meta.title.trim_end_matches(" · escapewheel.org");
            let tags = entries
                .iter()
                .find(|(e, _)| entry_path(e) == meta.path)
                .map(|(e, _)| {
                    e.facts
                        .facets()
                        .into_iter()
                        .flat_map(|(facet, values)| {
                            values
                                .into_iter()
                                .map(move |v| (facet.label, words.shown(v), v.to_owned()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            records.borrow_mut().push(Record {
                path: meta.path.to_owned(),
                title: if meta.path == "/" { &home_title } else { title }.to_owned(),
                text: text_of(content, &known),
                tags,
            });
        }
        write_page_and_twin(out, &frame, meta, content, twin).map_err(one)
    };

    // Which terms each page uses, in the path's order: the glossary's
    // locators, each page by its name.
    let mut uses: Vec<Use> = Vec::new();

    // The cards are drawn before the pages are written, since each page names
    // its card by the card's bytes. The preview draws none, and names each
    // card at the path it would be drawn at.
    let mut cards = vec![Card::Home { hook }];
    let mut drawn: Vec<&str> = Vec::new();
    for (entry, face) in entries {
        if let Some(face) = face {
            copy_face(root, &face.name, out).map_err(one)?;
        }
        let Some(face) = entry.dial(face.as_ref()) else {
            continue;
        };
        cards.push(Card::Entry {
            path: format!("entries/{}/card.png", entry.slug),
            face: Drawn {
                tree: format!("faces/{}", face.name),
                width: face.size.0,
                height: face.size.1,
                name: entry.facts.name.clone(),
                instant: format!("{}T10:09:15Z", day(&entry.facts.published)),
                sample: face.sample.clone(),
            },
            sign: place(parts, entry.pictured()).map(|p| sign(entry, &p, words)),
        });
        drawn.push(&entry.slug);
    }
    let addresses: Vec<String> = if mode.preview {
        cards.iter().map(|c| format!("/{}", c.path())).collect()
    } else {
        for card in &cards {
            let dir = out.join(card.path());
            let dir = dir.parent().unwrap_or(out);
            fs::create_dir_all(dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
        }
        mode.cards.draw(out, &cards).map_err(one)?;
        cards
            .iter()
            .map(|c| named_card(out, c.path()))
            .collect::<Result<_, _>>()
            .map_err(one)?
    };
    let home_card = addresses[0].as_str();
    let entry_cards: BTreeMap<&str, &str> = drawn
        .into_iter()
        .zip(addresses[1..].iter().map(String::as_str))
        .collect();

    let title = "<h1 class=\"label\">escapewheel.org</h1>\n";
    let (home, home_md) = if let Some(copy) = &checked.welcome {
        let (mut html, md) =
            door(copy, essays, settings, entries, destinations, active).map_err(one)?;
        if !copy.source.trim_start().starts_with("# ") {
            html.insert_str(0, title);
        }
        (html, md)
    } else {
        (
            format!("{title}<p><a href=\"{}\">{}</a></p>\n", WHEEL.0, WHEEL.1),
            "# escapewheel.org\n\n[The Wheel](/wheel/index.md)\n".to_owned(),
        )
    };
    emit(
        &Page {
            path: "/",
            title: "escapewheel.org · a horological grimoire",
            description: &settings.summary,
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &home,
        Some(&home_md),
    )?;

    let indexes: String = [
        (STATIONS, !stations.is_empty()),
        (THREAD, !entries.is_empty()),
        (FIRST_SEQUENCE, active),
    ]
    .into_iter()
    .filter(|(_, held)| *held)
    .map(|((path, label), _)| format!("<a href=\"{path}\">{label}</a>\n"))
    .collect();
    let index_links = if indexes.is_empty() {
        String::new()
    } else {
        format!("<nav class=\"stations-link\" aria-label=\"Indexes\">\n{indexes}</nav>\n")
    };
    let apart = apart_section(checked.apart.as_ref(), parts, entries, &links).map_err(one)?;
    // The Wheel's own insights are last, and their terms link after those
    // of the faces apart.
    let told = insight_page::section(
        &Home::Wheel,
        &sequence_insights(&checked, false),
        entries,
        &links,
    )
    .map_err(one)?;
    let wheel = format!(
        "<header class=\"part-head wheel-head\"><div class=\"part-label\">{}</div><h1>{}</h1></header>\n{}{}{index_links}{}{}",
        escape(&domains_heading(parts)),
        WHEEL.1,
        figure(parts, &current, entries, checked.apart.as_ref(), active),
        zones(parts, &current, entries),
        apart,
        told.html,
    );
    let wheel_description = format!(
        "A map of the Wheel's {} domains, the Hub at the center and the Quarters round it, each leading to its page, which holds its stations and faces.",
        count_word(parts.len())
    );
    emit(
        &Page {
            path: WHEEL.0,
            title: "The Wheel · escapewheel.org",
            description: &wheel_description,
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &wheel,
        Some(&twin::wheel_page(
            parts,
            entries,
            checked.apart.as_ref(),
            !stations.is_empty(),
            &told,
            &current,
            active,
        )),
    )?;
    uses.push(Use {
        path: WHEEL.0.to_owned(),
        name: WHEEL.1.to_owned(),
        terms: links.taken(),
    });
    let mut first_sequence_description = None;
    if let Some(copy) = &checked.first_sequence {
        let introduction = markdown::render_linked(copy, &links).map_err(one)?;
        let mut archived = sequence_insights(&checked, true);
        for insight in &mut archived {
            insight.home = Home::Wheel;
        }
        let archived =
            insight_page::section(&Home::Wheel, &archived, entries, &links).map_err(one)?;
        let (description, html, md) = first_sequence_page(
            copy,
            &introduction,
            entries,
            checked.apart.as_ref(),
            settings,
            &archived,
        );
        emit(
            &Page {
                path: FIRST_SEQUENCE.0,
                title: "The first sequence · escapewheel.org",
                description: &description,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &html,
            Some(&md),
        )?;
        first_sequence_description = Some(description);
        uses.push(Use {
            path: FIRST_SEQUENCE.0.to_owned(),
            name: FIRST_SEQUENCE.1.to_owned(),
            terms: links.taken(),
        });
    }
    let indexes = [
        (
            STATIONS,
            STATIONS_DESCRIPTION,
            (!stations.is_empty()).then(|| station_index(&stations)),
        ),
        (
            THREAD,
            THREAD_DESCRIPTION,
            (!entries.is_empty()).then(|| thread_page(parts, entries, checked.apart.as_ref())),
        ),
    ];
    for ((path, label), description, page) in indexes {
        let Some((html, md)) = page else { continue };
        emit(
            &Page {
                path,
                title: &format!("{label} · escapewheel.org"),
                description,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &html,
            Some(&md),
        )?;
    }

    // An old address leads to the page it named, and takes the bookmark it
    // is opened at along. It is in no index, and its counts are that page's.
    let moved = redirects
        .entries
        .iter()
        .map(|moved| (moved.path(), DestinationId::Working(moved.entry.clone())))
        .chain(
            redirects
                .stations
                .iter()
                .map(|moved| (moved.path(), DestinationId::Station(moved.station.clone()))),
        );
    for (old, id) in moved {
        let page = destinations
            .get(&id)
            .ok_or_else(|| one(format!("{old}: no page for {id:?}")))?;
        let (to, title) = (&page.path, &page.title);
        emit(
            &Page {
                path: &old,
                title: &format!("{title} · escapewheel.org"),
                description: title,
                card: home_card,
                hidden: true,
                redirect: Some(to),
                bookmarked: true,
                twin: true,
                uncounted: true,
                ..Page::default()
            },
            &format!("<h1><a href=\"{to}\">{}</a></h1>\n", escape(title)),
            Some(&format!("{}\n", station_md(title, to))),
        )?;
    }
    // A page shared before it moved names the card it had then, at the old
    // address: the entry's present card answers there. The preview has none.
    if !mode.preview {
        for moved in &redirects.entries {
            let (Some(name), Some(card)) = (&moved.card, entry_cards.get(moved.entry.as_str()))
            else {
                continue;
            };
            let to = out.join("entries").join(&moved.from).join(name);
            fs::copy(out.join(card.trim_start_matches('/')), &to)
                .map_err(|e| one(format!("{}: {e}", to.display())))?;
        }
    }

    let placed: Vec<Place<'_>> = places(parts).collect();
    for (i, part) in parts.iter().enumerate() {
        let before = i.checked_sub(1).map(|j| &parts[j]);
        let after = parts.get(i + 1);
        let held: Vec<Place<'_>> = placed
            .iter()
            .filter(|place| std::ptr::eq(place.part, part))
            .copied()
            .collect();
        let (content, md) =
            part_page(&checked, &current, part, &held, (before, after), &links).map_err(one)?;
        let page = &destinations.pages[&DestinationId::Quarter(part.slug.clone())];
        let path = &page.path;
        let title = format!("{} · {} · escapewheel.org", part.facts.label, page.title);
        emit(
            &Page {
                path,
                title: &title,
                description: &page.description(),
                card: home_card,
                twin: true,
                part: Some(path),
                ..Page::default()
            },
            &content,
            Some(&md),
        )?;
        uses.push(Use {
            path: path.clone(),
            name: part.facts.label.clone(),
            terms: links.taken(),
        });
        for place in &held {
            let Some(text) = place.station.text.as_deref() else {
                continue;
            };
            let slug = place.station.slug();
            let destination = destinations
                .get(&DestinationId::Station(slug.clone()))
                .ok_or_else(|| one(format!("{slug} needs a station page's data")))?;
            let url = format!("{}{}", settings.origin, destination.path);
            let (html, md) = station_page(
                place,
                destination,
                (text, &url),
                &checked,
                &current,
                &links,
                &stations,
            )
            .map_err(one)?;
            let former = redirects.station(&slug).map(MovedStation::path);
            emit(
                &Page {
                    path: &destination.path,
                    title: &format!("{} · escapewheel.org", place.title()),
                    description: &destination.description(),
                    card: home_card,
                    twin: true,
                    former: former.as_deref(),
                    part: Some(&part_path(part)),
                    ..Page::default()
                },
                &html,
                Some(&md),
            )?;
            uses.push(Use {
                path: destination.path.clone(),
                name: place.title(),
                terms: links.taken(),
            });
        }
    }

    let method_copy = read(root, "site/copy/method.md").map_err(one)?;
    let method = format!(
        "<article class=\"method\">\n<h1>The method</h1>\n{}{}</article>\n",
        pairs_kept(&headings_anchored(
            &markdown::render_linked(&method_copy, &links).map_err(one)?,
            &method_copy,
        )),
        // The method stands after the last part, and its place is the Wheel.
        path_nav(parts.last().map(part_step), Some(home_step()), None),
    );
    let method_twin = twin::method(&method_copy, parts.last());
    emit(
        &Page {
            path: "/method/",
            title: "The method · escapewheel.org",
            description: "How the Wheel makes a sigil in two operations and renders it in a face and a song.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &method,
        Some(&method_twin),
    )?;
    uses.push(Use {
        path: METHOD.0.to_owned(),
        name: METHOD.1.to_owned(),
        terms: links.taken(),
    });

    let mut philosophy = philosophy_page(intro, &links, &frame.mark).map_err(one)?;
    let mut index_md = twin::page(PHILOSOPHY.1, intro);
    if !essays.is_empty() {
        let (list, md) = contents(essays);
        philosophy = philosophy.replace("</article>", &format!("{list}</article>"));
        let _ = write!(index_md, "\n{md}");
    }
    emit(
        &Page {
            path: PHILOSOPHY.0,
            title: "Philosophy · escapewheel.org",
            description: "The ideas the Wheel rests on: Chora, Zoe, and the Braid, the five domains, and magic as technique.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &philosophy,
        Some(&index_md),
    )?;
    uses.push(Use {
        path: PHILOSOPHY.0.to_owned(),
        name: PHILOSOPHY.1.to_owned(),
        terms: links.taken(),
    });

    for (i, essay) in essays.iter().enumerate() {
        let dial = if essay.path == "/philosophy/the-five-domains/" {
            figure(parts, &current, entries, checked.apart.as_ref(), active)
        } else {
            String::new()
        };
        let page = &destinations.pages[&DestinationId::Philosophy(essay.id.clone())];
        let (html, md) =
            essay_page(essays, i, &page.compact, &links, &frame.mark, &dial).map_err(one)?;
        emit(
            &Page {
                path: &page.path,
                title: &format!("{} · escapewheel.org", page.title),
                description: &page.description(),
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &html,
            Some(&md),
        )?;
        uses.push(Use {
            path: essay.path.clone(),
            name: essay.title.clone(),
            terms: links.taken(),
        });
    }

    // A saved link from the six-essay edition still reaches the argument.
    // Only the current essays enter search, the sitemap, and the index.
    if let Some(magic) = essays.iter().find(|e| e.id == MAGIC) {
        for (alias, section) in PHILOSOPHY_ALIASES {
            let old = format!("/philosophy/{alias}/");
            if essays.iter().any(|e| e.path == old) {
                continue;
            }
            let chapter = essays
                .iter()
                .find(|e| e.parent() == Some(magic.id.as_str()) && e.fragment() == section);
            let (to, title) = chapter.map_or_else(
                || {
                    let mut path = magic.path.clone();
                    if magic.sections.iter().any(|(id, _)| id == section) {
                        let _ = write!(path, "#{section}");
                    }
                    (path, magic.title.as_str())
                },
                |chapter| (chapter.path.clone(), chapter.title.as_str()),
            );
            emit(
                &Page {
                    path: &old,
                    title: &format!("{title} · escapewheel.org"),
                    description: title,
                    card: home_card,
                    hidden: true,
                    redirect: Some(&to),
                    twin: true,
                    uncounted: true,
                    ..Page::default()
                },
                &format!("<h1><a href=\"{to}\">{}</a></h1>\n", escape(title)),
                Some(&format!("[{title}]({to})\n")),
            )?;
        }
    }

    let colophon_copy = read(root, "site/copy/colophon.md").map_err(one)?;
    let dedication = source::dedication(root).map_err(one)?;
    let dedication_html = match dedication.as_deref() {
        Some(text) => {
            markdown::render(text)
                .map_err(one)?
                .replacen("<p>", "<p class=\"dedication\">", 1)
        }
        None => String::new(),
    };
    let first_turn_listing = first_turn.map_or_else(String::new, |offer| {
        format!(
            "<dt>{}</dt><dd><a href=\"{FIRST_TURN}\">{}</a></dd>\n",
            escape(&offer.title),
            escape(&offer.description)
        )
    });
    let colophon = format!(
        "<article class=\"colophon\">\n<h1>Colophon</h1>\n{dedication_html}{}<dl class=\"data\">\n<dt>Repository</dt><dd><a href=\"{repo}\">escapewheel.org on WeForge</a></dd>\n<dt>The Wheel</dt><dd><a href=\"{repo}/tree/site/wheel\">site/wheel/ in the repository</a></dd>\n<dt>Drawn by</dt><dd>wff_web at {}</dd>\n<dt>{}</dt><dd><a href=\"{}\">The public library, and what each face reads</a></dd>\n<dt>{}</dt><dd><a href=\"{}\">{APPROACHES_LEADS}</a></dd>\n<dt>{}</dt><dd><a href=\"{}\">{PHILOSOPHY_LEADS}</a></dd>\n{first_turn_listing}</dl>\n</article>\n",
        markdown::render_linked(&colophon_copy, &links).map_err(one)?,
        escape(&renderer),
        INSTALL.1,
        INSTALL.0,
        APPROACHES.1,
        APPROACHES.0,
        PHILOSOPHY.1,
        PHILOSOPHY.0,
        repo = escape(&settings.repository),
    );
    let colophon_twin_copy = match dedication {
        Some(text) => format!("{}\n\n{colophon_copy}", text.trim_end()),
        None => colophon_copy,
    };
    let mut colophon_twin = format!(
        "{}\n- Repository: [escapewheel.org on WeForge]({repo})\n- The Wheel: [site/wheel/ in the repository]({repo}/tree/site/wheel)\n- Drawn by: wff_web at {renderer}\n- {}: [The public library, and what each face reads]({}index.md)\n- {}: [{APPROACHES_LEADS}]({}index.md)\n- {}: [{PHILOSOPHY_LEADS}]({}index.md)\n",
        twin::page("Colophon", &colophon_twin_copy),
        INSTALL.1,
        INSTALL.0,
        APPROACHES.1,
        APPROACHES.0,
        PHILOSOPHY.1,
        PHILOSOPHY.0,
        repo = settings.repository,
    );
    if let Some(offer) = first_turn {
        let _ = writeln!(
            colophon_twin,
            "- {}: [{}]({FIRST_TURN}index.md)",
            offer.title, offer.description
        );
    }
    emit(
        &Page {
            path: "/colophon/",
            title: "Colophon · escapewheel.org",
            description: "How each face is kept as Watch Face Format code, and drawn live from it.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &colophon,
        Some(&colophon_twin),
    )?;
    let colophon_use = Use {
        path: "/colophon/".to_owned(),
        name: "Colophon".to_owned(),
        terms: links.taken(),
    };

    let install_copy = read(root, "site/copy/install.md").map_err(one)?;
    let install = install_page(
        &markdown::render_linked(&install_copy, &links).map_err(one)?,
        (parts, entries),
    );
    emit(
        &Page {
            path: INSTALL.0,
            title: "Installation · escapewheel.org",
            description: "How a face of the Wheel reaches a watch: Pujie's public library, what every face's package declares, and what each face's code reads.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &install,
        Some(&twin::install(&install_copy, (parts, entries))),
    )?;
    let install_use = Use {
        path: INSTALL.0.to_owned(),
        name: INSTALL.1.to_owned(),
        terms: links.taken(),
    };

    let approaches_copy = read(root, "site/copy/approaches.md").map_err(one)?;
    let approaches = approaches_page(
        &markdown::render_linked(&approaches_copy, &links).map_err(one)?,
        parts,
        entries,
    );
    emit(
        &Page {
            path: APPROACHES.0,
            title: "Approaches · escapewheel.org",
            description: "The ways to have a face of the Wheel: on any screen, as a prayer wheel, and on a watch.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &approaches,
        Some(&twin::approaches(&approaches_copy, parts, entries)),
    )?;
    let approaches_use = Use {
        path: APPROACHES.0.to_owned(),
        name: APPROACHES.1.to_owned(),
        terms: links.taken(),
    };

    let first_turn_use = match first_turn {
        Some(offer) => {
            let (html, twin) = first_turn_page(offer, &links).map_err(one)?;
            emit(
                &Page {
                    path: FIRST_TURN,
                    title: &format!("{} · escapewheel.org", offer.title),
                    description: &offer.description,
                    card: home_card,
                    twin: true,
                    ..Page::default()
                },
                &html,
                Some(&twin),
            )?;
            Some(Use {
                path: FIRST_TURN.to_owned(),
                name: offer.title.clone(),
                terms: links.taken(),
            })
        }
        None => None,
    };

    let names = wheel_names(parts, entries);
    // The path runs through the stationed faces alone; a face with none has
    // no neighbor on it.
    let walk = walked(entries);
    for (entry, face) in entries {
        let walk: Vec<_> = walk
            .iter()
            .copied()
            .filter(|(candidate, _)| {
                !active || in_first_sequence(candidate) == in_first_sequence(entry)
            })
            .collect();
        // Where the face that pictures it stands on the path.
        let at = walk
            .iter()
            .position(|(e, _)| e.pictured() == entry.pictured());
        let (before, after) = match at.filter(|_| entry.face().is_some()) {
            Some(i) => (
                i.checked_sub(1).map(|j| &walk[j].0),
                walk.get(i + 1).map(|(e, _)| e),
            ),
            None => (None, None),
        };
        // The next song is the next face's that has one: a face with no
        // station has none, as it has no neighbor. A working that answers
        // gives the one its face's place gives.
        let next_song = at.and_then(|i| {
            walk[i + 1..]
                .iter()
                .find_map(|(e, _)| Some((e, e.facts.song.as_ref()?)))
        });
        let face = face.as_ref();
        let entry_links = section_links(&links, &names, parts, entry);
        let chord: Vec<&Kept> = entry
            .face()
            .and_then(|face| place(parts, face))
            .map(|p| {
                entries_of(p.station, entries)
                    .into_iter()
                    .filter(|(e, _)| !active || in_first_sequence(e) == in_first_sequence(entry))
                    .collect()
            })
            .unwrap_or_default();
        let content = entry_page(
            entry,
            face,
            settings,
            (
                parts,
                &chord,
                checked.apart.as_ref(),
                active && in_first_sequence(entry),
            ),
            (before, after, next_song),
            &entry_links,
            words,
        )
        .map_err(one)?;
        let path = entry_path(entry);
        let card = entry_cards
            .get(entry.slug.as_str())
            .copied()
            .unwrap_or(home_card);
        let place = place(parts, entry.pictured());
        let title = format!("{} · escapewheel.org", named(entry, parts).1);
        let description = introduce(entry, parts, settings);
        let shared = share_title(entry, words);
        let alt = face_alt(entry);
        let part = place.as_ref().map(|p| part_path(p.part));
        let published = day(&entry.facts.published);
        let kept_face = face.map(face_path);
        let former = redirects.entry(&entry.slug).map(MovedEntry::path);
        emit(
            &Page {
                path: &path,
                title: &title,
                description: &description,
                card,
                shared: Some(&shared),
                // An entry whose face is not kept has the home card.
                card_alt: entry.dial(face).is_some().then_some(alt.as_str()),
                twin: true,
                part: part.as_deref(),
                published: Some(&published),
                face_path: kept_face.as_deref(),
                former: former.as_deref(),
                ..Page::default()
            },
            &content,
            Some(&twin::entry(
                entry,
                face,
                settings,
                (parts, &chord, checked.apart.as_ref()),
                (before, after, next_song),
                words,
                active && in_first_sequence(entry),
            )),
        )?;
        // A face kept has a page of its own, beside its tree: the face alone,
        // which names its entry and its card. It is no entry's text, so it is
        // in no index and has no twin.
        if let Some(face) = face {
            let page = alone_page(
                &face_template,
                entry,
                face,
                parts,
                settings,
                (card, &shared),
            )
            .map_err(one)?;
            write(
                out,
                &format!("faces/{}/index.html", face.name),
                page.as_bytes(),
            )
            .map_err(one)?;
        }
        uses.push(Use {
            path,
            name: entry.facts.name.clone(),
            terms: entry_links.taken(),
        });
    }
    uses.push(colophon_use);
    uses.push(install_use);
    uses.push(approaches_use);
    uses.extend(first_turn_use);

    // A page for each facet in use and each of its tags, and their index;
    // with no tag, none of them.
    let tagged = tags(entries);
    for (facet, values) in &tagged {
        let path = facet_path(facet);
        let title = format!("{} · Tags · escapewheel.org", facet.heading);
        emit(
            &Page {
                path: &path,
                title: &title,
                description: facet.note,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &facet_page(facet, values, words),
            Some(&twin::facet(facet, values, words)),
        )?;
        for (value, of) in values {
            let path = tag_path(facet, value);
            let shown = words.shown(value);
            let title = format!("{shown} · {} · escapewheel.org", facet.label);
            let description = format!("The Wheel's entries tagged {}: {shown}.", facet.key);
            emit(
                &Page {
                    path: &path,
                    title: &title,
                    description: &description,
                    card: home_card,
                    twin: true,
                    ..Page::default()
                },
                &tag_page(facet, value, of, parts, words),
                Some(&twin::tag(facet, value, of, parts, words)),
            )?;
        }
    }
    if !tagged.is_empty() {
        emit(
            &Page {
                path: TAGS,
                title: "Tags · escapewheel.org",
                description: "The tags of the Wheel's entries, by facet.",
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &tags_page(&tagged, words),
            Some(&twin::tags(&tagged, words)),
        )?;
    }
    if !library.copy.is_empty() {
        emit(
            &Page {
                path: LIBRARY.0,
                title: "Library · escapewheel.org",
                description: LIBRARY_DESCRIPTION,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &format!(
                "<article class=\"method library\">\n<h1>{}</h1>\n{}</article>\n",
                LIBRARY.1,
                library_bookmarks(library, &checked.redirects),
            ),
            Some(&twin::library(library, &checked.redirects)),
        )?;
    }
    for (i, text) in library.texts.iter().enumerate() {
        let path = text.path();
        for (file, bytes) in &text.figures {
            write(out, &format!("assets{path}{file}"), bytes).map_err(one)?;
        }
        let title = &text.record.title;
        let before = i.checked_sub(1).and_then(|i| library.texts.get(i));
        let after = library.texts.get(i + 1);
        let step = |text: &library::Text| Step {
            href: text.path(),
            name: escape(&text.record.title),
        };
        let up = Step {
            href: escape(&text.shelf.path()),
            name: escape(&text.shelf.name),
        };
        let [over, under] = text.notes();
        let link = |text: &library::Text| format!("[{}]({})", text.record.title, text.path());
        let copy = format!(
            "{over}\n\n---\n\n{}\n\n---\n\n{under}{}",
            text.words.trim_end(),
            twin::path_line(
                before.map(link),
                Some(format!("[{}]({})", text.shelf.name, text.shelf.path())),
                after.map(link),
            )
        );
        emit(
            &Page {
                path: &path,
                title: &format!("{title} · escapewheel.org"),
                description: &format!("{title}, {}", text.record.edition),
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &format!(
                "<article class=\"method library\">\n<h1>{}</h1>\n{}<div class=\"reading\">\n{}</div>\n{}</article>\n{}",
                escape(title),
                markdown::render(&over).map_err(one)?,
                text.html,
                markdown::render(&under).map_err(one)?,
                path_nav(before.map(step), Some(up), after.map(step))
            ),
            Some(&twin::page(title, &copy)),
        )?;
    }
    if !studies.is_empty() {
        let (path, name) = study::LIST;
        let (html, md) = study_list(studies);
        emit(
            &Page {
                path,
                title: &format!("{name} · escapewheel.org"),
                description: study::DESCRIPTION,
                research_feed: true,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &html,
            Some(&md),
        )?;
    }
    for (i, study) in studies.iter().enumerate() {
        let before = i.checked_sub(1).map(|i| &studies[i]);
        let (html, md) = study_page(study, (before, studies.get(i + 1)));
        emit(
            &Page {
                path: &study.path(),
                title: &format!("{} · escapewheel.org", study.record.title),
                description: &study.opening,
                research_feed: true,
                card: home_card,
                twin: true,
                ..Page::default()
            },
            &html,
            Some(&md),
        )?;
    }
    // The glossary comes last, once every page has said which terms it uses.
    let mut terms: Vec<&Term> = checked.terms.iter().collect();
    terms.sort_by_key(|t| (alphabetical(&t.name), t.name.clone()));
    let mut glossary = String::from(
        "<article class=\"glossary\">\n<h1>Glossary</h1>\n<nav class=\"letters\" aria-label=\"Letters\">",
    );
    // The search index holds each term under its own anchor, in place of
    // the glossary's page as a whole.
    let mut defined: Vec<Record> = Vec::new();
    let mut letter = None;
    for term in &terms {
        let initial = alphabetical(&term.name).chars().next();
        if initial != letter {
            letter = initial;
            let _ = write!(
                glossary,
                "<a href=\"#{}\">{}</a>",
                term.anchor(),
                initial
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_default()
            );
        }
    }
    glossary.push_str("</nav>\n<dl class=\"terms\">\n");
    for term in &terms {
        let anchor = term.anchor();
        let used: Vec<String> = uses
            .iter()
            .filter(|u| u.terms.contains(&anchor))
            .map(|u| format!("<a href=\"{}\">{}</a>", u.path, escape(&u.name)))
            .collect();
        let used = if used.is_empty() {
            String::new()
        } else {
            format!("<p class=\"locators\">{}</p>", used.join(", "))
        };
        let definition =
            markdown::render_linked(&term.definition, &links.except(&anchor)).map_err(one)?;
        let held = markdown::render(&library::holds(library, term)).map_err(one)?;
        let _ = writeln!(
            glossary,
            "<dt id=\"{anchor}\"><a href=\"#{anchor}\">{}</a></dt><dd>{definition}{used}{held}</dd>",
            escape(&term.name),
        );
        defined.push(Record {
            path: format!("/glossary/#{anchor}"),
            title: term.name.clone(),
            text: text_of(&definition, &[]),
            tags: Vec::new(),
        });
    }
    glossary.push_str("</dl>\n</article>\n");
    emit(
        &Page {
            path: "/glossary/",
            title: "Glossary · escapewheel.org",
            description: "The Wheel's technical vocabulary, with its sources in the traditions.",
            card: home_card,
            twin: true,
            ..Page::default()
        },
        &glossary,
        Some(&twin::glossary(&terms, &uses, library)),
    )?;
    if mode.preview {
        let specimen = read(root, "design/specimen/specimen.html").map_err(one)?;
        emit(
            &Page {
                path: "/design/",
                title: "Specimen · escapewheel.org",
                description: "The design system's specimen, for review.",
                card: home_card,
                uncounted: true,
                ..Page::default()
            },
            &specimen,
            None,
        )?;
        for line in read(root, "design/specimen/faces.txt")
            .map_err(one)?
            .lines()
        {
            let name = line.trim();
            if !name.is_empty() && !out.join("faces").join(name).exists() {
                copy_face(root, name, out).map_err(one)?;
            }
        }
    }
    let search_meta = Page {
        path: SEARCH,
        title: "Search · escapewheel.org",
        description: "Search the grimoire.",
        card: home_card,
        hidden: true,
        ..Page::default()
    };
    let statistics_title = format!("{} · escapewheel.org", STATISTICS_WORDS.title);
    let statistics_meta = Page {
        path: STATISTICS,
        title: &statistics_title,
        description: STATISTICS_WORDS.description,
        card: home_card,
        twin: true,
        ..Page::default()
    };
    let mut statistics_rows = statistics_rows.into_inner();
    statistics_rows.push(StatisticsRow::from(&statistics_meta));
    statistics_rows.push(StatisticsRow::from(&search_meta));
    let mut sitemap_pages = sitemap_pages(parts, entries, essays, &stations, active);
    if first_turn.is_some() {
        sitemap_pages.push((FIRST_TURN.to_owned(), None));
    }
    if !library.copy.is_empty() {
        sitemap_pages.push((LIBRARY.0.to_owned(), None));
    }
    sitemap_pages.extend(library.texts.iter().map(|text| (text.path(), None)));
    if !studies.is_empty() {
        sitemap_pages.push((study::LIST.0.to_owned(), None));
    }
    sitemap_pages.extend(studies.iter().map(|study| {
        let changed = day(study.record.last_change());
        (study.path(), Some(changed))
    }));
    let sitemap_order: BTreeMap<_, _> = sitemap_pages
        .iter()
        .enumerate()
        .map(|(i, (path, _))| (path.as_str(), i))
        .collect();
    statistics_rows.sort_by_key(|row| {
        sitemap_order
            .get(row.path.as_str())
            .copied()
            .unwrap_or(usize::MAX)
    });

    let copy = read(root, "site/copy/statistics.md").map_err(one)?;
    let copy_html = markdown::render(&copy).map_err(one)?;
    let statistics = statistics_page(&copy_html, settings, &statistics_rows).map_err(one)?;
    write_page_and_twin(
        out,
        &frame,
        &statistics_meta,
        &statistics,
        Some(&twin::statistics(&copy, settings)),
    )
    .map_err(one)?;

    let mut records = records.into_inner();
    records.retain(|r| r.path != "/glossary/");
    records.append(&mut defined);
    records.push(Record {
        path: STATISTICS.to_owned(),
        title: STATISTICS_WORDS.title.to_owned(),
        text: text_of(&copy_html, &[]),
        tags: Vec::new(),
    });
    write(out, "assets/search.json", search_index(&records).as_bytes()).map_err(one)?;
    let search = page(
        &frame,
        &search_meta,
        &search_page(!tagged.is_empty(), !studies.is_empty()),
    )
    .map_err(one)?;
    write(out, "search/index.html", search.as_bytes()).map_err(one)?;

    // A missing page leads back to the directory of the Wheel's zones.
    let missing = format!(
        "<article class=\"colophon\">\n<h1>Not here</h1>\n<p>Nothing is kept at this address.</p>\n</article>\n<h2 class=\"label\">The Wheel</h2>\n{}",
        zones(parts, &current, entries)
    );
    let missing = page(
        &frame,
        &Page {
            path: "/404.html",
            title: "Not here · escapewheel.org",
            description: "Nothing is kept at this address.",
            card: home_card,
            hidden: true,
            uncounted: true,
            ..Page::default()
        },
        &missing,
    )
    .map_err(one)?;
    write(out, "404.html", missing.as_bytes()).map_err(one)?;
    write(
        out,
        "sitemap.xml",
        sitemap(settings, &sitemap_pages).as_bytes(),
    )
    .map_err(one)?;
    write(out, "robots.txt", robots(settings).as_bytes()).map_err(one)?;
    if let Some(security) = &settings.security {
        write(
            out,
            ".well-known/security.txt",
            security_txt(settings, security).as_bytes(),
        )
        .map_err(one)?;
    }
    // The feed comes after the glossary, whose locators are the pages' own:
    // the terms the feed links are not counted again.
    write(
        out,
        "feed.xml",
        feed(settings, redirects, parts, entries, &links, words, active)
            .map_err(one)?
            .as_bytes(),
    )
    .map_err(one)?;
    if !studies.is_empty() {
        write(
            out,
            "research/feed.xml",
            research_feed(settings, studies).as_bytes(),
        )
        .map_err(one)?;
    }
    write(
        out,
        "llms.txt",
        twin::llms(
            settings,
            parts,
            entries,
            essays,
            destinations,
            (first_turn, first_sequence_description.as_deref()),
            (library, studies),
        )
        .as_bytes(),
    )
    .map_err(one)?;

    // The host serves the audio; the render writes nothing under its path.
    if out.join(settings.audio.trim_start_matches('/')).exists() {
        return Err(vec![format!(
            "{}: the render writes nothing under the audio path, which the host serves",
            settings.audio
        )]);
    }
    // The host serves the counts, so the render leaves its path empty.
    if out.join(settings.counts.trim_start_matches('/')).exists() {
        return Err(vec![format!(
            "{}: the render writes nothing under the counts path, which the host serves",
            settings.counts
        )]);
    }
    crate::assets::version(out).map_err(one)?;
    crate::assets::check(out)?;
    output::check_with_checkout(
        out,
        &settings.origin,
        !mode.preview,
        &[&settings.audio, &settings.counts],
        first_turn.and_then(|offer| offer.checkout.as_ref()),
    )?;
    if !mode.preview {
        weigh(out, CEILING).map_err(one)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    #[test]
    fn search_omits_note_marks_without_losing_punctuation_or_superscripts() {
        let html = "<p>Word<sup class=\"footnote-reference\"><a href=\"#n\">1</a></sup>, H<sup>2</sup>O.</p><div class=\"footnote-definition\" id=\"n\"><sup class=\"footnote-definition-label\">1</sup><p>Note words.</p></div>";
        assert_eq!(super::text_of(html, &[]), "Word, H2O. Note words.");
    }

    use super::*;
    use face_unpack::facts::Facts as PackageFacts;

    #[test]
    fn home_cards_fold_canonical_names_only_for_comparison() {
        assert_eq!(folded_name("Samāna"), folded_name("SAMANA"));
        assert_eq!(folded_name("Sama\u{304}na"), folded_name("SAMANA"));
        assert_eq!(folded_name("Straße"), folded_name("STRASSE"));
    }

    #[test]
    fn a_card_says_a_name_as_its_whole_words() {
        assert!(says("Chora, Zoe, and the Braid", "Zōē"));
        assert!(says("Wu Wei", "Wu wei"));
        assert!(!says("Samāna", "Samāna Vāyu"));
        assert!(!says("Separation", "Separatio"));
    }

    #[test]
    fn home_cards_name_zero_and_singular_counts() {
        assert_eq!(home_count(0, "station"), "0 stations");
        assert_eq!(home_count(1, "station"), "1 station");
        assert_eq!(home_count(0, "published face"), "0 published faces");
        assert_eq!(home_count(1, "published face"), "1 published face");
    }

    #[test]
    fn two_pages_with_one_row_id_are_refused() {
        let pages = ["/one/two/", "/one-two/"].map(|path| {
            StatisticsRow::from(&Page {
                path,
                title: "Test page",
                ..Page::default()
            })
        });
        let error = statistics_rows(&mut String::new(), &pages).unwrap_err();
        assert_eq!(
            error,
            "Statistics: /one/two/ and /one-two/ have the same row id page-one-two"
        );
    }

    #[test]
    fn footer_maps_every_standalone_page_in_groups_by_what_a_reader_is_after() {
        let frame = Frame {
            template: "{{title}}{{shared}}{{description}}{{card_alt}}{{canonical}}{{card}}{{twin}}{{og}}{{research_feed}}{{mark}}{{nav}}{{content}}{{foot}}".to_owned(),
            settings: settings(),
            mark: String::new(),
            card_alt: String::new(),
            parts: Vec::new(),
            twins: [TAGS.to_owned()].into_iter().collect(),
            first_turn: None,
        };
        let html = page(
            &frame,
            &Page {
                path: PHILOSOPHY.0,
                title: "Philosophy",
                ..Page::default()
            },
            "",
        )
        .unwrap();
        let nav = html
            .split_once("<nav class=\"foot-path\"")
            .unwrap()
            .1
            .split_once("</nav>")
            .unwrap()
            .0;
        for (href, _) in NAV {
            assert!(
                nav.contains(&format!("href=\"{href}\"")),
                "footer misses {href}: {nav}"
            );
        }
        for href in [METHOD.0, PHILOSOPHY.0, INSTALL.0, APPROACHES.0, TAGS] {
            assert!(
                nav.contains(&format!("href=\"{href}\"")),
                "footer misses {href}: {nav}"
            );
        }
        assert!(nav.contains("href=\"/philosophy/\" aria-current=\"page\""));
        let groups = nav.split("<section ").skip(1).collect::<Vec<_>>();
        // The groups follow what a reader is after: the Wheel, the reading
        // that explains it, having a face, the instruments for finding a
        // page, and the site's own record.
        let ids = groups
            .iter()
            .map(|group| {
                group
                    .trim_start_matches("aria-labelledby=\"")
                    .split_once('"')
                    .unwrap()
                    .0
            })
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            [
                "foot-wheel",
                "foot-learn",
                "foot-use",
                "foot-explore",
                "foot-site"
            ],
            "footer groups: {nav}"
        );
        let links = |id: &str| {
            let group = groups
                .iter()
                .find(|group| group.starts_with(&format!("aria-labelledby=\"{id}\"")))
                .unwrap();
            group
                .split("<li><a href=\"")
                .skip(1)
                .map(|item| item.split_once('"').unwrap().0)
                .collect::<Vec<_>>()
        };
        assert_eq!(links("foot-learn"), [PHILOSOPHY.0, METHOD.0, "/glossary/"]);
        assert_eq!(links("foot-use"), [APPROACHES.0, INSTALL.0]);
        assert_eq!(links("foot-explore"), [SEARCH, TAGS]);
        // The Site group holds how the site is made and read, and ends with
        // its source, the repository the settings name.
        assert_eq!(
            links("foot-site"),
            ["/colophon/", STATISTICS, "https://example.org/repo"]
        );
        for (id, name) in [
            ("foot-wheel", "Wheel"),
            ("foot-learn", "Learn"),
            ("foot-use", "Use"),
            ("foot-explore", "Explore"),
            ("foot-site", "Site"),
        ] {
            assert!(
                nav.contains(&format!("<h2 id=\"{id}\">{name}</h2>")),
                "{id}: {nav}"
            );
        }
        for group in groups {
            let heading = group.find("<h2 ").unwrap();
            let list = group.find("<ul>").unwrap();
            assert!(
                heading < list,
                "group heading must precede its list: {group}"
            );
            assert!(
                group.contains("<li><a href="),
                "group links must be listed: {group}"
            );
            assert_eq!(
                group.matches("<li><a href=").count(),
                group.matches("<a href=").count(),
                "every group link must be in a list: {group}"
            );
        }
        assert_eq!(
            nav.matches("<a href=").count(),
            nav.matches("<li><a href=").count(),
            "every footer link must belong to a headed group: {nav}"
        );
    }

    fn settings() -> Settings {
        toml::from_str(
            "origin = \"https://example.org\"\nrepository = \"https://example.org/repo\"\ndescription = \"D\"\nsummary = \"S\"\nfounded = 2026-11-25\naudio = \"/audio\"\ncounts = \"/counts\"\n",
        )
        .unwrap()
    }

    fn kept(n: u32, face: &str, min_sdk: u32, format: &str) -> (Entry, Option<Face>) {
        (
            Entry {
                slug: face.to_owned(),
                facts: toml::from_str(&format!(
                    "thread = {n}\nname = \"{face}\"\nface = \"{face}\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n"
                ))
                .unwrap(),
                sections: Vec::new(),
                lyrics: None,
                apart: None,
                answered: None,
            },
            Some(Face {
                name: face.to_owned(),
                watchface: "watchface.xml".to_owned(),
                size: (450, 450),
                sample: "{}".to_owned(),
                hash: String::new(),
                xml: Vec::new(),
                package: PackageFacts {
                    min_sdk,
                    format: format.to_owned(),
                    signer: package::SIGNER.to_owned(),
                },
                reads: Vec::new(),
            }),
        )
    }

    #[test]
    fn current_selection_excludes_the_first_sequence() {
        let entries = [kept(1, "old", 36, "4"), kept(3, "new", 36, "4")];
        let current = current_entries(&entries, Some(2));
        assert_eq!(
            current
                .iter()
                .map(|(entry, _)| entry.slug.as_str())
                .collect::<Vec<_>>(),
            vec!["new"]
        );
        assert_eq!(current_entries(&entries, None).len(), 2);
    }

    #[test]
    fn current_selection_keeps_only_answers_to_current_faces() {
        let old = kept(1, "old", 36, "4");
        let new = kept(3, "new", 36, "4");
        let answer = |number, name: &str, face: &str| {
            let mut item = kept(number, name, 36, "4");
            item.0.facts = toml::from_str(&format!(
                "thread = {number}\nname = \"{name}\"\nanswers = \"{face}\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n"
            )).unwrap();
            item.1 = None;
            item
        };
        let entries = [
            old,
            answer(5, "old-answer", "old"),
            new,
            answer(4, "new-answer", "new"),
        ];
        let current = current_entries(&entries, Some(2));
        assert_eq!(
            current
                .iter()
                .map(|(e, _)| e.slug.as_str())
                .collect::<Vec<_>>(),
            ["new", "new-answer"]
        );
        assert_eq!(latest(stationed(&current)).unwrap().slug, "new-answer");
    }

    #[test]
    fn current_ticks_follow_map_order_and_start_with_an_empty_station() {
        let part = Part {
            stem: "0-hub".into(),
            number: 0,
            slug: "hub".into(),
            telling: String::new(),
            facts: toml::from_str(include_str!("../../test/chord/0-hub.toml")).unwrap(),
        };
        let entries = [
            kept(1, "salt-and-void", 36, "4"),
            kept(3, "datum-zero", 36, "4"),
            kept(4, "panthera", 36, "4"),
        ];
        let selected = current_entries(&entries, Some(2));
        assert_eq!(
            made(&part, &selected)[0],
            [dial::Tick::Made, dial::Tick::Made]
        );
        assert_eq!(
            entries_of(&part.facts.passes[0].stations[0], &selected)[0]
                .0
                .slug,
            "panthera"
        );
        let old_only = current_entries(&entries, Some(4));
        assert_eq!(
            made(&part, &old_only)[0],
            [dial::Tick::Coming, dial::Tick::Coming]
        );
        assert!(stands(&[part], &old_only).is_none());
    }

    #[test]
    fn current_dial_waits_for_a_station_and_does_not_restore_an_old_answer() {
        let part = Part {
            stem: "0-hub".into(),
            number: 0,
            slug: "hub".into(),
            telling: String::new(),
            facts: toml::from_str(include_str!("../../test/chord/0-hub.toml")).unwrap(),
        };
        let parts = [part];
        let apart: Apart = toml::from_str(include_str!("../../test/chord/apart.toml")).unwrap();
        let old = kept(1, "salt-and-void", 36, "4");
        let mut unstationed = kept(3, "athanor", 36, "4");
        unstationed.0.apart = Some(apart.faces[0].clone());
        let before = [old.clone(), unstationed.clone()];
        let current = current_entries(&before, Some(2));
        assert!(!figure(&parts, &current, &before, Some(&apart), true).contains("Latest working:"));
        assert!(!zones(&parts, &current, &before).contains("class=\"standing\""));
        let empty_twin = twin::wheel_page(
            &parts,
            &before,
            Some(&apart),
            false,
            &crate::insight_page::Section::default(),
            &current,
            true,
        );
        assert!(!empty_twin.contains("Latest working:"), "{empty_twin}");
        let new = kept(4, "panthera", 36, "4");
        let mut answer = kept(5, "old-answer", 36, "4");
        answer.0.facts = toml::from_str("thread = 5\nname = \"Old answer\"\nanswers = \"salt-and-void\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n").unwrap();
        answer.1 = None;
        let all = [old, answer, new, unstationed];
        let current = current_entries(&all, Some(2));
        let dial = figure(&parts, &current, &all, Some(&apart), true);
        assert!(dial.contains("#5 Old answer</a></span>"), "{dial}");
        assert!(!dial.contains("#5 Old answer</a>, at"), "{dial}");
        let twin = twin::wheel_page(
            &parts,
            &all,
            Some(&apart),
            false,
            &crate::insight_page::Section::default(),
            &current,
            true,
        );
        let line = twin
            .lines()
            .find(|line| line.starts_with("Latest working:"))
            .unwrap();
        assert!(line.contains("#5 Old answer"), "{line}");
        assert!(!line.contains(", at") && !line.contains(" ("), "{line}");
        assert!(zones(&parts, &current, &all).contains("Latest working at a station"));
    }

    #[test]
    fn ordinary_wheel_uses_renamed_apart_heading() {
        let parts = [Part {
            stem: "0-hub".into(),
            number: 0,
            slug: "hub".into(),
            telling: String::new(),
            facts: toml::from_str(include_str!("../../test/chord/0-hub.toml")).unwrap(),
        }];
        let mut apart: Apart = toml::from_str(include_str!("../../test/chord/apart.toml")).unwrap();
        apart.heading = Some("Everyday carry".into());
        let mut unstationed = kept(4, "athanor", 36, "4");
        unstationed.0.apart = Some(apart.faces[0].clone());
        let all = [kept(3, "panthera", 36, "4"), unstationed];
        let html = figure(&parts, &all, &all, Some(&apart), false);
        assert!(html.contains("(Everyday carry)"), "{html}");
        let twin = twin::wheel_page(
            &parts,
            &all,
            Some(&apart),
            false,
            &crate::insight_page::Section::default(),
            &all,
            false,
        );
        assert!(twin.contains("(Everyday carry)"), "{twin}");
    }

    #[test]
    fn current_latest_apart_heading_is_escaped_and_matches_the_twin() {
        let parts = [Part {
            stem: "0-hub".into(),
            number: 0,
            slug: "hub".into(),
            telling: String::new(),
            facts: toml::from_str(include_str!("../../test/chord/0-hub.toml")).unwrap(),
        }];
        let mut apart: Apart = toml::from_str(include_str!("../../test/chord/apart.toml")).unwrap();
        apart.heading = Some("Apart & unknown".into());
        let mut unstationed = kept(4, "athanor", 36, "4");
        unstationed.0.apart = Some(apart.faces[0].clone());
        let all = [kept(3, "panthera", 36, "4"), unstationed];
        let current = current_entries(&all, Some(2));
        let html = figure(&parts, &current, &all, Some(&apart), true);
        assert!(html.contains("(Apart &amp; unknown)"), "{html}");
        let twin = twin::wheel_page(
            &parts,
            &all,
            Some(&apart),
            false,
            &crate::insight_page::Section::default(),
            &current,
            true,
        );
        assert!(twin.contains("(Apart & unknown)"), "{twin}");
    }

    /// What every package shares stands once; what two packages declare
    /// differently stands with each face, so the page stays true of both.
    #[test]
    fn a_line_two_packages_differ_in_stands_with_each_face() {
        let entries = [kept(1, "one", 36, "4"), kept(2, "two", 37, "4")];
        let page = install_page("", (&[], &entries));
        assert!(
            page.contains("<dl class=\"data\">\n<dt>Format</dt><dd>Watch Face Format, version 4</dd>\n<dt>Code</dt>"),
            "{page}"
        );
        assert!(
            page.contains("<dt>Reads</dt><dd>The clock</dd>\n<dt>Requires</dt><dd>Wear OS 6 or later (API level 36)</dd>\n</dl>")
                && page.contains("<dt>Reads</dt><dd>The clock</dd>\n<dt>Requires</dt><dd>API level 37 or later</dd>\n</dl>"),
            "{page}"
        );
        let twin = twin::install("Copy.\n", (&[], &entries));
        assert!(
            twin.contains(
                "## Every package\n\n- Format: Watch Face Format, version 4\n- Code: None\n"
            ) && twin.contains("- Reads: The clock\n- Requires: API level 37 or later\n"),
            "{twin}"
        );

        let entries = [kept(1, "one", 36, "4"), kept(2, "two", 36, "5")];
        let page = install_page("", (&[], &entries));
        assert!(
            page.contains("<dl class=\"data\">\n<dt>Requires</dt><dd>Wear OS 6 or later (API level 36)</dd>\n<dt>Code</dt>")
                && page.contains("<dt>Format</dt><dd>Watch Face Format, version 5</dd>\n</dl>"),
            "{page}"
        );
    }
}
