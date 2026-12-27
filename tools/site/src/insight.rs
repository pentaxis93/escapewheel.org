//! The insights of the Wheel's workings: one record to a file in
//! `site/insights/`, with the standing and the home worked out from it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use url::Url;

use crate::source::{self, Entry, Face, Part};
use crate::{check, destination, markdown};

/// The line that follows the Insights heading where one stands there or is
/// pointed to.
pub const LEAD: &str = "The statements below are the Wheel's own, drawn at the \
     making of the workings named. Each gives what it rests on and what would \
     test it.";

/// The line over the pointers from a station to the insights that stand
/// elsewhere.
pub const BEYOND: &str = "Insights that reach beyond this station, each told \
     where it stands:";

/// One insight's record. Which of the optional keys it holds goes with its
/// standing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// The stations it is about, each by its slug.
    pub about: Vec<String>,
    /// The casting at whose formulation it was raised.
    pub raised: String,
    /// The day it entered the site.
    pub on: toml::value::Datetime,
    /// The conclusion, as one sentence.
    pub statement: Option<String>,
    /// The evidence, casting by casting.
    pub text: Option<String>,
    /// The castings the present words rest on.
    pub rests: Option<Vec<String>>,
    /// What a later casting would have to show to go against it.
    pub test: Option<String>,
    /// The casting its words were last changed after.
    pub reworded_after: Option<String>,
    /// The castings that have borne the present words out.
    #[serde(default)]
    pub borne_out: Vec<Casting>,
    /// Only where it did not hold.
    pub not_held: Option<NotHeld>,
}

/// A casting that bears on an insight, and how it does.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Casting {
    /// Its face's directory under `faces/`.
    pub by: String,
    pub how: How,
}

/// Whether a casting bears on an insight in its making or in its wear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Making,
    Wear,
}

/// What is left to say of an insight that did not hold.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotHeld {
    /// What was proposed and what went against it.
    pub text: String,
    /// The casting that went against it, where one did.
    pub against: Option<Casting>,
}

/// How an insight stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Untested,
    Held,
    NotHeld,
}

impl Record {
    /// Its standing, worked out from what the record holds.
    #[must_use]
    pub fn standing(&self) -> Standing {
        if self.not_held.is_some() {
            Standing::NotHeld
        } else if self.borne_out.is_empty() {
            Standing::Untested
        } else {
            Standing::Held
        }
    }
}

/// The smallest unit of the Map that holds every station an insight is
/// about, each unit by its name in paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Home {
    Station(String),
    Pass { domain: String, pass: String },
    Domain(String),
    Wheel,
}

/// An insight that has a home.
#[derive(Debug, Clone)]
pub struct Insight {
    pub id: String,
    pub record: Record,
    pub home: Home,
    /// The address of its home's page.
    pub page: String,
}

/// Every insight, by `on` and then by id.
pub type Insights = Vec<Insight>;

/// Gives each record `load` read its home. One that is not of its form, that
/// names a casting it may not, or that can have no home, is refused and left
/// out. The problems `load` found come first. `origin` is the site's own,
/// which no link of a record's texts spells out.
#[must_use]
pub fn check(
    loaded: (BTreeMap<String, Record>, Vec<String>),
    parts: &[Part],
    entries: &[(Entry, Option<Face>)],
    origin: &str,
) -> (Insights, Vec<String>) {
    let (records, mut problems) = loaded;
    let stands = stands(parts);
    // Each face that a published entry owns, and whether it has Field notes.
    let faces: BTreeMap<&str, bool> = entries
        .iter()
        .filter_map(|(entry, _)| {
            let noted = entry.shown().any(|(label, _)| *label == "Field notes");
            entry.face().map(|face| (face, noted))
        })
        .collect();
    // Without the faces apart, whose order says nothing here.
    let order = source::wheel_order(parts, None);
    let mut insights = Insights::new();
    for (id, record) in records {
        let at = format!("site/insights/{id}.toml");
        let before = problems.len();
        form(&at, &record, origin, &mut problems);
        castings(&at, &record, &faces, &order, &mut problems);
        match home(&record.about, &stands) {
            Ok((home, page)) if problems.len() == before => insights.push(Insight {
                id,
                record,
                home,
                page,
            }),
            Ok(_) => {}
            Err(why) => problems.push(format!("{at}: {why}")),
        }
    }
    // The records come by id, which a stable sort keeps within a day.
    insights.sort_by_key(|insight| insight.record.on);
    (insights, problems)
}

/// Refuses, each by its key, what a record's standing does not let it hold
/// or leave out, a day with a time, and a text of another form.
fn form(at: &str, record: &Record, origin: &str, problems: &mut Vec<String>) {
    if check::date(&record.on).is_none() {
        problems.push(format!("{at}: on: must be a date with no time"));
    }
    // What a record that stands holds, and one that did not hold does not.
    let standing = [
        ("statement", record.statement.is_some()),
        ("text", record.text.is_some()),
        ("rests", record.rests.is_some()),
        ("test", record.test.is_some()),
    ];
    if let Some(not_held) = &record.not_held {
        let besides = [
            ("reworded_after", record.reworded_after.is_some()),
            ("borne_out", !record.borne_out.is_empty()),
        ];
        for (key, held) in standing.into_iter().chain(besides) {
            if held {
                problems.push(format!("{at}: {key}: a record that did not hold has none"));
            }
        }
        let at = format!("{at}: not_held.text");
        prose(&at, &not_held.text, 60, Shape::Paragraph, origin, problems);
        return;
    }
    for (key, held) in standing {
        if !held {
            problems.push(format!("{at}: {key}: a record that stands must have it"));
        }
    }
    if record.rests.as_ref().is_some_and(Vec::is_empty) {
        problems.push(format!("{at}: rests: must name a casting"));
    }
    if let Some(statement) = &record.statement {
        destination::validate(&format!("{at}: statement"), statement, Some(160), problems);
    }
    if let Some(text) = &record.text {
        let at = format!("{at}: text");
        prose(&at, text, 120, Shape::Free, origin, problems);
    }
    if let Some(test) = &record.test {
        let at = format!("{at}: test");
        prose(&at, test, 40, Shape::Paragraph, origin, problems);
    }
}

/// Refuses, each by its key, a name that no published entry owns a face by, a
/// casting that cannot bear the words out, and a wear of a face with no Field
/// notes.
fn castings(
    at: &str,
    record: &Record,
    faces: &BTreeMap<&str, bool>,
    order: &BTreeMap<&str, (u32, usize)>,
    problems: &mut Vec<String>,
) {
    let rests = record.rests.as_deref().unwrap_or_default();
    let against = record.not_held.iter().filter_map(|n| n.against.as_ref());
    let bearing = record
        .borne_out
        .iter()
        .map(|casting| ("borne_out", casting))
        .chain(against.map(|casting| ("not_held.against", casting)));
    let named = rests
        .iter()
        .map(|face| ("rests", face))
        .chain([("raised", &record.raised)])
        .chain(record.reworded_after.iter().map(|f| ("reworded_after", f)))
        .chain(bearing.clone().map(|(key, casting)| (key, &casting.by)));
    for (key, face) in named {
        if !faces.contains_key(face.as_str()) {
            problems.push(format!("{at}: {key}: no published entry's face is {face}"));
        }
    }
    for (i, face) in rests.iter().enumerate() {
        if rests[..i].contains(face) {
            problems.push(format!("{at}: rests: names {face} twice"));
        }
    }
    for (i, Casting { by, .. }) in record.borne_out.iter().enumerate() {
        // Castings have an order here only where they share a station.
        let before = |other: &String| {
            matches!(
                (order.get(by.as_str()), order.get(other.as_str())),
                (Some(a), Some(b)) if a.0 == b.0 && a.1 < b.1
            )
        };
        let why = if rests.contains(by) {
            "is among those the words rest on"
        } else if *by == record.raised {
            "raised it"
        } else if record.reworded_after.as_ref() == Some(by) {
            "is the one it was reworded after"
        } else if record.borne_out[..i].iter().any(|c| c.by == *by) {
            "is named twice"
        } else if before(&record.raised) {
            "was cast at its station before the one that raised it"
        } else if record.reworded_after.as_ref().is_some_and(before) {
            "was cast at its station before the one it was reworded after"
        } else {
            continue;
        };
        problems.push(format!("{at}: borne_out: {by} {why}"));
    }
    for (key, casting) in bearing {
        if casting.how == How::Wear && faces.get(casting.by.as_str()) == Some(&false) {
            let by = &casting.by;
            problems.push(format!(
                "{at}: {key}: a wear of {by}, whose entry has no Field notes"
            ));
        }
    }
}

/// How many paragraphs a text may have.
#[derive(PartialEq, Eq)]
enum Shape {
    Free,
    Paragraph,
}

/// What a record's text may hold, as a message says it.
const HELD: &str = "paragraphs of words, emphasis, and links written [words](address)";

/// One of a record's Markdown texts as the check reads it and a section tells
/// it: each line ending, which to Markdown may be a carriage return, a line
/// feed, or both, as a line feed, and without the blank lines that open it and
/// the space that ends it. Space is Markdown's alone, so a no-break space stays
/// as prose, and the first line keeps its indentation, which can make code of
/// it.
pub(crate) fn as_read(text: &str) -> String {
    const SPACE: [char; 3] = [' ', '\t', '\n'];
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = text.trim_end_matches(SPACE);
    let opening = text.len() - text.trim_start_matches(SPACE).len();
    text[text[..opening].rfind('\n').map_or(0, |end| end + 1)..].to_owned()
}

/// Holds one of a record's Markdown texts to its form, which the page and its
/// twin tell alike: one to `limit` words in paragraphs, with emphasis and
/// links, and nothing else.
fn prose(
    at: &str,
    text: &str,
    limit: usize,
    shape: Shape,
    origin: &str,
    problems: &mut Vec<String>,
) {
    let words = text.split_whitespace().count();
    let problem = if words == 0 || words > limit {
        Some(format!("must have from 1 to {limit} words"))
    } else {
        other_than_prose(&as_read(text), shape, origin)
    };
    if let Some(problem) = problem {
        problems.push(format!("{at}: {problem}"));
    }
}

/// The first thing in `text` that its form does not allow.
fn other_than_prose(text: &str, shape: Shape, origin: &str) -> Option<String> {
    let parser = Parser::new_ext(text, Options::empty());
    // A definition leaves a text without an event.
    if parser.reference_definitions().iter().next().is_some() {
        return Some(format!(
            "holds a definition, [label]: address, and may hold {HELD}"
        ));
    }
    let mut paragraphs = 0;
    // The open link's source, until a word to see it by has come.
    let mut unworded = None;
    for (event, range) in parser.into_offset_iter() {
        let other = match event {
            Event::Start(Tag::Paragraph) => {
                paragraphs += 1;
                continue;
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                // The one comparison shuts out every other form of link.
                let source = &text[range];
                if !source.starts_with('[') || !source.ends_with(&format!("]({dest_url})")) {
                    return Some(format!(
                        "holds the link {source}, and a link is written [words](address)"
                    ));
                }
                if !is_address(&dest_url, origin) {
                    return Some(format!(
                        "links to {dest_url}; a link leads to a page of the site by its path, \
                         as /method/ or /glossary/#a-term, or to an outside source at its \
                         https address"
                    ));
                }
                unworded = Some(source);
                continue;
            }
            Event::Text(words) => {
                if words.chars().any(char::is_alphanumeric) {
                    unworded = None;
                }
                continue;
            }
            Event::End(TagEnd::Link) => match unworded {
                Some(source) => {
                    return Some(format!(
                        "holds the link {source}, and a link has words between its brackets"
                    ));
                }
                None => continue,
            },
            Event::Start(Tag::Emphasis | Tag::Strong)
            | Event::End(TagEnd::Paragraph | TagEnd::Emphasis | TagEnd::Strong)
            | Event::SoftBreak => continue,
            Event::Start(Tag::Heading { .. }) => "a heading",
            Event::Start(Tag::List(_)) => "a list",
            Event::Start(Tag::BlockQuote(_)) => "a quotation",
            Event::Start(Tag::CodeBlock(_)) | Event::Code(_) => "code",
            Event::Start(Tag::HtmlBlock) | Event::Html(_) | Event::InlineHtml(_) => "HTML",
            Event::Start(Tag::Image { .. }) => "an image",
            Event::HardBreak => "a forced line break",
            Event::Rule => "a rule",
            _ => "other markup",
        };
        return Some(format!("holds {other}, and may hold {HELD}"));
    }
    (shape == Shape::Paragraph && paragraphs > 1)
        .then(|| format!("has {paragraphs} paragraphs, and may have one"))
}

/// Whether a text may link to `to`: a page of the site by its path from the
/// root, which has no query and ends in `/` before any fragment, or an outside
/// source at its `https` address.
fn is_address(to: &str, origin: &str) -> bool {
    if to.starts_with('/') {
        let path = to.split_once('#').map_or(to, |(path, _)| path);
        return markdown::safe(to) && path.ends_with('/') && !path.contains('?');
    }
    // `Url` passes over more slashes, and so takes `https:///a` for the host
    // `a`.
    let whole = to
        .strip_prefix("https://")
        .is_some_and(|rest| !rest.starts_with(['/', '\\']));
    let own = Url::parse(origin).ok().map(|url| url.origin());
    whole && Url::parse(to).is_ok_and(|url| Some(url.origin()) != own)
}

/// Where one station stands in the Map.
struct Stand<'a> {
    part: &'a Part,
    /// Its pass's anchor.
    pass: String,
    /// Its own page's address, where it has one.
    page: Option<String>,
}

/// Every station by its slug, which no two share.
fn stands(parts: &[Part]) -> BTreeMap<String, Stand<'_>> {
    let mut stands = BTreeMap::new();
    for part in parts {
        for pass in &part.facts.passes {
            for station in &pass.stations {
                stands.insert(
                    station.slug(),
                    Stand {
                        part,
                        pass: pass.anchor(),
                        page: destination::station_path(station),
                    },
                );
            }
        }
    }
    stands
}

/// The home of an insight about these stations and its page's address, or
/// why it can have none.
fn home(about: &[String], stands: &BTreeMap<String, Stand<'_>>) -> Result<(Home, String), String> {
    let mut held = Vec::new();
    for (i, slug) in about.iter().enumerate() {
        if about[..i].contains(slug) {
            return Err(format!("about names {slug} twice"));
        }
        match stands.get(slug) {
            Some(stand) => held.push(stand),
            None => return Err(format!("about: no station has the slug {slug}")),
        }
    }
    match held.as_slice() {
        [] => Err("about names no station".to_owned()),
        [one] => match &one.page {
            Some(page) => Ok((Home::Station(about[0].clone()), page.clone())),
            None => Err(format!(
                "about: {} has no page for the insight to stand on",
                about[0]
            )),
        },
        [first, rest @ ..] => {
            if rest.iter().any(|s| s.part.slug != first.part.slug) {
                return Ok((Home::Wheel, "/wheel/".to_owned()));
            }
            let domain = first.part.slug.clone();
            let home = if rest.iter().all(|s| s.pass == first.pass) {
                Home::Pass {
                    domain,
                    pass: first.pass.clone(),
                }
            } else {
                Home::Domain(domain)
            };
            Ok((home, destination::part_path(first.part)))
        }
    }
}

/// Reads every file of `site/insights/`: the records by id, and the problems
/// of the files that cannot be read. Such a file is left out.
#[must_use]
pub fn load(root: &Path) -> (BTreeMap<String, Record>, Vec<String>) {
    let mut records = BTreeMap::new();
    let mut problems = Vec::new();
    let files = match source::listing(&root.join("site/insights")) {
        Ok(files) => files,
        Err(e) => return (records, vec![e]),
    };
    for (name, path) in files {
        let at = format!("site/insights/{name}");
        let Some(id) = name.strip_suffix(".toml").filter(|id| is_id(id)) else {
            problems.push(format!(
                "{at}: not named <id>.toml, its id lower-case words joined by hyphens, with no digit"
            ));
            continue;
        };
        match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| toml::from_str(&t).map_err(|e| source::one_line(&e.to_string())))
        {
            Ok(record) => {
                records.insert(id.to_string(), record);
            }
            Err(e) => problems.push(format!("{at}: {e}")),
        }
    }
    (records, problems)
}

/// Lower-case words joined by single hyphens, with no digit.
fn is_id(id: &str) -> bool {
    id.split('-')
        .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// What every made-up record holds.
    const OPEN: &str = "about = [\"alder\", \"birch\"]\nraised = \"brine\"\non = 2027-01-10\n";

    /// What a record that stands holds besides.
    const STANDS: &str = "statement = \"Alder and Birch keep one horizon.\"\n\
        text = \"Ember and Brine set it at one height.\"\n\
        rests = [\"ember\", \"brine\"]\n\
        test = \"A third face that sets it elsewhere.\"\n";

    /// A tree holding `files` under `site/insights/`.
    fn tree(files: &[(&str, String)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("site/insights");
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            fs::write(dir.join(name), text).unwrap();
        }
        root
    }

    /// Asserts that each file of `files`, given in the order of their names,
    /// is left out with one problem that names it.
    fn refused(files: &[(&str, String)]) {
        let (records, problems) = load(tree(files).path());
        assert!(records.is_empty());
        assert_eq!(problems.len(), files.len(), "{problems:#?}");
        for ((name, _), problem) in files.iter().zip(&problems) {
            let at = format!("site/insights/{name}: ");
            assert!(problem.starts_with(&at), "{problem}");
        }
    }

    #[test]
    fn a_standing_follows_from_what_the_record_holds() {
        let root = tree(&[
            ("untested.toml", format!("{OPEN}{STANDS}")),
            (
                "held-once-reworded.toml",
                format!(
                    "{OPEN}{STANDS}reworded_after = \"ember\"\n\
                     borne_out = [{{ by = \"lantern\", how = \"making\" }}]\n"
                ),
            ),
            (
                "not-held.toml",
                format!("{OPEN}[not_held]\ntext = \"A horizon was proposed.\"\n"),
            ),
            (
                "not-held-against.toml",
                format!(
                    "{OPEN}[not_held]\ntext = \"A horizon was proposed.\"\n\
                     against = {{ by = \"lantern\", how = \"wear\" }}\n"
                ),
            ),
        ]);
        let (records, problems) = load(root.path());
        assert_eq!(problems, Vec::<String>::new());
        let standings: Vec<(&str, Standing)> = records
            .iter()
            .map(|(id, record)| (id.as_str(), record.standing()))
            .collect();
        assert_eq!(
            standings,
            [
                ("held-once-reworded", Standing::Held),
                ("not-held", Standing::NotHeld),
                ("not-held-against", Standing::NotHeld),
                ("untested", Standing::Untested),
            ]
        );
    }

    #[test]
    fn a_record_of_another_form_is_refused() {
        refused(&[
            (
                "key-in-a-casting.toml",
                format!(
                    "{OPEN}{STANDS}\
                     borne_out = [{{ by = \"lantern\", how = \"making\", at = 1 }}]\n"
                ),
            ),
            (
                "key-in-not-held.toml",
                format!("{OPEN}[not_held]\ntext = \"Proposed.\"\nwhy = \"x\"\n"),
            ),
            ("key.toml", format!("{OPEN}{STANDS}scope = \"wheel\"\n")),
            (
                "no-how.toml",
                format!("{OPEN}{STANDS}borne_out = [{{ by = \"lantern\" }}]\n"),
            ),
            (
                "other-how.toml",
                format!("{OPEN}{STANDS}borne_out = [{{ by = \"lantern\", how = \"talk\" }}]\n"),
            ),
        ]);
    }

    #[test]
    fn a_file_is_named_by_words_joined_by_hyphens() {
        let sound = format!("{OPEN}{STANDS}");
        let names = [
            "-horizon.toml",
            ".toml",
            "Horizon.toml",
            "horizon",
            "horizon-.toml",
            "horizon.md",
            "horizon2.toml",
            "low horizon.toml",
            "low--horizon.toml",
            "low_horizon.toml",
        ];
        refused(&names.map(|name| (name, sound.clone())));
    }

    #[test]
    fn a_tree_without_the_folder_has_no_insight() {
        let root = tempfile::tempdir().unwrap();
        let (records, problems) = load(root.path());
        assert!(records.is_empty());
        assert_eq!(problems, Vec::<String>::new());
    }
}
