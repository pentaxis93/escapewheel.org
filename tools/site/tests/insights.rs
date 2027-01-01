//! The insights of a made-up Wheel: where each one stands.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::{FakeCards, apart, chords, parts, quarters, site, unkept_entry, write};
use pulldown_cmark::{Event, Parser, Tag};
use site::check::{Text, check, texts, voice};
use site::insight::{self, Home, Insights};
use site::render::{Mode, render};
use site::voice::Place;

/// The hub: an apex of two stations, and a pass of two, of which Damson has
/// no account and so no page.
const HUB: &str = r#"label = "The Hub"
name = "The vessel"
theme = "Made up"

[[pass]]
name = "The apex"
apex = true

[[pass.station]]
name = "Alder"
line = "A made-up line."
text = "Made up for the tests."

[[pass.station]]
name = "Birch"
line = "A made-up line."
text = "Made up for the tests."

[[pass]]
name = "Pass 1 · The body"

[[pass.station]]
name = "Cedar"
line = "A made-up line."
text = "Made up for the tests."

[[pass.station]]
name = "Damson"
"#;

/// The second domain: one pass of two stations.
const FAR: &str = r#"label = "Quarter I"
name = "Far currents"
theme = "Made up"

[[pass]]
name = "Pass 1 · The shore"

[[pass.station]]
name = "Elder"
line = "A made-up line."
text = "Made up for the tests."

[[pass.station]]
name = "Fir"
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
    for (n, face, name) in [
        (0, "ember", "Ember"),
        (0, "brine", "Brine"),
        (0, "lantern", "Lantern"),
        (1, "moss", "Moss"),
        (2, "flint", "Flint"),
        (4, "reed", "Reed"),
    ] {
        unkept_entry(root, n, face, name);
    }
    write(
        root,
        "entries/lantern/field-notes.md",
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
            "/wheel/stations/alder/",
        ),
        (
            "shore-one",
            &["elder"],
            station("elder"),
            "/wheel/stations/elder/",
        ),
        (
            "shore-two",
            &["elder", "fir"],
            pass("far", "pass-1-the-shore"),
            "/wheel/far/",
        ),
        (
            "two-passes",
            &["birch", "cedar"],
            domain("hub"),
            "/wheel/hub/",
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
fn a_station_keeps_no_address_that_an_insight_on_its_page_holds() {
    let s = wheel();
    let root = s.path();
    record(root, "one-horizon", &["alder"], "2026-12-01");
    let primer = "name = \"Alder\"\nline = \"A made-up line.\"\ntext = '''\n# Alder\n\n*№ 0 · The Hub*\n\n{#one-horizon}\n\nMade up for the tests.\n'''";
    common::change(
        root,
        "site/wheel/0-hub.toml",
        "name = \"Alder\"\nline = \"A made-up line.\"\ntext = \"Made up for the tests.\"",
        primer,
    );
    assert_eq!(
        check(root).err(),
        Some(vec![
            "site/wheel/0-hub.toml: Alder: the kept address #one-horizon is another id on its page"
                .to_owned()
        ])
    );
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
    let (insights, problems) = insight::check(
        insight::load(root),
        &site::source::parts(root).0,
        &entries,
        "https://escapewheel.org",
    );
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
    // The form of a record's texts: what one may hold is on a short list, a
    // link is written one way, and its address is a page of the site or an
    // outside source.
    for (id, text) in [
        ("listed-text", r#""- Ember sets it.""#),
        // The indentation of a first line is Markdown's, and makes code.
        ("indented-text", r#""\n    Ember sets it.""#),
        (
            "titled-link",
            r#""[Alder](/wheel/stations/alder/ 'Alder') keeps it.""#,
        ),
        ("unused-definition", r#""Ember sets it.\n\n[a]: /method/""#),
        ("unworded-link", r#""Ember sets it. [](/method/)""#),
        // A no-break space written as an entity shows nothing either.
        ("blank-link", r#""Ember sets it. [ &nbsp; ](/method/)""#),
        (
            "unended-path",
            r#""[Alder](/wheel/stations/alder) keeps it.""#,
        ),
        // Its path ends as a page's does, so the query alone refuses it.
        (
            "queried-path",
            r#""[The Method](/method/?view=plain#a-part) keeps it.""#,
        ),
        (
            "own-origin",
            r#""[Alder](https://escapewheel.org/wheel/stations/alder/) keeps it.""#,
        ),
        (
            "plain-address",
            r#""[The record](http://example.org/horizon) sets it.""#,
        ),
        ("hostless-address", r#""See [the record](https://#note).""#),
        ("slashed-address", r#""See [the record](https:///record).""#),
        (
            "port-address",
            r#""See [the record](https://example.org:wrong/record).""#,
        ),
        (
            "backslashed-path",
            r#""See [the record](/\\example.org/).""#,
        ),
    ] {
        standing(id, "text", Some(text));
    }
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
    standing("site-path", "text", r#""[Alder](/wheel/stations/alder/).""#);
    standing("site-fragment", "text", r#""[Terms](/glossary/#a-term).""#);
    standing(
        "queried-address",
        "text",
        r#""[The record](https://example.org/horizon?view=plain) sets it.""#,
    );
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
cast_at = "elder"
line = "A line."
text = "A sentence."
note = "A note."

[[face]]
face = "ibis"
cast_at = "elder"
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

/// `site render` of the tree at `root`, into a new folder: a preview, since
/// the made-up faces have no kept code to publish.
fn rendered(root: &Path) -> tempfile::TempDir {
    let out = tempfile::tempdir().unwrap();
    let mode = Mode {
        preview: true,
        cards: &FakeCards,
    };
    render(root, out.path(), &mode).unwrap();
    out
}

#[test]
fn a_station_page_tells_its_insights_whole_in_both_forms() {
    let dir = wheel();
    let root = dir.path();
    // One that stands at Alder, one told at its pass, and one not held.
    for (id, toml) in [
        (
            "one-line",
            "about = [\"alder\"]\nraised = \"brine\"\non = 2027-01-10\n\
             statement = \"A made-up statement.\"\ntext = \"Its evidence.\"\n\
             rests = [\"brine\"]\ntest = \"A face that differs would go against it.\"\n\
             borne_out = [{ by = \"moss\", how = \"making\" }, \
             { by = \"lantern\", how = \"wear\" }]\n",
        ),
        (
            "one-pair",
            "about = [\"alder\", \"birch\"]\nraised = \"brine\"\non = 2027-01-10\n\
             statement = \"A wider statement.\"\ntext = \"Its evidence.\"\n\
             rests = [\"brine\"]\ntest = \"A face that differs would go against it.\"\n",
        ),
        (
            "one-lost",
            "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
             [not_held]\ntext = \"It was proposed.\"\n\
             against = { by = \"lantern\", how = \"wear\" }\n",
        ),
    ] {
        write(root, &format!("site/insights/{id}.toml"), toml);
    }
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    // After Workings, and before the path.
    let lead = insight::LEAD.replace('\'', "&#39;");
    let section = format!(
        r#"<section class="insights">
<h2>Insights</h2>
<p>{lead}</p>
<h3 id="one-line">A made-up statement.</h3>
<p>Its evidence.</p>
<p>Rests on: <a href="/entries/brine/">Brine</a>.</p>
<p><strong>Held.</strong> Raised at the making of Brine. Borne out by <a href="/entries/moss/">Moss</a> and in the wear of <a href="/entries/lantern/#field-notes">Lantern</a>.</p>
<p>What would test it: A face that differs would go against it.</p>
<p>{beyond}</p>
<ul>
<li><a href="/wheel/hub/#one-pair">A wider statement.</a> Untested.</li>
</ul>
<h3>Raised and not held</h3>
<ul>
<li id="one-lost"><p>It was proposed.</p>
<p>Raised at the making of Ember. Gone against in the wear of <a href="/entries/lantern/#field-notes">Lantern</a>.</p>
</li>
</ul>
</section>
"#,
        beyond = insight::BEYOND,
    );
    let html = read("index.html");
    let want = format!("</ul></section>\n{section}<nav class=\"path-nav\"");
    assert!(html.contains(&want), "{html}");

    let section = format!(
        r#"## Insights

{lead}

<a id="one-line"></a>
### A made-up statement.

Its evidence.

Rests on: [Brine](/entries/brine/index.md).

**Held.** Raised at the making of Brine. Borne out by [Moss](/entries/moss/index.md) and in the wear of [Lantern](/entries/lantern/index.md#field-notes).

What would test it: A face that differs would go against it.

{beyond}

- [A wider statement.](/wheel/hub/index.md#one-pair) Untested.

### Raised and not held

- <a id="one-lost"></a>It was proposed.

  Raised at the making of Ember. Gone against in the wear of [Lantern](/entries/lantern/index.md#field-notes).
"#,
        lead = insight::LEAD,
        beyond = insight::BEYOND,
    );
    let md = read("index.md");
    let want = format!("- [#3 Lantern](/entries/lantern/index.md)\n\n{section}\n[Stations](");
    assert!(md.contains(&want), "{md}");
}

/// Writes a record that stands, its `rest` the keys that differ, as TOML.
fn stated(root: &Path, id: &str, about: &[&str], statement: &str, text: &str, rest: &str) {
    write(
        root,
        &format!("site/insights/{id}.toml"),
        &format!(
            "about = {about:?}\non = 2027-01-10\nstatement = \"{statement}\"\n\
             text = \"{text}\"\n\
             test = \"A face that differs would go against it.\"\n{rest}"
        ),
    );
}

/// The keys of a record raised at Brine's making and resting on it.
const AT_BRINE: &str = "raised = \"brine\"\nrests = [\"brine\"]\n";

/// The one section of `page` that `heading` opens, whole.
fn section_of<'a>(page: &'a str, heading: &str) -> &'a str {
    let start = page
        .find(&format!("<section class=\"insights\">\n{heading}"))
        .unwrap_or_else(|| panic!("no section under {heading}: {page}"));
    let end = start + page[start..].find("</section>\n").unwrap();
    &page[start..end + "</section>\n".len()]
}

#[test]
fn each_other_kind_of_home_tells_its_insights_in_both_forms() {
    let dir = wheel();
    let root = dir.path();
    let terms = std::fs::read_to_string(root.join("site/glossary.toml")).unwrap();
    write(
        root,
        "site/glossary.toml",
        &format!(
            "{terms}\n[[term]]\nname = \"Zorple\"\nforms = [\"zorple\"]\n\
             definition = \"A made-up term.\"\nown = true\n"
        ),
    );
    // The apex's, with a statement that a heading in Markdown would end at.
    stated(
        root,
        "apex-one",
        &["alder", "birch"],
        "Alder and Birch keep one #",
        "The zorple again.",
        "raised = \"brine\"\nrests = [\"ember\", \"brine\"]\n",
    );
    // A pass with a station that has no page.
    stated(
        root,
        "body-one",
        &["cedar", "damson"],
        "A body statement.",
        "Its evidence.",
        AT_BRINE,
    );
    stated(
        root,
        "domain-one",
        &["birch", "cedar"],
        "A domain statement.",
        "The zorple is level.",
        &format!("{AT_BRINE}reworded_after = \"lantern\"\n"),
    );
    write(
        root,
        "site/insights/domain-lost.toml",
        "about = [\"birch\", \"cedar\"]\nraised = \"brine\"\non = 2027-01-10\n\
         [not_held]\ntext = \"It was proposed.\"\n\
         against = { by = \"lantern\", how = \"making\" }\n",
    );
    stated(
        root,
        "wheel-one",
        &["alder", "elder"],
        "A statement of the whole.",
        "Its evidence.",
        "raised = \"brine\"\nrests = [\"brine\", \"ember\", \"reed\"]\n\
         borne_out = [{ by = \"moss\", how = \"making\" }, { by = \"lantern\", how = \"wear\" }, \
         { by = \"flint\", how = \"making\" }]\n",
    );
    let out = rendered(root);
    let read = |name: &str| std::fs::read_to_string(out.path().join(name)).unwrap();
    let untested = "No later casting is recorded as testing it.";

    // The domain's own stands directly before the passes' index.
    let hub = read("wheel/hub/index.html");
    let domain = section_of(&hub, "<h2>Insights</h2>");
    assert!(
        hub.contains(&format!("{domain}<nav class=\"passes\"")),
        "{hub}"
    );
    assert!(domain.contains("<h3 id=\"domain-one\">A domain statement.</h3>"));
    assert!(domain.contains(&format!(
        "<p><strong>Untested.</strong> Raised at the making of Brine and reworded after \
         Lantern. {untested}</p>"
    )));
    assert!(domain.ends_with(
        "<h3>Raised and not held</h3>\n<ul>\n<li id=\"domain-lost\"><p>It was proposed.</p>\n\
         <p>Raised at the making of Brine.</p>\n</li>\n</ul>\n</section>\n"
    ));

    // A pass's stands after its stations, its headings one level lower.
    let apex = section_of(&hub, "<h3>Insights</h3>");
    assert!(hub.contains(&format!(
        "{apex}</section>\n<section class=\"pass\" id=\"pass-1-the-body\">"
    )));
    assert!(apex.contains("<h4 id=\"apex-one\">Alder and Birch keep one #</h4>"));
    assert!(apex.contains(
        "<p>Rests on: <a href=\"/entries/ember/\">Ember</a> and \
         <a href=\"/entries/brine/\">Brine</a>.</p>"
    ));
    assert!(apex.contains(&format!(
        "<p><strong>Untested.</strong> Raised at the making of Brine. {untested}</p>"
    )));
    assert!(hub.contains("id=\"body-one\">A body statement.</h4>"));

    // A term links at its first use on the page, and the glossary counts it.
    let term = "<a class=\"term\" href=\"/glossary/#zorple\">zorple</a>";
    assert_eq!(hub.matches(term).count(), 1);
    assert!(domain.contains(term));
    let glossary = read("glossary/index.html");
    let start = glossary.find("<dt id=\"zorple\">").unwrap();
    let definition = &glossary[start..start + glossary[start..].find("</dd>").unwrap()];
    let locators = definition.split_once("<p class=\"locators\">").unwrap().1;
    assert!(locators.contains("href=\"/wheel/hub/\""), "{definition}");

    let md = read("wheel/hub/index.md");
    let at = |needle: &str| md.find(needle).unwrap_or_else(|| panic!("{needle}: {md}"));
    assert!(at("\n## Insights\n") < at("<a id=\"domain-one\"></a>\n### A domain statement.\n"));
    at(
        "- <a id=\"domain-lost\"></a>It was proposed.\n\n  Raised at the making of Brine.\n\n## The apex\n",
    );
    at("\n### Insights\n");
    at("<a id=\"apex-one\"></a>\n#### Alder and Birch keep one \\#\n");
    at("go against it.\n\n## Pass 1 · The body\n");

    // The Wheel's is last on its page.
    let map = read("wheel/index.html");
    let whole = section_of(&map, "<h2>Insights</h2>");
    assert!(map.contains(&format!("{whole}\n</main>")), "{map}");
    assert!(whole.contains(
        "<p>Rests on: <a href=\"/entries/brine/\">Brine</a>, \
         <a href=\"/entries/ember/\">Ember</a>, and <a href=\"/entries/reed/\">Reed</a>.</p>"
    ));
    assert!(whole.contains(
        "<p><strong>Held.</strong> Raised at the making of Brine. Borne out by \
         <a href=\"/entries/moss/\">Moss</a> and <a href=\"/entries/flint/\">Flint</a>, and in \
         the wear of <a href=\"/entries/lantern/#field-notes\">Lantern</a>.</p>"
    ));
    let map = read("wheel/index.md");
    assert!(map.contains("\n\n## Insights\n\n"), "{map}");
    assert!(map.ends_with("What would test it: A face that differs would go against it.\n"));

    // A station points to each that stands elsewhere, and a station with no
    // page has none to point from.
    let cedar = read("wheel/stations/cedar/index.html");
    assert!(section_of(&cedar, "<h2>Insights</h2>").ends_with(
        "<ul>\n<li><a href=\"/wheel/hub/#body-one\">A body statement.</a> Untested.</li>\n\
         <li><a href=\"/wheel/hub/#domain-one\">A domain statement.</a> Untested.</li>\n\
         </ul>\n</section>\n"
    ));
    assert!(
        read("wheel/stations/elder/index.md")
            .contains("- [A statement of the whole.](/wheel/index.md#wheel-one) Held.\n")
    );
    assert!(!out.path().join("wheel/stations/damson").exists());
}

#[test]
fn a_text_of_several_paragraphs_and_links_is_told_alike_in_both_forms() {
    let dir = wheel();
    let root = dir.path();
    let to_wear = "[the *wear*\\nof Lantern](/entries/lantern/#field-notes)";
    stated(
        root,
        "one-line",
        &["alder"],
        "A made-up statement.",
        &format!("See [a **record**](https://example.org/horizon#line).\\n\\nAnd {to_wear}."),
        AT_BRINE,
    );
    write(
        root,
        "site/insights/one-lost.toml",
        &format!(
            "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
             [not_held]\ntext = \"Against {to_wear}.\"\n"
        ),
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    let linked = "<a href=\"/entries/lantern/#field-notes\">the <em>wear</em>\nof Lantern</a>";
    for want in [
        "<p>See <a href=\"https://example.org/horizon#line\">a <strong>record</strong></a>.</p>\n"
            .to_owned(),
        format!("<p>And {linked}.</p>"),
        format!("<p>Against {linked}.</p>"),
    ] {
        assert!(html.contains(&want), "{want}: {html}");
    }
    // The twin carries each text as written, its link led to the page's twin.
    let md = read("index.md");
    let led = "[the *wear*\nof Lantern](/entries/lantern/index.md#field-notes)";
    for want in [
        format!(
            "\n\nSee [a **record**](https://example.org/horizon#line).\n\nAnd {led}.\n\nRests on:"
        ),
        // In a line not held, the second line stays in the list's item.
        format!("</a>Against {}.\n", led.replace('\n', "\n  ")),
    ] {
        assert!(md.contains(&want), "{want}: {md}");
    }
}

#[test]
fn a_mark_that_closes_no_link_reads_in_the_twin_as_on_the_page() {
    let dir = wheel();
    let root = dir.path();
    let mark = "The mark ](/method/) recurs.";
    let linked = "[A ](/method/) mark](/method/).";
    stated(
        root,
        "one-line",
        &["alder"],
        mark,
        &format!("{mark}\\n\\n{}", linked.replace("A ]", "A \\\\]")),
        AT_BRINE,
    );
    write(
        root,
        "site/insights/one-lost.toml",
        &format!(
            "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
             [not_held]\ntext = \"{mark}\"\n"
        ),
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    assert!(html.contains(&format!("<p>{mark}</p>")), "{html}");
    let md = read("index.md");
    let written = "The mark \\]\\(/method/) recurs.";
    for want in [
        format!(" The mark \\]\\(/method/) recurs.\n\n{written}\n\n"),
        // The mark in a link's words stays, and the link itself is led.
        "[A \\]\\(/method/) mark](/method/index.md).".to_owned(),
        format!("</a>{written}\n"),
    ] {
        assert!(md.contains(&want), "{want}: {md}");
    }
}

/// Whether some link of the Markdown `md` leads to `to`.
fn leads(md: &str, to: &str) -> bool {
    Parser::new(md)
        .any(|event| matches!(event, Event::Start(Tag::Link { dest_url, .. }) if *dest_url == *to))
}

#[test]
fn a_definition_of_the_page_makes_no_link_of_an_insights_words() {
    let dir = wheel();
    let root = dir.path();
    // Alder's account defines a label, which the whole twin reads by.
    let account = "text = \"Made up for the tests.\"";
    let hub = root.join("site/wheel/0-hub.toml");
    let defined = std::fs::read_to_string(&hub).unwrap().replacen(
        account,
        "text = \"Made up.\\n\\n[reference]: https://example.org/source\"",
        1,
    );
    std::fs::write(&hub, defined).unwrap();
    // In words alone, and in a link's own words.
    let words = "The notation [reference] appears, and [a [reference] too](/method/).";
    stated(
        root,
        "one-line",
        &["alder"],
        "A made-up statement.",
        words,
        AT_BRINE,
    );
    write(
        root,
        "site/insights/one-lost.toml",
        &format!(
            "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
             [not_held]\ntext = \"{words}\"\n"
        ),
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    assert!(html.contains("The notation [reference] appears"), "{html}");
    let md = read("index.md");
    let written = "The notation \\[reference\\] appears, and \
                   [a \\[reference\\] too](/method/index.md).";
    assert_eq!(md.matches(written).count(), 2, "{md}");
    assert!(!leads(&md, "https://example.org/source"), "{md}");
    assert!(leads(&md, "/method/index.md"), "{md}");
}

#[test]
fn an_address_that_holds_a_link_mark_leads_alike_in_both_forms() {
    let dir = wheel();
    let root = dir.path();
    // Each is one link's address, whatever it holds. The twin must not take
    // the mark inside it for the start of another.
    let text = "[One](https://example.org/archive](2026)) and \
                [two](https://example.org/see](/method/)).";
    stated(
        root,
        "one-line",
        &["alder"],
        "A made-up statement.",
        text,
        AT_BRINE,
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    for to in [
        "https://example.org/archive%5D(2026)",
        "https://example.org/see%5D(/method/)",
    ] {
        assert!(html.contains(&format!("href=\"{to}\"")), "{to}: {html}");
    }
    let md = read("index.md");
    let want = "[One](https://example.org/archive%5D(2026)) and \
                [two](https://example.org/see%5D(/method/)).";
    assert!(md.contains(want), "{md}");
}

#[test]
fn a_text_is_checked_as_it_is_told() {
    let dir = wheel();
    let root = dir.path();
    // A no-break space is no space to Markdown, so what follows one opens no
    // block. It is prose to the check, and must stay prose where it is told.
    write(
        root,
        "site/insights/one-line.toml",
        &format!(
            "about = [\"alder\"]\non = 2027-01-10\nstatement = \"A made-up statement.\"\n\
             text = \"\\n\\n\\u00a0# A line of evidence.\\n\"\n\
             test = \"\\u00a0- A face that differs.\\n\"\n{AT_BRINE}"
        ),
    );
    write(
        root,
        "site/insights/one-lost.toml",
        "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
         [not_held]\ntext = \"\\u00a01. It was proposed.\"\n",
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    for want in [
        "<p>\u{a0}# A line of evidence.</p>",
        "<p>What would test it: \u{a0}- A face that differs.</p>",
        "<p>\u{a0}1. It was proposed.</p>",
    ] {
        assert!(html.contains(want), "{want}: {html}");
    }
    let md = read("index.md");
    for want in [
        "\n\n\u{a0}# A line of evidence.\n\n",
        "What would test it: \u{a0}- A face that differs.\n",
        "</a>\u{a0}1. It was proposed.\n",
    ] {
        assert!(md.contains(want), "{want}: {md}");
    }
}

#[test]
fn a_text_ends_its_lines_alike_in_both_forms() {
    let dir = wheel();
    let root = dir.path();
    // A carriage return ends a line in Markdown, alone or before a line feed.
    write(
        root,
        "site/insights/one-line.toml",
        &format!(
            "about = [\"alder\"]\non = 2027-01-10\nstatement = \"A made-up statement.\"\n\
             text = \"\\r\\rIts evidence.\"\n\
             test = \"\\r\\rA face that differs.\"\n{AT_BRINE}"
        ),
    );
    write(
        root,
        "site/insights/one-lost.toml",
        "about = [\"alder\"]\nraised = \"ember\"\non = 2027-01-10\n\
         [not_held]\ntext = \"\\r\\nIt was\\rproposed.\"\n",
    );
    let out = rendered(root);
    let read = |name: &str| {
        std::fs::read_to_string(out.path().join("wheel/stations/alder").join(name)).unwrap()
    };

    let html = read("index.html");
    assert!(
        html.contains("<p>What would test it: A face that differs.</p>"),
        "{html}"
    );
    let md = read("index.md");
    assert!(!md.contains('\r'), "{md:?}");
    // The label and the test are one paragraph, as on the page.
    assert!(
        md.contains("\n\nWhat would test it: A face that differs.\n"),
        "{md:?}"
    );
    // Every line of a line not held stays inside its item.
    assert!(md.contains("</a>It was\n  proposed.\n"), "{md:?}");
}

#[test]
fn a_broken_library_link_in_an_insight_fails_the_render() {
    let dir = wheel();
    let root = dir.path();
    stated(
        root,
        "one-line",
        &["alder"],
        "A made-up statement.",
        "See [a text](/library/nothing/).",
        AT_BRINE,
    );
    let out = tempfile::tempdir().unwrap();
    let mode = Mode {
        preview: true,
        cards: &FakeCards,
    };
    let problems = render(root, out.path(), &mode).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("/library/nothing/")),
        "{problems:#?}"
    );
}

/// Every file under `dir`, by its path from there.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(at) = open.pop() {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap().to_str().unwrap();
                found.insert(rel.to_owned(), std::fs::read(path).unwrap());
            }
        }
    }
    found
}

/// The files of `before`, each address that `after` gives a search file in
/// place of the one it had: in the paths, the assets and their list, the
/// search page, and `llms.txt`, and nowhere else. The index holds each
/// page's text, and it and the script that reads it are named by their
/// bytes, so a change to any page's text renames them (ADR 0021). An insight
/// is let into the index at that cost, since one left out of search would hide
/// from a reader what its page is there to show.
fn readdressed(
    before: BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> BTreeMap<String, Vec<u8>> {
    let addresses = |files: &BTreeMap<String, Vec<u8>>| -> BTreeMap<String, String> {
        serde_json::from_slice(&files[site::assets::MANIFEST]).unwrap()
    };
    let new = addresses(after);
    let renamed: Vec<(String, String)> = addresses(&before)
        .into_iter()
        .filter(|(source, old)| new[source] != *old)
        .map(|(source, old)| {
            assert!(
                ["assets/search.js", "assets/search.json"].contains(&source.as_str()),
                "{source} was renamed"
            );
            (old, new[&source].clone())
        })
        .collect();
    let put = |text: String| {
        renamed
            .iter()
            .fold(text, |text, (old, new)| text.replace(old, new))
    };
    before
        .into_iter()
        .map(|(path, bytes)| {
            let names = path.starts_with("assets/")
                || [site::assets::MANIFEST, "search/index.html", "llms.txt"]
                    .contains(&path.as_str());
            let bytes = match String::from_utf8(bytes) {
                Ok(text) if names => put(text).into_bytes(),
                Ok(text) => text.into_bytes(),
                Err(binary) => binary.into_bytes(),
            };
            (put(path), bytes)
        })
        .collect()
}

#[test]
fn records_change_only_the_pages_that_show_them() {
    let dir = site();
    let root = dir.path();
    chords(root);
    quarters(root);
    // The Quarters have no stations, and the Wheel's own insight needs one
    // beyond the Hub.
    let east = std::fs::read_to_string(root.join("site/wheel/1-east.toml")).unwrap();
    write(
        root,
        "site/wheel/1-east.toml",
        &format!(
            "{east}\n[[pass]]\nname = \"Pass 1 · The shore\"\n\n[[pass.station]]\nname = \"Shore\"\n"
        ),
    );
    let before = files(rendered(root).path());
    for (id, about) in [
        ("apex-one", ["banishing", "strength"]),
        ("domain-one", ["banishing", "calcination"]),
        ("wheel-one", ["banishing", "shore"]),
    ] {
        stated(
            root,
            id,
            &about,
            "A made-up statement.",
            "Its evidence.",
            "raised = \"panthera\"\nrests = [\"salt-and-void\"]\n",
        );
    }
    let out = rendered(root);
    let after = files(out.path());
    // Lists of pages, and Statistics, keep their very bytes.
    for path in [
        "sitemap.xml",
        "feed.xml",
        "statistics/index.html",
        "statistics/index.md",
    ] {
        assert_eq!(before[path], after[path], "{path}");
    }
    let before = readdressed(before, &after);
    assert!(before.keys().eq(after.keys()));
    let changed: Vec<&str> = after
        .iter()
        .filter(|(path, bytes)| before.get(*path) != Some(bytes))
        .map(|(path, _)| path.as_str())
        .collect();
    // So `llms.txt` differs only in the search index's address.
    let index = changed
        .iter()
        .position(|path| path.starts_with("assets/search-"))
        .expect("the search index holds the new text");
    let mut changed = changed;
    changed.remove(index);
    assert_eq!(
        changed,
        [
            "wheel/hub/index.html",
            "wheel/hub/index.md",
            "wheel/index.html",
            "wheel/index.md",
        ]
    );
    // On the Wheel's page the section follows the faces apart.
    let map = std::fs::read_to_string(out.path().join("wheel/index.html")).unwrap();
    assert!(map.find("class=\"apart\"").unwrap() < map.find("class=\"insights\"").unwrap());
}
