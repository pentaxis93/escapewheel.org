//! `site library`, run as a process on a made-up site.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{change, site, write};

const HELD: &str = "library/texts/made-book/text.toml";
const LOCATOR: &str = "library/texts/unopened-book/text.toml";

/// The exit code and the two streams of `site library` with `args`, run in
/// `root`.
fn run(root: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_site"))
        .arg("library")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// What the report prints, where it succeeds.
fn report(root: &Path, args: &[&str]) -> String {
    let (code, out, err) = run(root, args);
    assert_eq!((code, err.as_str()), (0, ""), "{args:?}");
    out
}

/// How many of `out`'s lines hold `part`.
fn lines(out: &str, part: &str) -> usize {
    out.lines().filter(|line| line.contains(part)).count()
}

/// The made-up library, with a held passage and a locator's that bear on one
/// station, and a locator passage that bears on none.
fn shelved() -> tempfile::TempDir {
    let s = site();
    common::library(s.path());
    let record = fs::read_to_string(s.path().join(HELD)).unwrap();
    write(
        s.path(),
        HELD,
        &format!(
            "{record}\n[[passage]]\nat = \"one-2\"\ncite = \"1.2\"\nline = \"The sill.\"\nstations = [\"hub#banishing\"]\n"
        ),
    );
    change(
        s.path(),
        LOCATOR,
        "cite = \"chapter 3\"",
        "cite = \"chapter 3\"\nstations = [\"hub#banishing\"]",
    );
    let record = fs::read_to_string(s.path().join(LOCATOR)).unwrap();
    write(
        s.path(),
        LOCATOR,
        &format!("{record}\n[[passage]]\ncite = \"chapter 9\"\nline = \"More.\"\n"),
    );
    s
}

/// Every file at or below `dir`, with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut open = vec![dir.to_owned()];
    while let Some(dir) = open.pop() {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else {
                out.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    out
}

/// A rendering with a Library page, a text's page, their twins, one current
/// figure that two names share, and a figure carried from an earlier one.
fn rendering() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let figure = "assets/library/made-book/lamp-0123456789ab.png";
    write(dir.path(), "index.html", "home");
    write(
        dir.path(),
        ".site-assets.json",
        &format!(
            "{{\"assets/library/made-book/lamp.png\":\"{figure}\",\"assets/library/made-book/same.png\":\"{figure}\",\"assets/site.css\":\"assets/site-0123456789ab.css\"}}"
        ),
    );
    for (rel, bytes) in [
        ("library/index.html", 100),
        ("library/index.md", 20),
        ("library/made-book/index.html", 3),
        ("library/made-book/index.md", 1),
        (figure, 4000),
        ("assets/library/made-book/lamp-ffffffffffff.png", 50_000),
        ("assets/site-0123456789ab.css", 600_000),
    ] {
        write(dir.path(), rel, &"x".repeat(bytes));
    }
    dir
}

#[test]
fn an_empty_library_reports_itself() {
    let s = site();
    let out = report(s.path(), &[]);
    assert_eq!(lines(&out, "no shelf"), 1, "{out}");
    assert_eq!(lines(&out, "not measured"), 1, "{out}");
}

#[test]
fn the_report_lists_each_shelf_its_texts_and_their_passages() {
    let s = shelved();
    let out = report(s.path(), &[]);
    let at = |part: &str| out.find(part).unwrap_or_else(|| panic!("{part}: {out}"));
    assert!(at("made-apex") < at("made-pass"));
    assert!(at("made-pass") < at("unopened-book"));
    // The held text stands on both shelves.
    assert_eq!(lines(&out, "made-book  held"), 2, "{out}");
    for part in [
        "public-domain",
        "2026-12-20",
        "page-images",
        "whole",
        "until 2027-01-01",
        "/library/made-book/#one-2",
        "hub#banishing",
        "chapter 9",
        "https://books.example.org/unopened",
        "not measured",
    ] {
        assert!(lines(&out, part) > 0, "{part}: {out}");
    }
    let apex = report(s.path(), &["made-apex"]);
    assert!(lines(&apex, "made-book") > 0, "{apex}");
    assert_eq!(lines(&apex, "made-pass"), 0, "{apex}");
    assert_eq!(lines(&apex, "unopened-book"), 0, "{apex}");
}

#[test]
fn a_station_takes_each_of_its_passages_once() {
    let s = shelved();
    let out = report(s.path(), &["--station", "hub#banishing"]);
    assert_eq!(lines(&out, "/library/made-book/#one-2"), 1, "{out}");
    assert_eq!(lines(&out, "chapter 3"), 1, "{out}");
    assert_eq!(
        lines(&out, "https://books.example.org/unopened"),
        1,
        "{out}"
    );
    assert_eq!(lines(&out, "/library/unopened-book/"), 0, "{out}");
    assert_eq!(lines(&out, "chapter 9"), 0, "{out}");
    let none = report(s.path(), &["--station", "hub#strength"]);
    assert_eq!(none.lines().count(), 1, "{none}");
    assert!(none.contains("not measured"), "{none}");
}

#[test]
fn an_unknown_shelf_or_station_and_an_unsound_library_are_refused() {
    let s = shelved();
    for args in [
        &["nowhere"][..],
        &["--station", "hub#nowhere"],
        &["--station", "nowhere#banishing"],
        &["--station", "banishing"],
    ] {
        let (code, out, err) = run(s.path(), args);
        assert_eq!((code, out.as_str()), (1, ""), "{args:?}");
        assert!(err.contains(args[args.len() - 1]), "{err}");
    }
    change(s.path(), HELD, "year = 1801", "year = 0");
    let (code, out, err) = run(s.path(), &[]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains(HELD), "{err}");
}

#[test]
fn a_report_asked_wrongly_is_given_its_usage() {
    let s = shelved();
    for args in [
        &["--station"][..],
        &["--rendered"],
        &["--bogus"],
        &["made-apex", "made-pass"],
        &["made-apex", "--station", "hub#banishing"],
        &["--station", "hub#banishing", "made-apex"],
        &["--rendered", "out", "made-apex"],
        &["--rendered", "out", "--rendered", "out"],
        &["--station", "--rendered", "out"],
        &["--station", "hub#banishing", "--station", "hub#banishing"],
        &["made-apex", "--rendered"],
    ] {
        let (code, out, err) = run(s.path(), args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.starts_with("usage:"), "{err}");
    }
}

#[test]
fn a_renderings_library_is_weighed_and_nothing_is_written() {
    let s = shelved();
    let rendered = rendering();
    let dir = rendered.path().to_str().unwrap();
    let before = (snapshot(s.path()), snapshot(rendered.path()));
    for args in [
        &["--rendered", dir][..],
        &["made-apex", "--rendered", dir],
        &["--station", "hub#banishing", "--rendered", dir],
    ] {
        let out = report(s.path(), args);
        assert_eq!(
            lines(&out, "4124 bytes (124 in pages and twins, 4000 in figures)"),
            1,
            "{out}"
        );
    }
    assert!(before == (snapshot(s.path()), snapshot(rendered.path())));
}

#[test]
fn a_directory_that_is_no_rendering_is_refused() {
    let s = shelved();
    let refused = |dir: &Path| {
        let (code, out, err) = run(s.path(), &["--rendered", dir.to_str().unwrap()]);
        assert_eq!((code, out.as_str()), (1, ""), "{}", dir.display());
        assert!(!err.is_empty());
    };
    refused(&s.path().join("nowhere"));
    for (rel, bytes) in [
        ("index.html", None),
        (".site-assets.json", None),
        (".site-assets.json", Some("not a manifest")),
        ("assets/library/made-book/lamp-0123456789ab.png", None),
        (
            ".site-assets.json",
            Some("{\"assets/library/a.png\":\"assets/library/../../index.html\"}"),
        ),
    ] {
        let rendered = rendering();
        match bytes {
            Some(bytes) => write(rendered.path(), rel, bytes),
            None => fs::remove_file(rendered.path().join(rel)).unwrap(),
        }
        refused(rendered.path());
    }
}

#[test]
fn a_rendering_with_no_library_page_weighs_nothing() {
    let s = shelved();
    let out = tempfile::tempdir().unwrap();
    let mode = site::render::Mode {
        preview: true,
        cards: &site::render::NoCards,
    };
    site::render::render(s.path(), out.path(), &mode).unwrap();
    let report = report(s.path(), &["--rendered", out.path().to_str().unwrap()]);
    assert_eq!(
        lines(&report, "0 bytes (0 in pages and twins, 0 in figures)"),
        1,
        "{report}"
    );
}
