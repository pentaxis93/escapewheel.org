//! The site's sources, read from the repository: its settings, the entries,
//! each entry's face, and the Escape Wheel's manifest.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::markdown;
use face_unpack::facts::{Facts as PackageFacts, SIGNER};

use crate::package;

/// The kinds of section an entry may hold, in their fixed order, each
/// with its file name and its label. The order is the page's, the twin's,
/// and the feed's, for the sections they show ([`Entry::shown`]).
pub const SECTIONS: [(&str, &str); 6] = [
    ("function.md", "Function and role"),
    ("synthesis.md", "Operational synthesis"),
    ("formulation.md", "Formulation"),
    ("crafting.md", "Morphology"),
    ("reflections.md", "Reflections"),
    ("field-notes.md", "Field notes"),
];

/// The section an entry keeps in its source and no surface shows: its
/// Morphology, the record of its making, which the craft reads from the
/// repository (the operator's decision of 2026-12-16).
pub const RECORD: &str = "Morphology";

/// The file beside an entry's `entry.toml` that holds its song's lyrics.
pub const LYRICS: &str = "song.md";

/// `site/site.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The canonical origin, as `https://escapewheel.org`.
    pub origin: String,
    /// The repository's page on WeForge's Explorer.
    pub repository: String,
    /// What the site is, in a line: the feed's subtitle and the line that
    /// opens `/llms.txt`.
    pub description: String,
    /// What is inside, for a stranger: the home page's description, for a
    /// search result or a shared link.
    pub summary: String,
    /// The feed's date while no entry is published.
    pub founded: toml::value::Datetime,
    /// The path under the origin at which a song's audio is served, as
    /// `/audio`; a song's address is this, its hash, and `.mp3`.
    pub audio: String,
    /// The path under the origin where the host serves the counts, as
    /// `/counts`.
    pub counts: String,
    /// The offer page at `/first-turn/`, once its copy is installed.
    pub first_turn: Option<FirstTurn>,
    /// The security contact, served at `/.well-known/security.txt`.
    pub security: Option<Security>,
}

/// The site's security contact, as RFC 9116 asks of a `security.txt`: where
/// a problem is reported, and the moment after which the file is stale.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Security {
    /// A `mailto:` or `https:` URI.
    pub contact: String,
    /// A date, a time, and an offset; RFC 9116 asks for less than a year
    /// ahead.
    pub expires: toml::value::Datetime,
}

/// How a destination stands to what a claim of it states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stance {
    /// It rests on what a tradition or a cited text says.
    Takes,
    /// The Wheel's own assertion, past what a tradition says.
    Extends,
    /// It refuses a term or a comparison, or sets itself apart from one.
    SetsAside,
    /// A concrete touchstone of it: a noun phrase, not a sentence.
    Figures,
}

impl Stance {
    /// The stance as a claim writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Takes => "takes",
            Self::Extends => "extends",
            Self::SetsAside => "sets-aside",
            Self::Figures => "figures",
        }
    }
}

/// One claim of a destination, `[[claim]]` (ADR 0033).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub stance: Stance,
    pub text: String,
    /// Canonical names of terms in `site/glossary.toml`.
    #[serde(default)]
    pub terms: Vec<String>,
    /// The `id`s of lenses in `site/lenses.toml`.
    #[serde(default)]
    pub lenses: Vec<String>,
    /// A citation the destination's own prose already makes.
    pub source: Option<ClaimSource>,
    /// `true` where it rests on the Wheel's own word; absent otherwise.
    pub own: Option<bool>,
    /// `true` where a working's code or recording bears it out; absent
    /// otherwise.
    pub form: Option<bool>,
}

/// A claim's own citation, `[claim.source]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimSource {
    pub cite: String,
    /// The place in it, as written: a literal coordinate, not Markdown.
    pub at: String,
    /// Left out for a work in print alone.
    pub url: Option<String>,
}

/// The offer page of The First Turn: what the site's lists say of it, and
/// where it is sold. The page's own words are `site/copy/first-turn.md`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirstTurn {
    /// Its heading, and its name in every list.
    pub title: String,
    /// Its description, for a search result, a shared link, and `/llms.txt`.
    pub description: String,
    /// The merchant's checkout; none while buying is paused.
    pub checkout: Option<String>,
}

/// What a working renders, read from which key its `entry.toml` holds:
/// exactly one of `face` and `answers`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A working with a face: its directory under `faces/`.
    Face(String),
    /// A working that answers: a song cast for a face that was closed
    /// without one, which it names by that face's directory under `faces/`.
    Answers(String),
}

/// An entry's `entry.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "Raw")]
pub struct Facts {
    /// Its place in the Thread: the count of the workings cast up to it,
    /// from 1, which never changes.
    pub thread: u32,
    pub name: String,
    /// A short description of this working, in plain text.
    pub line: String,
    pub kind: Kind,
    pub published: toml::value::Datetime,
    /// The day its text or tags were last corrected, where they have been:
    /// a date alone. A correction leaves the publication day in place.
    pub corrected: Option<toml::value::Datetime>,
    /// Its tags, as it lists them: each a facet and a value, as
    /// `condition:rumination`. An entry need have none.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Its song, where it has one.
    pub song: Option<Song>,
    /// What the site claims of it, in the file's order.
    #[serde(default)]
    pub claim: Vec<Claim>,
}

/// `entry.toml` as written, before its kind is settled.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    thread: u32,
    name: String,
    line: String,
    face: Option<String>,
    answers: Option<String>,
    published: toml::value::Datetime,
    corrected: Option<toml::value::Datetime>,
    #[serde(default)]
    tags: Vec<String>,
    song: Option<Song>,
    #[serde(default)]
    claim: Vec<Claim>,
}

impl TryFrom<Raw> for Facts {
    type Error = &'static str;

    fn try_from(raw: Raw) -> Result<Self, Self::Error> {
        let kind = match (raw.face, raw.answers) {
            (Some(face), None) => Kind::Face(face),
            (None, Some(face)) => Kind::Answers(face),
            _ => return Err("it holds exactly one of face and answers"),
        };
        Ok(Self {
            thread: raw.thread,
            name: raw.name,
            line: raw.line,
            kind,
            published: raw.published,
            corrected: raw.corrected,
            tags: raw.tags,
            song: raw.song,
            claim: raw.claim,
        })
    }
}

/// An entry's song: its title and credit as shown, and its audio named by
/// its bytes. The file is never in the repository.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Song {
    pub title: String,
    pub style: Option<String>,
    /// Shown as given, one line, where present.
    pub credit: Option<String>,
    pub sha256: String,
    /// The audio file's size, in bytes.
    pub bytes: u64,
}

/// One of the five facets a tag is under.
#[derive(Debug, PartialEq, Eq)]
pub struct Facet {
    /// Its name in a tag and in an address, as `condition`.
    pub key: &'static str,
    /// Its label beside one value, as `Condition`.
    pub label: &'static str,
    /// Its heading over its values, as `Conditions`.
    pub heading: &'static str,
    /// What it is, in a line.
    pub note: &'static str,
    /// Its values in their own order, when they are a closed set.
    pub closed: Option<&'static [&'static str]>,
}

/// The facets, in the order a page shows them.
pub const FACETS: [Facet; 5] = [
    Facet {
        key: "condition",
        label: "Condition",
        heading: "Conditions",
        note: "What a face meets: the condition its working is set against, by association in its tradition or in the Wheel's reading of it.",
        closed: None,
    },
    Facet {
        key: "state",
        label: "State",
        heading: "States",
        note: "The state a working names, as already so.",
        closed: None,
    },
    Facet {
        key: "lineage",
        label: "Lineage",
        heading: "Lineages",
        note: "The tradition or taxonomy a face is anchored in.",
        closed: None,
    },
    Facet {
        key: "element",
        label: "Element",
        heading: "Elements",
        note: "A face's element: void, earth, water, fire, or air.",
        closed: Some(&["void", "earth", "water", "fire", "air"]),
    },
    Facet {
        key: "body",
        label: "Body",
        heading: "Body",
        note: "The body system or somatic locus a face's working is associated with, in its tradition or in the Wheel's reading of it.",
        closed: None,
    },
];

/// A tag as written, in its two halves: `condition:rumination` is
/// `condition` and `rumination`. A tag with no colon has none.
#[must_use]
pub fn halves(tag: &str) -> Option<(&str, &str)> {
    tag.split_once(':')
}

/// The facet a tag is under and its value, when the facet is one of the five.
#[must_use]
pub fn faceted(tag: &str) -> Option<(&'static Facet, &str)> {
    let (key, value) = halves(tag)?;
    let facet = FACETS.iter().find(|f| f.key == key)?;
    Some((facet, value))
}

/// `site/tags.toml`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TagsFile {
    #[serde(default)]
    shown: BTreeMap<String, String>,
}

/// The words of the tags' values that a page shows otherwise than a tag
/// writes them: each word as written, as `vayus`, with the form shown, as
/// `vāyus`. A tag's value and its address keep the word as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words(pub BTreeMap<String, String>);

impl Words {
    /// A tag's value as a page shows it: the form the table gives the whole
    /// value, as `non-attachment`, where it gives one; otherwise its hyphens
    /// as spaces and each word in the form the table gives it, as
    /// `five vāyus` for `five-vayus`. A word the table does not hold is
    /// shown as written.
    #[must_use]
    pub fn shown(&self, value: &str) -> String {
        if let Some(form) = self.0.get(value) {
            return form.clone();
        }
        value
            .split('-')
            .map(|word| self.0.get(word).map_or(word, String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Reads `site/tags.toml`, the table of the words shown otherwise than
/// written. A site with no such file shows every word as written.
///
/// # Errors
///
/// Why it cannot be read.
pub fn words(root: &Path) -> Result<Words, String> {
    let path = root.join("site/tags.toml");
    if !path.exists() {
        return Ok(Words::default());
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("site/tags.toml: {e}"))?;
    let file: TagsFile = toml::from_str(&text)
        .map_err(|e| format!("site/tags.toml: {}", one_line(&e.to_string())))?;
    Ok(Words(file.shown))
}

/// Reads `site/copy/door.md`, the home page's door: the operator's welcome,
/// which opens on the page's title and closes on where a reader goes next.
/// A site with no such file, or with no word in it, has no door.
///
/// # Errors
///
/// Why it cannot be read.
pub fn door(root: &Path) -> Result<Option<String>, String> {
    let path = root.join("site/copy/door.md");
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("site/copy/door.md: {e}"))?;
    Ok(Some(text).filter(|text| !text.trim().is_empty()))
}

/// The introduction switches on the first sequence when it is present.
///
/// # Errors
///
/// Why the introduction cannot be read, or is empty.
pub fn first_sequence(root: &Path) -> Result<Option<String>, String> {
    const COPY: &str = "site/copy/first-sequence.md";
    match fs::read_to_string(root.join(COPY)) {
        Ok(text) if text.trim().is_empty() => Err(format!("{COPY}: it is empty")),
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{COPY}: cannot be read: {e}")),
    }
}

/// Reads `site/copy/dedication.md`, the colophon's dedication: one line,
/// set apart at the colophon's head as a book's dedication page is. A
/// site with no such file, or with no word in it, has none.
///
/// The text is the operator's (December 3, 2026, 14:38Z), and spells the
/// name as his own books print it (15:22Z that day).
///
/// # Errors
///
/// Why it cannot be read.
pub fn dedication(root: &Path) -> Result<Option<String>, String> {
    let path = root.join("site/copy/dedication.md");
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("site/copy/dedication.md: {e}"))?;
    Ok(Some(text).filter(|text| !text.trim().is_empty()))
}

impl Facts {
    /// Its tags by facet, in the facets' order, each facet with its values
    /// in the order the entry lists them. A facet it does not use is left
    /// out.
    #[must_use]
    pub fn facets(&self) -> Vec<(&'static Facet, Vec<&str>)> {
        FACETS
            .iter()
            .filter_map(|facet| {
                let values: Vec<&str> = self
                    .tags
                    .iter()
                    .filter_map(|t| faceted(t))
                    .filter(|(f, _)| *f == facet)
                    .map(|(_, v)| v)
                    .collect();
                (!values.is_empty()).then_some((facet, values))
            })
            .collect()
    }
}

/// One entry, as read.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Its directory's name, which is its face's, as `salt-and-void`.
    pub slug: String,
    pub facts: Facts,
    /// The sections it holds, in their fixed order: label and Markdown.
    pub sections: Vec<(&'static str, String)>,
    /// Its song's lyrics, `song.md`, where it has them.
    pub lyrics: Option<String>,
    /// The record in `apart.toml` of the face it is shown by, where that
    /// face has no station; `check` sets it. An entry read alone has none.
    pub apart: Option<ApartFace>,
    /// The entry it answers, where it answers one; `check` sets it.
    pub answered: Option<Answered>,
}

/// What a working that answers takes from the entry it answers.
#[derive(Debug, Clone)]
pub struct Answered {
    /// That entry's directory under `entries/`.
    pub slug: String,
    /// Its name, the face's.
    pub name: String,
    /// Its statement of intent, which stands there and nowhere else.
    pub statement: Option<String>,
    /// Its face, which pictures the working that answers it, where its
    /// code is kept.
    pub face: Option<Face>,
}

impl Entry {
    /// The face it owns: the one its own working made. A working that
    /// answers owns none. A station's faces, its count and chord, the path
    /// and the walk of songs, the Escape Wheel, and a face's own page read
    /// this.
    #[must_use]
    pub fn face(&self) -> Option<&str> {
        match &self.facts.kind {
            Kind::Face(face) => Some(face),
            Kind::Answers(_) => None,
        }
    }

    /// The face that pictures it and gives it its place in the Wheel: its
    /// own, or the face it answers.
    #[must_use]
    pub fn pictured(&self) -> &str {
        match &self.facts.kind {
            Kind::Face(face) | Kind::Answers(face) => face,
        }
    }

    /// The line it stands under where its place has no station: the apart
    /// record's for the face itself, and its own for a working that answers
    /// that face, since the record's line tells of the face.
    #[must_use]
    pub fn apart_line(&self) -> Option<&str> {
        let record = self.apart.as_ref()?;
        Some(match &self.facts.kind {
            Kind::Face(_) => &record.line,
            Kind::Answers(_) => &self.facts.line,
        })
    }

    /// The dial that pictures it, given the face it owns: its own, or the
    /// one it answers.
    #[must_use]
    pub fn dial<'a>(&'a self, own: Option<&'a Face>) -> Option<&'a Face> {
        own.or_else(|| self.answered.as_ref().and_then(|a| a.face.as_ref()))
    }

    /// The sections its page, twin and feed show, in their fixed order:
    /// every one it holds but its [`RECORD`].
    pub fn shown(&self) -> impl Iterator<Item = &(&'static str, String)> {
        self.sections.iter().filter(|(label, _)| *label != RECORD)
    }

    /// The working's statement of intent: the block quote that opens its
    /// Formulation, as Markdown, where the Formulation opens with one.
    #[must_use]
    pub fn statement(&self) -> Option<&str> {
        if let Some(answered) = &self.answered {
            return answered.statement.as_deref();
        }
        self.sections
            .iter()
            .find(|(label, _)| *label == "Formulation")
            .and_then(|(_, text)| markdown::opening_quote(text))
    }

    /// The Formulation below the statement, with its opening quote removed
    /// and its text trimmed. Empty for a quote alone; None without a Formulation.
    #[must_use]
    pub fn commentary(&self) -> Option<&str> {
        self.sections
            .iter()
            .find(|(label, _)| *label == "Formulation")
            .map(|(_, text)| {
                markdown::opening_quote(text)
                    .and_then(|quote| text.split_once(quote))
                    .map_or(text.as_str(), |(_, rest)| rest)
                    .trim()
            })
    }
}

/// What a page needs of a kept face.
#[derive(Debug, Clone)]
pub struct Face {
    /// The face's directory under `faces/`.
    pub name: String,
    /// The watch face XML's path inside `face/`.
    pub watchface: String,
    /// Its width and height in the watch's pixels.
    pub size: (u32, u32),
    /// The neutral sample data its manifest names, as JSON.
    pub sample: String,
    /// The SHA-256 of its watch face XML: its prayer's name.
    pub hash: String,
    /// The XML's bytes.
    pub xml: Vec<u8>,
    /// The facts of its package, which the Installation page states, as its
    /// manifest records them: the package itself is not kept (ADR 0043).
    pub package: PackageFacts,
    /// What its code reads beyond the clock, in the Installation page's
    /// words and order.
    pub reads: Vec<&'static str>,
}

/// The lowercase hex SHA-256 of `bytes`.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Reads `site/site.toml`.
///
/// # Errors
///
/// Why it cannot be read.
pub fn settings(root: &Path) -> Result<Settings, String> {
    let path = root.join("site/site.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("site/site.toml: {e}"))?;
    toml::from_str(&text).map_err(|e| format!("site/site.toml: {}", one_line(&e.to_string())))
}

/// The first line of a message, trimmed.
#[must_use]
pub fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The directories under `dir`, sorted, or none when it does not exist.
///
/// # Errors
///
/// Why it cannot be listed.
pub fn listing(dir: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for item in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let item = item.map_err(|e| format!("{}: {e}", dir.display()))?;
        out.push((item.file_name().to_string_lossy().into_owned(), item.path()));
    }
    out.sort();
    Ok(out)
}

/// Reads every entry under `entries/`, each with the problems it has. An
/// entry that cannot be read at all is left out, with its problems.
#[must_use]
pub fn entries(root: &Path) -> (Vec<Entry>, Vec<String>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let dirs = match listing(&root.join("entries")) {
        Ok(dirs) => dirs,
        Err(e) => return (found, vec![e]),
    };
    for (slug, path) in dirs {
        let at = format!("entries/{slug}");
        if !path.is_dir() {
            problems.push(format!("{at}: only entry directories belong in entries/"));
            continue;
        }
        let facts: Facts = match fs::read_to_string(path.join("entry.toml"))
            .map_err(|e| e.to_string())
            .and_then(|t| toml::from_str(&t).map_err(|e| one_line(&e.to_string())))
        {
            Ok(facts) => facts,
            Err(e) => {
                problems.push(format!("{at}/entry.toml: {e}"));
                continue;
            }
        };
        let mut sections = Vec::new();
        for (file, label) in SECTIONS {
            let p = path.join(file);
            if p.exists() {
                match fs::read_to_string(&p) {
                    Ok(text) => sections.push((label, text)),
                    Err(e) => problems.push(format!("{at}/{file}: {e}")),
                }
            }
        }
        let lyrics = if path.join(LYRICS).exists() {
            match fs::read_to_string(path.join(LYRICS)) {
                Ok(text) => Some(text),
                Err(e) => {
                    problems.push(format!("{at}/{LYRICS}: {e}"));
                    None
                }
            }
        } else {
            None
        };
        match listing(&path) {
            Ok(files) => {
                for (name, _) in files {
                    if name != "entry.toml"
                        && name != LYRICS
                        && !SECTIONS.iter().any(|(f, _)| *f == name)
                    {
                        problems.push(format!("{at}/{name}: not a section an entry can hold"));
                    }
                }
            }
            Err(e) => problems.push(e),
        }
        found.push(Entry {
            slug,
            facts,
            sections,
            lyrics,
            apart: None,
            answered: None,
        });
    }
    found.sort_by_key(|e| e.facts.thread);
    (found, problems)
}

#[derive(Deserialize)]
struct Manifest {
    face: ManifestFace,
    person: Person,
}

#[derive(Deserialize)]
struct ManifestFace {
    watchface: String,
    wff_version: String,
    min_sdk: String,
    signer: String,
    sha256: String,
}

#[derive(Deserialize)]
struct Person {
    name: String,
    #[serde(default)]
    sample_data: toml::Table,
}

/// Reads the kept face `faces/<name>/`, and the name its manifest gives it.
///
/// # Errors
///
/// Why it cannot be read.
pub fn face(root: &Path, name: &str) -> Result<(Face, String), String> {
    let dir = root.join("faces").join(name);
    let at = format!("faces/{name}");
    let text = fs::read_to_string(dir.join("manifest.toml"))
        .map_err(|e| format!("{at}/manifest.toml: {e}"))?;
    let manifest: Manifest = toml::from_str(&text)
        .map_err(|e| format!("{at}/manifest.toml: {}", one_line(&e.to_string())))?;
    let xml_path = dir.join("face").join(&manifest.face.watchface);
    let xml =
        fs::read(&xml_path).map_err(|e| format!("{at}/face/{}: {e}", manifest.face.watchface))?;
    let text = String::from_utf8_lossy(&xml);
    let doc = roxmltree::Document::parse(&text)
        .map_err(|e| format!("{at}/face/{}: {e}", manifest.face.watchface))?;
    let root_el = doc.root_element();
    let dim = |k: &str| root_el.attribute(k).and_then(|v| v.parse::<f64>().ok());
    let size = match (dim("width"), dim("height")) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 =>
        {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            (w.round() as u32, h.round() as u32)
        }
        _ => return Err(format!("{at}: its WatchFace has no width and height")),
    };
    let sample: BTreeMap<String, toml::Value> = manifest.person.sample_data.into_iter().collect();
    let sample = json_of(&sample);
    // What the Installation page states of the face: every problem of its
    // package's record and of its code together, so that one check names
    // them all.
    let package =
        facts(&manifest.face).map_err(|problems| format!("{at}/manifest.toml: {problems}"));
    let reads = package::reads(&text).map_err(|problems| format!("{at}: {}", problems.join("; ")));
    let (package, reads) = match (package, reads) {
        (Ok(package), Ok(reads)) => (package, reads),
        (package, reads) => {
            return Err([package.err(), reads.err()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n"));
        }
    };
    Ok((
        Face {
            name: name.to_owned(),
            watchface: manifest.face.watchface,
            size,
            sample,
            hash: sha256(&xml),
            xml,
            package,
            reads,
        },
        manifest.person.name,
    ))
}

/// The facts of a face's package as its manifest records them, which
/// face-unpack wrote from the package when it kept the face.
fn facts(face: &ManifestFace) -> Result<PackageFacts, String> {
    let min_sdk = face
        .min_sdk
        .parse::<u32>()
        .map_err(|_| format!("its min_sdk {:?} is no API level", face.min_sdk))?;
    // The package's hash is its record, the proof that the tree is what it
    // unpacks to, now that the package itself is not kept (ADR 0043).
    if face.sha256.len() != 64
        || !face
            .sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!(
            "its sha256 {:?} is not the package's SHA-256 in lowercase hex",
            face.sha256
        ));
    }
    if face.wff_version.is_empty() {
        return Err("it records no Watch Face Format version".to_owned());
    }
    if face.signer != SIGNER {
        return Err(format!(
            "its package was signed by {:?}, not {SIGNER}, who the Installation page says signed it",
            face.signer
        ));
    }
    Ok(PackageFacts {
        min_sdk,
        format: face.wff_version.clone(),
        signer: face.signer.clone(),
    })
}

/// Sample data as a JSON object of numbers, booleans and strings.
fn json_of(table: &BTreeMap<String, toml::Value>) -> String {
    let fields: Vec<String> = table
        .iter()
        .filter_map(|(k, v)| {
            let value = match v {
                toml::Value::Integer(i) => i.to_string(),
                toml::Value::Float(f) if f.is_finite() => f.to_string(),
                toml::Value::Boolean(b) => b.to_string(),
                toml::Value::String(s) => format!("\"{}\"", json_escape(s)),
                _ => return None,
            };
            Some(format!("\"{}\":{value}", json_escape(k)))
        })
        .collect();
    format!("{{{}}}", fields.join(","))
}

/// `text` escaped for a JSON string.
#[must_use]
pub fn json_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// One line of the Escape Wheel's manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prayer {
    pub hash: String,
    pub name: String,
}

/// Reads `wheel/manifest` by Prayer Wheel's rules.
///
/// # Errors
///
/// Every line at fault, by its number.
pub fn wheel(root: &Path) -> Result<Vec<Prayer>, Vec<String>> {
    let path = root.join("wheel/manifest");
    let bytes = fs::read(&path).map_err(|e| vec![format!("wheel/manifest: {e}")])?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Err(vec!["wheel/manifest: not UTF-8".to_owned()]);
    };
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut problems = Vec::new();
    let mut prayers: Vec<Prayer> = Vec::new();
    if !text.ends_with('\n') {
        problems.push("wheel/manifest: the last line has no line feed".to_owned());
    }
    for (i, line) in text
        .strip_suffix('\n')
        .unwrap_or(&text)
        .split('\n')
        .enumerate()
    {
        let at = format!("wheel/manifest line {}", i + 1);
        if line.ends_with('\r') {
            problems.push(format!("{at}: ends with a carriage return"));
            continue;
        }
        let Some((hash, name)) = line.split_once("  ") else {
            problems.push(format!("{at}: not a hash, two spaces and a name"));
            continue;
        };
        if hash.len() != 64
            || !hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            problems.push(format!(
                "{at}: the hash is not 64 lowercase hexadecimal characters"
            ));
        }
        if name.is_empty() || name != name.trim() || name.chars().any(char::is_control) {
            problems.push(format!(
                "{at}: a name is not empty, does not begin or end with a space, and holds no control character"
            ));
        }
        if prayers.iter().any(|p| p.hash == hash) {
            problems.push(format!("{at}: the hash appears twice"));
        }
        if prayers.iter().any(|p| p.name == name) {
            problems.push(format!("{at}: the name appears twice"));
        }
        prayers.push(Prayer {
            hash: hash.to_owned(),
            name: name.to_owned(),
        });
    }
    if problems.is_empty() {
        Ok(prayers)
    } else {
        Err(problems)
    }
}

/// A part's `site/wheel/<n>-<part>.toml`: one of the Wheel's domains.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartFacts {
    /// Where it stands in the Wheel, as `The Hub` or `Quarter I`.
    pub label: String,
    pub name: String,
    /// Its element, as `Air`.
    pub element: Option<String>,
    /// Its hour, as `Dawn`.
    pub hour: Option<String>,
    pub theme: String,
    /// The domain's compact phrase in plain language.
    pub line: Option<String>,
    /// Its anchor seeds, in order: what stands in it before its passes are
    /// worked out. A seed is not a station, and carries no number.
    #[serde(default, rename = "seed")]
    pub seeds: Vec<Seed>,
    /// Its passes, in order, each with its stations.
    #[serde(default, rename = "pass")]
    pub passes: Vec<Pass>,
    /// What the site claims of it, in the file's order.
    #[serde(default)]
    pub claim: Vec<Claim>,
}

impl PartFacts {
    /// Its aspect: its element and its hour, those it has, as `Air · Dawn`.
    #[must_use]
    pub fn aspect(&self) -> Option<String> {
        let held: Vec<&str> = [&self.element, &self.hour]
            .into_iter()
            .filter_map(|v| v.as_deref())
            .collect();
        (!held.is_empty()).then(|| held.join(" · "))
    }
}

/// One anchor seed of a part.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub name: String,
    /// One line on what it holds, as plain text.
    pub line: Option<String>,
    /// The public passage the line draws on.
    pub source: Option<SeedSource>,
}

/// A citation shown beside a Quarter's anchor seed.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSource {
    pub cite: String,
    pub url: String,
}

/// `site/wheel/layers.toml`: the layers every Quarter is worked out in,
/// which are the same in all of them, and so are written once.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layers {
    /// The heading over them on a Quarter's page.
    pub title: String,
    /// Markdown set under the heading.
    pub text: Option<String>,
    /// One plain line that stands with them while a Quarter has no pass.
    pub pending: Option<String>,
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
}

/// One layer: its name, and a plain line on what it does.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    pub line: String,
}

/// The layers' file, among the parts' files.
pub const LAYERS: &str = "layers.toml";

/// Reads `site/wheel/layers.toml`, where it is kept: a Wheel with no Quarter
/// needs none.
///
/// # Errors
///
/// A file that cannot be read as the layers.
pub fn layers(root: &Path) -> Result<Option<Layers>, String> {
    let path = root.join("site/wheel").join(LAYERS);
    if !path.is_file() {
        return Ok(None);
    }
    fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| toml::from_str(&t).map_err(|e| one_line(&e.to_string())))
        .map(Some)
        .map_err(|e| format!("site/wheel/{LAYERS}: {e}"))
}

/// The file of the Wheel's faces that have no station, in `site/wheel/`.
pub const APART: &str = "apart.toml";

/// `site/wheel/apart.toml`: the faces of the Wheel that have no station
/// yet, in the order they are set down (the operator's decision of
/// 2 December 2026). The site says of each that it is of the Wheel,
/// where it was cast, and that its station is not known, and no more.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    /// The heading over them on the Wheel's page, and the place an entry
    /// of one links up to.
    pub heading: Option<String>,
    #[serde(default, rename = "face")]
    pub faces: Vec<ApartFace>,
}

/// One face of the Wheel with no station.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApartFace {
    /// Its directory under `faces/`.
    pub face: String,
    /// The slug of the station it was cast at. It says nothing of where
    /// the face stands.
    pub cast_at: String,
    /// Its own line, as plain text, where a station's line would stand.
    pub line: String,
    /// Its sentence under the Wheel's page's map, in Markdown.
    pub text: String,
    /// The note under its entry's head, in Markdown.
    pub note: String,
}

/// Reads `site/wheel/apart.toml`, where the Wheel has one.
///
/// # Errors
///
/// Why it cannot be read.
pub fn apart(root: &Path) -> Result<Option<Apart>, String> {
    let path = root.join("site/wheel").join(APART);
    if !path.is_file() {
        return Ok(None);
    }
    fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| toml::from_str(&t).map_err(|e| one_line(&e.to_string())))
        .map(Some)
        .map_err(|e| format!("site/wheel/{APART}: {e}"))
}

/// One pass of a part: one tradition's stations, in its own sequence.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pass {
    /// Its heading, as `Pass 2 · Alchemy`, which gives it its anchor.
    pub name: String,
    /// Whether it is the Hub's opening group, which stands before every
    /// tradition.
    #[serde(default)]
    pub apex: bool,
    /// The tradition its stations are of, as a plain line under its name.
    pub tradition: Option<String>,
    /// Its opening line, in Markdown.
    pub text: Option<String>,
    /// The glossary's names for what it does.
    #[serde(default)]
    pub operations: Vec<String>,
    /// What a card names under a station's name: its lineage and its
    /// operation, written once with the pass, `{}` standing for the
    /// station's name, as `Alchemy · {}` or `{} vāyu`.
    pub sign: Option<String>,
    #[serde(default, rename = "station")]
    pub stations: Vec<Station>,
}

impl Pass {
    /// Its anchor on its part's page.
    #[must_use]
    pub fn anchor(&self) -> String {
        anchor(&self.name)
    }

    /// Its short name, as `Pass 2` for `Pass 2 · Alchemy`.
    #[must_use]
    pub fn short(&self) -> &str {
        self.name.split(" · ").next().unwrap_or(&self.name)
    }
}

/// One station of the Wheel. Its number is its place in the Map, counted
/// from 0 through every part's passes in order ([`station_seqs`]), and
/// moves with it. Its slug is its address, and does not.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub name: String,
    /// Its slug, where its name alone would not serve: two stations may
    /// bear one name, and the later takes a slug of its own.
    pub slug: Option<String>,
    /// What its card names under its name, in place of its pass's sign.
    pub sign: Option<String>,
    /// What it holds, in the ledger and on the pages of its workings.
    pub line: Option<String>,
    /// A short, plain description on its own page and its card.
    pub caption: Option<String>,
    /// A short, sourced account in Markdown for the station's own page.
    pub text: Option<String>,
    /// The faces cast here, by their directories under `faces/`, first
    /// cast first. A station holds a chord where it lists more than one. A
    /// face joins the list in the change that publishes its entry.
    #[serde(default)]
    pub faces: Vec<String>,
    /// What the site claims of it, in the file's order.
    #[serde(default)]
    pub claim: Vec<Claim>,
}

impl Station {
    /// Its slug, which is its anchor on its part's page too: its own, or
    /// else its name's.
    #[must_use]
    pub fn slug(&self) -> String {
        self.slug.clone().unwrap_or_else(|| anchor(&self.name))
    }

    /// Its line of place and what follows, where its text is a primer: a
    /// text that opens with the station's name as the page's title.
    #[must_use]
    pub fn primer(&self) -> Option<(&str, &str)> {
        self.text
            .as_deref()?
            .strip_prefix("# ")?
            .strip_prefix(self.name.as_str())?
            .strip_prefix("\n\n")?
            .split_once("\n\n")
    }
}

/// The address of a section on a station's page: its heading's name, without
/// the number a harmonic's opens with, as `a-fortified-circle` for
/// `1 · A fortified circle`. The order may change, and an address may not.
#[must_use]
pub fn harmonic_anchor(heading: &str) -> String {
    let name = heading
        .split_once(" · ")
        .filter(|(number, _)| number.parse::<u32>().is_ok())
        .map_or(heading, |(_, name)| name);
    directory_name(&unmarked(name))
}

/// The address of each wish a station's text writes, and where its quote
/// starts: one for each block quote, in the order they open, and none for a
/// quote that is no wish. A wish's address is made of the words after THIS MY
/// WISH on its line alone, so that neither a heading nor a note moves it.
#[must_use]
pub fn wishes(text: &markdown::Addressed) -> Vec<Option<(usize, String)>> {
    text.quotes
        .iter()
        .map(|quote| {
            let (at, line) = quote.as_ref()?;
            let wish = line.strip_prefix("THIS MY WISH")?;
            (wish.is_empty() || wish.starts_with(' '))
                .then(|| (*at, directory_name(&unmarked(wish))))
        })
        .collect()
}

/// The address of each section of a station's text, in order: the one the
/// text keeps for its heading, or else its name's. Where a wish of the page
/// has the same words, the name's address is the wish's line's, and the
/// section's ends in `-section`.
#[must_use]
pub fn sections(text: &markdown::Addressed, wishes: &[Option<(usize, String)>]) -> Vec<String> {
    text.headings
        .iter()
        .map(|heading| {
            heading.kept.clone().unwrap_or_else(|| {
                let address = harmonic_anchor(&heading.words);
                if wishes.iter().flatten().any(|(_, wish)| *wish == address) {
                    format!("{address}-section")
                } else {
                    address
                }
            })
        })
        .collect()
}

/// Every station's number in the Map, by its slug: its place from 0, the
/// parts, their passes and each pass's stations taken in order.
#[must_use]
pub fn station_seqs(parts: &[Part]) -> BTreeMap<String, u32> {
    (0..)
        .zip(parts.iter().flat_map(Part::stations))
        .map(|(seq, station)| (station.slug(), seq))
        .collect()
}

/// Where each named face stands in the Wheel's order: its station's
/// number, then its place in the station's list, which is the order of
/// casting; and after every such face, the faces with no station, in the
/// order `apart` lists them.
#[must_use]
pub fn wheel_order<'a>(
    parts: &'a [Part],
    apart: Option<&'a Apart>,
) -> BTreeMap<&'a str, (u32, usize)> {
    let mut order: BTreeMap<&str, (u32, usize)> = (0..)
        .zip(parts.iter().flat_map(Part::stations))
        .flat_map(|(seq, station)| {
            station
                .faces
                .iter()
                .enumerate()
                .map(move |(i, face)| (face.as_str(), (seq, i)))
        })
        .collect();
    for (i, face) in apart.iter().flat_map(|a| &a.faces).enumerate() {
        order.entry(face.face.as_str()).or_insert((u32::MAX, i));
    }
    order
}

/// One part, as read.
#[derive(Debug, Clone)]
pub struct Part {
    /// Its files' stem, as `0-hub`.
    pub stem: String,
    pub number: u32,
    /// Its name in the site's paths, as `hub`.
    pub slug: String,
    pub facts: PartFacts,
    /// Its telling, in Markdown; empty where it has none.
    pub telling: String,
}

impl Part {
    /// Whether it is the Wheel's center, as the Hub is: the first part. The
    /// parts after it stand round it, each a Quarter.
    #[must_use]
    pub fn center(&self) -> bool {
        self.number == 0
    }

    /// Its stations, in the Map's order.
    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        self.facts.passes.iter().flat_map(|pass| &pass.stations)
    }

    /// Whether any station is written out in it.
    #[must_use]
    pub fn worked(&self) -> bool {
        self.stations().next().is_some()
    }
}

/// A heading's id: its words in lower case, with each run of characters
/// that are not letters or digits made one hyphen.
pub fn heading_anchor(words: &str) -> String {
    let mut id = String::new();
    for c in words.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            id.push(c);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    id.trim_end_matches('-').to_owned()
}

/// One page in the Philosophy manuscript, with its own address and copy.
#[derive(Debug)]
pub struct Essay {
    pub id: String,
    pub title: String,
    pub path: String,
    pub explicit_id: bool,
    pub body: String,
    pub sections: Vec<(String, String)>,
}

impl Essay {
    /// The bookmark for this page in the index and, for a concept, the opening.
    #[must_use]
    pub fn fragment(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }

    #[must_use]
    pub fn parent(&self) -> Option<&str> {
        self.id.split_once('/').map(|(parent, _)| parent)
    }
}

/// Philosophy copy with essays in manuscript order.
#[derive(Debug, Default)]
pub struct Manuscript {
    pub intro: String,
    pub essays: Vec<Essay>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EssayFacts {
    pub line: String,
    /// What the site claims of it, in the file's order.
    #[serde(default)]
    pub claim: Vec<Claim>,
}

#[derive(Debug, Default)]
pub struct Philosophy {
    pub manuscript: Manuscript,
    pub facts: BTreeMap<String, EssayFacts>,
}

const PHILOSOPHY_FACTS: &str = "site/copy/philosophy.toml";

/// Read the companion file independently of the manuscript's IDs.
pub fn philosophy_facts(root: &Path) -> Result<BTreeMap<String, EssayFacts>, String> {
    let source = match fs::read_to_string(root.join(PHILOSOPHY_FACTS)) {
        Ok(source) => source,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("{PHILOSOPHY_FACTS}: cannot be read: {e}")),
    };
    toml::from_str(&source).map_err(|e| format!("{PHILOSOPHY_FACTS}: {}", one_line(&e.to_string())))
}

/// Pair the manuscript's essays with exactly one companion table apiece.
pub fn load_philosophy(root: &Path) -> (Philosophy, Vec<String>) {
    let at = "site/copy/philosophy.md";
    let manuscript = fs::read_to_string(root.join(at))
        .map_err(|e| format!("{at}: cannot be read: {e}"))
        .and_then(|text| philosophy(&text));
    let facts = philosophy_facts(root);
    let mut problems = Vec::new();
    if let (Ok(manuscript), Ok(facts)) = (&manuscript, &facts) {
        for essay in &manuscript.essays {
            if !facts.contains_key(&essay.id) {
                problems.push(format!(
                    "{PHILOSOPHY_FACTS}: missing table for {}",
                    essay.id
                ));
            }
        }
        for id in facts.keys() {
            if !manuscript.essays.iter().any(|essay| essay.id == *id) {
                problems.push(format!("{PHILOSOPHY_FACTS}: no essay with ID {id}"));
            }
        }
    }
    let manuscript = manuscript.unwrap_or_else(|e| {
        problems.push(e);
        Manuscript::default()
    });
    let facts = facts.unwrap_or_else(|e| {
        problems.push(e);
        BTreeMap::new()
    });
    (Philosophy { manuscript, facts }, problems)
}

/// Split only at actual top-level titles, never at a # inside a quotation
/// or a code block. All former section ids share the index's namespace.
pub fn philosophy(text: &str) -> Result<Manuscript, String> {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
    use std::collections::BTreeSet;

    let mut titles = Vec::new();
    let mut depth = 0;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0
                    && matches!(
                        tag,
                        Tag::Heading {
                            level: HeadingLevel::H1,
                            ..
                        }
                    )
                {
                    titles.push(range);
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    let intro = &text[..titles.first().map_or(text.len(), |r| r.start)];
    opening(&markdown::named(intro))?;
    let mut ids = BTreeSet::from(["main".to_owned()]);
    let mut essays: Vec<Essay> = Vec::new();
    for (i, range) in titles.iter().enumerate() {
        let title = text[range.clone()].trim();
        let body = text[range.end..titles.get(i + 1).map_or(text.len(), |r| r.start)].trim();
        let Some(title) = title.strip_prefix("# ") else {
            return Err("site/copy/philosophy.md: begin each essay with # and a title".into());
        };
        let explicit = title.strip_suffix('}').and_then(|t| t.rsplit_once(" {#"));
        let (title, id) = if let Some((title, id)) = explicit {
            if id.split('/').any(|part| !essay_slug(part))
                || id.split_once('/').is_some_and(|(parent, concept)| {
                    concept.contains('/') || !essays.iter().any(|e| e.id == parent)
                })
            {
                return Err(format!(
                    "site/copy/philosophy.md: {title} needs a plain slug or a parent/concept ID with the parent first"
                ));
            }
            (title, id.to_owned())
        } else {
            (title, anchor(title))
        };
        let fragment = id.rsplit('/').next().unwrap_or(&id);
        if fragment.is_empty()
            || !ids.insert(fragment.to_owned())
            || body.is_empty()
            || !crate::check::plain(title)
            || title.contains(['[', ']', '#', '\\'])
        {
            return Err(format!(
                "site/copy/philosophy.md: {title} needs a unique plain title and a body"
            ));
        }
        opening(&markdown::named(body))?;
        let mut sections = Vec::new();
        for (level, name) in markdown::headings(body) {
            let id = heading_anchor(&name);
            if !(2..=3).contains(&level) || id.is_empty() || !ids.insert(id.clone()) {
                return Err(format!(
                    "site/copy/philosophy.md: {name} needs a unique level-2 or level-3 heading"
                ));
            }
            sections.push((id, name));
        }
        essays.push(Essay {
            path: format!("/philosophy/{id}/"),
            id,
            title: title.to_owned(),
            explicit_id: explicit.is_some(),
            body: body.to_owned(),
            sections,
        });
    }
    Ok(Manuscript {
        intro: intro.to_owned(),
        essays,
    })
}

fn essay_slug(part: &str) -> bool {
    part.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// Whether the Philosophy page's copy opens with its ideas, given which of its top-level
/// blocks are paragraphs that open with a name in bold: the three ideas
/// the Wheel rests on (two, and the third their alternation),
/// each a paragraph that opens with its name in bold, and then a paragraph on
/// what comes of them. The page draws that opening as one figure. A copy with
/// no such paragraph has no figure.
///
/// # Errors
///
/// A copy that names ideas in another form, which the figure cannot draw.
pub fn opening(named: &[bool]) -> Result<bool, String> {
    if !named.contains(&true) {
        return Ok(false);
    }
    if named.len() > 3 && named[..4] == [true, true, true, false] && !named[4..].contains(&true) {
        return Ok(true);
    }
    Err("site/copy/philosophy.md: its ideas are its first three paragraphs, each opening with its name in bold, and a paragraph follows them on what comes of them; no other paragraph opens in bold".to_owned())
}

/// Reads every part under `site/wheel/`, in order, each with the problems it
/// has. A part that cannot be read at all is left out, with its problems. A
/// part is its `.toml`, and its `.md` where it has a telling.
#[must_use]
pub fn parts(root: &Path) -> (Vec<Part>, Vec<String>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let files = match listing(&root.join("site/wheel")) {
        Ok(files) => files,
        Err(e) => return (found, vec![e]),
    };
    let mut stems: Vec<String> = Vec::new();
    for (name, _) in &files {
        if name == LAYERS || name == APART {
            continue;
        }
        let stem = name
            .strip_suffix(".toml")
            .or_else(|| name.strip_suffix(".md"));
        match stem {
            Some(stem) if !stems.iter().any(|s| s == stem) => stems.push(stem.to_owned()),
            Some(_) => {}
            None => problems.push(format!("site/wheel/{name}: not a part's .toml or .md")),
        }
    }
    for stem in stems {
        let at = format!("site/wheel/{stem}");
        let (toml_path, md_path) = (
            root.join(format!("{at}.toml")),
            root.join(format!("{at}.md")),
        );
        if !toml_path.is_file() {
            problems.push(format!(
                "{at}: a part is a .toml, with a .md where it has a telling"
            ));
            continue;
        }
        let parsed = stem.split_once('-').and_then(|(n, slug)| {
            let plain = !slug.is_empty()
                && slug
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            let canonical = n == "0" || !n.starts_with('0');
            match n.parse::<u32>() {
                Ok(n) if plain && canonical => Some((n, slug.to_owned())),
                _ => None,
            }
        });
        let Some((number, slug)) = parsed else {
            problems.push(format!(
                "{at}: a part is named <number>-<name>, in lowercase letters, digits and hyphens"
            ));
            continue;
        };
        let facts: PartFacts = match fs::read_to_string(&toml_path)
            .map_err(|e| e.to_string())
            .and_then(|t| toml::from_str(&t).map_err(|e| one_line(&e.to_string())))
        {
            Ok(facts) => facts,
            Err(e) => {
                problems.push(format!("{at}.toml: {e}"));
                continue;
            }
        };
        let telling = if md_path.is_file() {
            match fs::read_to_string(&md_path) {
                Ok(text) => text,
                Err(e) => {
                    problems.push(format!("{at}.md: {e}"));
                    continue;
                }
            }
        } else {
            String::new()
        };
        found.push(Part {
            stem,
            number,
            slug,
            facts,
            telling,
        });
    }
    found.sort_by_key(|p| p.number);
    for (i, part) in found.iter().enumerate() {
        if usize::try_from(part.number).ok() != Some(i) {
            problems.push(format!(
                "site/wheel/{}: parts are numbered from 0 with no gap",
                part.stem
            ));
        }
    }
    (found, problems)
}

/// `site/glossary.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GlossaryFile {
    #[serde(default, rename = "term")]
    terms: Vec<Term>,
}

/// The text of each level-2 heading of `site/glossary-readings.md`, in
/// order; none when the file is absent.
///
/// # Errors
///
/// Why it cannot be read.
pub fn readings(root: &Path) -> Result<Vec<String>, String> {
    let path = root.join("site/glossary-readings.md");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("site/glossary-readings.md: cannot be read: {e}"))?;
    Ok(markdown::headings(&text)
        .into_iter()
        .filter(|(level, _)| *level == 2)
        .map(|(_, heading)| heading)
        .collect())
}

/// One term of the technical glossary.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub name: String,
    /// The exact forms of the term that link to it.
    pub forms: Vec<String>,
    /// Its definition, in Markdown.
    pub definition: String,
    /// `true` for a term of the site's own; absent otherwise.
    #[serde(default)]
    pub own: Option<bool>,
    /// The tradition or discipline, one of `glossary::LINEAGES`.
    #[serde(default)]
    pub lineage: Option<String>,
    /// The seal under which its reading was written.
    #[serde(default)]
    pub sealed: Option<String>,
    /// The sources its definition rests on, in the file's order.
    #[serde(default, rename = "source")]
    pub sources: Vec<Source>,
    /// What the term claims beyond its definition, in the file's order.
    #[serde(default)]
    pub claim: Vec<TermClaim>,
}

/// One claim of a term, `[[term.claim]]`: a line and the lenses it states.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermClaim {
    pub text: String,
    /// The `id`s of lenses in `site/lenses.toml`, in any order.
    #[serde(default)]
    pub lenses: Vec<String>,
}

/// What a lens names, each literal: a concrete act, a bodily seat, or a
/// concrete figure or object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LensKind {
    Operation,
    Locus,
    Motif,
}

impl LensKind {
    /// The kind as the lenses' file writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Operation => "operation",
            Self::Locus => "locus",
            Self::Motif => "motif",
        }
    }
}

/// One lens of the Wheel's vocabulary, `[[lens]]`: an index key that claims
/// share (ADR 0033).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lens {
    pub id: String,
    pub kind: LensKind,
    /// What the lens names, in one line.
    pub line: String,
    /// `true`: the lens is the Wheel's own apparatus. The check refuses
    /// `false`.
    pub own: bool,
}

/// The lenses' file.
pub const LENSES: &str = "site/lenses.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LensFile {
    #[serde(default, rename = "lens")]
    lenses: Vec<Lens>,
}

/// Reads `site/lenses.toml`, as written. A site with no such file has no
/// lens.
///
/// # Errors
///
/// Why it cannot be read.
pub fn lenses(root: &Path) -> Result<Vec<Lens>, String> {
    let text = match fs::read_to_string(root.join(LENSES)) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{LENSES}: cannot be read: {e}")),
    };
    toml::from_str::<LensFile>(&text)
        .map(|file| file.lenses)
        .map_err(|e| format!("{LENSES}: {}", one_line(&e.to_string())))
}

/// A source a definition rests on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// What is cited, as a reader would cite it.
    pub cite: String,
    /// Where it can be opened at the passage.
    pub url: String,
    /// The place in it that the definition rests on.
    pub at: String,
    /// Its rung on the ladder: 1 or 2. An integer, so that a wrong rung
    /// reaches the rule that names it.
    pub rung: i64,
}

impl Term {
    /// Its anchor on `/glossary/`.
    #[must_use]
    pub fn anchor(&self) -> String {
        anchor(&self.name)
    }
}

/// A name as an anchor on a page: in lowercase, with each run of characters
/// that are neither letters nor digits a hyphen, as `the-gap-between-breaths`.
/// A transliteration's marks are dropped, so `Suññatā` is `sunnata`.
#[must_use]
pub fn anchor(name: &str) -> String {
    hyphenated(unmarked(name).chars())
}

/// `chars` in lowercase, each run of those that are neither letters nor
/// digits one hyphen, and none at either end.
fn hyphenated(chars: impl Iterator<Item = char>) -> String {
    let mut out = String::new();
    for c in chars {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// The directory a working's name takes: its letters in lowercase with
/// their marks dropped, "&" written "and", and each other run of characters
/// that are not letters or digits one hyphen, as Salt & Void's is
/// `salt-and-void`. The rule of the craft's package reference, which makes
/// the address its closing line gives.
#[must_use]
pub fn directory_name(name: &str) -> String {
    let name = name.replace('&', "and");
    hyphenated(name.nfd().filter(|&c| !is_combining_mark(c)))
}

/// `text` in lowercase without the marks of scholarly transliteration: a
/// letter under a macron, a dot below, a tilde or an acute becomes its plain
/// letter, and the signs for hamza and ayn go. An anchor and the glossary's
/// order are made from it, so that `Vāyus` stands at `vayus`, among the Vs.
#[must_use]
pub fn unmarked(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'ā' | 'á' => Some('a'),
            'ē' | 'é' => Some('e'),
            'ī' | 'í' => Some('i'),
            'ō' | 'ó' => Some('o'),
            'ū' | 'ú' => Some('u'),
            'ḍ' => Some('d'),
            'ḥ' => Some('h'),
            'ḷ' => Some('l'),
            'ṃ' => Some('m'),
            'ṇ' | 'ñ' | 'ń' => Some('n'),
            'ṛ' => Some('r'),
            'ṣ' | 'ś' => Some('s'),
            'ṭ' => Some('t'),
            'ẓ' | 'ź' => Some('z'),
            'ʻ' | 'ʼ' => None,
            c => Some(c),
        })
        .collect()
}

/// Reads `site/glossary.toml`.
///
/// # Errors
///
/// Why it cannot be read.
pub fn glossary(root: &Path) -> Result<Vec<Term>, String> {
    let text = fs::read_to_string(root.join("site/glossary.toml"))
        .map_err(|e| format!("site/glossary.toml: cannot be read: {e}"))?;
    let file: GlossaryFile = toml::from_str(&text)
        .map_err(|e| format!("site/glossary.toml: {}", one_line(&e.to_string())))?;
    Ok(file.terms)
}

/// Reads the lineage keys in `site/glossary.ignore`.
///
/// # Errors
/// Why an existing file cannot be read.
pub fn glossary_ignore(root: &Path) -> Result<BTreeSet<String>, String> {
    let ignore = "site/glossary.ignore";
    let ignored = match fs::read_to_string(root.join(ignore)) {
        Ok(text) => text,
        // Glossary link comparisons render revisions from before the list existed.
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(e) => return Err(format!("{ignore}: cannot be read: {e}")),
    };
    Ok(ignored
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An entry holding `sections`, in the order given.
    fn entry_of(sections: Vec<(&'static str, &str)>) -> Entry {
        Entry {
            slug: "made-up".to_string(),
            facts: toml::from_str(
                "thread = 1\nname = \"Made up\"\nface = \"made-up\"\nline = \"A quiet moment.\"\npublished = 2026-12-02\n",
            )
            .unwrap(),
            sections: sections
                .into_iter()
                .map(|(label, text)| (label, text.to_string()))
                .collect(),
            lyrics: None,
            apart: None,
            answered: None,
        }
    }

    #[test]
    fn a_names_directory_drops_its_marks_and_writes_and() {
        for (name, dir) in [
            ("Salt & Void", "salt-and-void"),
            ("Suññatā", "sunnata"),
            ("Datum Zero", "datum-zero"),
            ("The Tide, at My Door!", "the-tide-at-my-door"),
            ("  Low  Water  ", "low-water"),
        ] {
            assert_eq!(directory_name(name), dir, "{name}");
        }
    }

    #[test]
    fn an_entry_holds_its_sections_in_their_files_order() {
        let entry = entry_of(vec![
            ("Function and role", "The function.\n"),
            ("Formulation", "> THIS MY WISH\n\nThe derivation.\n"),
            ("Field notes", "The notes.\n"),
        ]);
        let labels: Vec<&str> = entry.sections.iter().map(|(label, _)| *label).collect();
        assert_eq!(labels, ["Function and role", "Formulation", "Field notes"]);
        assert_eq!(entry.statement().map(str::trim_end), Some("> THIS MY WISH"));
    }

    #[test]
    fn an_entry_has_a_statement_only_where_its_formulation_opens_with_a_quote() {
        let later = entry_of(vec![(
            "Formulation",
            "The derivation.\n\n> A later quote\n",
        )]);
        assert_eq!(later.statement(), None);
        let none = entry_of(vec![("Function and role", "> Not a formulation\n")]);
        assert_eq!(none.statement(), None);
    }

    #[test]
    fn the_commentary_is_the_formulation_without_its_opening_quote() {
        for text in [
            "> THIS MY WISH\n> ONE BELL\n\nThe derivation.\n",
            "\n\n  > THIS MY WISH\n  > ONE BELL\n\nThe derivation.\n",
        ] {
            let entry = entry_of(vec![("Formulation", text)]);
            assert_eq!(entry.commentary(), Some("The derivation."));
        }
        let absent = entry_of(vec![("Function and role", "The function.\n")]);
        assert_eq!(absent.commentary(), None);
        let prose = entry_of(vec![("Formulation", "\nThe derivation.\n")]);
        assert_eq!(prose.commentary(), Some("The derivation."));
    }

    #[test]
    fn a_formulation_of_a_quote_alone_has_empty_commentary() {
        let entry = entry_of(vec![("Formulation", "> THIS MY WISH\n> ONE BELL\n\n")]);
        assert_eq!(entry.commentary(), Some(""));
        assert_eq!(
            entry.statement().map(str::trim_end),
            Some("> THIS MY WISH\n> ONE BELL")
        );
    }

    #[test]
    fn a_later_quote_stays_in_the_commentary() {
        for opening in ["", "> THIS MY WISH\n\n"] {
            let text = format!("{opening}The derivation.\n\n> A later quote\n");
            let entry = entry_of(vec![("Formulation", &text)]);
            assert_eq!(
                entry.commentary(),
                Some("The derivation.\n\n> A later quote")
            );
        }
    }
}
