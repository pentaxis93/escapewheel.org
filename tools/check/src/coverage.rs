//! wff_web's coverage, made machine-readable from its two coverage documents
//! and its source at the pinned commit.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    /// The commit the list was made from.
    pub commit: String,
    /// Every element a coverage row names in its first column.
    pub elements: BTreeSet<String>,
    /// Every attribute-like word in a row's second column.
    pub words: BTreeSet<String>,
    /// Every upper-case name wff_web's source mentions; a data source the
    /// face reads that is not here cannot be one wff_web supplies.
    pub names: BTreeSet<String>,
    /// Every identifier wff_web's source mentions: an element or attribute
    /// the documents do not list, but the source names, may be handled.
    pub identifiers: BTreeSet<String>,
}

fn cells(line: &str) -> Vec<&str> {
    let t = line.trim();
    if !t.starts_with('|') {
        return Vec::new();
    }
    t.trim_matches('|').split('|').map(str::trim).collect()
}

fn backticked(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn words(cell: &str) -> Vec<String> {
    cell.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_alphabetic()))
        .map(str::to_string)
        .collect()
}

/// Upper-case names (three characters or more) in a source file.
pub fn upper_names(source: &str) -> Vec<String> {
    source
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| {
            w.len() >= 3
                && w.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && w.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_string)
        .collect()
}

impl Coverage {
    pub fn add_document(&mut self, markdown: &str) {
        for line in markdown.lines() {
            let c = cells(line);
            if c.len() < 2 || c[0].starts_with("---") || c[0] == "Elements / feature" {
                continue;
            }
            for e in backticked(c[0]) {
                for part in e.split(['/', ',']) {
                    let part = part.trim();
                    if !part.is_empty() {
                        self.elements.insert(part.to_string());
                    }
                }
            }
            for w in words(c[1]) {
                self.words.insert(w);
            }
            for b in backticked(c[1]) {
                for w in words(&b) {
                    self.words.insert(w);
                }
            }
        }
    }

    pub fn add_source(&mut self, typescript: &str) {
        self.names.extend(upper_names(typescript));
        self.identifiers.extend(words(typescript));
    }
}

#[cfg(test)]
mod tests {
    use super::Coverage;

    #[test]
    fn rows_give_elements_and_words() {
        let mut c = Coverage::default();
        c.add_document(
            "| Elements / feature | Attributes and behavior | Target | Evidence |\n|---|---|---|---|\n\
             | `Scene`, `Group`, `PartDraw` | x/y, pivotX/Y, angle, alpha | v4 | B |\n\
             | `Animation` | duration, interpolation, repeat | v4 | U |\n",
        );
        for e in ["Scene", "Group", "PartDraw", "Animation"] {
            assert!(c.elements.contains(e), "{e}");
        }
        for w in ["x", "y", "pivotX", "angle", "alpha", "duration", "repeat"] {
            assert!(c.words.contains(w), "{w}");
        }
        assert!(!c.elements.contains("Elements"));
    }

    #[test]
    fn the_source_gives_upper_case_names() {
        let mut c = Coverage::default();
        c.add_source("sources.SECONDS_SINCE_EPOCH = x; const y = \"UTC_TIMESTAMP\"; let Ab = 1;");
        assert!(c.names.contains("SECONDS_SINCE_EPOCH"));
        assert!(c.names.contains("UTC_TIMESTAMP"));
        assert!(!c.names.contains("Ab"));
        assert!(c.identifiers.contains("Ab") && c.identifiers.contains("sources"));
    }
}
