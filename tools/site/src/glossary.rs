//! The glossary's rules beyond its names and forms: a term's shape, its
//! sources, its seal and its reading, and the listing of its sources.

use std::collections::BTreeSet;

use unicode_normalization::is_nfc;

use crate::check::{https, plain};
use crate::markdown;
use crate::source::{self, Term};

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

/// The seal of a term's text: its name, definition and lineage, then
/// each source's cite, url, place and rung, each with its line endings
/// made line feeds and ended by U+001F; the first twelve hex digits of
/// the SHA-256 of that text. `None` for a term with no lineage.
#[must_use]
pub fn seal(term: &Term) -> Option<String> {
    let lineage = term.lineage.as_deref()?;
    let mut text = String::new();
    let mut field = |value: &str| {
        text.push_str(&value.replace("\r\n", "\n"));
        text.push('\u{1f}');
    };
    field(&term.name);
    field(&term.definition);
    field(lineage);
    for source in &term.sources {
        field(&source.cite);
        field(&source.url);
        field(&source.at);
        field(&source.rung.to_string());
    }
    Some(source::sha256(text.as_bytes())[..12].to_owned())
}

/// The heading of the reading a term's `sealed` answers: its name and the
/// field as written.
fn reading_of(term: &Term, sealed: &str) -> String {
    format!("{} ({sealed})", term.name)
}

/// The problems with a term's shape, its sources, its seal and its links.
/// `readings` is the level-2 headings of the readings' file.
#[must_use]
pub fn rules(term: &Term, readings: &[String]) -> Vec<String> {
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
        if term.lineage.is_some() {
            problems.extend(sealed(term, readings));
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

/// The problems with a lineage term's seal: it carries one, it is the
/// term's own as it stands, and a reading answers it. A changed term gives
/// the one problem and names no seal, so a reader reads it again and does
/// not copy a value.
fn sealed(term: &Term, readings: &[String]) -> Vec<String> {
    let name = &term.name;
    let Some(sealed) = term.sealed.as_deref() else {
        return vec![format!("{name} is not sealed")];
    };
    let mut problems = Vec::new();
    if seal(term).as_deref() != Some(sealed) {
        problems.push(format!(
            "{name} was changed after its reading: read it again, as skills/glossary-pass/SKILL.md says"
        ));
    }
    if !readings.contains(&reading_of(term, sealed)) {
        problems.push(format!(
            "{name} has no reading under its seal in site/glossary-readings.md"
        ));
    }
    problems
}

/// The problems with the readings' file: each heading must be some sealed
/// term's name and its `sealed` field as written. It compares with the field
/// and never with the computed seal, so that a changed term gives the one
/// problem "changed after its reading" and not a second.
#[must_use]
pub fn readings_answered(terms: &[Term], readings: &[String]) -> Vec<String> {
    let answered: BTreeSet<String> = terms
        .iter()
        .filter_map(|term| term.sealed.as_deref().map(|s| reading_of(term, s)))
        .collect();
    readings
        .iter()
        .filter(|heading| !answered.contains(*heading))
        .map(|heading| {
            format!(
                "site/glossary-readings.md: the reading {heading} answers no sealed term as it stands"
            )
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct File {
        #[serde(rename = "term")]
        terms: Vec<Term>,
    }

    /// `TONOS`, the spec's example term, as the tests' fixture writes it.
    const TONOS: &str = "[[term]]\nname = \"Tonos\"\nforms = [\"tonos\"]\ndefinition = \"Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"](https://iep.utm.edu/stoicmind/)).\"\nlineage = \"stoicism\"\nsealed = \"92e4626f94fa\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"2. The Stoic Theory of the Soul\"\nrung = 2\n";

    fn term(toml: &str) -> Term {
        let file: File = toml::from_str(toml).unwrap();
        file.terms.into_iter().next().unwrap()
    }

    #[test]
    fn tonos_seals_as_its_vector() {
        let tonos = term(TONOS);
        assert_eq!(seal(&tonos), Some("92e4626f94fa".to_owned()));
        // Line endings are made line feeds before they are sealed.
        let mut crlf = tonos.clone();
        crlf.definition = crlf.definition.replace(' ', "\r\n");
        let mut lf = tonos.clone();
        lf.definition = lf.definition.replace(' ', "\n");
        assert!(seal(&crlf).is_some());
        assert_eq!(seal(&crlf), seal(&lf));
        // A term with no lineage seals as nothing.
        let mut own = tonos;
        own.lineage = None;
        assert_eq!(seal(&own), None);
    }
}
