//! The glossary's rules beyond its names and forms: a term's shape, its
//! sources, its seal and its reading, and the listing of its sources.

use std::collections::BTreeSet;

use unicode_normalization::is_nfc;

use crate::check::{https, plain};
use crate::markdown;
use crate::source::Term;

/// The lineages a term may name: the traditions, as the entries' tags
/// name them at the tradition's level, then the disciplines. A patch
/// whose term needs another adds it here.
pub const LINEAGES: &[&str] = &[
    "alchemy",
    "buddhism",
    "chaos-magic",
    "daoism",
    "hermeticism",
    "kabbalah",
    "kashmir-shaivism",
    "spare",
    "stoicism",
    "sufism",
    "tantra",
    "yoga",
    "computing",
    "grammar",
    "horology",
    "philosophy",
    "physics",
    "physiology",
];

/// Whether a term carries any of the shape's fields.
#[must_use]
pub fn shaped(term: &Term) -> bool {
    term.own.is_some()
        || term.lineage.is_some()
        || term.sealed.is_some()
        || !term.sources.is_empty()
}

/// The problems with a term's shape, its sources and its links.
/// `readings` is the level-2 headings of the readings' file; no seal is
/// tied to a reading yet.
#[must_use]
pub fn rules(term: &Term, _readings: &[String]) -> Vec<String> {
    let name = &term.name;
    let mut problems = Vec::new();
    match term.own {
        Some(false) => problems.push(format!("{name}: own is true or absent")),
        Some(true)
            if term.lineage.is_some() || term.sealed.is_some() || !term.sources.is_empty() =>
        {
            problems.push(format!(
                "{name} is the site's own and also carries a lineage, a source or a seal"
            ));
        }
        Some(true) | None => {}
    }
    if term.own != Some(true) {
        match &term.lineage {
            Some(lineage) if !LINEAGES.contains(&lineage.as_str()) => problems.push(format!(
                "{name}'s lineage {lineage} is not among the lineages"
            )),
            Some(_) => {}
            None if shaped(term) => problems.push(format!("{name} has no lineage")),
            None => problems.push(format!("{name} has neither own = true nor a lineage")),
        }
        if term.sources.is_empty() {
            problems.push(format!("{name} has no source"));
        }
    }
    for (i, source) in term.sources.iter().enumerate() {
        let at = format!("{name}'s source {}", i + 1);
        if source.cite.is_empty() {
            problems.push(format!("{at} has no cite"));
        } else if !plain(&source.cite) {
            problems.push(format!("{at}'s cite is not plain"));
        }
        if !https(&source.url) {
            problems.push(format!("{at}'s url is not https"));
        }
        if source.at.is_empty() {
            problems.push(format!("{at} has no place"));
        } else if !plain(&source.at) {
            problems.push(format!("{at}'s place is not plain"));
        }
        if !matches!(source.rung, 1 | 2) {
            problems.push(format!("{at}'s rung is {}, not 1 or 2", source.rung));
        }
    }
    problems.extend(links(term));
    problems
}

/// The problems with a term's NFC; held for every term.
#[must_use]
pub fn normal(term: &Term) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_nfc(&term.name) {
        problems.push(format!(
            "a term's name {:?} is not in Unicode's NFC",
            term.name
        ));
    }
    for form in &term.forms {
        if !is_nfc(form) {
            problems.push(format!(
                "{}'s form {form:?} is not in Unicode's NFC",
                term.name
            ));
        }
    }
    if !is_nfc(&term.definition) {
        problems.push(format!(
            "{}'s definition is not in Unicode's NFC",
            term.name
        ));
    }
    problems
}

/// The problems with the links of a definition against the term's sources:
/// the https links are the sources' addresses, each compared with its
/// scheme and host in lowercase; a root-relative link is free, and any
/// other link is refused.
fn links(term: &Term) -> Vec<String> {
    let name = &term.name;
    let mut problems = Vec::new();
    let mut linked = BTreeSet::new();
    for destination in markdown::destinations(&term.definition) {
        if root_relative(&destination) {
            continue;
        }
        let normal = lower_host(&destination);
        if https(&normal) {
            linked.insert(normal);
        } else {
            problems.push(format!(
                "{name}'s definition links {destination}, which is not https or within the site"
            ));
        }
    }
    let recorded: BTreeSet<String> = term.sources.iter().map(|s| lower_host(&s.url)).collect();
    for source in &term.sources {
        if !linked.contains(&lower_host(&source.url)) {
            problems.push(format!(
                "{name}'s source {} is not linked in its definition",
                source.url
            ));
        }
    }
    for destination in linked.difference(&recorded) {
        problems.push(format!(
            "{name}'s definition links {destination}, which no source records"
        ));
    }
    problems
}

/// Whether `destination` is a path within the site: it starts with `/` and
/// not `//`.
fn root_relative(destination: &str) -> bool {
    destination.starts_with('/') && !destination.starts_with("//")
}

/// `url` with its scheme and host in lowercase and the rest as written.
fn lower_host(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(end);
    format!(
        "{}://{}{tail}",
        scheme.to_ascii_lowercase(),
        host.to_ascii_lowercase()
    )
}
