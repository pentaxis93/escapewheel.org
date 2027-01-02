//! The Wheel's library of source texts (ADR 0044): its page's copy, whose
//! headings are its shelves, and each text that a shelf links.

use std::collections::BTreeSet;
use std::io::Cursor;

use pulldown_cmark::{Event, Tag, TagEnd};
use serde::Deserialize;
use toml::value::Datetime;

use crate::copy;
use crate::glossary::Term;
use crate::markdown;
use crate::text::{anchor, https, is_slug};
use crate::tree::Tree;

#[derive(Debug, Default)]
pub struct Library {
    pub copy: String,
    pub html: String,
    pub shelves: Vec<Shelf>,
    pub texts: Vec<Text>,
}

/// The texts of a pass, or of the Apex, under its name.
#[derive(Debug, Clone, Default)]
pub struct Shelf {
    pub id: String,
    pub name: String,
}

/// A text, `library/texts/<name>/`: its record `text.toml`, its words
/// `text.md`, and the figures they place.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    #[serde(skip)]
    pub name: String,
    /// The first shelf that links it.
    #[serde(skip)]
    pub shelf: Shelf,
    pub title: String,
    author: String,
    translator: Option<String>,
    pub edition: String,
    source: String,
    /// What of the edition is held, and what it was read against.
    held: String,
    license: License,
    credit: Option<String>,
    /// The facts that the finding of its license rests on, and its day.
    basis: String,
    checked: Datetime,
    /// The addresses at which the glossary cites this edition.
    #[serde(default)]
    cited_as: Vec<String>,
    #[serde(skip)]
    pub words: String,
    #[serde(skip)]
    pub html: String,
    #[serde(skip)]
    pub figures: Vec<(String, Vec<u8>)>,
}

/// The licenses that open the library to a text's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum License {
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
            Self::PublicDomain => "Public domain",
            Self::Cc0 => "[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)",
            Self::CcBy => "[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)",
            Self::CcBySa => "[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)",
        }
    }
}

impl Shelf {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/library/#{}", self.id)
    }
}

impl Library {
    /// The shelf of the pass or the Apex headed `group`.
    #[must_use]
    pub fn shelf(&self, group: &str) -> Option<&Shelf> {
        let id = anchor(group);
        self.shelves.iter().find(|shelf| shelf.id == id)
    }

    /// Links to the texts that `term`'s sources are, in Markdown.
    #[must_use]
    pub fn holding(&self, term: &Term) -> String {
        let cited = |text: &&Text| {
            term.sources
                .iter()
                .any(|source| text.cited_as.contains(&source.url))
        };
        let links = self.texts.iter().filter(cited);
        let links: Vec<String> = links
            .map(|text| format!("[{}]({})", text.title, text.path()))
            .collect();
        match links.is_empty() {
            true => String::new(),
            false => format!("In the library: {}\n", links.join(", ")),
        }
    }
}

impl Text {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/library/{}/", self.name)
    }

    /// Where its figures are served.
    #[must_use]
    pub fn assets(&self) -> String {
        format!("/assets/library/{}/", self.name)
    }

    /// What stands over its words, the edition, and under them, the finding of
    /// its license.
    #[must_use]
    pub fn notes(&self) -> [String; 2] {
        let Self {
            author,
            edition,
            held,
            source,
            checked,
            basis,
            ..
        } = self;
        let translator = self
            .translator
            .iter()
            .map(|name| format!(", translated by {name}"));
        let credit = self.credit.iter().map(|credit| format!(" {credit}"));
        let (translator, credit) = (translator.collect::<String>(), credit.collect::<String>());
        let license = self.license.named();
        [
            format!(
                "{author}{translator}. {edition}\n\n{license}.{credit} {held} [The source](<{source}>)"
            ),
            format!("The license was checked on {checked}. {basis}\n"),
        ]
    }
}

/// The library. What is committed is public for good, so a file that no sound
/// record accounts for is refused, whatever it is.
pub fn load(tree: &mut Tree) -> Library {
    let at = copy::path("library");
    let copy = tree.text(&at).unwrap_or_default();
    let events = tree
        .take(&at, markdown::reading(&copy, false))
        .unwrap_or_default();
    tree.sourced(&at, &copy);
    let mut files = tree.files("library");
    let mut library = Library::default();
    let mut heading = false;
    let mut shelf: Option<Shelf> = None;
    for event in &events {
        match event {
            Event::Start(Tag::Heading { id, .. }) => {
                heading = true;
                library.shelves.extend(shelf.take());
                shelf = id.as_ref().map(|id| Shelf {
                    id: id.to_string(),
                    name: String::new(),
                });
            }
            Event::Text(words) | Event::Code(words) if heading => {
                if let Some(shelf) = &mut shelf {
                    shelf.name += words;
                }
            }
            Event::End(TagEnd::Heading(_)) => heading = false,
            Event::Start(Tag::Link { dest_url, .. }) if !heading => {
                let path = dest_url
                    .split('#')
                    .next()
                    .and_then(|path| path.strip_prefix("/library/"));
                let name = path.and_then(|path| path.strip_suffix('/'));
                if let (Some(name), Some(shelf)) = (name.filter(|name| is_slug(name)), &shelf)
                    && !library.texts.iter().any(|text| text.name == name)
                {
                    let text = text(tree, name, shelf, &mut files);
                    library
                        .texts
                        .extend(tree.take(format_args!("library/texts/{name}"), text));
                }
            }
            _ => {}
        }
    }
    library.shelves.extend(shelf);
    for file in files {
        let why = "the library holds a listed text's record, its words, and the PNG files they place, and nothing else";
        tree.refuse(file, why);
    }
    library.html = markdown::event_html(events);
    Library { copy, ..library }
}

fn text(
    tree: &Tree,
    name: &str,
    shelf: &Shelf,
    files: &mut BTreeSet<String>,
) -> Result<Text, String> {
    let dir = format!("library/texts/{name}");
    let mut take = |file: &str| {
        let bytes = tree.claim(files, &format!("{dir}/{file}"));
        bytes.map_err(|e| format!("{file}: {e}"))
    };
    let mut read = |file: &str| String::from_utf8(take(file)?).map_err(|e| format!("{file}: {e}"));
    let mut text: Text =
        toml::from_str(&read("text.toml")?).map_err(|e| format!("text.toml: {e}"))?;
    text.words = read("text.md")?;
    text.name = name.to_owned();
    text.shelf = shelf.clone();
    let fields = [
        &text.title,
        &text.author,
        &text.edition,
        &text.held,
        &text.basis,
    ];
    let fields = fields
        .into_iter()
        .chain(&text.translator)
        .chain(&text.credit);
    if fields.map(|field| field.trim()).any(str::is_empty) {
        return Err("text.toml: a field is blank".to_owned());
    }
    if text.credit.is_some() != matches!(text.license, License::CcBy | License::CcBySa) {
        return Err("text.toml: cc-by and cc-by-sa give a credit, and no other does".to_owned());
    }
    if text.checked.date.is_none() || text.checked.time.is_some() || !https(&text.source) {
        return Err("text.toml: checked is a date and source is an HTTPS address".to_owned());
    }
    let events = markdown::reading(&text.words, true).map_err(|e| format!("text.md: {e}"))?;
    let images = events.iter().filter_map(|event| match event {
        Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.as_ref()),
        _ => None,
    });
    for url in images.collect::<BTreeSet<&str>>() {
        let file = url.strip_prefix(&text.assets());
        let file = file.filter(|file| file.strip_suffix(".png").is_some_and(is_slug));
        let file = file.ok_or_else(|| format!("{url} is no file here"))?;
        let bytes = take(file)?;
        whole_png(&bytes).map_err(|e| format!("{file}: {e}"))?;
        text.figures.push((file.to_owned(), bytes));
    }
    text.html = markdown::event_html(events);
    Ok(text)
}

/// That `bytes` are one PNG with nothing after it, where a page cut down in
/// place can keep what was cut, and with nothing in it but the picture: a
/// scan's own notes can carry a name or a place.
///
/// # Errors
///
/// What else it holds, or why it cannot be read.
pub fn whole_png(bytes: &[u8]) -> Result<(), String> {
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
