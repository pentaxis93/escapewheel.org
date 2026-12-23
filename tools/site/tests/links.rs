//! `site links`, on made-up renderings.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;

use site::links::list;

/// A rendering of the given pages, each as its path and its text.
fn rendering(pages: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in pages {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    dir
}

fn lines(rendering: &Path, page: Option<&str>) -> Vec<String> {
    list(rendering, page).unwrap()
}

#[test]
fn a_term_link_is_listed_with_its_page_and_section() {
    let dir = rendering(&[(
        "entries/9-unison/index.html",
        r#"<h2 class="label" id="formulation">Formulation</h2><p>Unison is <a class="term" href="/glossary/#vayus">Vyāna Vāyu</a> &amp; more.</p>"#,
    )]);
    assert_eq!(
        lines(dir.path(), None),
        ["/entries/9-unison/\tformulation\tVyāna Vāyu\t/glossary/#vayus"]
    );
}

#[test]
fn only_links_of_class_term_are_listed() {
    let dir = rendering(&[
        (
            "a/index.html",
            r##"<a href="/x/">x</a><a class="anchor" href="#y">#</a>"##,
        ),
        ("b/index.html", r#"<a class="term entry" href="/x/">x</a>"#),
    ]);
    assert_eq!(lines(dir.path(), Some("/a/")), Vec::<String>::new());
    assert_eq!(lines(dir.path(), Some("/b/")), ["/b/\t\tx\t/x/"]);
}

#[test]
fn the_section_is_the_last_id_before_the_link() {
    let dir = rendering(&[(
        "index.html",
        concat!(
            r#"<a class="term" href="/g/#a">before</a>"#,
            r#"<h2 id="one">One</h2><a class="term" href="/g/#b">first</a>"#,
            r#"<h2 id="two">Two</h2><a class="term" href="/g/#c">second</a>"#,
        ),
    )]);
    assert_eq!(
        lines(dir.path(), None),
        [
            "/\t\tbefore\t/g/#a",
            "/\tone\tfirst\t/g/#b",
            "/\ttwo\tsecond\t/g/#c",
        ]
    );
}

#[test]
fn the_words_lose_their_markup_and_entities() {
    let dir = rendering(&[(
        "index.html",
        r#"<a class="term" href="/g/#a"><em>a</em> &amp; b</a>"#,
    )]);
    assert_eq!(lines(dir.path(), None), ["/\t\ta & b\t/g/#a"]);
}

#[test]
fn pages_are_their_addresses_in_order() {
    // The home page is `index.html` and is `/`.
    let home = rendering(&[("index.html", r#"<a class="term" href="/h/#1">home</a>"#)]);
    assert_eq!(lines(home.path(), None), ["/\t\thome\t/h/#1"]);
    // These sort alike by path and by address, so the order asked of them
    // is the same whichever the walk keeps.
    let dir = rendering(&[
        (
            "glossary/index.html",
            r#"<a class="term" href="/h/#2">first</a><a class="term" href="/h/#3">second</a>"#,
        ),
        ("404.html", r#"<a class="term" href="/h/#4">gone</a>"#),
        (
            "entries/index.html",
            r#"<a class="term" href="/h/#5">entries</a>"#,
        ),
    ]);
    assert_eq!(
        lines(dir.path(), None),
        [
            "/404.html\t\tgone\t/h/#4",
            "/entries/\t\tentries\t/h/#5",
            "/glossary/\t\tfirst\t/h/#2",
            "/glossary/\t\tsecond\t/h/#3",
        ]
    );
}

#[test]
fn one_page_may_be_asked() {
    let dir = rendering(&[
        ("index.html", r#"<a class="term" href="/h/#1">home</a>"#),
        (
            "glossary/index.html",
            r#"<a class="term" href="/h/#2">first</a>"#,
        ),
    ]);
    assert_eq!(
        lines(dir.path(), Some("/glossary/")),
        ["/glossary/\t\tfirst\t/h/#2"]
    );
    let error = list(dir.path(), Some("/nowhere/")).unwrap_err();
    assert!(error.contains("/nowhere/"), "{error}");
}

#[test]
fn only_an_attribute_named_id_gives_a_section() {
    let dir = rendering(&[(
        "index.html",
        r#"<h2 id="real" data-id="no" valid="no">H</h2><a class="term" href="/g/#a">a</a>"#,
    )]);
    assert_eq!(lines(dir.path(), None), ["/\treal\ta\t/g/#a"]);
    let dir = rendering(&[(
        "index.html",
        r#"<h2 data-id="no" valid="no">H</h2><a class="term" href="/g/#a">a</a>"#,
    )]);
    assert_eq!(lines(dir.path(), None), ["/\t\ta\t/g/#a"]);
}

#[test]
fn a_class_that_only_contains_term_is_not_a_term_link() {
    let dir = rendering(&[(
        "index.html",
        r#"<a class="terms" href="/x/">x</a><a class="determine" href="/y/">y</a>"#,
    )]);
    assert_eq!(lines(dir.path(), None), Vec::<String>::new());
}

#[test]
fn a_course_checkout_can_appear_only_on_the_offer_and_its_twin() {
    let source = common::site();
    common::practice(source.path(), common::PRACTICE_SALE);
    let path = source.path().join("site/copy/method.md");
    let copy = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        format!("{copy}\n[Buy](https://checkout.example.org/monthly?from=method)\n"),
    )
    .unwrap();
    let problems = site::render::render(
        source.path(),
        &source.path().join("out"),
        &site::render::Mode {
            preview: false,
            cards: &common::FakeCards,
        },
    )
    .unwrap_err();
    for file in ["method/index.html", "method/index.md"] {
        assert!(
            problems
                .iter()
                .any(|e| e.starts_with(file) && e.contains("a checkout link belongs on /practice/")),
            "{problems:?}"
        );
    }
}
