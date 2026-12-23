//! Checked descriptions and relationships for the site's destinations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;

use crate::check;
use crate::glossary::LINEAGES;
use crate::library::{Citation, Citer, Rest};
use crate::markdown;
use crate::source::{
    self, Apart, Entry, Face, Layers, Part, Philosophy, Seed, Set, Song, Station, Term,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DestinationId {
    Working(String),
    Station(u32),
    /// A domain slug, including the Hub.
    Quarter(String),
    Philosophy(String),
}

#[derive(Debug)]
pub struct Destination {
    pub title: String,
    pub path: String,
    pub compact: String,
    pub summary: String,
    pub concepts: Vec<TermReference>,
    pub images: Vec<String>,
    pub kind: DestinationKind,
}

impl Destination {
    /// Distinct source lineages in glossary order.
    pub fn lineages(&self) -> Vec<&'static str> {
        LINEAGES
            .iter()
            .copied()
            .filter(|&lineage| {
                self.concepts
                    .iter()
                    .any(|concept| !concept.own && concept.lineage.as_deref() == Some(lineage))
            })
            .collect()
    }
}

#[derive(Debug)]
pub enum DestinationKind {
    Working {
        published: toml::value::Datetime,
        song: Option<Song>,
        station: Option<StationKey>,
    },
    Station(StationKey),
    Domain(Domain),
    Philosophy {
        parent: Option<String>,
        /// Zero-based position in the manuscript's reading order.
        position: usize,
    },
}

#[derive(Debug)]
pub struct Domain {
    pub label: String,
    pub theme: String,
    pub seeds: Vec<Seed>,
    pub aspect: Option<String>,
    pub center: bool,
    pub station_count: usize,
    pub published_face_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StationKey {
    pub domain: String,
    pub anchor: String,
}

#[derive(Debug)]
pub struct StationFacts {
    pub name: String,
    pub seq: Option<u32>,
    pub group: Option<String>,
    pub strand: Option<StrandKey>,
    pub strand_position: Option<StrandPosition>,
    pub line: Option<String>,
    pub caption: Option<String>,
    /// Working identities in casting order.
    pub faces: Vec<DestinationId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StrandPosition {
    First,
    Second,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StrandKey {
    pub domain: String,
    pub group: usize,
    pub position: StrandPosition,
}

#[derive(Debug)]
pub struct Strand {
    pub heading: String,
    pub operation: Option<TermReference>,
}

#[derive(Debug)]
pub struct TermReference {
    pub name: String,
    pub anchor: String,
    pub lineage: Option<String>,
    pub own: bool,
}

impl From<&Term> for TermReference {
    fn from(term: &Term) -> Self {
        Self {
            name: term.name.clone(),
            anchor: term.anchor(),
            lineage: term.lineage.clone(),
            own: term.own == Some(true),
        }
    }
}

#[derive(Debug, Default)]
pub struct Destinations {
    pub pages: BTreeMap<DestinationId, Destination>,
    pub stations: BTreeMap<StationKey, StationFacts>,
    pub strands: BTreeMap<StrandKey, Strand>,
}

impl Destinations {
    pub fn get(&self, id: &DestinationId) -> Option<&Destination> {
        self.pages.get(id)
    }

    pub fn station_pages(&self) -> impl Iterator<Item = (u32, &Destination)> {
        self.pages.iter().filter_map(|(id, page)| match id {
            DestinationId::Station(seq) => Some((*seq, page)),
            _ => None,
        })
    }
}

#[derive(Default)]
pub struct Resolved {
    pub destinations: Destinations,
    pub problems: Vec<String>,
    pub notices: Vec<String>,
}

pub(crate) fn part_path(part: &Part) -> String {
    format!("/wheel/{}/", part.slug)
}

pub(crate) fn entry_path(entry: &Entry) -> String {
    format!("/entries/{}/", entry.slug)
}

pub(crate) const STATION_INDEX: &str = "/wheel/stations/";

pub(crate) fn station_path(station: &Station) -> Option<String> {
    station.text.as_ref()?;
    station.seq.map(|seq| format!("{STATION_INDEX}{seq}/"))
}

/// The sources whose links and recorded sources the pages show.
pub(crate) struct Shown<'a> {
    pub parts: &'a [Part],
    pub layers: Option<&'a Layers>,
    pub apart: Option<&'a Apart>,
    pub terms: &'a [Term],
    pub entries: &'a [(Entry, Option<Face>)],
    pub philosophy: &'a Philosophy,
    /// Each general page's copy.
    pub copy: Vec<PageCopy>,
}

/// One general page's copy.
pub(crate) struct PageCopy {
    /// Where it is written.
    pub file: String,
    /// Its page's address and title, where the site has the page.
    pub page: Option<(&'static str, &'static str)>,
    pub words: String,
}

fn shown_as(citer: Citer, name: &str, path: String) -> Option<Rest> {
    Some(Rest {
        citer,
        name: name.to_owned(),
        path,
    })
}

/// The links of the Markdown `words`, written at `at` and shown at `shown`.
fn prose(out: &mut Vec<Citation>, at: String, shown: Option<Rest>, words: &str) {
    out.extend(
        markdown::destinations(words)
            .into_iter()
            .map(|url| Citation {
                at: at.clone(),
                url,
                cite: None,
                shown: shown.clone(),
            }),
    );
}

/// Every link and recorded source in `sources`, each with the page that shows
/// it. A definition's own links are held and are listed nowhere: a term rests
/// on its recorded sources.
pub(crate) fn citations(sources: &Shown<'_>) -> Vec<Citation> {
    let mut out = Vec::new();
    for part in sources.parts {
        let (stem, name, path) = (&part.stem, &part.facts.name, part_path(part));
        prose(
            &mut out,
            format!("site/wheel/{stem}.md"),
            shown_as(Citer::Domain, name, path.clone()),
            &part.telling,
        );
        let at = format!("site/wheel/{stem}.toml");
        for seed in &part.facts.seeds {
            if let Some(source) = &seed.source {
                let fragment = source::anchor(&seed.name);
                out.push(Citation {
                    at: format!("{at}: {}", seed.name),
                    url: source.url.clone(),
                    cite: Some(source.cite.clone()),
                    shown: shown_as(Citer::Seed, &seed.name, format!("{path}#{fragment}")),
                });
            }
        }
        for (group, sets) in part.groups() {
            let shown = group.map_or_else(
                || shown_as(Citer::Domain, name, path.clone()),
                |group| {
                    let fragment = source::anchor(group);
                    shown_as(Citer::Pass, group, format!("{path}#{fragment}"))
                },
            );
            for set in sets {
                if let Some(text) = &set.text {
                    prose(&mut out, format!("{at}: a set's text"), shown.clone(), text);
                }
                for station in &set.stations {
                    if let Some(text) = &station.text {
                        prose(
                            &mut out,
                            format!("{at}: the account of {}", station.name),
                            station_path(station)
                                .and_then(|path| shown_as(Citer::Station, &station.name, path)),
                            text,
                        );
                    }
                }
            }
        }
        // The layers stand on every page round the center.
        if let Some(text) = sources.layers.and_then(|l| l.text.as_ref())
            && !part.center()
        {
            prose(
                &mut out,
                format!("site/wheel/{}: its text", source::LAYERS),
                shown_as(Citer::Domain, name, path.clone()),
                text,
            );
        }
    }
    for face in sources.apart.iter().flat_map(|a| &a.faces) {
        let Some((entry, _)) = sources
            .entries
            .iter()
            .find(|(e, _)| e.facts.face == face.face)
        else {
            continue;
        };
        let heading = sources.apart.and_then(|a| a.heading.as_deref());
        let section = heading.map_or_else(String::new, |h| format!("#{}", source::anchor(h)));
        let at = format!("site/wheel/{}: face {}", source::APART, face.face);
        prose(
            &mut out,
            format!("{at}: its text"),
            shown_as(Citer::Page, "The Wheel", format!("/wheel/{section}")),
            &face.text,
        );
        prose(
            &mut out,
            format!("{at}: its note"),
            shown_as(Citer::Entry, &entry.facts.name, entry_path(entry)),
            &face.note,
        );
    }
    for term in sources.terms {
        let at = format!("site/glossary.toml: {}", term.name);
        prose(&mut out, at.clone(), None, &term.definition);
        for source in &term.sources {
            out.push(Citation {
                at: at.clone(),
                url: source.url.clone(),
                cite: Some(source.cite.clone()),
                shown: shown_as(
                    Citer::Term,
                    &term.name,
                    format!("/glossary/#{}", term.anchor()),
                ),
            });
        }
    }
    for (entry, _) in sources.entries {
        let shown = shown_as(Citer::Entry, &entry.facts.name, entry_path(entry));
        for (label, text) in entry.shown() {
            let at = format!("entries/{}: {label}", entry.slug);
            // The page shows a Formulation as its statement of intent and
            // the commentary below it.
            if *label == "Formulation" {
                for text in [entry.statement(), entry.commentary()]
                    .into_iter()
                    .flatten()
                {
                    prose(&mut out, at.clone(), shown.clone(), text);
                }
            } else {
                prose(&mut out, at, shown.clone(), text);
            }
        }
    }
    let manuscript = &sources.philosophy.manuscript;
    let file = "site/copy/philosophy.md";
    prose(
        &mut out,
        file.to_owned(),
        shown_as(Citer::Page, "Philosophy", "/philosophy/".to_owned()),
        &manuscript.intro,
    );
    for essay in &manuscript.essays {
        prose(
            &mut out,
            format!("{file}: {}", essay.title),
            shown_as(Citer::Essay, &essay.title, essay.path.clone()),
            &essay.body,
        );
    }
    for PageCopy { file, page, words } in &sources.copy {
        prose(
            &mut out,
            file.clone(),
            page.and_then(|(path, title)| shown_as(Citer::Page, title, path.to_owned())),
            words,
        );
    }
    out
}

/// Every supplied description, with the same field names for source and voice checks.
pub(crate) struct Authored<'a> {
    pub summary: Option<&'a str>,
    pub concepts: &'a [String],
    pub images: &'a [String],
}

impl<'a> Authored<'a> {
    pub fn fields(&self) -> impl Iterator<Item = (&'static str, &'a str)> {
        self.summary
            .map(|summary| ("summary", summary))
            .into_iter()
            .chain(
                self.concepts
                    .iter()
                    .map(|value| ("concepts", value.as_str())),
            )
            .chain(self.images.iter().map(|value| ("images", value.as_str())))
    }
}

pub(crate) fn validate(
    at: &str,
    text: &str,
    limit: Option<usize>,
    problems: &mut Vec<String>,
) -> bool {
    let problem = if !check::plain(text)
        || text.contains(['\u{2028}', '\u{2029}'])
        || !plain_markdown(text)
    {
        Some("must be plain text on one line".to_owned())
    } else if !unicode_normalization::is_nfc(text) {
        Some("must be in NFC".to_owned())
    } else if let Some(limit) = limit
        && text.chars().count() > limit
    {
        Some(format!("must have at most {limit} characters"))
    } else {
        None
    };
    if let Some(problem) = problem {
        problems.push(format!("{at}: {problem}"));
        false
    } else {
        true
    }
}

fn plain_markdown(text: &str) -> bool {
    let mut events = Parser::new_ext(text, Options::empty());
    if !matches!(events.next(), Some(Event::Start(Tag::Paragraph))) {
        return false;
    }
    let mut words = String::new();
    for event in events.by_ref() {
        match event {
            Event::Text(word) => words.push_str(&word),
            Event::End(TagEnd::Paragraph) => return words == text && events.next().is_none(),
            _ => return false,
        }
    }
    false
}

type Canonical<'a> = Option<BTreeMap<&'a str, &'a Term>>;

fn concept(
    at: &str,
    name: &str,
    canonical: &Canonical<'_>,
    problems: &mut Vec<String>,
) -> Option<TermReference> {
    let canonical = canonical.as_ref()?;
    match canonical.get(name) {
        Some(term) => Some(TermReference::from(*term)),
        None => {
            problems.push(format!("{at}: unknown canonical term {name:?}"));
            None
        }
    }
}

fn descriptions(
    at: &str,
    authored: &Authored<'_>,
    canonical: &Canonical<'_>,
    problems: &mut Vec<String>,
) -> Vec<TermReference> {
    if let Some(summary) = authored.summary {
        validate(&format!("{at}: summary"), summary, Some(280), problems);
    }
    let at_images = format!("{at}: images");
    let mut images = BTreeSet::new();
    for image in authored.images {
        validate(&at_images, image, None, problems);
        if !images.insert(image) {
            problems.push(format!("{at_images}: duplicate image {image:?}"));
        }
    }
    let at_concepts = format!("{at}: concepts");
    let mut names = BTreeSet::new();
    let mut anchors = BTreeSet::new();
    let mut concepts = Vec::new();
    for name in authored.concepts {
        if !validate(&at_concepts, name, None, problems) {
            continue;
        }
        if !names.insert(name) {
            problems.push(format!("{at_concepts}: duplicate term {name:?}"));
            continue;
        }
        if let Some(term) = concept(&at_concepts, name, canonical, problems) {
            if anchors.insert(term.anchor.clone()) {
                concepts.push(term);
            } else {
                problems.push(format!(
                    "{at_concepts}: duplicate term identity for {name:?}"
                ));
            }
        }
    }
    concepts
}

fn page(
    title: &str,
    path: String,
    compact: &str,
    authored: &Authored<'_>,
    concepts: Vec<TermReference>,
    kind: DestinationKind,
) -> Destination {
    Destination {
        title: title.to_owned(),
        path,
        compact: compact.to_owned(),
        summary: authored.summary.unwrap_or(compact).to_owned(),
        concepts,
        images: authored.images.to_vec(),
        kind,
    }
}

fn numbered(group: &str) -> bool {
    group.strip_prefix("Pass ").is_some_and(|group| {
        let n = group.split_once(" · ").map_or(group, |(n, _)| n);
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
    })
}

fn heading_agrees(heading: &str, name: &str) -> bool {
    let Some(phrase) = heading
        .strip_prefix("Clearing, by ")
        .or_else(|| heading.strip_prefix("Charging, by "))
    else {
        return false;
    };
    fn folded(name: &str) -> String {
        let name = name.to_lowercase();
        name.strip_prefix("the ").unwrap_or(&name).to_owned()
    }
    let canonical = match phrase.to_lowercase().as_str() {
        "the five vāyus" => "Vāyus",
        "abandoning the nīvaraṇa" => "Nīvaraṇa",
        "tzimtzum and inflow" => "Tzimtzum",
        _ => phrase,
    };
    folded(canonical) == folded(name)
}

fn operation(
    at: &str,
    set: &Set,
    braid: bool,
    group: Option<&str>,
    canonical: &Canonical<'_>,
    resolved: &mut Resolved,
) -> Option<TermReference> {
    let Some(name) = &set.operation else {
        if braid && group.is_some_and(numbered) {
            resolved
                .notices
                .push(format!("{at}: operation has no reference"));
        }
        return None;
    };
    let at = format!("{at}: operation");
    let valid = validate(&at, name, None, &mut resolved.problems);
    if !braid {
        resolved.problems.push(format!(
            "{at}: only a braided set can reference an operation"
        ));
    }
    if !valid {
        return None;
    }
    let term = concept(&at, name, canonical, &mut resolved.problems)?;
    if braid {
        let heading = set.heading.as_deref().unwrap_or_default();
        if !heading_agrees(heading, &term.name) {
            resolved
                .problems
                .push(format!("{at}: {name:?} disagrees with heading {heading:?}"));
        }
        if term.lineage.is_none() {
            resolved
                .notices
                .push(format!("{at}: {name:?} has no lineage"));
        }
    }
    Some(term)
}

fn lineage_notice(at: &str, entry: &Entry, destination: &Destination, notices: &mut Vec<String>) {
    if destination.concepts.is_empty() || destination.concepts.len() != entry.facts.concepts.len() {
        return;
    }
    let tags: BTreeSet<_> = entry
        .facts
        .tags
        .iter()
        .filter_map(|tag| source::faceted(tag))
        .filter_map(|(facet, value)| (facet.key == "lineage").then_some(value))
        .collect();
    let lineages: BTreeSet<_> = destination.lineages().into_iter().collect();
    if tags != lineages {
        notices.push(format!(
            "{at}: lineage tags {tags:?} differ from concept lineages {lineages:?}"
        ));
    }
}

/// Resolve the checked graph, retaining addressable records for independent
/// path checks even when some of their metadata fails.
pub fn resolve(
    parts: &[Part],
    entries: &[(Entry, Option<Face>)],
    philosophy: &Philosophy,
    terms: Option<&[Term]>,
) -> Resolved {
    let canonical = terms.map(|terms| {
        terms
            .iter()
            .map(|term| (term.name.as_str(), term))
            .collect()
    });
    let by_face: BTreeMap<_, _> = entries
        .iter()
        .map(|(entry, face)| {
            (
                entry.facts.face.as_str(),
                (entry.slug.as_str(), face.is_some()),
            )
        })
        .collect();
    let mut resolved = Resolved::default();
    let mut memberships = BTreeMap::new();
    for part in parts {
        project_domain(part, &by_face, &canonical, &mut memberships, &mut resolved);
    }
    for (entry, _) in entries {
        let at = format!("entries/{}/entry.toml", entry.slug);
        let facts = &entry.facts;
        if let Some(style) = facts.song.as_ref().and_then(|song| song.style.as_deref()) {
            validate(
                &format!("{at}: song.style"),
                style,
                Some(48),
                &mut resolved.problems,
            );
        }
        let authored = Authored {
            summary: facts.summary.as_deref(),
            concepts: &facts.concepts,
            images: &facts.images,
        };
        let concepts = descriptions(&at, &authored, &canonical, &mut resolved.problems);
        let destination = page(
            &facts.name,
            entry_path(entry),
            &facts.line,
            &authored,
            concepts,
            DestinationKind::Working {
                published: facts.published,
                song: facts.song.clone(),
                station: memberships.get(facts.face.as_str()).cloned(),
            },
        );
        lineage_notice(&at, entry, &destination, &mut resolved.notices);
        resolved
            .destinations
            .pages
            .insert(DestinationId::Working(entry.slug.clone()), destination);
    }
    let mut essay_concepts = BTreeMap::new();
    for (id, facts) in &philosophy.facts {
        let at = format!("site/copy/philosophy.toml: {id}");
        validate(
            &format!("{at}: line"),
            &facts.line,
            None,
            &mut resolved.problems,
        );
        let authored = Authored {
            summary: facts.summary.as_deref(),
            concepts: &facts.concepts,
            images: &facts.images,
        };
        let concepts = descriptions(&at, &authored, &canonical, &mut resolved.problems);
        essay_concepts.insert(id.as_str(), concepts);
    }
    for (position, essay) in philosophy.manuscript.essays.iter().enumerate() {
        let facts = philosophy.facts.get(&essay.id);
        let authored = Authored {
            summary: facts.and_then(|facts| facts.summary.as_deref()),
            concepts: facts.map_or(&[] as &[String], |facts| &facts.concepts),
            images: facts.map_or(&[] as &[String], |facts| &facts.images),
        };
        resolved.destinations.pages.insert(
            DestinationId::Philosophy(essay.id.clone()),
            page(
                &essay.title,
                essay.path.clone(),
                facts.map_or("", |facts| facts.line.as_str()),
                &authored,
                essay_concepts.remove(essay.id.as_str()).unwrap_or_default(),
                DestinationKind::Philosophy {
                    parent: essay.parent().map(str::to_owned),
                    position,
                },
            ),
        );
    }
    resolved
}

fn project_domain(
    part: &Part,
    by_face: &BTreeMap<&str, (&str, bool)>,
    canonical: &Canonical<'_>,
    memberships: &mut BTreeMap<String, StationKey>,
    resolved: &mut Resolved,
) {
    let at = format!("site/wheel/{}.toml", part.stem);
    let facts = &part.facts;
    let mut station_count = 0;
    let mut published_face_count = 0;
    let mut set_number = 0;
    for (group_index, (group, sets)) in part.groups().into_iter().enumerate() {
        let braid = source::braids(&sets);
        for (i, set) in sets.into_iter().enumerate() {
            set_number += 1;
            let at_set = match set.heading.as_deref() {
                Some(heading) => format!("{at}: set {set_number} ({heading})"),
                None => format!("{at}: set {set_number}"),
            };
            let term = operation(&at_set, set, braid, group, canonical, resolved);
            let strand = braid.then(|| StrandKey {
                domain: part.slug.clone(),
                group: group_index,
                position: [StrandPosition::First, StrandPosition::Second][i],
            });
            if let Some(key) = &strand {
                resolved.destinations.strands.insert(
                    key.clone(),
                    Strand {
                        heading: set.heading.clone().unwrap_or_default(),
                        operation: term,
                    },
                );
            }
            for station in &set.stations {
                station_count += 1;
                let key = StationKey {
                    domain: part.slug.clone(),
                    anchor: station.anchor(),
                };
                let mut faces = Vec::new();
                for face in &station.faces {
                    memberships.insert(face.clone(), key.clone());
                    if let Some(&(slug, kept)) = by_face.get(face.as_str()) {
                        faces.push(DestinationId::Working(slug.to_owned()));
                        published_face_count += usize::from(kept);
                    }
                }
                resolved.destinations.stations.insert(
                    key.clone(),
                    StationFacts {
                        name: station.name.clone(),
                        seq: station.seq,
                        group: group.map(str::to_owned),
                        strand: strand.clone(),
                        strand_position: strand.as_ref().map(|strand| strand.position),
                        line: station.line.clone(),
                        caption: station.caption.clone(),
                        faces,
                    },
                );
                let authored = Authored {
                    summary: station.summary.as_deref(),
                    concepts: &station.concepts,
                    images: &station.images,
                };
                let at_station = format!("{at}: station {}", station.name);
                let concepts =
                    descriptions(&at_station, &authored, canonical, &mut resolved.problems);
                if let (Some(seq), Some(path)) = (station.seq, station_path(station)) {
                    let compact = station
                        .caption
                        .as_deref()
                        .or(station.line.as_deref())
                        .unwrap_or_default();
                    resolved.destinations.pages.insert(
                        DestinationId::Station(seq),
                        page(
                            &station.name,
                            path,
                            compact,
                            &authored,
                            concepts,
                            DestinationKind::Station(key),
                        ),
                    );
                }
            }
        }
    }
    if part.center()
        && let Some(line) = facts.line.as_deref()
    {
        validate(&format!("{at}: line"), line, None, &mut resolved.problems);
    }
    let authored = Authored {
        summary: facts.summary.as_deref(),
        concepts: &facts.concepts,
        images: &facts.images,
    };
    let concepts = descriptions(&at, &authored, canonical, &mut resolved.problems);
    let domain = Domain {
        label: facts.label.clone(),
        theme: facts.theme.clone(),
        seeds: facts.seeds.clone(),
        aspect: facts.aspect(),
        center: part.center(),
        station_count,
        published_face_count,
    };
    resolved.destinations.pages.insert(
        DestinationId::Quarter(part.slug.clone()),
        page(
            &facts.name,
            part_path(part),
            facts.line.as_deref().unwrap_or(&facts.theme),
            &authored,
            concepts,
            DestinationKind::Domain(domain),
        ),
    );
}

pub(crate) const GAPS: &str = "site/concept-gaps.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GapFile {
    #[serde(default)]
    gap: Vec<Gap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gap {
    path: String,
    pub candidate: String,
}

pub(crate) fn gaps(root: &Path) -> Result<Vec<Gap>, String> {
    let text = match fs::read_to_string(root.join(GAPS)) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{GAPS}: cannot be read: {e}")),
    };
    toml::from_str::<GapFile>(&text)
        .map(|file| file.gap)
        .map_err(|e| format!("{GAPS}: {}", source::one_line(&e.to_string())))
}

pub(crate) fn check_gaps(root: &Path, resolved: &mut Resolved, philosophy_loaded: bool) {
    let gaps = match gaps(root) {
        Ok(gaps) => gaps,
        Err(e) => {
            resolved.problems.push(e);
            return;
        }
    };
    let paths: BTreeSet<_> = resolved
        .destinations
        .pages
        .values()
        .map(|page| page.path.as_str())
        .collect();
    let mut seen = BTreeSet::new();
    for (i, gap) in gaps.iter().enumerate() {
        let at = format!("{GAPS}: gap {}", i + 1);
        let candidate = validate(
            &format!("{at}: candidate"),
            &gap.candidate,
            None,
            &mut resolved.problems,
        );
        let addressable = paths.contains(gap.path.as_str());
        if !addressable && (philosophy_loaded || !gap.path.starts_with("/philosophy/")) {
            resolved
                .problems
                .push(format!("{at}: unknown destination path {:?}", gap.path));
        }
        if !seen.insert((&gap.path, &gap.candidate)) {
            resolved.problems.push(format!(
                "{at}: duplicate gap for {:?} at {}",
                gap.candidate, gap.path
            ));
        } else if candidate && addressable {
            resolved.notices.push(format!(
                "{at}: {} has a concept gap for {:?}",
                gap.path, gap.candidate
            ));
        }
    }
}
