//! The insights of a made-up Wheel: where each one stands.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::{apart, change, parts, site, unkept_entry, write};
use site::check::{Text, check, texts, voice};
use site::insight::{self, Home, Insights};
use site::voice::Place;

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

/// Asserts that the record `id`, the one record in the tree at `root`, is
/// left out with one problem, which names its file and then `part`, and that
/// `site check` gives that problem. The record is taken out again.
fn refused(root: &Path, id: &str, part: &str) {
    let entries: Vec<_> = site::source::entries(root)
        .0
        .into_iter()
        .map(|entry| (entry, None))
        .collect();
    let (insights, problems) =
        insight::check(insight::load(root), &site::source::parts(root).0, &entries);
    assert!(insights.is_empty(), "{id} is not left out");
    assert_eq!(problems.len(), 1, "{id}: {problems:#?}");
    let at = format!("site/insights/{id}.toml: ");
    let why = problems[0].strip_prefix(&at);
    assert!(why.is_some_and(|why| why.contains(part)), "{}", problems[0]);
    assert_eq!(check(root).err(), Some(problems));
    std::fs::remove_file(root.join(format!("site/insights/{id}.toml"))).unwrap();
}

/// Asserts that the record `id` about `about` has no home.
fn homeless(root: &Path, id: &str, about: &[&str], part: &str) {
    record(root, id, about, "2027-01-10");
    refused(root, id, part);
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

/// A sound record that stands, a key and its TOML value to a row.
const STANDING: &[(&str, &str)] = &[
    ("about", r#"["alder", "birch"]"#),
    ("raised", r#""brine""#),
    ("on", "2027-01-10"),
    ("statement", r#""Alder and Birch keep one horizon.""#),
    ("text", r#""Ember and Brine set it at one height.""#),
    ("rests", r#"["ember", "brine"]"#),
    ("test", r#""A third face that sets it elsewhere.""#),
];

/// A sound record of an insight that did not hold.
const NOT_HELD: &[(&str, &str)] = &[
    ("about", r#"["alder", "birch"]"#),
    ("raised", r#""brine""#),
    ("on", "2027-01-10"),
    ("not_held", r#"{ text = "A horizon was proposed." }"#),
];

/// The TOML of `base` with `key` set to `value`, or taken out where there is
/// none.
fn with(base: &[(&str, &str)], key: &str, value: Option<&str>) -> String {
    base.iter()
        .filter(|(k, _)| *k != key)
        .copied()
        .chain(value.map(|value| (key, value)))
        .map(|(k, v)| format!("{k} = {v}\n"))
        .collect()
}

/// A TOML string of `n` words.
fn words(n: usize) -> String {
    format!("\"{}\"", vec!["word"; n].join(" "))
}

/// A TOML string of `n` characters.
fn chars(n: usize) -> String {
    format!("\"{}\"", "a".repeat(n))
}

/// A `not_held` table whose text is the TOML string `text`.
fn not_held(text: &str) -> String {
    format!("{{ text = {text} }}")
}

#[test]
fn a_record_that_breaks_a_rule_of_its_form_is_refused_for_it_alone() {
    let dir = wheel();
    let root = dir.path();
    let refuses = |id: &str, text: String, part: &str| {
        write(root, &format!("site/insights/{id}.toml"), &text);
        refused(root, id, part);
    };
    let standing = |id: &str, key: &str, value: Option<&str>| {
        refuses(id, with(STANDING, key, value), &format!("{key}:"));
    };
    let kept = |id: &str, key: &str, value: &str| {
        refuses(id, with(NOT_HELD, key, Some(value)), &format!("{key}:"));
    };

    // What a record that stands holds.
    standing("no-statement", "statement", None);
    standing("no-text", "text", None);
    standing("no-rests", "rests", None);
    standing("empty-rests", "rests", Some("[]"));
    standing("no-test", "test", None);

    // What one that did not hold may not.
    kept("kept-statement", "statement", r#""A horizon.""#);
    kept("kept-text", "text", r#""A horizon.""#);
    kept("kept-rests", "rests", r#"["ember"]"#);
    kept("kept-test", "test", r#""A third face.""#);
    kept("kept-rewording", "reworded_after", r#""ember""#);
    kept(
        "kept-bearing",
        "borne_out",
        r#"[{ by = "lantern", how = "making" }]"#,
    );

    standing("day-and-hour", "on", Some("2027-01-10T12:00:00"));

    standing("long-statement", "statement", Some(&chars(161)));
    standing(
        "marked-statement",
        "statement",
        Some(r#""**Alder** keeps one horizon.""#),
    );
    standing(
        "broken-statement",
        "statement",
        Some(r#""Alder keeps\none horizon.""#),
    );

    // The Markdown texts: their length in words, and what they may hold.
    standing("empty-text", "text", Some(r#""""#));
    standing("long-text", "text", Some(&words(121)));
    standing("empty-test", "test", Some(r#""""#));
    standing("long-test", "test", Some(&words(41)));
    standing("headed-text", "text", Some(r##""# A horizon\nEmber.""##));
    standing("headed-test", "test", Some(r##""# A third face""##));
    standing("markup-text", "text", Some(r#""<b>Ember</b> sets it.""#));
    standing("parted-test", "test", Some(r#""A face.\n\nAnother.""#));
    standing(
        "relative-link",
        "text",
        Some(r#""[Ember](ember) sets it.""#),
    );
    standing("bare-fragment", "test", Some(r##""[A face](#ember).""##));
    standing(
        "mail-link",
        "text",
        Some(r#""[Ember](mailto:a@example.org) sets it.""#),
    );
    for (id, text) in [
        ("empty-telling", r#""""#.to_owned()),
        ("long-telling", words(61)),
        ("headed-telling", r##""# A horizon""##.to_owned()),
        ("parted-telling", r#""Proposed.\n\nAgainst.""#.to_owned()),
        ("relative-telling", r#""[Ember](ember).""#.to_owned()),
    ] {
        refuses(
            id,
            with(NOT_HELD, "not_held", Some(&not_held(&text))),
            "not_held",
        );
    }
}

/// Asserts that the record `id`, the one record in the tree at `root`, passes
/// `site check`. The record is taken out again.
fn passes(root: &Path, id: &str, text: String) {
    let path = format!("site/insights/{id}.toml");
    write(root, &path, &text);
    let found: Vec<String> = checked(root).into_iter().map(|i| i.id).collect();
    assert_eq!(found, [id]);
    std::fs::remove_file(root.join(path)).unwrap();
}

#[test]
fn a_sound_record_passes_at_the_limits_of_its_form() {
    let dir = wheel();
    let root = dir.path();
    let standing = |id: &str, key: &str, value: &str| {
        passes(root, id, with(STANDING, key, Some(value)));
    };
    standing("full-statement", "statement", &chars(160));
    standing("full-text", "text", &words(120));
    standing("full-test", "test", &words(40));
    standing(
        "whole-address",
        "text",
        r#""[The record](https://example.org/horizon) sets it.""#,
    );
    standing(
        "plain-address",
        "text",
        r#""[The record](http://example.org/horizon) sets it.""#,
    );
    standing("site-path", "text", r#""[Alder](/wheel/stations/0/).""#);
    // A string of three quotes ends in a new line, which parts nothing.
    standing("ended-test", "test", r#""A third face,\nset elsewhere.\n""#);
    standing("parted-text", "text", r#""Ember.\n\nBrine.""#);
    passes(root, "not-held", with(NOT_HELD, "", None));
    passes(
        root,
        "full-telling",
        with(NOT_HELD, "not_held", Some(&not_held(&words(60)))),
    );
}

/// The TOML of `base` with each key of `changes` set to its value.
fn changed(base: &[(&str, &str)], changes: &[(&str, &str)]) -> String {
    base.iter()
        .filter(|(key, _)| !changes.iter().any(|(changed, _)| changed == key))
        .chain(changes)
        .map(|(k, v)| format!("{k} = {v}\n"))
        .collect()
}

#[test]
fn a_record_that_names_a_casting_it_may_not_is_refused_for_it_alone() {
    let dir = wheel();
    let root = dir.path();
    let refuses = |id: &str, base: &[(&str, &str)], changes: &[(&str, &str)], key: &str| {
        let path = format!("site/insights/{id}.toml");
        write(root, &path, &changed(base, changes));
        refused(root, id, &format!("{key}:"));
    };
    let standing = |id: &str, changes: &[(&str, &str)], key: &str| {
        refuses(id, STANDING, changes, key);
    };
    let bearing = |id: &str, changes: &[(&str, &str)]| {
        refuses(id, STANDING, changes, "borne_out");
    };

    // A face with no entry, under each key that names one, and one named
    // twice among those the words rest on.
    standing(
        "rests-unknown",
        &[("rests", r#"["ember", "sorrel"]"#)],
        "rests",
    );
    standing(
        "rests-twice",
        &[("rests", r#"["ember", "brine", "ember"]"#)],
        "rests",
    );
    standing("raised-unknown", &[("raised", r#""sorrel""#)], "raised");
    standing(
        "reworded-unknown",
        &[("reworded_after", r#""sorrel""#)],
        "reworded_after",
    );
    bearing(
        "bearer-unknown",
        &[("borne_out", r#"[{ by = "sorrel", how = "making" }]"#)],
    );
    refuses(
        "untold-raiser-unknown",
        NOT_HELD,
        &[("raised", r#""sorrel""#)],
        "raised",
    );
    refuses(
        "against-unknown",
        NOT_HELD,
        &[(
            "not_held",
            r#"{ text = "Proposed.", against = { by = "sorrel", how = "making" } }"#,
        )],
        "against",
    );

    // A casting that cannot bear the words out. Alder's three faces were cast
    // in the order ember, brine, lantern.
    bearing(
        "bearer-rested-on",
        &[
            ("rests", r#"["ember", "brine", "lantern"]"#),
            ("borne_out", r#"[{ by = "lantern", how = "making" }]"#),
        ],
    );
    bearing(
        "bearer-raised-it",
        &[
            ("rests", r#"["ember"]"#),
            ("borne_out", r#"[{ by = "brine", how = "making" }]"#),
        ],
    );
    bearing(
        "bearer-reworded-it",
        &[
            ("reworded_after", r#""lantern""#),
            ("borne_out", r#"[{ by = "lantern", how = "making" }]"#),
        ],
    );
    bearing(
        "bearer-twice",
        &[(
            "borne_out",
            r#"[{ by = "lantern", how = "making" }, { by = "lantern", how = "making" }]"#,
        )],
    );
    bearing(
        "bearer-before-raiser",
        &[
            ("rests", r#"["brine"]"#),
            ("borne_out", r#"[{ by = "ember", how = "making" }]"#),
        ],
    );
    // A rewording at another station does not lift the raiser's order.
    bearing(
        "bearer-before-raiser-reworded-elsewhere",
        &[
            ("reworded_after", r#""moss""#),
            ("rests", r#"["brine"]"#),
            ("borne_out", r#"[{ by = "ember", how = "making" }]"#),
        ],
    );
    bearing(
        "bearer-before-rewording",
        &[
            ("raised", r#""ember""#),
            ("reworded_after", r#""lantern""#),
            ("rests", r#"["ember"]"#),
            ("borne_out", r#"[{ by = "brine", how = "making" }]"#),
        ],
    );

    // A wear is told as a link to Field notes, which only Lantern has.
    bearing(
        "bearer-worn-unnoted",
        &[("borne_out", r#"[{ by = "moss", how = "wear" }]"#)],
    );
    refuses(
        "against-worn-unnoted",
        NOT_HELD,
        &[(
            "not_held",
            r#"{ text = "Proposed.", against = { by = "brine", how = "wear" } }"#,
        )],
        "against",
    );
}

/// Two faces with no station, listed heron first.
const APART: &str = r#"heading = "Station not yet known"

[[face]]
face = "heron"
at = 4
line = "A line."
text = "A sentence."
note = "A note."

[[face]]
face = "ibis"
at = 4
line = "A line."
text = "A sentence."
note = "A note."
"#;

#[test]
fn a_casting_that_may_bear_on_an_insight_passes() {
    let dir = wheel();
    let root = dir.path();
    apart(root, APART);
    unkept_entry(root, 4, "heron", "Heron");
    unkept_entry(root, 4, "ibis", "Ibis");
    let standing = |id: &str, changes: &[(&str, &str)]| {
        passes(root, id, changed(STANDING, changes));
    };
    let against = |id: &str, table: &str| {
        passes(root, id, changed(NOT_HELD, &[("not_held", table)]));
    };

    // The words may rest on the casting they were reworded after, and a later
    // one bears them out.
    standing(
        "reworded-and-borne-out",
        &[
            ("raised", r#""ember""#),
            ("reworded_after", r#""brine""#),
            ("borne_out", r#"[{ by = "lantern", how = "making" }]"#),
        ],
    );
    standing(
        "bearer-worn",
        &[("borne_out", r#"[{ by = "lantern", how = "wear" }]"#)],
    );
    // The order of two castings at two stations is not the site's to hold.
    standing(
        "bearer-elsewhere",
        &[
            ("raised", r#""moss""#),
            ("rests", r#"["moss"]"#),
            ("borne_out", r#"[{ by = "ember", how = "making" }]"#),
        ],
    );
    // Nor is the order of two faces apart, however they are listed.
    standing(
        "bearer-apart",
        &[
            ("raised", r#""ibis""#),
            ("rests", r#"["ibis"]"#),
            ("borne_out", r#"[{ by = "heron", how = "making" }]"#),
        ],
    );
    against(
        "against-worn",
        r#"{ text = "Proposed.", against = { by = "lantern", how = "wear" } }"#,
    );
    // What went against it has no order to keep.
    against(
        "against-earlier",
        r#"{ text = "Proposed.", against = { by = "ember", how = "making" } }"#,
    );
}

#[test]
fn the_voice_reads_an_insights_words() {
    let dir = wheel();
    let root = dir.path();
    assert_eq!(voice(root), Vec::<String>::new());
    // One word the made-up voice refuses in each text a record holds.
    write(
        root,
        "site/insights/stands.toml",
        &changed(
            STANDING,
            &[
                ("statement", r#""Alder and zorp keep one horizon.""#),
                ("text", r#""Ember and Brine set it with *zorps*.""#),
                ("test", r#""A third face that is zorpself.""#),
            ],
        ),
    );
    write(
        root,
        "site/insights/fell.toml",
        &changed(
            NOT_HELD,
            &[("not_held", r#"{ text = "A blick was proposed." }"#)],
        ),
    );
    assert_eq!(checked(root).len(), 2);
    let mut found = voice(root);
    found.sort();
    assert_eq!(
        found,
        [
            ("fell", "not_held.text", "blick", 2),
            ("stands", "statement", "zorp", 1),
            ("stands", "test", "zorpself", 1),
            ("stands", "text", "zorps", 1),
        ]
        .map(|(id, key, word, clause)| format!(
            "site/insights/{id}.toml: {key}: \"{word}\" breaks clause {clause} of the voice reference"
        ))
    );
    // The statement is one plain line, and the others are Markdown.
    let mut read: Vec<(String, bool)> = texts(root)
        .into_iter()
        .filter(|t| t.at.starts_with("site/insights/"))
        .map(|t| (t.at, t.markdown))
        .collect();
    read.sort();
    assert_eq!(
        read,
        [
            ("fell.toml: not_held.text", true),
            ("stands.toml: statement", false),
            ("stands.toml: test", true),
            ("stands.toml: text", true),
        ]
        .map(|(at, markdown)| (format!("site/insights/{at}"), markdown))
    );
}

#[test]
fn the_voice_reads_the_lines_the_tool_sets_on_a_page() {
    let dir = wheel();
    let gathered = texts(dir.path());
    for line in [
        "The statements below are the Wheel's own, drawn at the making of the workings named. Each gives what it rests on and what would test it.",
        "Insights that reach beyond this station, each told where it stands:",
    ] {
        let read: Vec<&Text> = gathered.iter().filter(|t| t.words == line).collect();
        assert_eq!(read.len(), 1, "{line}");
        assert_eq!(read[0].place, Place::Elsewhere);
    }
}
