//! The Wheel's library: what may stand in `library/`, and its pages.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use common::{FakeCards, change, write};
use site::library::load;
use site::render::{Mode, render};

const BOOK: &str = "library/texts/made-book";
const WORDS: &str = "library/texts/made-book/text.md";
const VERSES: &str = "library/texts/made-verses/text.toml";
const SHELVES: &str = "site/copy/library.md";
const FIGURE: &str = "/assets/library/made-book/lamp.png";
const NOTHING_ELSE: &str = "and nothing else";

fn refuses(file: &str, why: &str, edit: impl Fn(&Path)) {
    let dir = tempfile::tempdir().unwrap();
    common::library(dir.path());
    edit(dir.path());
    let (_, problems) = load(dir.path());
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with(file) && p.contains(why)),
        "{file}, {why}: {problems:#?}"
    );
}

#[test]
fn a_file_no_record_accounts_for_is_refused_wherever_it_stands() {
    for file in [
        "library/texts/made-book/scan.pdf",
        "library/texts/made-book/ocr.txt",
        "library/texts/made-book/page.png",
        "library/texts/made-book/.hidden",
        "library/texts/made-book/pages/lamp.png",
        "library/texts/loose.md",
        "library/tables/table.toml",
        "library/README.md",
    ] {
        refuses(file, NOTHING_ELSE, |root| write(root, file, "x"));
    }
}

#[test]
fn a_link_is_refused_wherever_it_leads() {
    let outside = tempfile::tempdir().unwrap();
    common::library(outside.path());
    let link = |root: &Path, rel: &str| {
        let at = root.join(rel);
        if at.is_dir() {
            fs::remove_dir_all(&at).unwrap();
        } else if at.exists() {
            fs::remove_file(&at).unwrap();
        }
        symlink(outside.path().join(rel), at).unwrap();
    };
    for rel in [
        "library/texts/made-book/lamp.png",
        "library/texts/made-book/text.md",
        "library/texts/made-book/text.toml",
        "library/texts/made-book",
        "library/texts",
        "library",
    ] {
        refuses(rel, NOTHING_ELSE, |root| link(root, rel));
    }
    // A link to nothing, and one that no text places.
    refuses("library/texts/made-book/gone", NOTHING_ELSE, |root| {
        symlink("nowhere", root.join(BOOK).join("gone")).unwrap();
    });
}

#[test]
fn a_figure_is_a_file_of_its_text_and_is_placed_by_it() {
    for figure in [
        "../made-book/lamp.png",
        "/assets/library/made-book/../made-book/lamp.png",
        "/assets/library/made-book/gone.png",
        "/assets/library/made-verses/lamp.png",
        "https://books.example.org/lamp.png",
    ] {
        refuses(BOOK, "is no file here", |root| {
            change(root, WORDS, FIGURE, figure);
        });
    }
    refuses(&format!("{BOOK}/lamp.png"), NOTHING_ELSE, |root| {
        change(
            root,
            WORDS,
            &format!("![A lamp standing on a sill.]({FIGURE})"),
            "",
        );
    });
}

#[test]
fn a_figure_is_one_whole_png_and_ends_where_its_file_ends() {
    let lamp = |root: &Path| root.join(BOOK).join("lamp.png");
    refuses(BOOK, "bytes after its end", |root| {
        let mut bytes = fs::read(lamp(root)).unwrap();
        bytes.push(0);
        fs::write(lamp(root), bytes).unwrap();
    });
    refuses(BOOK, "its tEXt chunk", |root| {
        let mut encoder = png::Encoder::new(fs::File::create(lamp(root)).unwrap(), 1, 1);
        encoder
            .add_text_chunk("Author".to_owned(), "A name".to_owned())
            .unwrap();
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[0]).unwrap();
    });
    refuses(BOOK, "lamp.png: ", |root| {
        let bytes = fs::read(lamp(root)).unwrap();
        fs::write(lamp(root), &bytes[..bytes.len() / 2]).unwrap();
    });
    refuses(BOOK, "lamp.png: ", |root| {
        fs::write(lamp(root), "%PDF-1.4").unwrap();
    });
}

#[test]
fn words_without_a_sound_record_are_refused() {
    refuses(BOOK, "text.toml is no file here", |root| {
        fs::remove_file(root.join(BOOK).join("text.toml")).unwrap();
    });
    refuses(BOOK, "text.md is no file here", |root| {
        fs::remove_file(root.join(BOOK).join("text.md")).unwrap();
    });
    let record = format!("{BOOK}/text.toml");
    let whole = fs::read_to_string(common::repo().join("tools/test/chord").join(&record)).unwrap();
    for line in whole
        .lines()
        .filter(|line| !line.starts_with("translator") && !line.starts_with("cited_as"))
    {
        refuses(BOOK, "missing field", |root| {
            change(root, &record, &format!("{line}\n"), "");
        });
    }
    for (from, to, why) in [
        ("\"public-domain\"", "\"cc-by-nc-4.0\"", "unknown variant"),
        ("\"public-domain\"", "\"cc-by-sa-4.0\"", "credit"),
        ("license =", "credit = \"A. Maker\"\nlicense =", "credit"),
        (
            "license =",
            "deed = \"https://example.org\"\nlicense =",
            "unknown field",
        ),
        ("\"It was made up for the tests.\"", "\" \"", "blank"),
        ("2026-12-23", "\"today\"", "text.toml: "),
        ("2026-12-23", "12:00:00", "checked is a date"),
    ] {
        refuses(BOOK, why, |root| change(root, &record, from, to));
    }
    refuses("library/texts/made-verses", "credit", |root| {
        change(root, VERSES, "credit = \"Verses by B. Maker.\"\n", "");
    });
    refuses("library/texts/made-verses", "blank", |root| {
        change(root, VERSES, "\"Verses by B. Maker.\"", "\"\"");
    });
}

#[test]
fn a_text_on_no_shelf_is_refused() {
    refuses("library/texts/made-verses", "a listed text", |root| {
        change(root, SHELVES, "/library/made-verses/", "/library/");
    });
    refuses(BOOK, "a listed text", |root| {
        fs::remove_file(root.join(SHELVES)).unwrap();
    });
}

fn wheel() -> tempfile::TempDir {
    let site = common::site();
    let root = site.path();
    common::chords(root);
    common::library(root);
    common::glossary(root, common::TONOS);
    common::readings(root, common::TONOS_READING);
    site
}

fn rendered(root: &Path) -> Result<(), Vec<String>> {
    let mode = Mode {
        preview: false,
        cards: &FakeCards,
    };
    render(root, &root.join("out"), &mode)
}

#[test]
fn a_text_has_its_page_and_its_place() {
    let site = wheel();
    rendered(site.path()).unwrap();
    let out = site.path().join("out");
    let figure = common::asset(&out, "assets/library/made-book/lamp.png");
    assert!(figure.is_file(), "{}", figure.display());
    let figure = format!("/{}", figure.strip_prefix(&out).unwrap().display());
    for (file, held) in [
        (
            "library/index.html",
            r#"<h2 id="the-apex">The apex</h2>
               href="/library/made-book/#two"
               href="/library/made-verses/""#,
        ),
        (
            "library/made-book/index.html",
            r#"<h1>The Made Book</h1>
               A. Maker, translated by C. Turner. Made up for the tests, 1801
               Public domain. The whole of it, read against nothing. <a href="https://books.example.org/made"
               <h2 id="two">Two</h2>
               The license was checked on 2026-12-23. It was made up for the tests.
               <a rel="up" href="/library/#the-apex">The apex</a>
               <a rel="next" href="/library/made-verses/">Made Verses"#,
        ),
        (
            "library/made-book/index.md",
            "## Two {#two}
             [The apex](/library/index.md#the-apex) · [Made Verses](/library/made-verses/index.md) →",
        ),
        (
            "library/made-verses/index.html",
            r#"https://creativecommons.org/licenses/by/4.0/
               Verses by B. Maker.
               <a rel="prev" href="/library/made-book/">
               /library/#pass-1-the-body"#,
        ),
        ("wheel/hub/index.html", "/library/#pass-1-the-body\n/library/#the-apex"),
        ("wheel/hub/index.md", "/library/index.md#pass-1-the-body\n/library/index.md#the-apex"),
        ("glossary/index.html", r#"In the library: <a href="/library/made-book/">The Made Book</a>"#),
        (
            "glossary/index.md",
            "In the library: [The Made Book](/library/made-book/index.md)",
        ),
        ("sitemap.xml", "/library/</loc>\n/library/made-book/</loc>"),
        ("llms.txt", "/library/index.md\n/library/made-book/index.md"),
        ("index.html", r#"<a href="/library/">Library</a>"#),
    ] {
        let page = fs::read_to_string(out.join(file)).unwrap();
        for part in held.lines().map(str::trim) {
            assert!(page.contains(part), "{file} holds no {part}:\n{page}");
        }
        if file.starts_with("library/made-book/") {
            assert!(page.contains(&figure), "{file} holds no {figure}");
        }
    }
    let search = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    assert!(!search.contains("The lamp is set on the sill"));
}

#[test]
fn a_citation_of_a_passage_that_is_not_there_fails_the_render() {
    let site = wheel();
    change(site.path(), SHELVES, "made-book/#two", "made-book/#three");
    change(
        site.path(),
        SHELVES,
        "[the sill](/library/made-book/#three)",
        "[the sill](https://escapewheel.org/library/made-book/#four)",
    );
    let problems = rendered(site.path()).unwrap_err();
    for id in ["three", "four"] {
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&format!("/library/made-book/#{id}"))),
            "{problems:#?}"
        );
    }
}

#[test]
fn a_shelf_keeps_the_bookmark_its_pass_had() {
    let site = wheel();
    fs::write(
        site.path().join("site/redirects.toml"),
        "[[fragment]]\ndomain = \"hub\"\nfrom = \"pass-1-the-flesh\"\nto = \"pass-1-the-body\"\n",
    )
    .unwrap();
    rendered(site.path()).unwrap();
    let read = |file| fs::read_to_string(site.path().join("out").join(file)).unwrap();
    let page = read("library/index.html");
    assert!(
        page.contains(r#"<span id="pass-1-the-flesh"></span><h2 id="pass-1-the-body">"#),
        "{page}"
    );
    let twin = read("library/index.md");
    assert!(
        twin.contains("<a id=\"pass-1-the-flesh\"></a>\n\n## "),
        "{twin}"
    );
}

#[test]
fn a_site_with_no_library_leads_to_none() {
    let site = common::site();
    common::chords(site.path());
    rendered(site.path()).unwrap();
    let out = site.path().join("out");
    assert!(!out.join("library").exists());
    for file in ["index.html", "wheel/hub/index.html", "llms.txt"] {
        let page = fs::read_to_string(out.join(file)).unwrap();
        assert!(!page.contains("/library/"), "{file}");
    }
}

#[test]
fn library_pipe_and_note_syntax_remain_literal() {
    let site = wheel();
    let out = site.path().join("out");
    render(
        site.path(),
        &out,
        &Mode {
            preview: false,
            cards: &FakeCards,
        },
    )
    .unwrap();
    let page = fs::read_to_string(out.join("library/made-book/index.html")).unwrap();
    assert!(page.contains("A pipe | and a mark [^1] stay literal."));
    assert!(!page.contains("footnote-reference"));
}
