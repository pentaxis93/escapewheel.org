//! What changes in a rendering when a source does, and what does not. What a
//! rendering holds is kept in `tools/test/expected/`.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use common::{Files, edit, made, rendered, text};
use site::render::{Mode, render};

const SALT: &str = "entries/salt-and-void/entry.toml";

const OFFER: &str = r#"
[first_turn]
title = "The Invented Turn"
description = "An invented kit for a made-up Wheel."
checkout = "https://checkout.example.org/first-turn"
"#;

/// The files that one rendering has and the other has not, or has otherwise.
fn changed(before: &Files, after: &Files) -> BTreeSet<String> {
    let files = before.keys().chain(after.keys());
    let files = files.filter(|file| before.get(*file) != after.get(*file));
    files.cloned().collect()
}

/// The items of the feed, each as it stands.
fn items(files: &Files) -> Vec<&str> {
    let feed = text(files, "feed.xml").split("<entry>").skip(1);
    feed.map(|item| item.split("</entry>").next().unwrap())
        .collect()
}

/// Publishes a face cast at `thread` that no kept code draws, at `station`.
fn publish(root: &Path, thread: u32, name: &str, station: &str) {
    let entry = format!(
        "thread = {thread}\nname = \"{name}\"\nface = \"{name}\"\nline = \"A line.\"\npublished = 2026-12-{thread}\n"
    );
    edit(root, &format!("entries/{name}/entry.toml"), "", &entry);
    let named = format!("name = \"{station}\"\n");
    let hub = fs::read_to_string(root.join("site/wheel/0-hub.toml")).unwrap();
    let (_, rest) = hub.split_once(&named).unwrap();
    match rest.split("[[").next().unwrap().split_once("faces = [") {
        None => edit(
            root,
            "site/wheel/0-hub.toml",
            &named,
            &format!("{named}faces = [\"{name}\"]\n"),
        ),
        Some((_, faces)) => {
            let faces = faces.split(']').next().unwrap();
            edit(
                root,
                "site/wheel/0-hub.toml",
                faces,
                &format!("{faces}, \"{name}\""),
            );
        }
    }
}

#[test]
fn a_rendering_is_alike_each_time_and_holds_no_path_of_the_hosts_or_the_specimen() {
    let dir = made();
    let files = rendered(dir.path(), false).unwrap();
    assert_eq!(
        changed(&files, &rendered(dir.path(), false).unwrap()),
        BTreeSet::new()
    );
    let others = ["audio", "counts", "design"];
    assert!(
        !files
            .keys()
            .any(|file| others.iter().any(|other| file.starts_with(other)))
    );
}

#[test]
fn a_correction_moves_the_time_its_entry_was_updated_and_nothing_else() {
    let dir = made();
    let before = rendered(dir.path(), false).unwrap();
    edit(
        dir.path(),
        SALT,
        "published = 2026-12-01\n",
        "published = 2026-12-01\ncorrected = 2026-12-30\n",
    );
    let after = rendered(dir.path(), false).unwrap();
    let moved = ["feed.xml", "sitemap.xml"];
    assert_eq!(changed(&before, &after), moved.map(str::to_owned).into());
    let lines = |files| {
        text(files, "feed.xml")
            .lines()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
    };
    let (before, after) = (lines(&before), lines(&after));
    assert!(
        after
            .difference(&before)
            .all(|line| line.starts_with("<updated>2026-12-30"))
    );
}

#[test]
fn a_new_face_leaves_each_item_of_the_feed_as_it_was() {
    let dir = made();
    let before = rendered(dir.path(), true).unwrap();
    // It makes a chord of a station that held one face.
    publish(dir.path(), 10, "newcomer", "Strength");
    let after = rendered(dir.path(), true).unwrap();
    let after = items(&after);
    assert_eq!(after.len(), items(&before).len() + 1);
    assert!(items(&before).iter().all(|item| after.contains(item)));
}

#[test]
fn a_card_is_named_by_what_it_shows_and_its_page_keeps_its_address() {
    let dir = made();
    let card = |files: &Files| {
        let page = text(files, "entries/salt-and-void/index.html");
        let (_, card) = page.split_once("/entries/salt-and-void/card-").unwrap();
        format!(
            "entries/salt-and-void/card-{}",
            card.split('"').next().unwrap()
        )
    };
    let before = rendered(dir.path(), false).unwrap();
    edit(dir.path(), SALT, "Salt & Void", "Salt and Void");
    edit(
        dir.path(),
        "faces/salt-and-void/manifest.toml",
        "Salt & Void",
        "Salt and Void",
    );
    edit(dir.path(), "wheel/manifest", "Salt & Void", "Salt and Void");
    let after = rendered(dir.path(), false).unwrap();
    assert!(text(&before, &card(&before)).contains("Salt & Void"));
    assert!(text(&after, &card(&after)).contains("Salt and Void"));
    assert!(!after.contains_key(&card(&before)));
}

#[test]
fn what_a_source_keeps_for_its_maker_is_shown_nowhere() {
    let dir = made();
    for (file, bytes) in rendered(dir.path(), true).unwrap() {
        let text = String::from_utf8_lossy(&bytes);
        for kept in ["Palette: made up", "Sonic Transmutation", "Morphology"] {
            assert!(!text.contains(kept), "{file} shows {kept}");
        }
    }
}

#[test]
fn a_face_whose_code_is_not_kept_is_previewed_and_not_published() {
    let dir = made();
    publish(dir.path(), 10, "newcomer", "Dissolution");
    let why =
        "entries/newcomer/entry.toml: its face's code is not kept yet, so it cannot be published";
    assert_eq!(rendered(dir.path(), false), Err(vec![why.to_owned()]));
    let preview = rendered(dir.path(), true).unwrap();
    assert!(preview.contains_key("design/index.html"), "the specimen");
    let page = text(&preview, "entries/newcomer/index.html");
    assert!(page.contains("is not kept yet") && !page.contains("data-face="));
    assert!(!text(&preview, "install/index.html").contains("newcomer"));
}

/// A render refuses a link that leads nowhere, so each of these shows that
/// nothing still leads to the part that is gone.
#[test]
fn a_site_may_lack_a_part_and_then_nothing_leads_to_it() {
    for (part, address, edits) in [
        ("site/studies", "research", &[][..]),
        ("site/insights", "no address", &[]),
        ("site/redirects.toml", "entries/7-salt-and-void", &[]),
        ("site/copy/door.md", "no address", &[]),
        (
            "site/copy/first-turn.md",
            "first-turn",
            &[
                ("site/site.toml", OFFER, ""),
                (
                    "site/copy/approaches.md",
                    "[The Invented Turn](/first-turn/)",
                    "The Invented Turn",
                ),
            ],
        ),
    ] {
        let dir = made();
        let path = dir.path().join(part);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap()
        } else {
            fs::remove_file(path).unwrap()
        }
        for (file, from, to) in edits {
            edit(dir.path(), file, from, to);
        }
        let files = rendered(dir.path(), true).unwrap_or_else(|why| panic!("{part}: {why:#?}"));
        assert!(
            !files.keys().any(|file| file.starts_with(address)),
            "{part}"
        );
    }
}

/// Each edit to the made-up site leaves its sources sound and breaks a page.
#[test]
fn a_page_that_would_be_broken_is_refused() {
    for (file, from, to, problem) in [
        (
            "site/studies/lamp-oil.toml",
            "The oil was",
            "[The oil](/library/made-book/#gone) was",
            "/library/made-book/#gone finds no anchor gone",
        ),
        (
            "site/insights/the-ground-moves.toml",
            "text = \"",
            "text = \"[A page](/gone/). ",
            "/gone/ does not resolve",
        ),
        (
            "site/wheel/0-hub.toml",
            "{#a-kept-place}",
            "{#the-door-stays-open}",
            "the-door-stays-open",
        ),
        (
            "site/wheel/5-stations.toml",
            "",
            "label = \"A domain\"\nname = \"A name\"\ntheme = \"A theme\"\n",
            "/wheel/stations/",
        ),
    ] {
        let dir = made();
        edit(dir.path(), file, from, to);
        let problems = rendered(dir.path(), true).err().unwrap_or_default();
        assert!(
            problems.iter().any(|why| why.contains(problem)),
            "{file}, {to}: {problems:#?}"
        );
    }
}

#[test]
fn a_directory_that_no_render_made_is_left_alone() {
    let (dir, out) = (made(), tempfile::tempdir().unwrap());
    fs::write(out.path().join("mine.txt"), "mine").unwrap();
    let sources = site::check::check(dir.path()).unwrap();
    let rendered = render(dir.path(), &sources, out.path(), Mode::Preview);
    assert!(rendered.is_err());
    assert_eq!(fs::read_dir(out.path()).unwrap().count(), 1);
}

/// The sequence of the Thread's first thirty workings, once its copy is
/// written: its faces leave the Wheel's pages for one of its own.
#[test]
fn the_first_sequence_goes_to_a_page_of_its_own() {
    let dir = made();
    let root = dir.path();
    for thread in 10..=30 {
        publish(root, thread, &format!("filler-{thread}"), "Conjunction");
    }
    publish(root, 31, "newcomer", "Banishing");
    let before = rendered(root, true).unwrap();
    assert!(!before.contains_key("wheel/first-sequence/index.html"));
    edit(
        root,
        "site/copy/first-sequence.md",
        "",
        "A made-up introduction.\n",
    );
    let after = rendered(root, true).unwrap();
    let sequence = text(&after, "wheel/first-sequence/index.md");
    assert!(sequence.contains("A made-up introduction.") && sequence.contains("[#4 Cupel]"));
    assert!(!sequence.contains("newcomer"));
    let station = text(&after, "wheel/stations/banishing/index.md");
    assert!(station.contains("## Workings\n\n- [#31 newcomer](/entries/newcomer/index.md)\n\nFrom [the first sequence](/wheel/first-sequence/index.md): [Salt & Void](/entries/salt-and-void/index.md), [Panthera](/entries/panthera/index.md).\n"));
    let ids = |files| {
        items(files)
            .iter()
            .map(|item| item.lines().nth(2).unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&before), ids(&after));
}
