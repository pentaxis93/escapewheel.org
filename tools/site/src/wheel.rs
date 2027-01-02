//! The Wheel's architecture, `site/wheel/`: a file `<number>-<name>.toml` for
//! each part, the Hub first and then the Quarters, with its telling beside it;
//! the layers that the Quarters are worked out in; and the faces that no
//! station has.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::claim::Claim;
use crate::entry::Entry;
use crate::text::{anchor, https, is_slug, worded};
use crate::tree::Tree;

const DIR: &str = "site/wheel";
const LAYERS: &str = "layers.toml";
const APART: &str = "apart.toml";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    #[serde(skip)]
    pub number: u32,
    /// Its name in an address, as `hub`.
    #[serde(skip)]
    pub slug: String,
    /// Where it stands in the Wheel, as `The Hub` or `Quarter I`.
    pub label: String,
    pub name: String,
    pub element: Option<String>,
    /// Its hour, as `Dawn`.
    pub hour: Option<String>,
    pub theme: String,
    /// Its compact phrase, in plain language.
    pub line: Option<String>,
    /// What stands in it before its passes are worked out.
    #[serde(default, rename = "seed")]
    pub seeds: Vec<Seed>,
    #[serde(default, rename = "pass")]
    pub passes: Vec<Pass>,
    #[serde(default, rename = "claim")]
    pub claims: Vec<Claim>,
    /// Its telling, in Markdown.
    #[serde(skip)]
    pub telling: String,
}

/// An anchor seed, which is no station and has no number.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub name: String,
    pub line: Option<String>,
    /// The passage its line draws on.
    pub source: Option<SeedSource>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSource {
    pub cite: String,
    pub url: String,
}

/// One tradition's stations, in its own sequence.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pass {
    /// Its heading, as `Pass 2 · Alchemy`.
    pub name: String,
    /// Whether it is the Hub's opening group, before every tradition.
    #[serde(default)]
    pub apex: bool,
    pub tradition: Option<String>,
    /// Its opening line, in Markdown.
    pub text: Option<String>,
    /// The glossary's names for what it does.
    #[serde(default)]
    pub operations: Vec<String>,
    /// What a card names under a station's name, `{}` standing for that name,
    /// as `Alchemy · {}` or `{} vāyu`.
    pub sign: Option<String>,
    #[serde(default, rename = "station")]
    pub stations: Vec<Station>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    /// Its place in the Map, from 0, which moves with the Map.
    #[serde(skip)]
    pub number: u32,
    pub name: String,
    /// Its address, where its name's would be another station's.
    slug: Option<String>,
    /// What its card names under its name, in place of its pass's sign.
    pub sign: Option<String>,
    /// What it holds, in the ledger and on the pages of its workings.
    pub line: Option<String>,
    /// What it is, on its own page and its card.
    pub caption: Option<String>,
    /// Its account, in Markdown, which gives it a page.
    pub text: Option<String>,
    /// The faces cast here, the first cast first.
    #[serde(default)]
    pub faces: Vec<String>,
    #[serde(default, rename = "claim")]
    pub claims: Vec<Claim>,
}

/// The layers every Quarter is worked out in.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layers {
    pub title: String,
    /// What stands under the title, in Markdown.
    pub text: Option<String>,
    /// What stands with them while a Quarter has no pass.
    pub pending: Option<String>,
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    pub line: String,
}

/// The faces that have no station yet (the operator's decision of 2 December
/// 2026). The site says of each where it was cast, and that its station is not
/// known, and no more.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    #[serde(default)]
    pub heading: String,
    #[serde(default, rename = "face")]
    pub faces: Vec<ApartFace>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApartFace {
    pub face: String,
    /// The station it was cast at, by its slug.
    pub cast_at: String,
    /// What stands where a station's line would.
    pub line: String,
    /// What the Wheel's page says of it, in Markdown.
    pub text: String,
    /// The note under its entry's head, in Markdown.
    pub note: String,
}

impl Part {
    #[must_use]
    pub fn file(&self) -> String {
        format!("{DIR}/{}-{}.toml", self.number, self.slug)
    }

    #[must_use]
    pub fn path(&self) -> String {
        format!("/wheel/{}/", self.slug)
    }

    /// Whether it is the Wheel's center, which the other parts stand round.
    #[must_use]
    pub fn center(&self) -> bool {
        self.number == 0
    }

    /// Its element and its hour, as `Air · Dawn`.
    #[must_use]
    pub fn aspect(&self) -> Option<String> {
        let held = self.element.iter().chain(&self.hour);
        let held: Vec<&str> = held.map(String::as_str).collect();
        (!held.is_empty()).then(|| held.join(" · "))
    }

    pub fn stations(&self) -> impl Iterator<Item = &Station> {
        self.passes.iter().flat_map(|pass| &pass.stations)
    }
}

impl Pass {
    /// Its address on its part's page.
    #[must_use]
    pub fn anchor(&self) -> String {
        anchor(&self.name)
    }

    /// Its short name, as `Pass 2`.
    #[must_use]
    pub fn short(&self) -> &str {
        self.name.split(" · ").next().unwrap_or(&self.name)
    }
}

impl Station {
    #[must_use]
    pub fn slug(&self) -> String {
        self.slug.clone().unwrap_or_else(|| anchor(&self.name))
    }

    /// Its own page, where it has one.
    #[must_use]
    pub fn page(&self) -> Option<String> {
        self.text.as_ref()?;
        Some(format!("/wheel/stations/{}/", self.slug()))
    }

    /// What it is, in a line.
    #[must_use]
    pub fn compact(&self) -> &str {
        self.caption
            .as_ref()
            .or(self.line.as_ref())
            .map_or("", String::as_str)
    }
}

/// The parts, in order.
pub fn load(tree: &mut Tree) -> Vec<Part> {
    let names = tree.names(DIR);
    let mut parts: Vec<Part> = Vec::new();
    for name in names
        .iter()
        .filter(|name| ![LAYERS, APART].contains(&name.as_str()))
    {
        let at = format!("{DIR}/{name}");
        let (stem, kind) = name.rsplit_once('.').unwrap_or((name, ""));
        let named = stem.split_once('-').filter(|(_, slug)| is_slug(slug));
        let named = named.and_then(|(number, slug)| Some((number.parse().ok()?, slug)));
        match named {
            Some((number, slug)) if kind == "toml" => {
                let telling = tree.text(&format!("{DIR}/{stem}.md")).unwrap_or_default();
                if let Some(part) = tree.needed_toml::<Part>(&at) {
                    parts.push(Part {
                        number,
                        slug: slug.to_owned(),
                        telling,
                        ..part
                    });
                }
            }
            Some(_) if kind == "md" && names.contains(&format!("{stem}.toml")) => {}
            _ => tree.refuse(
                at,
                "a part is <number>-<name>.toml, with its telling beside it",
            ),
        }
    }
    parts.sort_by_key(|part| part.number);
    if !(0..).zip(&parts).all(|(i, part)| part.number == i) {
        tree.refuse(
            DIR,
            "the parts are numbered from 0, each number once, with no gap",
        );
    }
    let passes = parts.iter_mut().flat_map(|part| &mut part.passes);
    for (number, station) in (0..).zip(passes.flat_map(|pass| &mut pass.stations)) {
        station.number = number;
    }
    let mut slugs = BTreeSet::new();
    for part in &parts {
        check(tree, part);
        for station in part.stations() {
            if !is_slug(&station.slug()) || !slugs.insert(station.slug()) {
                let why = format!(
                    "{} needs a slug of its own, which no other station has",
                    station.name
                );
                tree.refuse(part.file(), why);
            }
        }
    }
    parts
}

fn check(tree: &mut Tree, part: &Part) {
    let at = part.file();
    let fields = [
        ("label", Some(&part.label)),
        ("name", Some(&part.name)),
        ("element", part.element.as_ref()),
        ("hour", part.hour.as_ref()),
        ("theme", Some(&part.theme)),
        ("line", part.line.as_ref()),
    ];
    tree.each_plain(&at, fields);
    tree.markdown(at.replace(".toml", ".md"), &part.telling);
    for seed in &part.seeds {
        let at = format!("{at}: seed {}", seed.name);
        let cite = seed.source.as_ref().map(|source| &source.cite);
        tree.each_plain(
            &at,
            [
                ("name", Some(&seed.name)),
                ("line", seed.line.as_ref()),
                ("cite", cite),
            ],
        );
        if let Some(source) = &seed.source
            && (seed.line.is_none() || !https(&source.url))
        {
            tree.refuse(at, "a source has an https url, and a line that draws on it");
        }
    }
    for pass in &part.passes {
        let at = format!("{at}: {}", pass.name);
        tree.each_plain(
            &at,
            [
                ("name", Some(&pass.name)),
                ("tradition", pass.tradition.as_ref()),
            ],
        );
        sign(tree, &at, pass.sign.as_ref());
        tree.markdown(&at, pass.text.as_deref().unwrap_or_default());
        for station in &pass.stations {
            let at = format!("{at}: {}", station.name);
            let (line, caption) = (station.line.as_ref(), station.caption.as_ref());
            tree.each_plain(
                &at,
                [
                    ("name", Some(&station.name)),
                    ("line", line),
                    ("caption", caption),
                ],
            );
            sign(tree, &at, station.sign.as_ref());
            station.check(tree, &at);
        }
    }
}

fn sign(tree: &mut Tree, at: &str, sign: Option<&String>) {
    tree.each_plain(at, [("sign", sign)]);
    if sign.is_some_and(|sign| sign.matches("{}").count() > 1) {
        tree.refuse(at, "its sign names a station once");
    }
}

pub fn layers(tree: &mut Tree) -> Option<Layers> {
    let at = format!("{DIR}/{LAYERS}");
    let layers: Layers = tree.toml(&at)?;
    tree.each_plain(
        &at,
        [
            ("title", Some(&layers.title)),
            ("pending", layers.pending.as_ref()),
        ],
    );
    tree.markdown(&at, layers.text.as_deref().unwrap_or_default());
    for layer in &layers.layers {
        tree.each_plain(
            &at,
            [("name", Some(&layer.name)), ("line", Some(&layer.line))],
        );
    }
    Some(layers)
}

pub fn apart(tree: &mut Tree) -> Apart {
    let at = format!("{DIR}/{APART}");
    let apart: Apart = tree.toml(&at).unwrap_or_default();
    if !apart.faces.is_empty() {
        tree.each_plain(&at, [("heading", Some(&apart.heading))]);
    }
    for face in &apart.faces {
        let at = format!("{at}: {}", face.face);
        tree.each_plain(&at, [("line", Some(&face.line))]);
        for text in [&face.text, &face.note] {
            tree.markdown(&at, text);
            if !worded(text) {
                tree.refuse(&at, "its text and its note each say something");
            }
        }
    }
    apart
}

/// Every face the Wheel lists, in its order: the stations' and then those that
/// stand apart.
#[must_use]
pub fn faces<'a>(parts: &'a [Part], apart: &'a Apart) -> Vec<&'a str> {
    let stationed = parts
        .iter()
        .flat_map(Part::stations)
        .flat_map(|station| &station.faces);
    let apart = apart.faces.iter().map(|face| &face.face);
    stationed.chain(apart).map(String::as_str).collect()
}

/// Holds the Wheel's lists and the entries to each other: each face that an
/// entry made is listed once, and a station's in the order they were cast.
pub fn places(tree: &mut Tree, parts: &[Part], apart: &Apart, entries: &[Entry]) {
    let made = entries
        .iter()
        .filter_map(|entry| Some((entry.face()?, entry)));
    let made: BTreeMap<&str, &Entry> = made.collect();
    let faces = faces(parts, apart);
    tree.each_once(DIR, &faces, |face| made.contains_key(face));
    for (face, entry) in &made {
        if !faces.contains(face) {
            tree.refuse(
                entry.file(),
                format!("no station and no {APART} in {DIR} names its face"),
            );
        }
    }
    for part in parts {
        for station in part.stations() {
            let cast = station
                .faces
                .iter()
                .filter_map(|face| made.get(face.as_str()));
            if !cast.map(|entry| entry.thread).is_sorted() {
                let why = format!(
                    "{} lists its faces in the order they were cast",
                    station.name
                );
                tree.refuse(part.file(), why);
            }
        }
    }
    for face in &apart.faces {
        let mut stations = parts.iter().flat_map(Part::stations);
        if !stations.any(|station| station.slug() == face.cast_at) {
            let why = format!(
                "{} was cast at {}, which is no station",
                face.face, face.cast_at
            );
            tree.refuse(format_args!("{DIR}/{APART}"), why);
        }
    }
}
