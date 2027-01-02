//! An entry's tags, each a facet and a value, as `condition:rumination`.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::entry::Entry;
use crate::text::{is_slug, listed};
use crate::tree::Tree;

/// One of the five facets a tag is under.
#[derive(Debug, PartialEq, Eq)]
pub struct Facet {
    /// Its name in a tag and in an address.
    pub key: &'static str,
    /// Its label beside one value.
    pub label: &'static str,
    /// Its heading over its values.
    pub heading: &'static str,
    /// What it is, in a line.
    pub note: &'static str,
}

/// The facets, in the order a page shows them.
pub const FACETS: [Facet; 5] = [
    Facet {
        key: "condition",
        label: "Condition",
        heading: "Conditions",
        note: "What a face meets: the condition its working is set against, by association in its tradition or in the Wheel's reading of it.",
    },
    Facet {
        key: "state",
        label: "State",
        heading: "States",
        note: "The state a working names, as already so.",
    },
    Facet {
        key: "lineage",
        label: "Lineage",
        heading: "Lineages",
        note: "The tradition or taxonomy a face is anchored in.",
    },
    Facet {
        key: "element",
        label: "Element",
        heading: "Elements",
        note: "A face's element: void, earth, water, fire, or air.",
    },
    Facet {
        key: "body",
        label: "Body",
        heading: "Body",
        note: "The body system or somatic locus a face's working is associated with, in its tradition or in the Wheel's reading of it.",
    },
];

/// The values of `element`, in their own order.
pub const ELEMENTS: [&str; 5] = ["void", "earth", "water", "fire", "air"];

/// The longest a value may be, in characters.
const LENGTH: usize = 40;

/// The facet a tag is under and its value, where it is under one of the five.
#[must_use]
pub fn faceted(tag: &str) -> Option<(&'static Facet, &str)> {
    let (key, value) = tag.split_once(':')?;
    let facet = FACETS.iter().find(|facet| facet.key == key)?;
    Some((facet, value))
}

/// Holds an entry's tags to their form, each given once. No facet says what
/// force a working works by, which the Wheel states of none (ADR 0035).
pub fn check(tree: &mut Tree, entry: &Entry) {
    let form = |tag: &str| {
        faceted(tag).is_some_and(|(facet, value)| {
            let element = facet.key != "element" || ELEMENTS.contains(&value);
            is_slug(value) && value.len() <= LENGTH && element
        })
    };
    for (i, tag) in entry.tags.iter().enumerate() {
        if !form(tag) {
            let facets = listed(&FACETS.map(|facet| facet.key), "or");
            let elements = listed(&ELEMENTS, "or");
            let why = format!(
                "is not a facet ({facets}) and a value of at most {LENGTH} letters, its words joined by hyphens; an element is {elements}"
            );
            tree.refuse(entry.file(), format!("the tag {tag} {why}"));
        } else if entry.tags[..i].contains(tag) {
            tree.refuse(entry.file(), format!("the tag {tag} is listed twice"));
        }
    }
}

/// `site/tags.toml`: the words of the values in use, and the whole values, that
/// a page shows otherwise than a tag writes them, as `vāyus` for `vayus`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    #[serde(default)]
    shown: BTreeMap<String, String>,
}

impl Words {
    pub fn load(tree: &mut Tree, entries: &[Entry]) -> Self {
        const FILE: &str = "site/tags.toml";
        let words: Self = tree.toml(FILE).unwrap_or_default();
        let tags = entries.iter().flat_map(|entry| &entry.tags);
        let values: BTreeSet<&str> = tags.filter_map(|tag| Some(faceted(tag)?.1)).collect();
        let mut used: BTreeSet<&str> = values.iter().flat_map(|value| value.split('-')).collect();
        used.extend(values);
        for (word, form) in &words.shown {
            tree.plain(format_args!("{FILE}: shown.{word}"), form);
            if !used.contains(word.as_str()) {
                tree.refuse(FILE, format!("shown.{word}: no tag in use holds it"));
            }
        }
        words
    }

    /// A value as a page shows it: in the form the table gives the whole of it,
    /// or else its hyphens as spaces and each word in its form.
    #[must_use]
    pub fn shown(&self, value: &str) -> String {
        if let Some(form) = self.shown.get(value) {
            return form.clone();
        }
        let words = value.split('-');
        let words = words.map(|word| self.shown.get(word).map_or(word, String::as_str));
        words.collect::<Vec<_>>().join(" ")
    }
}
