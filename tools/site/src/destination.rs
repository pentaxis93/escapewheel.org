//! The pages that a card, a claim, or a gap can name: what each is called, its
//! compact phrase, and its claims.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::claim::{Claim, Known, Stance};
use crate::entry::Entry;
use crate::philosophy::Essay;
use crate::tree::Tree;
use crate::wheel::Part;

/// Each of them by its address.
pub type Destinations = BTreeMap<String, Destination>;

#[derive(Debug)]
pub struct Destination {
    pub title: String,
    pub compact: String,
    /// What is said of it after that, the text of its lead claim. A station
    /// has none, since its compact phrase alone describes it.
    pub lead: Option<String>,
    /// Its claims, in the order they are written.
    pub claims: Vec<Claim>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Working,
    Station,
    Domain,
    Philosophy,
}

impl Kind {
    /// The kind as a row of cards writes it.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "working" => Self::Working,
            "station" => Self::Station,
            "domain" | "quarter" => Self::Domain,
            "philosophy" => Self::Philosophy,
            _ => return None,
        })
    }

    /// The address of the page `name` of this kind.
    #[must_use]
    pub fn path(self, name: &str) -> String {
        match self {
            Self::Working => format!("/entries/{name}/"),
            Self::Station => format!("/wheel/stations/{name}/"),
            Self::Domain => format!("/wheel/{name}/"),
            Self::Philosophy => format!("/philosophy/{name}/"),
        }
    }
}

/// The compact phrase and then `lead`, as one paragraph: the description of
/// a page, its line in `llms.txt`, and the body of its card.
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
    /// The terms its `takes` and `extends` claims name, each once.
    #[must_use]
    pub fn concepts(&self) -> Vec<&str> {
        let states = |claim: &&Claim| matches!(claim.stance, Stance::Takes | Stance::Extends);
        let named = self.claims.iter().filter(states).flat_map(|c| &c.terms);
        let mut seen = BTreeSet::new();
        named
            .map(String::as_str)
            .filter(|name| seen.insert(*name))
            .collect()
    }

    /// Whether the lens `id` joins it to other pages. One on a `sets-aside`
    /// claim joins it to nothing.
    #[must_use]
    pub fn carries(&self, id: &str) -> bool {
        let mut claims = self.claims.iter().filter(|c| c.stance != Stance::SetsAside);
        claims.any(|claim| claim.lenses.iter().any(|lens| lens == id))
    }

    /// Its compact phrase and its lead.
    #[must_use]
    pub fn description(&self) -> String {
        compose(&self.compact, self.lead.as_deref())
    }
}

/// The text of the first of `claims` that is more than a touchstone.
fn lead(claims: &[Claim]) -> Option<String> {
    let lead = claims.iter().find(|c| c.stance != Stance::Figures);
    lead.map(|claim| claim.text.clone())
}

/// Every page that can be named, its claims held to `known`.
pub fn load(
    tree: &mut Tree,
    parts: &[Part],
    entries: &[Entry],
    essays: &[Essay],
    known: &Known,
) -> Destinations {
    let mut pages = Destinations::new();
    let mut add = |path: String, title: &str, compact: &str, lead, claims: &[Claim]| {
        let page = Destination {
            title: title.to_owned(),
            compact: compact.to_owned(),
            lead,
            claims: claims.to_owned(),
        };
        pages.insert(path, page);
    };
    for part in parts {
        let at = part.file();
        known.check(tree, &at, &part.claims, false);
        add(
            part.path(),
            &part.name,
            part.line.as_ref().unwrap_or(&part.theme),
            lead(&part.claims),
            &part.claims,
        );
        for pass in &part.passes {
            let at = format!("{at}: {}: operations", pass.name);
            tree.each_once(&at, &pass.operations, |name| known.terms.contains_key(name));
            if pass.apex && !pass.operations.is_empty() {
                tree.refuse(at, "the Apex names none");
            } else if !pass.apex && pass.operations.is_empty() {
                tree.notice(at, "it names no term");
            }
        }
        for station in part.stations() {
            let at = format!("{at}: station {}", station.name);
            known.check(tree, &at, &station.claims, false);
            if let Some(path) = station.page() {
                add(
                    path,
                    &station.name,
                    station.compact(),
                    None,
                    &station.claims,
                );
            }
        }
    }
    for entry in entries {
        known.check(tree, &entry.file(), &entry.claims, true);
        add(
            entry.path(),
            &entry.name,
            &entry.line,
            lead(&entry.claims),
            &entry.claims,
        );
    }
    for essay in essays {
        let at = format!("{}: {}", crate::philosophy::FACTS, essay.id);
        tree.line(format_args!("{at}: line"), &essay.line, None);
        known.check(tree, &at, &essay.claims, false);
        add(
            essay.path(),
            &essay.title,
            &essay.line,
            lead(&essay.claims),
            &essay.claims,
        );
    }
    for entry in entries {
        lineages(tree, entry, &pages[&entry.path()], known);
    }
    pages
}

/// Tells where an entry's lineage tags are not the lineages of its concepts.
fn lineages(tree: &mut Tree, entry: &Entry, page: &Destination, known: &Known) {
    let concepts = page.concepts();
    let terms = concepts.iter().filter_map(|name| known.terms.get(name));
    let concepts: BTreeSet<&str> = terms.filter_map(|term| term.lineage.as_deref()).collect();
    let tags = entry
        .tags
        .iter()
        .filter_map(|tag| tag.strip_prefix("lineage:"));
    let tags: BTreeSet<&str> = tags.collect();
    if !page.concepts().is_empty() && tags != concepts {
        let what = format!("lineage tags {tags:?} differ from concept lineages {concepts:?}");
        tree.notice(entry.file(), what);
    }
}

/// What a drafter needed and could not yet name, `site/concept-gaps.toml`.
const GAPS: &str = "site/concept-gaps.toml";

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gaps {
    #[serde(default)]
    gap: Vec<Gap>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gap {
    kind: Missing,
    path: String,
    candidate: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Missing {
    /// A term the glossary lacks.
    Concept,
    /// A lens no sealed source yet states.
    Lens,
    /// A member of a family that needs a term of its own.
    Split,
}

/// Tells of each gap, which is at a page of `pages`.
pub fn gaps(tree: &mut Tree, pages: &Destinations) {
    let gaps = tree.toml::<Gaps>(GAPS).unwrap_or_default().gap;
    for (i, gap) in gaps.iter().enumerate() {
        let at = format!("{GAPS}: gap {}", i + 1);
        tree.line(format_args!("{at}: candidate"), &gap.candidate, None);
        if !pages.contains_key(&gap.path) {
            tree.refuse(&at, format!("there is no page {}", gap.path));
        }
        if gaps[..i].contains(gap) {
            tree.refuse(&at, "it is listed already");
        }
        let kind = format!("{:?}", gap.kind).to_lowercase();
        tree.notice(
            at,
            format!("{} has a {kind} gap for {:?}", gap.path, gap.candidate),
        );
    }
}
