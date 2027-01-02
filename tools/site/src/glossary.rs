//! The technical glossary, `site/glossary.toml`: its terms, the rules they are
//! held to, their seals, and the listing of their sources.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::claim;
use crate::lens::{self, Lenses};
use crate::markdown;
use crate::text::{anchor, https, sha256};
use crate::tree::Tree;

pub const FILE: &str = "site/glossary.toml";

/// The level-2 headings of this file name the readings of the sealed terms.
const READINGS: &str = "site/glossary-readings.md";

/// The lineages that no term may have, one to a line.
const IGNORE: &str = "site/glossary.ignore";

/// The lineages a term may name: the traditions, as the entries' tags name
/// them, and then the disciplines.
pub const LINEAGES: [&str; 26] = [
    "alchemy",
    "ayurveda",
    "buddhism",
    "chaos-magic",
    "daoism",
    "hermetic-qabalah",
    "hermeticism",
    "kabbalah",
    "kashmir-shaivism",
    "spare",
    "stoicism",
    "sufism",
    "tantra",
    "thelema",
    "vedanta",
    "yoga",
    "astronomy",
    "computing",
    "grammar",
    "horology",
    "mathematics",
    "music",
    "philosophy",
    "physics",
    "physiology",
    "prosody",
];

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "term")]
    terms: Vec<Term>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub name: String,
    /// The exact forms of the term that link to it.
    pub forms: Vec<String>,
    /// Its definition, in Markdown.
    pub definition: String,
    /// Whether it is a term of the site's own.
    #[serde(default)]
    pub own: bool,
    /// The tradition or discipline, one of [`LINEAGES`].
    pub lineage: Option<String>,
    /// The seal under which its reading was written.
    pub sealed: Option<String>,
    /// The sources its definition rests on.
    #[serde(default, rename = "source")]
    pub sources: Vec<Source>,
    /// What it claims beyond its definition.
    #[serde(default, rename = "claim")]
    pub claims: Vec<Claim>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// What is cited, as a reader would cite it.
    pub cite: String,
    /// Where it can be opened at the passage.
    pub url: String,
    /// The place in it that the definition rests on.
    pub at: String,
    /// Its rung on the ladder, 1 or 2.
    pub rung: u8,
}

/// A line that a term states, and the lenses it is on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub text: String,
    #[serde(default)]
    pub lenses: Vec<String>,
}

impl Term {
    /// Its anchor on `/glossary/`.
    #[must_use]
    pub fn anchor(&self) -> String {
        anchor(&self.name)
    }

    /// The seal of its text: the first twelve hex digits of the SHA-256 of its
    /// name, definition, and lineage, then each source's cite, url, place, and
    /// rung, then each claim's text, the number of its lenses, and each lens's
    /// `id` and `line` by `id`; each field with line feeds for its line endings,
    /// and ended by U+001F.
    ///
    /// # Errors
    ///
    /// It is the site's own, or a claim names a lens that `lenses` lacks.
    pub fn seal(&self, lenses: &Lenses) -> Result<String, String> {
        let name = &self.name;
        let lineage = self.lineage.as_ref().filter(|_| !self.own);
        let lineage =
            lineage.ok_or_else(|| format!("{name} is the site's own and takes no seal"))?;
        let mut fields = vec![name.clone(), self.definition.clone(), lineage.clone()];
        for Source {
            cite,
            url,
            at,
            rung,
        } in &self.sources
        {
            fields.extend([cite.clone(), url.clone(), at.clone(), rung.to_string()]);
        }
        for claim in &self.claims {
            fields.extend([claim.text.clone(), claim.lenses.len().to_string()]);
            for id in claim.lenses.iter().collect::<BTreeSet<_>>() {
                let lens = lenses.get(id);
                let lens = lens.ok_or_else(|| {
                    format!(
                        "{name} has a claim on the lens {id}, which {} lacks",
                        lens::FILE
                    )
                })?;
                fields.extend([id.clone(), lens.line.clone()]);
            }
        }
        let ended = fields
            .iter()
            .map(|field| field.replace("\r\n", "\n") + "\u{1f}");
        Ok(sha256(ended.collect::<String>().as_bytes())[..12].to_owned())
    }
}

/// The terms as they are written, held to nothing.
pub fn read(tree: &mut Tree) -> Vec<Term> {
    tree.needed_toml::<File>(FILE).unwrap_or_default().terms
}

/// The terms, held to their rules and to `lenses`.
pub fn load(tree: &mut Tree, lenses: &Lenses) -> Vec<Term> {
    let terms = read(tree);
    let readings = markdown::headings(&tree.text(READINGS).unwrap_or_default());
    let readings = readings.into_iter().filter(|heading| heading.level == 2);
    let mut readings: Vec<String> = readings.map(|heading| heading.words).collect();
    let ignored = tree.text(IGNORE).unwrap_or_default();
    let ignored: Vec<&str> = ignored.lines().map(str::trim).collect();
    for line in &ignored {
        if !line.is_empty() && !line.starts_with('#') && !LINEAGES.contains(line) {
            tree.refuse(IGNORE, format!("{line} is not among the lineages"));
        }
    }
    let (mut anchors, mut forms) = (BTreeSet::new(), BTreeSet::new());
    for term in &terms {
        let at = format!("{FILE}: {}", term.name);
        tree.plain(format_args!("{FILE}: the name {}", term.name), &term.name);
        if !anchors.insert(term.anchor()) {
            tree.refuse(&at, format!("another term stands at #{}", term.anchor()));
        }
        if term.forms.is_empty() {
            tree.refuse(&at, "it has no form");
        }
        for form in &term.forms {
            tree.plain(format_args!("{at}: the form {form}"), form);
            if !forms.insert(form) {
                tree.refuse(&at, format!("the form {form} belongs to two terms"));
            }
        }
        tree.markdown(&at, &term.definition);
        for text in [&term.name, &term.definition]
            .into_iter()
            .chain(&term.forms)
        {
            if !unicode_normalization::is_nfc(text) {
                tree.refuse(&at, format!("{text} is not in NFC"));
            }
        }
        for (i, claim) in term.claims.iter().enumerate() {
            let at = format!("{at}: claim {}", i + 1);
            tree.line(format_args!("{at}: text"), &claim.text, claim::LENGTH);
            tree.each_once(&at, &claim.lenses, |id| lenses.contains_key(id));
        }
        sources(tree, &at, term);
        match &term.lineage {
            _ if term.own => {
                let claims = term.claims.iter().any(|claim| !claim.lenses.is_empty());
                let sourced = term.lineage.is_some() || !term.sources.is_empty();
                if sourced || term.sealed.is_some() || claims {
                    let why = "a term of the site's own has no lineage, source, seal, or lens";
                    tree.refuse(&at, why);
                }
            }
            None => tree.refuse(&at, "it has neither own = true nor a lineage"),
            Some(lineage) => {
                if !LINEAGES.contains(&lineage.as_str()) || ignored.contains(&lineage.as_str()) {
                    let why =
                        format!("{lineage} is not among the lineages, or {IGNORE} excludes it");
                    tree.refuse(&at, why);
                }
                if term.sources.is_empty() {
                    tree.refuse(&at, "it has no source");
                }
                let Some(sealed) = &term.sealed else {
                    tree.refuse(&at, "it is not sealed");
                    continue;
                };
                // A lens that is not there is refused above. The seal itself is
                // not named, so that a term is read again and no value copied.
                if term.seal(lenses).is_ok_and(|seal| seal != *sealed) {
                    let why = "it was changed after its reading: read it again, by the glossary pass that the craft keeps";
                    tree.refuse(&at, why);
                }
                let reading = format!("{} ({sealed})", term.name);
                match readings.iter().position(|heading| *heading == reading) {
                    Some(i) => _ = readings.remove(i),
                    None => tree.refuse(
                        &at,
                        format!("no reading stands under its seal in {READINGS}"),
                    ),
                }
            }
        }
    }
    for heading in readings {
        tree.refuse(
            READINGS,
            format!("the reading {heading} answers no sealed term as it stands"),
        );
    }
    lens::grounded(tree, lenses, &terms);
    terms
}

/// Holds a term's sources to their fields, and its definition's links to its
/// sources: an outside link is a source's, and each source is linked.
fn sources(tree: &mut Tree, at: &str, term: &Term) {
    for (i, source) in term.sources.iter().enumerate() {
        let at = format!("{at}: source {}", i + 1);
        tree.plain(format_args!("{at}: cite"), &source.cite);
        tree.plain(format_args!("{at}: at"), &source.at);
        if !https(&source.url) {
            tree.refuse(&at, "its url is not https");
        }
        if !matches!(source.rung, 1 | 2) {
            tree.refuse(&at, format!("its rung is {}, not 1 or 2", source.rung));
        }
    }
    let links = markdown::links(&term.definition);
    let linked: BTreeSet<&String> = links.iter().filter(|to| !within(to)).collect();
    let recorded: BTreeSet<&String> = term.sources.iter().map(|source| &source.url).collect();
    for url in linked.symmetric_difference(&recorded) {
        let why = "its definition links each of its sources, and no other address outside the site";
        tree.refuse(at, format!("{url}: {why}"));
    }
}

/// Whether `link` is a path within the site.
fn within(link: &str) -> bool {
    link.starts_with('/') && !link.starts_with("//")
}

/// `site sources`: each lineage, or the one named, with its sources by their
/// cites, and under each the terms that rest on it, each with its place.
///
/// # Errors
///
/// `lineage` is not one of [`LINEAGES`].
pub fn listing(terms: &[Term], lineage: Option<&str>) -> Result<Vec<String>, String> {
    if let Some(named) = lineage.filter(|named| !LINEAGES.contains(named)) {
        let all = LINEAGES.join(", ");
        return Err(format!("{named} is not a lineage; the lineages are {all}"));
    }
    let mut lines = Vec::new();
    for family in LINEAGES
        .iter()
        .filter(|family| lineage.is_none_or(|named| named == **family))
    {
        let mut rests: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for term in terms
            .iter()
            .filter(|term| term.lineage.as_deref() == Some(family))
        {
            for source in &term.sources {
                let key = (&source.cite, &source.url, source.rung);
                rests
                    .entry(key)
                    .or_default()
                    .insert((&term.name, &source.at));
            }
        }
        if !rests.is_empty() {
            lines.push((*family).to_owned());
        } else if lineage.is_some() {
            lines.push(format!("no term of {family} rests on a source"));
        }
        for ((cite, url, rung), terms) in rests {
            lines.push(format!("  rung {rung}  {cite}  {url}"));
            lines.extend(terms.iter().map(|(name, at)| format!("    {name} ({at})")));
        }
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `TONOS`, the spec's example term, as the tests' fixture writes it.
    const TONOS: &str = "[[term]]\nname = \"Tonos\"\nforms = [\"tonos\"]\ndefinition = \"Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"](https://iep.utm.edu/stoicmind/)).\"\nlineage = \"stoicism\"\nsealed = \"92e4626f94fa\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"2. The Stoic Theory of the Soul\"\nrung = 2\n";

    fn terms(toml: &str) -> Vec<Term> {
        toml::from_str::<File>(toml).unwrap().terms
    }

    /// The vectors are Python's `hashlib.sha256` of the fields, each ended by
    /// U+001F: Tonos's seven, and then `Claim text.`, `2`, `cord`, `A cord.`,
    /// `tension`, and `The pull on a cord.`
    #[test]
    fn a_term_seals_as_its_vector() {
        let lenses = "[cord]\nid = \"cord\"\nkind = \"motif\"\nline = \"A cord.\"\nown = true\n\
            [tension]\nid = \"tension\"\nkind = \"motif\"\nline = \"The pull on a cord.\"\nown = true\n";
        let lenses: Lenses = toml::from_str(lenses).unwrap();
        let claim = "[[term.claim]]\ntext = \"Claim text.\"\nlenses = [\"tension\", \"cord\"]\n";
        let sealed = |toml: &str| terms(toml)[0].seal(&lenses);
        assert_eq!(sealed(TONOS), Ok("92e4626f94fa".to_owned()));
        let claimed = format!("{TONOS}\n{claim}");
        assert_eq!(sealed(&claimed), Ok("14c7fd22cc18".to_owned()));
        // The order a claim lists its lenses in carries no meaning, nor the
        // line endings of a text.
        let other = claimed.replace(r#""tension", "cord""#, r#""cord", "tension""#);
        assert_eq!(sealed(&other), sealed(&claimed));
        let broken = |end: &str| {
            sealed(&TONOS.replace("in Stoic physics", &format!("in{end}Stoic physics")))
        };
        assert_eq!(broken("\\r\\n"), broken("\\n"));
        assert!(terms(&claimed)[0].seal(&Lenses::new()).is_err());
        assert!(sealed(&TONOS.replace("lineage = \"stoicism\"\n", "")).is_err());
    }

    /// `Pneuma`: a second stoicism term resting on `TONOS`'s source, at
    /// another place.
    const PNEUMA: &str = "[[term]]\nname = \"Pneuma\"\nforms = [\"pneuma\"]\ndefinition = \"Greek, 'breath'.\"\nlineage = \"stoicism\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"1. Pneuma\"\nrung = 2\n";

    /// `Bala`: a buddhism term resting on a source of its own.
    const BALA: &str = "[[term]]\nname = \"Bala\"\nforms = [\"bala\"]\ndefinition = \"Pali and Sanskrit, 'power'.\"\nlineage = \"buddhism\"\n\n[[term.source]]\ncite = \"Nyanatiloka, Buddhist Dictionary, s.v. bala\"\nurl = \"https://www.palikanon.com/english/wtb/b_f/bala.htm\"\nat = \"s.v. bala\"\nrung = 2\n";

    #[test]
    fn sources_are_listed_by_lineage() {
        // The same source at two places is one source, and at another rung two.
        let pneuma = PNEUMA.replace("rung = 2", "rung = 1");
        let all = terms(&format!("{TONOS}\n{PNEUMA}\n{BALA}"));
        let listed = "buddhism
  rung 2  Nyanatiloka, Buddhist Dictionary, s.v. bala  https://www.palikanon.com/english/wtb/b_f/bala.htm
    Bala (s.v. bala)
stoicism
  rung 2  Internet Encyclopedia of Philosophy, \"Stoic Philosophy of Mind\"  https://iep.utm.edu/stoicmind/
    Pneuma (1. Pneuma)
    Tonos (2. The Stoic Theory of the Soul)";
        let of = |terms: &[Term], lineage| listing(terms, lineage).map(|lines| lines.join("\n"));
        assert_eq!(of(&all, None).unwrap(), listed);
        assert!(listed.ends_with(&of(&all, Some("stoicism")).unwrap()));
        let parted = terms(&format!("{TONOS}\n{pneuma}"));
        assert_eq!(of(&parted, None).unwrap().matches("  rung").count(), 2);
        let none = of(&parted, Some("buddhism")).unwrap();
        assert_eq!(none, "no term of buddhism rests on a source");
        assert!(
            of(&all, Some("stoic"))
                .unwrap_err()
                .starts_with("stoic is not a lineage")
        );
    }
}
