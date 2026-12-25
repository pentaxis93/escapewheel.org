//! The insights of a made-up Wheel: where each one stands.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::{change, parts, site, unkept_entry, write};
use site::check::check;
use site::insight::{self, Home, Insights};

/// The hub: an apex of two stations, and a pass of two, of which Damson has
/// no account and so no page.
const HUB: &str = r#"label = "The Hub"
name = "The vessel"
theme = "Made up"

[[set]]
group = "The apex"

[[set.station]]
name = "Alder"
seq = 0
line = "A made-up line."
text = "Made up for the tests."

[[set.station]]
name = "Birch"
seq = 1
line = "A made-up line."
text = "Made up for the tests."

[[set]]
group = "Pass 1 · The body"

[[set.station]]
name = "Cedar"
seq = 2
line = "A made-up line."
text = "Made up for the tests."

[[set.station]]
name = "Damson"
seq = 3
"#;

/// The second domain: two stations in no group.
const FAR: &str = r#"label = "Quarter I"
name = "Far currents"
theme = "Made up"

[[set]]

[[set.station]]
name = "Elder"
seq = 4
line = "A made-up line."
text = "Made up for the tests."

[[set.station]]
name = "Fir"
seq = 5
line = "A made-up line."
text = "Made up for the tests."
"#;

/// The made-up Wheel. Alder has three faces, cast in the order given here,
/// and the last of them, Lantern, has Field notes. Birch, Cedar, and Elder
/// have one face each.
fn wheel() -> tempfile::TempDir {
    let dir = site();
    let root = dir.path();
    parts(
        root,
        &[
            ("0-hub", HUB, "The hub's telling.\n"),
            ("1-far", FAR, "The far part's telling.\n"),
        ],
    );
    for (seq, face, name) in [
        (0, "ember", "Ember"),
        (0, "brine", "Brine"),
        (0, "lantern", "Lantern"),
        (1, "moss", "Moss"),
        (2, "flint", "Flint"),
        (4, "reed", "Reed"),
    ] {
        unkept_entry(root, seq, face, name);
    }
    write(
        root,
        "entries/0-lantern/field-notes.md",
        "Made up for the tests.\n",
    );
    dir
}

/// A sound record about `about`, entered on `on`.
fn record(root: &Path, id: &str, about: &[&str], on: &str) {
    write(
        root,
        &format!("site/insights/{id}.toml"),
        &format!(
            "about = {about:?}\nraised = \"brine\"\non = {on}\n\
             statement = \"Alder and Birch keep one horizon.\"\n\
             text = \"Ember and Brine set it at one height.\"\n\
             rests = [\"ember\", \"brine\"]\n\
             test = \"A third face that sets it elsewhere.\"\n"
        ),
    );
}

/// The insights `site check` gives a tree it passes.
fn checked(root: &Path) -> Insights {
    match check(root) {
        Ok(checked) => checked.insights,
        Err(problems) => panic!("{problems:#?}"),
    }
}

#[test]
fn the_made_up_wheel_passes() {
    let dir = wheel();
    assert!(checked(dir.path()).is_empty());
    // Two pages may each hold a station of one name.
    change(dir.path(), "site/wheel/1-far.toml", "\"Fir\"", "\"Alder\"");
    assert!(checked(dir.path()).is_empty());
}

#[test]
fn an_insight_stands_at_the_smallest_unit_that_holds_its_stations() {
    let dir = wheel();
    let root = dir.path();
    let pass = |domain: &str, pass: &str| Home::Pass {
        domain: domain.to_owned(),
        pass: pass.to_owned(),
    };
    let station = |key: &str| Home::Station(key.to_owned());
    let domain = |slug: &str| Home::Domain(slug.to_owned());
    // In the order of their ids, which all entered on one day are given in.
    let rows: [(&str, &[&str], Home, &str); 7] = [
        (
            "apex",
            &["alder", "birch"],
            pass("hub", "the-apex"),
            "/wheel/hub/",
        ),
        ("domains", &["alder", "elder"], Home::Wheel, "/wheel/"),
        (
            "one-pass",
            &["cedar", "damson"],
            pass("hub", "pass-1-the-body"),
            "/wheel/hub/",
        ),
        (
            "one-station",
            &["alder"],
            station("alder"),
            "/wheel/stations/0/",
        ),
        (
            "two-passes",
            &["birch", "cedar"],
            domain("hub"),
            "/wheel/hub/",
        ),
        (
            "ungrouped-one",
            &["elder"],
            station("elder"),
            "/wheel/stations/4/",
        ),
        (
            "ungrouped-two",
            &["elder", "fir"],
            domain("far"),
            "/wheel/far/",
        ),
    ];
    for (id, about, ..) in &rows {
        record(root, id, about, "2027-01-10");
    }
    let found = checked(root);
    let got: Vec<(&str, &Home, &str)> = found
        .iter()
        .map(|i| (i.id.as_str(), &i.home, i.page.as_str()))
        .collect();
    let want: Vec<(&str, &Home, &str)> = rows
        .iter()
        .map(|(id, _, home, page)| (*id, home, *page))
        .collect();
    assert_eq!(got, want);
    for (insight, (_, about, ..)) in found.iter().zip(&rows) {
        assert_eq!(insight.record.about, *about);
    }
}

#[test]
fn insights_are_ordered_by_the_day_they_entered_and_then_by_id() {
    let dir = wheel();
    let root = dir.path();
    record(root, "amber", &["alder"], "2027-02-01");
    record(root, "zinc", &["elder"], "2027-01-01");
    record(root, "copper", &["alder"], "2027-02-01");
    let ids: Vec<String> = checked(root).into_iter().map(|i| i.id).collect();
    assert_eq!(ids, ["zinc", "amber", "copper"]);
}

/// Asserts that the record `id` about `about` has no home in the tree at
/// `root`: it is left out with one problem, which names its file and `part`,
/// and `site check` gives that problem.
fn homeless(root: &Path, id: &str, about: &[&str], part: &str) {
    record(root, id, about, "2027-01-10");
    let (insights, problems) = insight::check(insight::load(root), &site::source::parts(root).0);
    assert!(insights.is_empty(), "{id} has a home");
    assert_eq!(problems.len(), 1, "{id}: {problems:#?}");
    let at = format!("site/insights/{id}.toml: ");
    assert!(problems[0].starts_with(&at), "{}", problems[0]);
    assert!(problems[0].contains(part), "{}", problems[0]);
    assert_eq!(check(root).err(), Some(problems));
    std::fs::remove_file(root.join(format!("site/insights/{id}.toml"))).unwrap();
}

#[test]
fn a_record_that_can_have_no_home_is_refused() {
    let dir = wheel();
    let root = dir.path();
    homeless(root, "about-nothing", &[], "about");
    homeless(root, "station-twice", &["alder", "birch", "alder"], "alder");
    homeless(root, "no-station", &["alder", "larch"], "larch");
    homeless(root, "no-page", &["damson"], "damson");
    // A second station of the name of the first, on another page.
    change(root, "site/wheel/1-far.toml", "\"Fir\"", "\"Alder\"");
    homeless(root, "two-stations", &["alder", "elder"], "alder");
}
