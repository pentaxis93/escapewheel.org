//! What a page of the site claims, each claim with what it rests on (ADR 0033).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::glossary::Term;
use crate::lens::Lenses;
use crate::text::https;
use crate::tree::Tree;

/// How a page stands to what a claim of it states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stance {
    /// It rests on what a tradition or a cited text says.
    Takes,
    /// The Wheel's own assertion, past what a tradition says.
    Extends,
    /// It refuses a term or a comparison, or sets itself apart from one.
    SetsAside,
    /// A concrete touchstone of it: a noun phrase, not a sentence.
    Figures,
}

impl Stance {
    /// The stance as a claim writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Takes => "takes",
            Self::Extends => "extends",
            Self::SetsAside => "sets-aside",
            Self::Figures => "figures",
        }
    }
}

/// One claim, `[[claim]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub stance: Stance,
    pub text: String,
    /// The glossary's terms it names.
    #[serde(default)]
    pub terms: Vec<String>,
    /// The lenses it names, by their `id`s. It inherits none from its terms.
    #[serde(default)]
    pub lenses: Vec<String>,
    /// A citation the page's own prose already makes.
    pub source: Option<Cited>,
    /// Whether it rests on the Wheel's own word.
    #[serde(default)]
    pub own: bool,
    /// Whether a working's code or recording bears it out.
    #[serde(default)]
    pub form: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cited {
    pub cite: String,
    /// The place in it, as written, and not as Markdown.
    pub at: String,
    /// Left out for a work in print alone.
    pub url: Option<String>,
}

/// What a claim may name.
pub struct Known<'a> {
    pub terms: BTreeMap<&'a str, &'a Term>,
    pub lenses: &'a Lenses,
}

/// The longest a claim may be, in characters.
pub const LENGTH: usize = 280;

impl Known<'_> {
    /// Holds the claims written at `at` to the rules of their stances.
    /// `working` says whether they are a working's.
    pub fn check(&self, tree: &mut Tree, at: &str, claims: &[Claim], working: bool) {
        for (i, claim) in claims.iter().enumerate() {
            let at = format!("{at}: claim {}", i + 1);
            tree.line(format_args!("{at}: text"), &claim.text, LENGTH);
            let same = |c: &Claim| (c.stance, &c.text) == (claim.stance, &claim.text);
            if claims[..i].iter().any(same) {
                tree.refuse(&at, "another claim has its stance and text");
            }
            let term = |name: &str| self.terms.contains_key(name);
            tree.each_once(format_args!("{at}: terms"), &claim.terms, term);
            let lens = |id: &str| self.lenses.contains_key(id);
            tree.each_once(format_args!("{at}: lenses"), &claim.lenses, lens);
            if let Some(source) = &claim.source {
                tree.plain(format_args!("{at}: source.cite"), &source.cite);
                tree.plain(format_args!("{at}: source.at"), &source.at);
                if source.url.as_ref().is_some_and(|url| !https(url)) {
                    tree.refuse(&at, "its source's url is not https");
                }
            }
            for why in ground(claim, working) {
                tree.refuse(&at, why);
            }
            if claim.stance == Stance::Takes {
                self.guard(tree, &at, claim);
            }
        }
    }

    /// Holds a `takes` claim to the glossary: it names no term of the site's
    /// own, and each of its lenses is on a sealed claim of a term it names.
    fn guard(&self, tree: &mut Tree, at: &str, claim: &Claim) {
        let named = claim.terms.iter();
        let named: Vec<_> = named
            .filter_map(|name| self.terms.get(name.as_str()))
            .collect();
        for term in named.iter().filter(|term| term.own) {
            let why = format!(
                "a takes claim names no term of the site's own, as {} is",
                term.name
            );
            tree.refuse(at, why);
        }
        let sealed = named.iter().filter(|term| term.sealed.is_some());
        let sealed: Vec<_> = sealed.flat_map(|term| &term.claims).collect();
        for id in &claim.lenses {
            if !sealed.iter().any(|claim| claim.lenses.contains(id)) {
                let why = format!("no sealed claim of a term it names carries the lens {id}");
                tree.refuse(at, why);
            }
        }
    }
}

/// What a claim's stance asks of what it rests on, where it does not meet it.
fn ground(claim: &Claim, working: bool) -> Vec<&'static str> {
    let (own, form) = (claim.own, claim.form);
    let (terms, source) = (!claim.terms.is_empty(), claim.source.is_some());
    let rules = match claim.stance {
        Stance::Takes => vec![
            (!own, "a takes claim takes no own"),
            (
                terms || source,
                "a takes claim names a term or gives a source",
            ),
        ],
        Stance::Extends => vec![(own, "an extends claim is marked own = true")],
        Stance::SetsAside => vec![(
            terms || source || own,
            "a sets-aside claim names a term, gives a source, or is marked own = true",
        )],
        Stance::Figures => vec![
            (
                !terms,
                "a figures claim names no term: a touchstone of a term is a takes claim",
            ),
            (
                [own, form, source].into_iter().filter(|held| *held).count() == 1,
                "a figures claim rests on exactly one of form = true, own = true, or a source",
            ),
        ],
    };
    let form = (
        !form || working && claim.stance == Stance::Figures,
        "only a working's figures claim takes form",
    );
    let broken = rules.into_iter().chain([form]).filter(|(met, _)| !met);
    broken.map(|(_, why)| why).collect()
}
