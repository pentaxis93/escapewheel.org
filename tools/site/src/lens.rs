//! The Wheel's vocabulary of lenses, `site/lenses.toml`: index keys that the
//! claims of different traditions share (ADR 0033).

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::destination::Destinations;
use crate::glossary::Term;
use crate::text::is_slug;
use crate::tree::Tree;

pub const FILE: &str = "site/lenses.toml";

/// The lenses, by `id`.
pub type Lenses = BTreeMap<String, Lens>;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lens {
    id: String,
    pub kind: Kind,
    /// What it names, in one line.
    pub line: String,
    /// Always `true`: the lens is the Wheel's own apparatus.
    own: bool,
}

/// What a lens names, each literal: an act, a bodily seat, or a figure.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Operation,
    Locus,
    Motif,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "lens")]
    lenses: Vec<Lens>,
}

/// The longest an `id` may be, in characters.
const LENGTH: usize = 40;

pub fn load(tree: &mut Tree) -> Lenses {
    let file: File = tree.toml(FILE).unwrap_or_default();
    let mut lenses = Lenses::new();
    for lens in file.lenses {
        let at = format!("{FILE}: {}", lens.id);
        if !is_slug(&lens.id) || lens.id.len() > LENGTH {
            let why =
                format!("an id is lowercase words joined by hyphens, at most {LENGTH} characters");
            tree.refuse(&at, why);
        }
        if !lens.own {
            tree.refuse(&at, "own is true");
        }
        tree.line(format_args!("{at}: line"), &lens.line, None);
        if lenses.insert(lens.id.clone(), lens).is_some() {
            tree.refuse(&at, "another lens has this id");
        }
    }
    lenses
}

/// Refuses each lens that no claim of a sourced term carries.
pub fn grounded(tree: &mut Tree, lenses: &Lenses, terms: &[Term]) {
    let sourced = terms.iter().filter(|term| !term.sources.is_empty());
    let claims: Vec<_> = sourced.flat_map(|term| &term.claims).collect();
    for id in lenses.keys() {
        if !claims.iter().any(|claim| claim.lenses.contains(id)) {
            tree.refuse(
                format_args!("{FILE}: {id}"),
                "no claim of a sourced term carries it",
            );
        }
    }
}

/// `site lenses`: under each lens, or the one named `id`, the claims of terms on
/// it, by their names, and then the claims of pages, by their addresses.
///
/// # Errors
///
/// No lens is named `id`.
pub fn report(
    lenses: &Lenses,
    terms: &[Term],
    pages: &Destinations,
    id: Option<&str>,
) -> Result<Vec<String>, String> {
    if let Some(id) = id.filter(|id| !lenses.contains_key(*id)) {
        return Err(format!("{FILE} holds no lens {id}"));
    }
    let mut terms: Vec<&Term> = terms.iter().collect();
    terms.sort_by_key(|term| &term.name);
    let mut lines = Vec::new();
    for (key, lens) in lenses
        .iter()
        .filter(|(key, _)| id.is_none_or(|id| id == *key))
    {
        let kind = format!("{:?}", lens.kind).to_lowercase();
        lines.push(format!("{key} ({kind}): {}", lens.line));
        for term in &terms {
            let claims = term
                .claims
                .iter()
                .filter(|claim| claim.lenses.contains(key));
            lines.extend(claims.map(|claim| format!("  {}: {}", term.name, claim.text)));
        }
        for (path, page) in pages {
            let claims = page
                .claims
                .iter()
                .filter(|claim| claim.lenses.contains(key));
            lines.extend(claims.map(|claim| {
                let stance = claim.stance.word();
                format!("  {path} ({}), {stance}: {}", page.title, claim.text)
            }));
        }
    }
    Ok(lines)
}

/// The fewest pages with claims at which a lens's share of them is judged.
const JUDGED_FROM: usize = 20;

/// Tells of a lens that fewer than two pages carry, which joins nothing yet, or
/// more than a quarter of those with claims; and of a source that two pages
/// cite, which a term can hold.
pub fn watch(tree: &mut Tree, lenses: &Lenses, pages: &Destinations) {
    let claimed = pages
        .values()
        .filter(|page| !page.claims.is_empty())
        .count();
    for id in lenses.keys() {
        let at = format!("{FILE}: {id}");
        let carry = pages.values().filter(|page| page.carries(id)).count();
        if carry < 2 {
            let pages = if carry == 1 { "page" } else { "pages" };
            tree.notice(
                at,
                format!("{carry} {pages} carry it, and it joins nothing yet"),
            );
        } else if claimed >= JUDGED_FROM && carry * 4 > claimed {
            let what =
                format!("{carry} of {claimed} pages with claims carry it, more than a quarter");
            tree.notice(at, what);
        }
    }
    let mut cited: BTreeMap<_, BTreeSet<&str>> = BTreeMap::new();
    for (path, page) in pages {
        for source in page.claims.iter().filter_map(|claim| claim.source.as_ref()) {
            cited
                .entry((&source.cite, &source.url))
                .or_default()
                .insert(path);
        }
    }
    for ((cite, _), paths) in cited.into_iter().filter(|(_, paths)| paths.len() > 1) {
        let paths = paths.into_iter().collect::<Vec<_>>().join(", ");
        tree.notice(
            format_args!("the source {cite}"),
            format!("{paths} cite it; a sealed term can hold it"),
        );
    }
}
