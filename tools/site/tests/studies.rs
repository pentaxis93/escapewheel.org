//! The Wheel's own studies: what a study's file may hold, and its pages.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;

use common::{FakeCards, change, write};
use site::check::{check, texts};
use site::render::{Mode, render};

const LIST: &str = "site/studies/lamp-list.toml";

/// The made-up Wheel with chords, its library, and three studies: two about
/// its pass `Pass 1 · The body`, one of them corrected, and one about none.
fn wheel() -> tempfile::TempDir {
    let site = common::site();
    let root = site.path();
    common::chords(root);
    common::library(root);
    common::glossary(root, common::TONOS);
    common::readings(root, common::TONOS_READING);
    common::studies(root);
    site
}

/// Renders the site at `root` and reads a file of it.
fn rendered(root: &Path) -> impl Fn(&str) -> String {
    let out = root.join("out");
    let mode = Mode {
        preview: false,
        cards: &FakeCards,
    };
    render(root, &out, &mode).unwrap();
    move |file| fs::read_to_string(out.join(file)).unwrap()
}

/// That `page` holds each line of `held`, each after the one before it.
fn holds(file: &str, page: &str, held: &str) {
    let mut rest = page;
    for part in held.lines().map(str::trim) {
        let at = rest.find(part);
        assert!(at.is_some(), "{file} holds no {part}, in order:\n{page}");
        rest = &rest[at.unwrap() + part.len()..];
    }
}

#[test]
fn a_study_has_its_page_and_its_place() {
    let site = wheel();
    let read = rendered(site.path());
    for (file, held) in [
        (
            "studies/index.html",
            r#"<h1>Studies</h1>
               The Wheel's own research
               <a href="/studies/wicks/">Wicks</a>
               No made-up book says where its wicks were cut.
               2027-01-20
               <a href="/studies/lamp-list/">
               2027-01-10
               <a href="/studies/lamp-oil/">
               2027-01-05"#,
        ),
        (
            "studies/index.md",
            "## [Wicks](/studies/wicks/index.md)
             [Where the made-up lamp list comes from](/studies/lamp-list/index.md)
             [What the made-up lamps burn](/studies/lamp-oil/index.md)",
        ),
        (
            "studies/lamp-list/index.html",
            r#"<h1>Where the made-up lamp list comes from</h1>
               Published <time datetime="2027-01-10">2027-01-10</time> · About <a href="/wheel/hub/#pass-1-the-body">Pass 1 · The body</a></div>
               <a href="/library/made-book/#two">in its second part</a>
               <h2 id="lists">The two lists</h2>
               <a rel="prev" href="/studies/wicks/">
               <a rel="up" href="/studies/">Studies</a>
               <a rel="next" href="/studies/lamp-oil/">"#,
        ),
        (
            "studies/lamp-list/index.md",
            "# Where the made-up lamp list comes from
             Published 2027-01-10 · About [Pass 1 · The body](/wheel/hub/index.md#pass-1-the-body)
             [in its second part](/library/made-book/index.md#two)
             ## The two lists {#lists}
             ← [Wicks](/studies/wicks/index.md) · [Studies](/studies/index.md) · [What the made-up lamps burn](/studies/lamp-oil/index.md) →",
        ),
        (
            "studies/lamp-oil/index.html",
            r#"Published <time datetime="2027-01-05">2027-01-05</time> · Corrected <time datetime="2027-02-01">2027-02-01</time>"#,
        ),
        (
            "studies/lamp-oil/index.md",
            "Published 2027-01-05 · Corrected 2027-02-01 · About [Pass 1",
        ),
        (
            "wheel/hub/index.html",
            r#"<section class="pass" id="pass-1-the-body">
               Its source texts</a></p>
               <p>Study: <a href="/studies/lamp-list/">Where the made-up lamp list comes from</a></p>
               <p>Study: <a href="/studies/lamp-oil/">What the made-up lamps burn</a></p>
               Calcination"#,
        ),
        (
            "wheel/hub/index.md",
            "## Pass 1 · The body
             Study: [Where the made-up lamp list comes from](/studies/lamp-list/index.md)
             Study: [What the made-up lamps burn](/studies/lamp-oil/index.md)
             Calcination",
        ),
        ("index.html", r#"<a href="/studies/">Studies</a>"#),
        (
            "studies/index.html",
            r#"<a href="/studies/" aria-current="page">Studies</a>"#,
        ),
        (
            "search/index.html",
            r#"<a href="/studies/">Studies</a> lead to every page"#,
        ),
        (
            "statistics/index.html",
            "href=\"/studies/\"\nhref=\"/studies/lamp-list/\"",
        ),
        (
            "llms.txt",
            "/studies/index.md
             /studies/wicks/index.md
             /studies/lamp-list/index.md
             /studies/lamp-oil/index.md",
        ),
        (
            "sitemap.xml",
            "/studies/</loc></url>
             /studies/lamp-list/</loc><lastmod>2027-01-10</lastmod>
             /studies/lamp-oil/</loc><lastmod>2027-02-01</lastmod>",
        ),
    ] {
        holds(file, &read(file), held);
    }
    let out = site.path().join("out");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    for held in [
        r#""path":"/studies/""#,
        r#""path":"/studies/lamp-list/""#,
        "Whether either maker had seen",
    ] {
        assert!(index.contains(held), "the search index holds no {held}");
    }
}

#[test]
fn a_site_with_no_study_leads_to_none() {
    let site = common::site();
    common::chords(site.path());
    let read = rendered(site.path());
    assert!(!site.path().join("out/studies").exists());
    for file in [
        "index.html",
        "wheel/hub/index.html",
        "wheel/hub/index.md",
        "search/index.html",
        "statistics/index.html",
        "llms.txt",
        "sitemap.xml",
    ] {
        assert!(!read(file).contains("/studies/"), "{file}");
    }
}

#[test]
fn a_file_that_is_no_study_is_refused() {
    for (old, new, why) in [
        ("title = ", "heading = ", "unknown field `heading`"),
        ("published = 2027-01-10\n", "", "missing field `published`"),
        (
            "passes = [\"/wheel/hub/#pass-1-the-body\"]\n",
            "",
            "missing field `passes`",
        ),
        (
            "title = \"Where the made-up lamp list comes from\"",
            "title = \" \"",
            "title is blank",
        ),
        ("#pass-1-the-body", "#pass-9", "is no pass of the Wheel"),
        (
            "2027-01-10",
            "2027-01-10T12:00:00Z",
            "published must be a date alone",
        ),
        (
            "published = 2027-01-10",
            "published = 2027-01-10\ncorrected = 2027-01-09",
            "corrected is before published",
        ),
        (
            "Two made-up books",
            "## Books\n\nTwo made-up books",
            "open with a paragraph",
        ),
        (
            "## The two lists",
            "# The two lists",
            "headings begin at level 2",
        ),
        ("Two made-up books", "Two <b>made-up</b> books", "raw HTML"),
    ] {
        let site = wheel();
        change(site.path(), LIST, old, new);
        let problems = check(site.path()).err().unwrap_or_default();
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with(LIST) && p.contains(why)),
            "{why}: {problems:#?}"
        );
    }
    let site = wheel();
    write(site.path(), "site/studies/notes.md", "A note.\n");
    let problems = check(site.path()).err().unwrap_or_default();
    assert!(
        problems.iter().any(|p| p.contains("only a study's file")),
        "{problems:#?}"
    );
}

#[test]
fn the_voice_reads_a_studys_title_and_text() {
    let site = wheel();
    let read: Vec<String> = texts(site.path()).into_iter().map(|t| t.at).collect();
    for at in [format!("{LIST}: title"), format!("{LIST}: text")] {
        assert!(read.contains(&at), "{at}");
    }
}
