//! The insights of the Wheel's workings: one record to a file in
//! `site/insights/`, with its home worked out from it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use toml::value::Datetime;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::entry::{Entry, NOTES};
use crate::text::is_slug;
use crate::tree::Tree;
use crate::wheel::{Part, Station};

const DIR: &str = "site/insights";

/// What follows the Insights heading where one stands there or is pointed to.
pub const LEAD: &str = "The statements below are the Wheel's own, drawn at the \
     making of the workings named. Each gives what it rests on and what would \
     test it.";

/// What stands over the pointers from a station to the insights that stand
/// elsewhere.
pub const BEYOND: &str = "Insights that reach beyond this station, each told \
     where it stands:";

/// One that stands has every key but the last, though it need not have been
/// reworded or borne out; one that did not hold has the last alone.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Insight {
    /// Its address on its home's page.
    #[serde(skip)]
    pub id: String,
    /// The stations it is about, each by its slug.
    pub about: Vec<String>,
    /// The casting at whose formulation it was raised.
    pub raised: String,
    /// The day it entered the site.
    on: Datetime,
    /// The conclusion, as one sentence.
    #[serde(default)]
    pub statement: String,
    /// The evidence, casting by casting.
    #[serde(default)]
    pub text: String,
    /// The castings its present words rest on.
    #[serde(default)]
    pub rests: Vec<String>,
    /// What a later casting would have to show to go against it.
    #[serde(default)]
    pub test: String,
    /// The casting its words were last changed after.
    pub reworded_after: Option<String>,
    /// The castings that have borne the present words out.
    #[serde(default)]
    pub borne_out: Vec<Casting>,
    pub not_held: Option<NotHeld>,
    /// The address of the smallest unit of the Map that holds every station it
    /// is about: a station's page, a pass on its domain's page, a domain's
    /// page, or the Wheel's.
    #[serde(skip)]
    pub home: String,
}

/// A casting that bears on an insight.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Casting {
    /// Its face.
    pub by: String,
    pub how: How,
}

/// Whether it bears on it in its making or in its wear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Making,
    Wear,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotHeld {
    /// What was proposed and what went against it.
    pub text: String,
    pub against: Option<Casting>,
}

/// The insights, by the day each entered the site and then by id.
pub fn load(tree: &mut Tree, parts: &[Part], entries: &[Entry]) -> Vec<Insight> {
    let mut insights: Vec<Insight> = Vec::new();
    for name in tree.names(DIR) {
        let at = format!("{DIR}/{name}");
        let id = name.strip_suffix(".toml");
        let Some(id) = id.filter(|id| is_slug(id) && !id.contains(char::is_numeric)) else {
            tree.refuse(
                at,
                "an insight is <id>.toml, its id words joined by hyphens, with no digit",
            );
            continue;
        };
        let Some(mut insight) = tree.needed_toml::<Insight>(&at) else {
            continue;
        };
        insight.id = id.to_owned();
        words(tree, &at, &insight);
        castings(tree, &at, &insight, parts, entries);
        if let Some(home) = tree.take(&at, home(&insight.about, parts)) {
            insight.home = home;
            insights.push(insight);
        }
    }
    insights.sort_by_key(|insight| insight.on);
    insights
}

/// Holds an insight to the keys that go with how it stands, and its texts to
/// their form.
fn words(tree: &mut Tree, at: &str, insight: &Insight) {
    let Insight {
        statement,
        text,
        test,
        rests,
        borne_out,
        ..
    } = insight;
    tree.days(at, [&insight.on]);
    let standing = [
        statement.is_empty(),
        text.is_empty(),
        test.is_empty(),
        rests.is_empty(),
    ];
    if let Some(not_held) = &insight.not_held {
        let more = insight.reworded_after.is_some() || !borne_out.is_empty();
        if standing.contains(&false) || more {
            tree.refuse(
                at,
                "one that did not hold has not_held alone beside about, raised, and on",
            );
        }
        prose(tree, format!("{at}: not_held.text"), &not_held.text, 60, 1);
    } else if standing.contains(&true) {
        tree.refuse(
            at,
            "one that stands has a statement, a text, a test, and what it rests on",
        );
    } else {
        tree.line(format_args!("{at}: statement"), statement, 160);
        prose(tree, format!("{at}: text"), text, 120, usize::MAX);
        prose(tree, format!("{at}: test"), test, 40, 1);
    }
}

/// Holds a text to paragraphs of words, emphasis, and links.
fn prose(tree: &mut Tree, at: String, text: &str, words: usize, paragraphs: usize) {
    tree.markdown(&at, text);
    let mut held = 0;
    let plain = Parser::new_ext(text, Options::empty()).all(|event| {
        held += usize::from(event == Event::Start(Tag::Paragraph));
        matches!(
            event,
            Event::Start(Tag::Paragraph | Tag::Emphasis | Tag::Strong | Tag::Link { .. })
                | Event::End(TagEnd::Paragraph | TagEnd::Emphasis | TagEnd::Strong | TagEnd::Link)
                | Event::Text(_)
                | Event::SoftBreak
        )
    });
    if !plain || held == 0 || held > paragraphs || text.split_whitespace().count() > words {
        let count = if paragraphs == 1 {
            "one paragraph"
        } else {
            "paragraphs"
        };
        tree.refuse(
            at,
            format!("it is {count} of words, emphasis, and links, {words} words at most"),
        );
    }
}

/// Holds each casting an insight names to an entry's face, and each that bears
/// its words out to one that came after them.
fn castings(tree: &mut Tree, at: &str, insight: &Insight, parts: &[Part], entries: &[Entry]) {
    let Insight {
        raised,
        rests,
        reworded_after,
        borne_out,
        ..
    } = insight;
    let faces = entries
        .iter()
        .filter_map(|entry| Some((entry.face()?, entry)));
    let faces: BTreeMap<&str, &Entry> = faces.collect();
    let against = insight
        .not_held
        .iter()
        .filter_map(|not_held| not_held.against.as_ref());
    let bearing: Vec<&Casting> = borne_out.iter().chain(against).collect();
    let words: Vec<&String> = [raised].into_iter().chain(reworded_after).collect();
    for face in words
        .iter()
        .copied()
        .chain(bearing.iter().map(|casting| &casting.by))
    {
        if !faces.contains_key(face.as_str()) {
            tree.refuse(at, format!("no published entry's face is {face}"));
        }
    }
    tree.each_once(format_args!("{at}: rests"), rests, |face| {
        faces.contains_key(face)
    });
    // Castings have an order here only where they share a station.
    let before = |one: &String, other: &String| {
        let place = |station: &Station, face| station.faces.iter().position(|f| f == face);
        parts.iter().flat_map(Part::stations).any(|station| {
            let (one, other) = (place(station, one), place(station, other));
            one.is_some() && other.is_some() && one < other
        })
    };
    for (i, Casting { by, .. }) in borne_out.iter().enumerate() {
        let again = borne_out[..i].iter().any(|other| other.by == *by);
        let earlier = words.iter().any(|word| *word == by || before(by, word));
        if again || earlier || rests.contains(by) {
            let why = "a casting bears the words out once, and came after those they are from";
            tree.refuse(at, format!("borne_out: {by}: {why}"));
        }
    }
    for Casting { by, how } in bearing {
        let worn = faces
            .get(by.as_str())
            .is_none_or(|entry| entry.section(NOTES).is_some());
        if *how == How::Wear && !worn {
            tree.refuse(
                at,
                format!("{by} has no Field notes, which would tell of its wear"),
            );
        }
    }
}

/// The home of an insight about these stations, or why it can have none.
fn home(about: &[String], parts: &[Part]) -> Result<String, String> {
    let mut stands = Vec::new();
    for (i, slug) in about.iter().enumerate() {
        let passes = parts
            .iter()
            .flat_map(|part| part.passes.iter().map(move |pass| (part, pass)));
        let mut stations = passes.flat_map(|(part, pass)| {
            pass.stations
                .iter()
                .map(move |station| (part, pass.anchor(), station))
        });
        let stand = stations.find(|(.., station)| station.slug() == *slug);
        let stand = stand.filter(|_| !about[..i].contains(slug));
        stands.push(stand.ok_or_else(|| {
            format!("about names {slug}, which is no station, or is named twice")
        })?);
    }
    let Some((part, pass, station)) = stands.first() else {
        return Err("about names no station".to_owned());
    };
    if stands.len() == 1 {
        let page = station.page();
        return page.ok_or_else(|| format!("{} has no page for it to stand on", station.name));
    }
    Ok(
        if stands.iter().any(|(other, ..)| other.number != part.number) {
            "/wheel/".to_owned()
        } else if stands.iter().any(|(_, other, _)| other != pass) {
            part.path()
        } else {
            format!("{}#{pass}", part.path())
        },
    )
}

/// The fewest words in a row that `crossing` lists.
const RUN: usize = 8;

/// Each run of `RUN` or more words that the file at `record` shares with one
/// of `private`, after that file's path. A run listed stands whole in both
/// files. It advises the reader of a record before it is published, and what
/// it gives holds a private file's words.
pub fn crossing(record: &Path, private: &[impl AsRef<Path>]) -> Result<Vec<String>, String> {
    let read = |path: &Path| {
        fs::read_to_string(path)
            .map(|text| spoken(&text))
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let own = read(record)?;
    let mut listed = Vec::new();
    for path in private {
        let path = path.as_ref();
        let theirs = read(path)?;
        let mut end = 0;
        for at in 0..own.len() {
            // The longest match from here, listed where it passes the last one.
            let matched = |from| {
                let pairs = own[at..].iter().zip(&theirs[from..]);
                pairs.take_while(|(mine, other)| mine == other).count()
            };
            let length = (0..theirs.len()).map(matched).max().unwrap_or(0);
            if length >= RUN && at + length > end {
                end = at + length;
                listed.push(format!("{}: {}", path.display(), own[at..end].join(" ")));
            }
        }
    }
    Ok(listed)
}

/// The words of a file's text, code, and HTML, in lower case and without
/// punctuation.
fn spoken(text: &str) -> Vec<String> {
    let mut plain = String::new();
    for event in Parser::new_ext(text, Options::empty()) {
        match event {
            Event::Text(part) | Event::Code(part) | Event::Html(part) | Event::InlineHtml(part) => {
                plain.push_str(&part)
            }
            // These open and close within a word.
            Event::Start(Tag::Emphasis | Tag::Strong | Tag::Link { .. })
            | Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Link) => {}
            _ => plain.push(' '),
        }
    }
    // So that a word matches however its apostrophe is written.
    plain
        .chars()
        .filter(|&c| !matches!(c, '\'' | '‘' | '’'))
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c))
        // A mark before the first letter belongs to whatever the split took.
        .map(|word| word.trim_start_matches(is_combining_mark))
        .filter(|word| !word.is_empty())
        // And however its accents are encoded, which is settled in lower case:
        // not every letter with a composed small form has a composed capital.
        .map(|word| word.to_lowercase().nfc().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `crossing` lists of a record against one private file, each made
    /// of the text given, and that file's path.
    fn crossed(record: &str, private: &str) -> (Vec<String>, String) {
        let root = tempfile::tempdir().unwrap();
        let from = root.path().join("record.toml");
        let to = root.path().join("private.md");
        fs::write(&from, record).unwrap();
        fs::write(&to, private).unwrap();
        let listed = crossing(&from, std::slice::from_ref(&to)).unwrap();
        (listed, to.display().to_string())
    }

    /// Eight made-up words.
    const SHARED: &str = "the amber heron waits beside a quiet river";

    #[test]
    fn a_run_of_eight_shared_words_is_listed_with_its_file() {
        // Another case, emphasis, and a link.
        let record = "text = \"The *amber* [heron waits](/method/), beside a QUIET river.\"\n";
        let (listed, path) = crossed(record, SHARED);
        assert_eq!(listed, [format!("{path}: {SHARED}")]);
    }

    #[test]
    fn a_run_of_seven_shared_words_is_not_listed() {
        let record = "text = \"Amber heron waits beside a quiet river at dusk.\"\n";
        let (listed, _) = crossed(record, SHARED);
        assert_eq!(listed, Vec::<String>::new());
    }

    #[test]
    fn a_combining_mark_stays_in_its_word_and_makes_none_of_its_own() {
        // q with an acute has no composed form. U+0345 is a mark that counts
        // as a letter. A sign's selector is a mark that is no part of the word
        // set against it.
        assert_eq!(
            spoken("xq\u{301}r \u{345} \u{26a0}\u{fe0f}quiet"),
            ["xq\u{301}r", "quiet"]
        );
    }

    #[test]
    fn a_word_matches_however_its_case_and_accent_are_encoded() {
        // The small j with a caron has a composed form, and the capital none.
        let composed = "the \u{1f0}ota heron waits beside a quiet river";
        let (listed, path) = crossed(&composed.replace('\u{1f0}', "J\u{30c}"), composed);
        assert_eq!(listed, [format!("{path}: {composed}")]);
    }

    #[test]
    fn overlapping_runs_are_one_only_where_both_files_have_them_as_one() {
        let first = "amber birds cross quiet rivers below silver mountain";
        let second = "birds cross quiet rivers below silver mountain peaks";
        let record = format!("{first} peaks");
        let (listed, path) = crossed(&record, &record);
        assert_eq!(listed, [format!("{path}: {record}")]);
        let (listed, path) = crossed(&record, &format!("{second}. {first}."));
        assert_eq!(
            listed,
            [format!("{path}: {first}"), format!("{path}: {second}")]
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named() {
        let root = tempfile::tempdir().unwrap();
        let record = root.path().join("record.toml");
        fs::write(&record, SHARED).unwrap();
        let absent = root.path().join("absent.md");
        let why = crossing(&record, std::slice::from_ref(&absent)).unwrap_err();
        assert!(why.starts_with(&format!("{}: ", absent.display())), "{why}");
    }
}
