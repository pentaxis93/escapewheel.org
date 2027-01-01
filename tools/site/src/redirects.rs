//! The addresses the site served before the Map and the Thread were parted
//! (ADR 0034): `site/redirects.toml`, read and checked. Each old address of an
//! entry or a station leads to its page for good, each old bookmark on a
//! domain's page to the pass that took its place, and each old entry keeps the
//! identity its feed item was published under.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::source::{anchor, one_line};

/// The file, from the repository's root.
pub const FILE: &str = "site/redirects.toml";

/// The old addresses, as their file lists them.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Redirects {
    #[serde(default, rename = "entry")]
    pub entries: Vec<MovedEntry>,
    #[serde(default, rename = "station")]
    pub stations: Vec<MovedStation>,
    #[serde(default, rename = "fragment")]
    pub fragments: Vec<MovedFragment>,
    #[serde(default)]
    pub(crate) withdrawn: Vec<Withdrawn>,
}

/// An entry first published under a station's number.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedEntry {
    /// The last segment of its old address, as `6-interval`.
    pub from: String,
    /// The entry's directory now, which is its address.
    pub entry: String,
    /// The number that address began with. It is the second of the day at
    /// which the entry's feed item says it was published.
    pub legacy_seq: u32,
    /// The file name of the share card it last had there, as
    /// `card-<hash>.png`. A page shared before the cutover names it, so the
    /// entry's card is served there too.
    pub card: Option<String>,
}

/// A station whose page was addressed by its number.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedStation {
    pub from: u32,
    /// The station's slug.
    pub station: String,
}

/// A bookmark on a domain's page whose pass has another name now.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedFragment {
    /// The domain, by its slug.
    pub domain: String,
    pub from: String,
    /// The id of the pass on the same page that `from` leads to.
    pub to: String,
}

/// An address taken back on purpose, and why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Withdrawn {
    /// The published path, bookmark, or feed item's `id`.
    pub address: String,
    pub reason: String,
}

/// What the old addresses may lead to.
#[derive(Debug, Default)]
pub struct Live<'a> {
    /// The published entries, each by its directory.
    pub entries: BTreeSet<&'a str>,
    /// The stations that have a page, by slug.
    pub stations: BTreeSet<String>,
    /// The ids on each domain's page, by the domain's slug.
    pub ids: BTreeMap<&'a str, BTreeSet<String>>,
    /// Those of them that are a pass's.
    pub passes: BTreeMap<&'a str, BTreeSet<String>>,
}

impl MovedEntry {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/entries/{}/", self.from)
    }
}

impl MovedStation {
    #[must_use]
    pub fn path(&self) -> String {
        format!("/wheel/stations/{}/", self.from)
    }
}

impl Redirects {
    /// The old address of the entry in this directory, where it has one.
    #[must_use]
    pub fn entry(&self, slug: &str) -> Option<&MovedEntry> {
        self.entries.iter().find(|moved| moved.entry == slug)
    }

    /// The old address of the station of this slug, where it has one.
    #[must_use]
    pub fn station(&self, slug: &str) -> Option<&MovedStation> {
        self.stations.iter().find(|moved| moved.station == slug)
    }

    /// The old bookmarks that lead to an id on a domain's page.
    pub fn bookmarks<'a>(
        &'a self,
        domain: &'a str,
        to: &'a str,
    ) -> impl Iterator<Item = &'a str> + 'a {
        self.fragments
            .iter()
            .filter(move |moved| moved.domain == domain && moved.to == to)
            .map(|moved| moved.from.as_str())
    }

    /// What is wrong with the list, given what the site serves.
    #[must_use]
    pub fn problems(&self, live: &Live<'_>) -> Vec<String> {
        let mut problems = Vec::new();
        self.entry_problems(live, &mut problems);
        self.station_problems(live, &mut problems);
        self.fragment_problems(live, &mut problems);
        for gone in &self.withdrawn {
            if gone.reason.trim().is_empty() {
                problems.push(format!("{FILE}: {}: withdrawn for no reason", gone.address));
            }
        }
        problems
    }

    fn entry_problems(&self, live: &Live<'_>, problems: &mut Vec<String>) {
        let mut entries = BTreeSet::new();
        let mut froms = BTreeSet::new();
        for moved in &self.entries {
            let at = format!("{FILE}: the entry {:?}", moved.from);
            // Castings at one station shared its number, so two old addresses
            // may give one number. The name tells them apart.
            if moved.from != format!("{}-{}", moved.legacy_seq, moved.entry) {
                problems.push(format!(
                    "{at}: an old address is its legacy_seq and its entry, as {}-{}",
                    moved.legacy_seq, moved.entry
                ));
            }
            if moved.legacy_seq >= 24 * 60 * 60 {
                problems.push(format!(
                    "{at}: its legacy_seq {} is no second of a day",
                    moved.legacy_seq
                ));
            }
            if let Some(card) = &moved.card
                && !is_card(card)
            {
                problems.push(format!(
                    "{at}: its card {card:?} is not named as card-<hash>.png"
                ));
            }
            if !froms.insert(&moved.from) {
                problems.push(format!("{at}: listed twice"));
            }
            if !entries.insert(&moved.entry) {
                problems.push(format!(
                    "{at}: another old address leads to {:?}, and an entry has one",
                    moved.entry
                ));
            }
            if live.entries.contains(moved.from.as_str()) {
                problems.push(format!("{at}: a published entry has that address"));
            }
            if !live.entries.contains(moved.entry.as_str()) {
                problems.push(format!("{at}: no published entry is {:?}", moved.entry));
            }
        }
    }

    fn station_problems(&self, live: &Live<'_>, problems: &mut Vec<String>) {
        let mut slugs = BTreeSet::new();
        let mut froms = BTreeSet::new();
        for moved in &self.stations {
            let at = format!("{FILE}: the station {}", moved.from);
            if !froms.insert(moved.from) {
                problems.push(format!("{at}: listed twice"));
            }
            if !slugs.insert(&moved.station) {
                problems.push(format!(
                    "{at}: another old address leads to {:?}, and a station has one",
                    moved.station
                ));
            }
            if live.stations.contains(&moved.from.to_string()) {
                problems.push(format!("{at}: a station's page has that address"));
            }
            if !live.stations.contains(&moved.station) {
                problems.push(format!(
                    "{at}: no station with a page has the slug {:?}",
                    moved.station
                ));
            }
        }
        // The old stations were numbered from 0 with none left out.
        for (expected, from) in (0..).zip(&froms) {
            if expected != *from {
                problems.push(format!("{FILE}: the station {expected} is not listed"));
                break;
            }
        }
    }

    fn fragment_problems(&self, live: &Live<'_>, problems: &mut Vec<String>) {
        let mut froms = BTreeSet::new();
        for moved in &self.fragments {
            let at = format!("{FILE}: the bookmark {}#{}", moved.domain, moved.from);
            if moved.from.is_empty() || anchor(&moved.from) != moved.from {
                problems.push(format!("{at}: not an id as a name gives one"));
            }
            if !froms.insert((&moved.domain, &moved.from)) {
                problems.push(format!("{at}: listed twice"));
            }
            let Some(ids) = live.ids.get(moved.domain.as_str()) else {
                problems.push(format!("{at}: no domain has the slug {:?}", moved.domain));
                continue;
            };
            if ids.contains(&moved.from) {
                problems.push(format!("{at}: its page still has that id of its own"));
            }
            // The page gives a former id beside a pass's heading alone.
            if !live
                .passes
                .get(moved.domain.as_str())
                .is_some_and(|passes| passes.contains(&moved.to))
            {
                problems.push(format!("{at}: its page has no pass {:?}", moved.to));
            }
        }
    }
}

/// Whether a file is named as the render names a card: by the first twelve
/// hex digits of its SHA-256.
fn is_card(name: &str) -> bool {
    name.strip_prefix("card-")
        .and_then(|rest| rest.strip_suffix(".png"))
        .is_some_and(|hash| {
            hash.len() == 12 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
}

/// Reads the list. A tree without the file has no old address.
///
/// # Errors
///
/// Why it cannot be read.
pub fn load(root: &Path) -> Result<Redirects, String> {
    match fs::read_to_string(root.join(FILE)) {
        Ok(text) => {
            toml::from_str(&text).map_err(|e| format!("{FILE}: {}", one_line(&e.to_string())))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Redirects::default()),
        Err(e) => Err(format!("{FILE}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"
[[entry]]
from = "0-salt-and-void"
entry = "salt-and-void"
legacy_seq = 0

[[entry]]
from = "0-isobar"
entry = "isobar"
legacy_seq = 0

[[station]]
from = 0
station = "banishing"

[[station]]
from = 1
station = "strength"

[[fragment]]
domain = "hub"
from = "pass-1-the-body"
to = "pass-1-the-vayus"
"#;

    fn list(text: &str) -> Redirects {
        toml::from_str(text).unwrap()
    }

    fn live() -> Live<'static> {
        Live {
            entries: ["salt-and-void", "isobar", "fresh"].into(),
            stations: ["banishing", "strength", "conjunction"]
                .map(str::to_owned)
                .into(),
            ids: [(
                "hub",
                ["the-apex", "pass-1-the-vayus", "banishing"]
                    .map(str::to_owned)
                    .into(),
            )]
            .into(),
            passes: [(
                "hub",
                ["the-apex", "pass-1-the-vayus"].map(str::to_owned).into(),
            )]
            .into(),
        }
    }

    /// The one problem that a change to the list makes.
    fn problem(from: &str, to: &str) -> String {
        assert_eq!(LIST.matches(from).count(), 1, "{from}");
        let problems = list(&LIST.replace(from, to)).problems(&live());
        assert_eq!(problems.len(), 1, "{problems:?}");
        problems.into_iter().next().unwrap()
    }

    #[test]
    fn castings_at_one_station_may_share_its_old_number() {
        let list = list(LIST);
        assert_eq!(list.problems(&live()), Vec::<String>::new());
        assert_eq!(list.entry("isobar").unwrap().path(), "/entries/0-isobar/");
        assert!(list.entry("fresh").is_none());
        assert_eq!(
            list.station("strength").unwrap().path(),
            "/wheel/stations/1/"
        );
        assert!(list.station("conjunction").is_none());
        assert_eq!(
            list.bookmarks("hub", "pass-1-the-vayus")
                .collect::<Vec<_>>(),
            ["pass-1-the-body"]
        );
        assert_eq!(list.bookmarks("east", "pass-1-the-vayus").count(), 0);
    }

    #[test]
    fn an_old_entry_keeps_its_number_and_leads_to_a_published_face() {
        assert!(
            problem(
                "entry = \"isobar\"\nlegacy_seq = 0",
                "entry = \"isobar\"\nlegacy_seq = 7"
            )
            .contains("as 7-isobar")
        );
        assert!(
            problem(
                "from = \"0-isobar\"\nentry = \"isobar\"",
                "from = \"0-lost\"\nentry = \"lost\""
            )
            .contains("no published entry is \"lost\"")
        );
        assert!(
            problem(
                "from = \"0-isobar\"\nentry = \"isobar\"\nlegacy_seq = 0",
                "from = \"86400-isobar\"\nentry = \"isobar\"\nlegacy_seq = 86400"
            )
            .contains("no second of a day")
        );
        assert!(
            problem(
                "from = \"0-isobar\"\nentry = \"isobar\"\nlegacy_seq = 0",
                "from = \"3-salt-and-void\"\nentry = \"salt-and-void\"\nlegacy_seq = 3"
            )
            .contains("an entry has one")
        );
    }

    #[test]
    fn an_old_card_is_named_by_its_bytes() {
        let named = |card: &str| {
            let list = list(&LIST.replacen(
                "legacy_seq = 0",
                &format!("legacy_seq = 0\ncard = \"{card}\""),
                1,
            ));
            list.problems(&live())
        };
        assert_eq!(named("card-0123456789ab.png"), Vec::<String>::new());
        for card in [
            "card.png",
            "card-0123456789AB.png",
            "../card-0123456789ab.png",
        ] {
            let problems = named(card);
            assert_eq!(problems.len(), 1, "{card}: {problems:?}");
            assert!(problems[0].contains("is not named as"), "{problems:?}");
        }
    }

    #[test]
    fn an_old_address_never_takes_a_live_one() {
        let mut live = live();
        live.entries.insert("0-isobar");
        live.stations.insert("1".to_owned());
        let problems = list(LIST).problems(&live);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("a published entry has that address"));
        assert!(problems[1].contains("a station's page has that address"));
    }

    #[test]
    fn every_old_station_number_leads_to_one_station_with_a_page() {
        assert!(problem("station = \"strength\"", "station = \"lost\"").contains("\"lost\""));
        assert!(problem("station = \"strength\"", "station = \"banishing\"").contains("has one"));
        assert!(problem("from = 1\n", "from = 2\n").contains("the station 1 is not listed"));
        assert!(problem("from = 1\n", "from = 0\n").contains("listed twice"));
    }

    #[test]
    fn an_old_bookmark_leads_to_a_live_id_and_shadows_none() {
        assert!(problem("domain = \"hub\"", "domain = \"lost\"").contains("no domain"));
        assert!(problem("pass-1-the-body", "banishing").contains("id of its own"));
        assert!(problem("pass-1-the-vayus", "pass-2-alchemy").contains("no pass"));
        // A station's id is on the page, and takes no former one.
        assert!(problem("to = \"pass-1-the-vayus\"", "to = \"banishing\"").contains("no pass"));
        assert!(problem("pass-1-the-body", "Pass 1").contains("as a name gives one"));
    }

    #[test]
    fn a_key_the_list_does_not_have_is_refused() {
        let extra = LIST.replacen("legacy_seq = 0", "legacy_seq = 0\nnumber = 0", 1);
        assert!(toml::from_str::<Redirects>(&extra).is_err());
        assert!(toml::from_str::<Redirects>("[[address]]\nfrom = \"a\"\n").is_err());
    }

    #[test]
    fn a_tree_without_the_list_has_no_old_address() {
        let root = tempfile::tempdir().unwrap();
        let list = load(root.path()).unwrap();
        assert!(list.entries.is_empty() && list.stations.is_empty() && list.fragments.is_empty());
    }
}
