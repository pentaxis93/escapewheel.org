//! `site check`: the source tree, before anything renders.

use std::collections::BTreeMap;
use std::path::Path;

use crate::claim::Known;
use crate::copy::{self, Copy, Offer};
use crate::destination::{self, Destinations, Gap};
use crate::door::{self, Welcome};
use crate::entry::{self, Entry};
use crate::face;
use crate::glossary::{self, Term};
use crate::insight::{self, Insight};
use crate::lens::{self, Lenses};
use crate::library::{self, Library};
use crate::philosophy::{self, Philosophy};
use crate::prayers;
use crate::redirects::{self, Redirects};
use crate::settings::{self, Settings};
use crate::study::{self, Study};
use crate::tags::Words;
use crate::tree::Tree;
use crate::wheel::{self, Apart, Layers, Part};

/// Everything the site is made from, read and held to its rules.
pub struct Checked {
    pub settings: Settings,
    /// The pages' written copy, by name.
    pub copy: Copy,
    pub dedication: Option<String>,
    /// The introduction of the first sequence, which gives it its page.
    pub first_sequence: Option<String>,
    pub welcome: Option<Welcome>,
    pub offer: Option<Offer>,
    /// The Wheel's parts, the Hub first.
    pub parts: Vec<Part>,
    pub layers: Option<Layers>,
    /// The faces that have no station.
    pub apart: Apart,
    /// The workings, in the Wheel's order.
    pub entries: Vec<Entry>,
    /// How a page shows the values of the tags.
    pub words: Words,
    pub philosophy: Philosophy,
    pub lenses: Lenses,
    pub terms: Vec<Term>,
    pub destinations: Destinations,
    pub gaps: Vec<Gap>,
    pub redirects: Redirects,
    pub library: Library,
    pub insights: Vec<Insight>,
    /// The studies, the newest first.
    pub studies: Vec<Study>,
    /// What breaks no rule and is worth a look.
    pub notices: Vec<String>,
}

/// Reads the whole of `tree`. What is wrong with it is among its problems, and
/// where there are any, what is read may not be whole.
fn read(tree: &mut Tree) -> Option<Checked> {
    let settings = settings::load(tree)?;
    let copy = copy::load(tree);
    let approaches = copy.get("approaches").map_or("", String::as_str);
    let first_sequence = copy::first_sequence(tree);
    let parts = wheel::load(tree);
    let apart = wheel::apart(tree);
    let entries = entry::load(tree, &parts, &apart, first_sequence.is_some());
    prayers::check(tree, &entries);
    face::packages(tree);
    let philosophy = philosophy::load(tree);
    let lenses = lens::load(tree);
    let terms = glossary::load(tree, &lenses);
    let names = terms.iter().map(|term| (term.name.as_str(), term));
    let known = Known {
        terms: names.collect::<BTreeMap<_, _>>(),
        lenses: &lenses,
    };
    let destinations = destination::load(tree, &parts, &entries, &philosophy.essays, &known);
    lens::watch(tree, &lenses, &destinations);
    let welcome = door::load(tree);
    if let Some(welcome) = &welcome {
        welcome.check(tree, &destinations);
    }
    Some(Checked {
        offer: copy::offer(tree, &settings, approaches),
        dedication: copy::dedication(tree),
        layers: wheel::layers(tree),
        words: Words::load(tree, &entries),
        gaps: destination::gaps(tree, &destinations),
        redirects: redirects::load(tree, &parts, &destinations),
        library: library::load(tree),
        insights: insight::load(tree, &parts, &entries),
        studies: study::load(tree, &parts),
        settings,
        copy,
        first_sequence,
        welcome,
        parts,
        apart,
        entries,
        philosophy,
        lenses,
        terms,
        destinations,
        notices: std::mem::take(&mut tree.notices),
    })
}

/// The source tree at `root`, where every rule holds.
///
/// # Errors
///
/// Every problem found, one line each.
pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
    let mut tree = Tree::new(root);
    let read = read(&mut tree);
    tree.sound(read)
}
