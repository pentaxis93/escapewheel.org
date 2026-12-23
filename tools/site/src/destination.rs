//! Checked descriptions and relationships for the site's destinations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;

use crate::check;
use crate::glossary::{LINEAGES, Lenses};
use crate::library::{Citation, Citer, Rest};
use crate::markdown;
use crate::source::{
    self, Apart, Claim, ClaimSource, Entry, Face, Layers, Part, Philosophy, Seed, Set, Song,
    Stance, Station, Term,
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
    /// Its claims, in authored order.
    pub claims: Vec<ResolvedClaim>,
    pub kind: DestinationKind,
}

/// One claim of a destination, its references resolved.
#[derive(Debug)]
pub struct ResolvedClaim {
    pub stance: Stance,
    pub text: String,
    pub terms: Vec<TermReference>,
    /// The lenses the claim itself names; it inherits none from its terms.
    pub lenses: Vec<String>,
    pub source: Option<ClaimSource>,
}

/// The compact phrase and then `lead`, as one paragraph: the description of
/// a page, its line in `llms.txt`, and the body of its card. A caller with a
/// claim of its own to set first passes it as the lead.
#[must_use]
pub fn compose(compact: &str, lead: Option<&str>) -> String {
    match lead {
        None => compact.to_owned(),
        Some(lead) if compact.is_empty() => lead.to_owned(),
        Some(lead) if compact.ends_with(['.', '?', '"', '”', '\'', '’']) => {
            format!("{compact} {lead}")
        }
        Some(lead) => format!("{compact}. {lead}"),
    }
}

impl Destination {
    /// The distinct terms its `takes` and `extends` claims name, in the
    /// order the claims first use them.
    #[must_use]
    pub fn concepts(&self) -> Vec<&TermReference> {
        let mut anchors = BTreeSet::new();
        self.claims
            .iter()
            .filter(|claim| matches!(claim.stance, Stance::Takes | Stance::Extends))
            .flat_map(|claim| &claim.terms)
            .filter(|term| anchors.insert(term.anchor.as_str()))
            .collect()
    }

    /// The distinct source lineages of its concepts, in glossary order.
    #[must_use]
    pub fn lineages(&self) -> Vec<&'static str> {
        let concepts = self.concepts();
        LINEAGES
            .iter()
            .copied()
            .filter(|&lineage| {
                concepts
                    .iter()
                    .any(|concept| !concept.own && concept.lineage.as_deref() == Some(lineage))
            })
            .collect()
    }

    /// The distinct lenses of its `takes`, `extends` and `figures` claims:
    /// what joins it to other destinations. A lens on a `sets-aside` claim
    /// joins it to nothing.
    #[must_use]
    pub fn lenses(&self) -> BTreeSet<&str> {
        self.claims
            .iter()
            .filter(|claim| claim.stance != Stance::SetsAside)
            .flat_map(|claim| &claim.lenses)
            .map(String::as_str)
            .collect()
    }

    /// The text of its first claim that states something: any but a
    /// touchstone.
    #[must_use]
    pub fn lead(&self) -> Option<&str> {
        self.claims
            .iter()
            .find(|claim| claim.stance != Stance::Figures)
            .map(|claim| claim.text.as_str())
    }

    /// Its compact phrase and its lead claim.
    #[must_use]
    pub fn description(&self) -> String {
        compose(&self.compact, self.lead())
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

/// What a claim is checked against: the glossary and the lens vocabulary,
/// each `None` where it could not be read.
struct Checks<'a> {
    canonical: Canonical<'a>,
    lenses: Option<&'a Lenses>,
}

fn concept<'a>(
    at: &str,
    name: &str,
    canonical: &Canonical<'a>,
    problems: &mut Vec<String>,
) -> Option<&'a Term> {
    let term = canonical.as_ref()?.get(name).copied();
    if term.is_none() {
        problems.push(format!("{at}: unknown canonical term {name:?}"));
    }
    term
}

/// Resolves the claims written at `at`; `working` says whether they are a
/// working's, whose code and recording can bear out a `form` claim.
fn claims(
    at: &str,
    authored: &[Claim],
    working: bool,
    checks: &Checks<'_>,
    problems: &mut Vec<String>,
) -> Vec<ResolvedClaim> {
    let mut out = Vec::new();
    let mut said = Vec::new();
    for (i, claim) in authored.iter().enumerate() {
        let at = format!("{at}: claim {}", i + 1);
        validate(&format!("{at}: text"), &claim.text, Some(280), problems);
        if said.contains(&(claim.stance, &claim.text)) {
            problems.push(format!("{at}: duplicate claim of one stance and text"));
        }
        said.push((claim.stance, &claim.text));
        let terms = claim_terms(&at, &claim.terms, &checks.canonical, problems);
        claim_lenses(&at, &claim.lenses, checks.lenses, problems);
        if let Some(source) = &claim.source {
            claim_source(&format!("{at}: source"), source, problems);
        }
        ground(&at, claim, working, problems);
        if claim.stance == Stance::Takes {
            guarded(&at, claim, &terms, checks.lenses, problems);
        }
        out.push(ResolvedClaim {
            stance: claim.stance,
            text: claim.text.clone(),
            terms: terms.into_iter().map(TermReference::from).collect(),
            lenses: claim.lenses.clone(),
            source: claim.source.clone(),
        });
    }
    out
}

/// The terms a claim names, each by its canonical name and once.
fn claim_terms<'a>(
    at: &str,
    authored: &[String],
    canonical: &Canonical<'a>,
    problems: &mut Vec<String>,
) -> Vec<&'a Term> {
    let at = format!("{at}: terms");
    let mut names = BTreeSet::new();
    let mut terms = Vec::new();
    for name in authored {
        if !validate(&at, name, None, problems) {
            continue;
        }
        if !names.insert(name) {
            problems.push(format!("{at}: duplicate term {name:?}"));
            continue;
        }
        terms.extend(concept(&at, name, canonical, problems));
    }
    terms
}

/// The lenses a claim names, each once and in the vocabulary.
fn claim_lenses(
    at: &str,
    authored: &[String],
    lenses: Option<&Lenses>,
    problems: &mut Vec<String>,
) {
    let mut named = BTreeSet::new();
    for id in authored {
        if !named.insert(id) {
            problems.push(format!("{at}: lenses: duplicate lens {id:?}"));
        } else if lenses.is_some_and(|lenses| !lenses.contains_key(id)) {
            problems.push(format!("{at}: lenses: unknown lens {id:?}"));
        }
    }
}

/// A citation's coordinates are literal text, so `2. Chapter Two` keeps its
/// punctuation, and its link is `https`.
fn claim_source(at: &str, source: &ClaimSource, problems: &mut Vec<String>) {
    for (field, value) in [("cite", &source.cite), ("at", &source.at)] {
        if !check::plain(value) || value.contains(['\u{2028}', '\u{2029}']) {
            problems.push(format!("{at}: {field}: must be plain text on one line"));
        } else if !unicode_normalization::is_nfc(value) {
            problems.push(format!("{at}: {field}: must be in NFC"));
        }
    }
    if let Some(url) = &source.url
        && !check::https(url)
    {
        problems.push(format!("{at}: url: is not https"));
    }
}

/// Each stance's rule on what a claim rests on.
fn ground(at: &str, claim: &Claim, working: bool, problems: &mut Vec<String>) {
    for (flag, value) in [("own", claim.own), ("form", claim.form)] {
        if value == Some(false) {
            problems.push(format!("{at}: {flag} is true or absent"));
        }
    }
    let own = claim.own == Some(true);
    let form = claim.form == Some(true);
    let terms = !claim.terms.is_empty();
    let source = claim.source.is_some();
    if form && claim.stance != Stance::Figures {
        problems.push(format!("{at}: only a figures claim takes form"));
    }
    match claim.stance {
        Stance::Takes => {
            if own {
                problems.push(format!("{at}: a takes claim takes no own"));
            }
            if !terms && !source {
                problems.push(format!(
                    "{at}: a takes claim names a term or gives a source"
                ));
            }
        }
        Stance::Extends => {
            if !own {
                problems.push(format!("{at}: an extends claim is marked own = true"));
            }
        }
        Stance::SetsAside => {
            if !terms && !source && !own {
                problems.push(format!(
                    "{at}: a sets-aside claim names a term, gives a source or is marked own = true"
                ));
            }
        }
        Stance::Figures => {
            if terms {
                problems.push(format!(
                    "{at}: a figures claim names no term: a touchstone of a term is a takes claim"
                ));
            }
            if usize::from(own) + usize::from(form) + usize::from(source) != 1 {
                problems.push(format!(
                    "{at}: a figures claim rests on exactly one of form = true, own = true or a source"
                ));
            }
            if form && !working {
                problems.push(format!("{at}: only a working's claim takes form"));
            }
        }
    }
}

/// A `takes` claim stays under the glossary's guard: it names no term of the
/// site's own, and each of its lenses is on a sealed claim of a term it
/// names. One that rests on a source alone takes no lens.
fn guarded(
    at: &str,
    claim: &Claim,
    named: &[&Term],
    lenses: Option<&Lenses>,
    problems: &mut Vec<String>,
) {
    if claim.terms.is_empty() {
        if !claim.lenses.is_empty() {
            problems.push(format!(
                "{at}: lenses: a takes claim with no term takes no lens"
            ));
        }
        return;
    }
    for term in named.iter().filter(|term| term.own == Some(true)) {
        problems.push(format!(
            "{at}: terms: a takes claim names no term of the site's own, as {:?} is",
            term.name
        ));
    }
    // A name that does not resolve leaves the lenses with no ground to
    // judge them by, and its own problem says so.
    if named.len() != claim.terms.len() {
        return;
    }
    let grounded: BTreeSet<&str> = named
        .iter()
        .filter(|term| term.own != Some(true) && term.sealed.is_some())
        .flat_map(|term| &term.claim)
        .flat_map(|claim| claim.lenses.iter().map(String::as_str))
        .collect();
    for id in &claim.lenses {
        let known = lenses.is_none_or(|lenses| lenses.contains_key(id));
        if known && !grounded.contains(id.as_str()) {
            problems.push(format!(
                "{at}: lenses: no sealed claim of a term it names carries the lens {id:?}"
            ));
        }
    }
}

fn page(
    title: &str,
    path: String,
    compact: &str,
    claims: Vec<ResolvedClaim>,
    kind: DestinationKind,
) -> Destination {
    Destination {
        title: title.to_owned(),
        path,
        compact: compact.to_owned(),
        claims,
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
    let term = TermReference::from(concept(&at, name, canonical, &mut resolved.problems)?);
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
    if destination.concepts().is_empty() {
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
    lenses: Option<&Lenses>,
) -> Resolved {
    let checks = Checks {
        canonical: terms.map(|terms| {
            terms
                .iter()
                .map(|term| (term.name.as_str(), term))
                .collect()
        }),
        lenses,
    };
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
        project_domain(part, &by_face, &checks, &mut memberships, &mut resolved);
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
        let claims = claims(&at, &facts.claim, true, &checks, &mut resolved.problems);
        let destination = page(
            &facts.name,
            entry_path(entry),
            &facts.line,
            claims,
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
    let mut essay_claims = BTreeMap::new();
    for (id, facts) in &philosophy.facts {
        let at = format!("site/copy/philosophy.toml: {id}");
        validate(
            &format!("{at}: line"),
            &facts.line,
            None,
            &mut resolved.problems,
        );
        let claims = claims(&at, &facts.claim, false, &checks, &mut resolved.problems);
        essay_claims.insert(id.as_str(), claims);
    }
    for (position, essay) in philosophy.manuscript.essays.iter().enumerate() {
        let facts = philosophy.facts.get(&essay.id);
        resolved.destinations.pages.insert(
            DestinationId::Philosophy(essay.id.clone()),
            page(
                &essay.title,
                essay.path.clone(),
                facts.map_or("", |facts| facts.line.as_str()),
                essay_claims.remove(essay.id.as_str()).unwrap_or_default(),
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
    checks: &Checks<'_>,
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
            let term = operation(&at_set, set, braid, group, &checks.canonical, resolved);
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
                let at_station = format!("{at}: station {}", station.name);
                let claims = claims(
                    &at_station,
                    &station.claim,
                    false,
                    checks,
                    &mut resolved.problems,
                );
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
                            claims,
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
    let claims = claims(&at, &facts.claim, false, checks, &mut resolved.problems);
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
            claims,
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

/// What a drafter needed and could not yet reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum GapKind {
    /// A term the glossary lacks.
    Concept,
    /// A lens no sealed source yet states.
    Lens,
    /// A member of a family that needs a term of its own.
    Split,
}

impl GapKind {
    fn word(self) -> &'static str {
        match self {
            Self::Concept => "concept",
            Self::Lens => "lens",
            Self::Split => "split",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gap {
    kind: GapKind,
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
        if !seen.insert((gap.kind, &gap.path, &gap.candidate)) {
            resolved.problems.push(format!(
                "{at}: duplicate gap for {:?} at {}",
                gap.candidate, gap.path
            ));
        } else if candidate && addressable {
            resolved.notices.push(format!(
                "{at}: {} has a {} gap for {:?}",
                gap.path,
                gap.kind.word(),
                gap.candidate
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compose;

    #[test]
    fn a_lead_follows_the_compact_phrase_as_one_paragraph() {
        for (compact, lead, composed) in [
            ("The phrase.", None, "The phrase."),
            ("The theme", None, "The theme"),
            ("", None, ""),
            ("", Some("A lead."), "A lead."),
            ("The phrase.", Some("A lead."), "The phrase. A lead."),
            ("Which way?", Some("A lead."), "Which way? A lead."),
            ("The theme", Some("A lead."), "The theme. A lead."),
            ("Named \"so.\"", Some("A lead."), "Named \"so.\" A lead."),
            ("Named “so.”", Some("A lead."), "Named “so.” A lead."),
            ("Named 'so.'", Some("A lead."), "Named 'so.' A lead."),
            ("Named ‘so.’", Some("A lead."), "Named ‘so.’ A lead."),
        ] {
            assert_eq!(compose(compact, lead), composed, "{compact:?} {lead:?}");
        }
    }
}
