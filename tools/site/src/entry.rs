//! The Wheel's workings, each a directory under `entries/`: `entry.toml`, and
//! beside it a file for each section the working has.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use toml::value::Datetime;

use crate::claim::Claim;
use crate::face::{self, Face};
use crate::markdown;
use crate::song::CEILING;
use crate::tags::{self, FACETS, Facet, faceted};
use crate::text::{directory_name, is_hex, is_slug, worded};
use crate::tree::Tree;
use crate::wheel::{self, Apart, ApartFace, Part};

/// The sections a working may have, in the order a page tells them: the stem
/// of each one's file, which is its address on the page, and its label.
pub const SECTIONS: [(&str, &str); 6] = [
    ("function", "Function and role"),
    ("synthesis", "Operational synthesis"),
    ("formulation", "Formulation"),
    (RECORD, "Morphology"),
    ("reflections", "Reflections"),
    (NOTES, "Field notes"),
];

/// The record of a working's making, which the craft reads from the repository
/// and no page shows (the operator's decision of 2026-12-16).
const RECORD: &str = "crafting";

/// What its wear has shown.
pub const NOTES: &str = "field-notes";

/// The lyrics of its song, beside its sections.
const LYRICS: &str = "song";

/// The last working of the first sequence, by its number in the Thread.
pub const FIRST_SEQUENCE_END: u16 = 30;

/// A working: one with a face, or a song cast for a face that was closed
/// without one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Its directory, which is its address: its face's, or its name's.
    #[serde(skip)]
    pub slug: String,
    /// Its number in the Thread, the count of the workings cast up to it, from
    /// 1. It never changes.
    pub thread: u16,
    pub name: String,
    /// What it is, in a line.
    pub line: String,
    face: Option<String>,
    /// The face that its song answers, which another entry published.
    answers: Option<String>,
    pub published: Datetime,
    /// The day its text or tags were last corrected.
    pub corrected: Option<Datetime>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub song: Option<Song>,
    #[serde(default, rename = "claim")]
    pub claims: Vec<Claim>,
    /// The sections it has, by their addresses.
    #[serde(skip)]
    sections: BTreeMap<&'static str, String>,
    #[serde(skip)]
    pub lyrics: Option<String>,
    /// The face it made, once its code is kept.
    #[serde(skip)]
    pub kept: Option<Face>,
    /// What `apart.toml` says of the face that pictures it, where no station
    /// has that face.
    #[serde(skip)]
    pub apart: Option<ApartFace>,
    /// The entry it answers.
    #[serde(skip)]
    pub answered: Option<Box<Entry>>,
}

/// A song, its audio named by its bytes. The file is never in the repository.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Song {
    pub title: String,
    pub style: Option<String>,
    pub credit: Option<String>,
    pub sha256: String,
    /// Its file's size.
    pub bytes: u64,
}

impl Entry {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/entries/{}/", self.slug)
    }

    #[must_use]
    pub fn file(&self) -> String {
        format!("entries/{}/entry.toml", self.slug)
    }

    /// The face it made. A working that answers made none.
    #[must_use]
    pub fn face(&self) -> Option<&str> {
        self.face.as_deref()
    }

    /// The face that pictures it and gives it its place in the Wheel: its own,
    /// or the one it answers.
    #[must_use]
    pub fn pictured(&self) -> &str {
        self.answers.as_deref().unwrap_or(&self.slug)
    }

    /// That face's code, where it is kept.
    #[must_use]
    pub fn dial(&self) -> Option<&Face> {
        self.answered.as_deref().unwrap_or(self).kept.as_ref()
    }

    /// The line it stands under where no station has its face. The record's own
    /// line tells of the face.
    #[must_use]
    pub fn apart_line(&self) -> Option<&str> {
        let apart = self.apart.as_ref()?;
        Some(if self.answers.is_some() {
            &self.line
        } else {
            &apart.line
        })
    }

    #[must_use]
    pub fn section(&self, id: &str) -> Option<&str> {
        self.sections.get(id).map(String::as_str)
    }

    /// What a page tells of it, in order: each section's address, label, and
    /// text, the Formulation without the statement that opens it.
    pub fn told(&self) -> impl Iterator<Item = (&'static str, &'static str, &str)> {
        let shown = SECTIONS.iter().filter(|(id, _)| *id != RECORD);
        shown.filter_map(|&(id, label)| {
            let text = self.section(id)?;
            let text = match id {
                "formulation" => parted(text).1,
                _ => text,
            };
            (!text.is_empty()).then_some((id, label, text))
        })
    }

    /// Its statement of intent, in Markdown: the block quote that opens its
    /// Formulation, or that of the working it answers.
    #[must_use]
    pub fn statement(&self) -> Option<&str> {
        parted(
            self.answered
                .as_deref()
                .unwrap_or(self)
                .section("formulation")?,
        )
        .0
    }

    /// Its tags by facet, in the facets' order.
    #[must_use]
    pub fn facets(&self) -> Vec<(&'static Facet, Vec<&str>)> {
        let of = |facet: &'static Facet| {
            let tags = self.tags.iter().filter_map(|tag| faceted(tag));
            let values = tags.filter(|(of, _)| *of == facet).map(|(_, value)| value);
            (facet, values.collect::<Vec<_>>())
        };
        FACETS
            .iter()
            .map(of)
            .filter(|(_, values)| !values.is_empty())
            .collect()
    }

    /// Whether it was cast in the first sequence.
    #[must_use]
    pub fn in_first_sequence(&self) -> bool {
        self.thread <= FIRST_SEQUENCE_END
    }
}

/// The block quote that opens a Formulation, and what follows it.
fn parted(text: &str) -> (Option<&str>, &str) {
    let statement = markdown::opening_quote(text);
    let rest = statement.and_then(|quote| text.split_once(quote));
    (statement, rest.map_or(text, |(_, rest)| rest).trim())
}

/// The entries, in the Wheel's order, each working that answers after the one
/// it answers. `parted` says whether the first sequence has its page.
pub fn load(tree: &mut Tree, parts: &[Part], apart: &Apart, parted: bool) -> Vec<Entry> {
    let slugs = tree.names("entries");
    let mut entries: Vec<Entry> = slugs.iter().filter_map(|slug| read(tree, slug)).collect();
    let faces = wheel::faces(parts, apart);
    let place = |face: &str| faces.iter().position(|listed| *listed == face);
    entries.sort_by_key(|entry| {
        let place = place(entry.pictured()).unwrap_or(usize::MAX);
        (place, entry.answers.is_some(), entry.thread)
    });
    for entry in &mut entries {
        let mut lone = apart.faces.iter();
        entry.apart = lone.find(|face| face.face == entry.pictured()).cloned();
    }
    for i in 0..entries.len() {
        entries[i].answered = answered(tree, &entries[i], &entries);
    }
    numbered(tree, &entries, parted);
    wheel::places(tree, parts, apart, &entries);
    entries
}

pub fn read(tree: &mut Tree, slug: &str) -> Option<Entry> {
    let dir = format!("entries/{slug}");
    let mut files = tree.files(&dir);
    let at = format!("{dir}/entry.toml");
    files.remove(&at);
    let mut entry: Entry = tree.needed_toml(&at)?;
    entry.slug = slug.to_owned();
    let named = match (&entry.face, &entry.answers) {
        (Some(face), None) => face.clone(),
        (None, Some(_)) => directory_name(&entry.name),
        _ => {
            tree.refuse(&at, "it holds one of face and answers");
            return None;
        }
    };
    if slug != named || !is_slug(slug) {
        tree.refuse(
            &dir,
            format!("it takes the name of its face, or of a song its own, {named}"),
        );
    }
    tree.each_plain(
        &at,
        [("name", Some(&entry.name)), ("line", Some(&entry.line))],
    );
    tree.days(&at, [&entry.published].into_iter().chain(&entry.corrected));
    tags::check(tree, &entry);
    let mut take = |tree: &mut Tree, stem: &str| {
        let file = format!("{dir}/{stem}.md");
        files.remove(&file).then(|| tree.needed(&file)).flatten()
    };
    for (id, _) in SECTIONS {
        if let Some(text) = take(tree, id) {
            if id != RECORD {
                tree.markdown(format_args!("{dir}/{id}.md"), &text);
            }
            entry.sections.insert(id, text);
        }
    }
    for (id, _, text) in entry.told().filter(|(id, ..)| *id != NOTES) {
        tree.sourced(format_args!("{dir}/{id}.md"), text);
    }
    entry.lyrics = take(tree, LYRICS);
    for file in files {
        tree.refuse(
            file,
            "it is no file of an entry, and a song's audio is kept on its host alone",
        );
    }
    song(tree, &dir, &entry);
    if entry.face.is_some() && tree.root.join("faces").join(slug).is_dir() {
        entry.kept = face::load(tree, slug, &entry.name);
    }
    Some(entry)
}

fn song(tree: &mut Tree, dir: &str, entry: &Entry) {
    if let Some(lyrics) = &entry.lyrics {
        let at = format!("{dir}/{LYRICS}.md");
        tree.markdown(&at, lyrics);
        if entry.song.is_none() || !worded(&markdown::first_paragraph(lyrics)) {
            tree.refuse(
                at,
                "lyrics give a song's words, or a wordless vocalise, beside its [song]",
            );
        }
    }
    if let Some(song) = &entry.song {
        let at = format!("{}: song", entry.file());
        let (style, credit) = (song.style.as_ref(), song.credit.as_ref());
        tree.each_plain(
            &at,
            [
                ("title", Some(&song.title)),
                ("style", style),
                ("credit", credit),
            ],
        );
        if !is_hex(&song.sha256, 64) || song.bytes == 0 || song.bytes > CEILING {
            let why = "its sha256 is its file's, in lowercase hex, and its bytes the file's size, at most 20 MiB";
            tree.refuse(at, why);
        }
    }
}

/// The entry that `entry` answers: one whose face was closed without a song.
/// What a song is for is said on that entry's page.
fn answered(tree: &mut Tree, entry: &Entry, entries: &[Entry]) -> Option<Box<Entry>> {
    let face = entry.answers.as_ref()?;
    let at = entry.file();
    if entry
        .sections
        .keys()
        .any(|id| ![RECORD, NOTES].contains(id))
    {
        let why = format!("a working that answers holds {RECORD}.md and {NOTES}.md alone");
        tree.refuse(&at, why);
    }
    if entry
        .song
        .as_ref()
        .is_none_or(|song| song.title != entry.name)
    {
        tree.refuse(
            &at,
            "a working that answers holds its [song], and goes by its title",
        );
    }
    if tree.root.join("faces").join(&entry.slug).is_dir() {
        tree.refuse(&at, "a face has its name");
    }
    let Some(closed) = entries.iter().find(|other| other.face() == Some(face)) else {
        tree.refuse(at, format!("it answers {face}, which no entry has"));
        return None;
    };
    let answers = entries
        .iter()
        .filter(|other| other.answers.as_ref() == Some(face));
    if closed.song.is_some() || answers.count() > 1 {
        tree.refuse(&at, format!("it answers {face}, which has a song"));
    }
    if entry.thread < closed.thread || entry.published < closed.published {
        tree.refuse(
            at,
            format!(
                "it came no earlier than the working it answers, {}",
                closed.name
            ),
        );
    }
    Some(Box::new(closed.clone()))
}

/// Holds each entry to a number of its own in the Thread. The first sequence
/// has all of its numbers. A later one that no entry has is a working still
/// unpublished, or one that never will be, and is told of.
fn numbered(tree: &mut Tree, entries: &[Entry], parted: bool) {
    let last = entries
        .iter()
        .map(|entry| entry.thread)
        .max()
        .unwrap_or_default();
    let mut free: BTreeSet<u16> = (1..=last).collect();
    for entry in entries {
        if !free.remove(&entry.thread) {
            let why = format!(
                "#{} is another working's, or none: the Thread counts from 1",
                entry.thread
            );
            tree.refuse(entry.file(), why);
        }
    }
    let shown = |free: BTreeSet<u16>| {
        let numbers = free.iter().map(|number| format!("#{number}"));
        numbers.collect::<Vec<_>>().join(", ")
    };
    let later = free.split_off(&if parted { FIRST_SEQUENCE_END + 1 } else { 0 });
    if !free.is_empty() || parted && last < FIRST_SEQUENCE_END {
        tree.refuse(
            "entries",
            format!("the first sequence is not whole: {}", shown(free)),
        );
    }
    if !later.is_empty() {
        let what = format!("no published working is {} of the Thread", shown(later));
        tree.notice("entries", what);
    }
}
