//! The addresses the site served before the Map and the Thread were parted (ADR
//! 0034), `site/redirects.toml`: each old address of an entry or a station leads
//! to its page for good, each old bookmark on a domain's page to the pass that
//! took its place, and each old entry keeps the identity its feed item was
//! published under. Beside them are the addresses taken back on purpose.

use serde::Deserialize;

use crate::destination::{Destinations, Kind};
use crate::text::{is_hex, is_slug};
use crate::tree::Tree;
use crate::wheel::{Part, Pass};

pub const FILE: &str = "site/redirects.toml";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Redirects {
    #[serde(default, rename = "entry")]
    pub entries: Vec<MovedEntry>,
    #[serde(default, rename = "station")]
    pub stations: Vec<MovedStation>,
    #[serde(default, rename = "fragment")]
    fragments: Vec<MovedFragment>,
    #[serde(default)]
    pub withdrawn: Vec<Withdrawn>,
}

/// An entry first published under a station's number.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedEntry {
    /// Its directory now.
    pub entry: String,
    /// The number that address began with: the second of the day at which its
    /// feed item says it was published.
    pub legacy_seq: u16,
    /// The share card it last had there, as `card-<hash>.png`, which a page
    /// shared before the cutover names.
    pub card: Option<String>,
}

/// A station whose page was addressed by its number.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedStation {
    from: u32,
    /// Its slug.
    pub station: String,
}

/// A bookmark on a domain's page whose pass has another name now.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MovedFragment {
    domain: String,
    from: String,
    /// The pass on the same page that it leads to.
    to: String,
}

/// An address taken back on purpose, and why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Withdrawn {
    /// The published path, bookmark, or feed item's `id`.
    pub address: String,
    pub reason: String,
}

impl MovedEntry {
    #[must_use]
    pub fn path(&self) -> String {
        Kind::Working.path(&format!("{}-{}", self.legacy_seq, self.entry))
    }
}

impl MovedStation {
    #[must_use]
    pub fn path(&self) -> String {
        Kind::Station.path(&self.from.to_string())
    }
}

impl Redirects {
    /// The old address of the entry in this directory.
    #[must_use]
    pub fn entry(&self, slug: &str) -> Option<&MovedEntry> {
        self.entries.iter().find(|moved| moved.entry == slug)
    }

    /// The old address of the station of this slug.
    #[must_use]
    pub fn station(&self, slug: &str) -> Option<&MovedStation> {
        self.stations.iter().find(|moved| moved.station == slug)
    }

    /// The old bookmarks that lead to the pass `to` on a domain's page.
    pub fn bookmarks<'a>(&'a self, domain: &'a str, to: &'a str) -> impl Iterator<Item = &'a str> {
        let moved = self.fragments.iter();
        let moved = moved.filter(move |moved| moved.domain == domain && moved.to == to);
        moved.map(|moved| moved.from.as_str())
    }
}

/// The addresses as the file gives them, each taken back with its reason.
pub fn read(tree: &mut Tree) -> Redirects {
    let redirects: Redirects = tree.toml(FILE).unwrap_or_default();
    for Withdrawn { address, reason } in &redirects.withdrawn {
        tree.plain(format_args!("{FILE}: {address}: its reason"), reason);
    }
    redirects
}

/// The old addresses, each held to a page or a pass that is there. The render
/// writes no address twice, and a publication loses none (`kept`).
pub fn load(tree: &mut Tree, parts: &[Part], pages: &Destinations) -> Redirects {
    let redirects = read(tree);
    let entries = redirects.entries.iter();
    let entries = entries.map(|moved| (moved.path(), Kind::Working.path(&moved.entry)));
    let stations = redirects.stations.iter();
    let stations = stations.map(|moved| (moved.path(), Kind::Station.path(&moved.station)));
    for (from, to) in entries.chain(stations) {
        if !pages.contains_key(&to) || pages.contains_key(&from) {
            tree.refuse(
                FILE,
                format!("{from} leads to {to}, and {to} alone is a page"),
            );
        }
    }
    for card in redirects
        .entries
        .iter()
        .filter_map(|moved| moved.card.as_ref())
    {
        let hash = card
            .strip_prefix("card-")
            .and_then(|card| card.strip_suffix(".png"));
        if !hash.is_some_and(|hash| is_hex(hash, 12)) {
            tree.refuse(FILE, format!("{card} is not named as card-<hash>.png"));
        }
    }
    for MovedFragment { domain, from, to } in &redirects.fragments {
        let mut domains = parts.iter().filter(|part| part.slug == *domain);
        let leads =
            domains.any(|part| part.passes.iter().map(Pass::anchor).any(|pass| pass == *to));
        if !leads || !is_slug(from) {
            tree.refuse(
                FILE,
                format!("{domain}#{from} leads to {to}, which is no pass there"),
            );
        }
    }
    redirects
}
