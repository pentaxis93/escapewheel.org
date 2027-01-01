//! `site check`: one made-up site that breaks each rule, and one that passes.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;

use common::{apart, change, entry, hash, keep, site, write};
use site::check::check;

/// What the check finds, and what the voice finds by the site's made-up
/// reference.
fn problems(root: &Path) -> Vec<String> {
    let mut found = match check(root) {
        Ok(_) => Vec::new(),
        Err(p) => p,
    };
    found.extend(site::check::voice(root));
    found
}

/// The made-up voice's rules.
fn made_up() -> site::voice::Voice {
    site::voice::Voice::read(common::REFERENCE).unwrap()
}

/// Asserts that no problem contains any of `parts`: a changed `TONOS` is
/// refused for its seal, and a test of another rule asserts that rule alone.
fn lacks(root: &Path, parts: &[&str]) {
    let found = problems(root);
    for part in parts {
        assert!(
            !found.iter().any(|p| p.contains(part)),
            "{part:?} in {found:#?}"
        );
    }
}

fn has(root: &Path, part: &str) {
    let found = problems(root);
    assert!(
        found.iter().any(|p| p.contains(part)),
        "{part:?} not in {found:#?}"
    );
}

#[test]
fn no_entries_and_an_empty_wheel_pass() {
    let s = site();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    assert_eq!(check(s.path()).unwrap().entries.len(), 0);
}

#[test]
fn two_entries_pass() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let checked = check(s.path()).unwrap();
    let names: Vec<&str> = checked
        .entries
        .iter()
        .map(|(e, _)| e.facts.name.as_str())
        .collect();
    assert_eq!(names, ["Salt & Void", "Panthera"]);
}

#[test]
fn a_wheel_with_no_apart_file_passes() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    apart(s.path(), "heading = \"Apart\"\n");
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_apart_file_is_no_part_of_the_wheel() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    apart(s.path(), "heading = \"Apart\"\n");
    lacks(s.path(), &["site/wheel/apart: a part is named"]);
    lacks(s.path(), &["not a part's .toml or .md"]);
}

#[test]
fn the_apart_file_holds_only_its_fields() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    apart(
        s.path(),
        "heading = \"Apart\"\n\n[[face]]\nface = \"panthera\"\ncast_at = \"strength\"\nline = \"A line.\"\ntext = \"A sentence.\"\nnote = \"A note.\"\ncast = 2026-11-29\n",
    );
    let found = problems(s.path());
    assert!(
        found
            .iter()
            .any(|p| p.contains("site/wheel/apart.toml") && p.contains("cast")),
        "{found:#?}"
    );
    apart(
        s.path(),
        "heading = \"Apart\"\n\n[[face]]\nface = \"panthera\"\ncast_at = \"strength\"\nline = \"A line.\"\ntext = \"A sentence.\"\n",
    );
    let found = problems(s.path());
    assert!(
        found
            .iter()
            .any(|p| p.contains("site/wheel/apart.toml") && p.contains("note")),
        "{found:#?}"
    );
}

/// The file that names Tide Basin, a face with no station, cast for Strength.
const APART: &str = "heading = \"Station not yet known\"\n\n[[face]]\nface = \"tide-basin\"\ncast_at = \"strength\"\nline = \"A line.\"\ntext = \"A sentence.\"\nnote = \"A note.\"\n";

/// Two entries and a third whose face no station lists, named by
/// `apart.toml`; `cast` leaves it at no station.
fn with_apart(toml: &str) -> tempfile::TempDir {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    keep(s.path(), "tide-basin");
    apart(s.path(), toml);
    entry(s.path(), 1, "tide-basin", "Tide Basin");
    s
}

#[test]
fn a_face_with_no_station_is_named_by_the_apart_file() {
    let s = with_apart(APART);
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_face_is_named_once_in_the_whole_wheel() {
    let s = with_apart(APART);
    let hub = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub).unwrap();
    fs::write(
        &hub,
        text.replacen(
            "faces = [\"panthera\"]",
            "faces = [\"panthera\", \"tide-basin\"]",
            1,
        ),
    )
    .unwrap();
    let found = problems(s.path());
    assert!(
        found
            .iter()
            .any(|p| p.contains("site/wheel/apart.toml") && p.contains("which is listed already")),
        "{found:#?}"
    );
    let s = with_apart(&format!("{APART}\n{}", APART.split_once("\n\n").unwrap().1));
    let found = problems(s.path());
    assert!(
        found
            .iter()
            .any(|p| p.contains("site/wheel/apart.toml") && p.contains("which is listed already")),
        "{found:#?}"
    );
}

#[test]
fn an_apart_face_has_an_entry() {
    let s = with_apart(&APART.replace("tide-basin", "nadir"));
    has(s.path(), "has no entry in entries/");
}

#[test]
fn an_apart_face_was_cast_at_a_station() {
    for slug in ["1", "no-such-station", ""] {
        let s = with_apart(&APART.replace("strength", slug));
        has(
            s.path(),
            &format!(
                "site/wheel/apart.toml: tide-basin was cast at {slug:?}, and no station has that slug"
            ),
        );
    }
}

#[test]
fn an_entrys_face_is_named_by_a_station_or_the_apart_file() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    keep(s.path(), "tide-basin");
    entry(s.path(), 1, "tide-basin", "Tide Basin");
    let hub = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub).unwrap();
    fs::write(&hub, text.replace("\"tide-basin\"", "")).unwrap();
    has(
        s.path(),
        "neither a station nor apart.toml in site/wheel/ names its face, tide-basin",
    );
}

#[test]
fn an_apart_faces_words_are_there() {
    for (from, to, field) in [
        ("line = \"A line.\"", "line = \" \"", "line"),
        ("line = \"A line.\"", "line = \"!!!\"", "line"),
        ("text = \"A sentence.\"", "text = \"\"", "text"),
        ("note = \"A note.\"", "note = \"\\n\"", "note"),
        (
            "heading = \"Station not yet known\"",
            "heading = \"…\"",
            "heading",
        ),
        ("text = \"A sentence.\"", "text = \"<b>x</b>\"", "text"),
    ] {
        let s = with_apart(&APART.replace(from, to));
        let found = problems(s.path());
        assert!(
            found
                .iter()
                .any(|p| p.contains("site/wheel/apart.toml") && p.contains(field)),
            "{to}: {found:#?}"
        );
    }
    let s = with_apart(&APART.replace("heading = \"Station not yet known\"\n", ""));
    has(s.path(), "a heading whenever it lists a face");
}

#[test]
fn the_entries_go_in_the_wheels_order_with_the_apart_faces_last() {
    let s = with_apart(APART);
    let checked = check(s.path()).unwrap();
    let faces: Vec<&str> = checked.entries.iter().map(|(e, _)| e.pictured()).collect();
    assert_eq!(faces, ["salt-and-void", "panthera", "tide-basin"]);
    let apart: Vec<Option<&str>> = checked
        .entries
        .iter()
        .map(|(e, _)| e.apart.as_ref().map(|a| a.cast_at.as_str()))
        .collect();
    assert_eq!(apart, [None, None, Some("strength")]);
    assert_eq!(checked.apart.unwrap().faces.len(), 1);
}

#[test]
fn the_manifest_ends_with_the_apart_faces() {
    let s = with_apart(APART);
    let h = |f| hash(s.path(), f);
    fs::write(
        s.path().join("wheel/manifest"),
        format!(
            "{}  Salt & Void\n{}  Tide Basin\n{}  Panthera\n",
            h("salt-and-void"),
            h("tide-basin"),
            h("panthera")
        ),
    )
    .unwrap();
    has(
        s.path(),
        "it must list each entry's prayer in the Wheel's order",
    );
}

#[test]
fn the_directory_is_named_by_number_and_face() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    fs::rename(
        s.path().join("entries/salt-and-void"),
        s.path().join("entries/zero"),
    )
    .unwrap();
    has(
        s.path(),
        "entries/zero: the directory must be named salt-and-void",
    );
}

/// Two entries share a number where one station lists both their faces.
#[test]
fn a_station_lists_its_faces_in_casting_order() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "panthera", "Panthera");
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let hub = fs::read_to_string(s.path().join("site/wheel/0-hub.toml")).unwrap();
    assert!(
        hub.contains("faces = [\"panthera\", \"salt-and-void\"]"),
        "{hub}"
    );
}

#[test]
fn entry_toml_holds_only_its_facts() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("entries/salt-and-void/entry.toml");
    fs::write(
        &p,
        format!("{}mood = \"x\"\n", fs::read_to_string(&p).unwrap()),
    )
    .unwrap();
    has(s.path(), "unknown field `mood`");
}

#[test]
fn each_working_needs_one_descriptive_line() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    amend(s.path(), "A quiet moment.", "Two\\nlines.");
    has(s.path(), "line must describe the working");
    amend(s.path(), "Two\\nlines.", "");
    has(s.path(), "line must describe the working");
    amend(s.path(), "line = \"\"\n", "");
    has(s.path(), "missing field `line`");
}

#[test]
fn the_welcome_requires_resolvable_card_rows_after_its_two_rules() {
    let s = site();
    let root = s.path();
    common::parts(
        root,
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"Pass 1\"\n\n[[pass.station]]\nname = \"Clearing\"\n\n[[pass.station]]\nname = \"Strength\"\ncaption = \"Its caption.\"\ntext = \"Its account.\"\n\n[[pass.station]]\nname = \"Water\"\n",
            "",
        )],
    );
    common::quarters(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    let manuscript = root.join("site/copy/philosophy.md");
    let opening = fs::read_to_string(&manuscript).unwrap();
    let essays = format!(
        "{opening}\n# Magic as technique {{#magic-as-technique}}\n\nBody.\n\n# Meeting the integers {{#magic-as-technique/meeting-the-integers}}\n\nAnother paragraph.\n"
    );
    fs::write(&manuscript, &essays).unwrap();
    write(
        root,
        "site/copy/philosophy.toml",
        "[magic-as-technique]\nline = \"First.\"\n[\"magic-as-technique/meeting-the-integers\"]\nline = \"Second.\"\n",
    );
    let at = "site/copy/door.md";
    let greeting = "# Welcome\n\n[The Wheel](/wheel/)\n\n";
    let rules = "---\n\nMore workings\n\n---\n\n";
    let welcome = |row: &str| write(root, at, &format!("{greeting}{rules}{row}"));
    for row in [
        "{{cards: station strength}}",
        "{{cards: quarter east south west north}}\n\n{{cards: domain hub east}}",
        "{{cards: mix working:salt-and-void philosophy:magic-as-technique/meeting-the-integers domain:hub}}",
        "{{cards: station strength}}\n \n{{cards: station strength}}",
    ] {
        welcome(row);
        check(root).unwrap_or_else(|errors| panic!("{row}: {errors:?}"));
    }
    write(
        root,
        at,
        &format!("{greeting}{rules}{{{{cards: station strength}}}}").replace('\n', "\r\n"),
    );
    check(root).unwrap();
    for (row, error) in [
        ("{{cards: station}}", "invalid card row"),
        ("{{cards: none 1}}", "invalid card row"),
        ("{{cards: mix none:1}}", "invalid card row"),
        ("{{cards: mix east}}", "invalid card row"),
        ("{{cards: mix domain:}}", "invalid card row"),
        ("{{cards: station strength}} extra", "invalid card row"),
        ("Prose {{cards: station strength}}", "invalid card row"),
        ("Prose\n{{cards: station strength}}", "blank lines"),
        ("{{cards: station strength}}\nProse", "blank lines"),
        (
            "{{cards: station strength}}\n{{cards: station strength}}",
            "blank lines",
        ),
        (
            "{{cards: station water}}",
            "no destination for Station(\"water\")",
        ),
        ("{{cards: station 1}}", "no destination for Station(\"1\")"),
        (
            "{{cards: station strength strength}}",
            "duplicate destination",
        ),
        (
            "{{cards: mix quarter:east domain:east}}",
            "duplicate destination",
        ),
        ("{{cards: quarter hub}}", "quarter rows cannot name the Hub"),
        (
            "{{cards: mix quarter:hub}}",
            "quarter rows cannot name the Hub",
        ),
    ] {
        welcome(row);
        let problems = check(root)
            .err()
            .unwrap_or_else(|| panic!("{row} accepted"));
        assert!(
            problems
                .iter()
                .any(|problem| (problem.starts_with("site/copy/door.md:11:")
                    || problem.starts_with("site/copy/door.md:12:"))
                    && problem.contains(error)),
            "{row}: {problems:?}",
        );
    }
    for between in ["", "---\n\nMore workings\n\n"] {
        write(
            root,
            at,
            &format!("{greeting}{between}{{{{cards: station strength}}}}"),
        );
        has(root, "card rows belong after the second rule");
    }
    write(
        root,
        at,
        &format!("---\n\n[The Wheel](/wheel/)\n\n{rules}{{{{cards: station strength}}}}"),
    );
    check(root).unwrap();

    write(
        root,
        "site/concept-gaps.toml",
        "[[gap]]\nkind = \"concept\"\npath = \"/philosophy/magic-as-technique/\"\ncandidate = \"A candidate term\"\n",
    );
    fs::remove_file(manuscript).unwrap();
    welcome(
        "{{cards: station nowhere nowhere}}\n\n{{cards: philosophy a}} {{cards: philosophy b}}\n\n{{cards: philosophy a a}}",
    );
    let problems = check(root).err().unwrap();
    for error in [
        "site/copy/philosophy.md: cannot be read",
        "site/copy/door.md:11: no destination for Station(\"nowhere\")",
        "site/copy/door.md:11: duplicate destination Station(\"nowhere\")",
        "site/copy/door.md:13: invalid card row",
        "site/copy/door.md:15: duplicate destination Philosophy",
    ] {
        assert!(
            problems.iter().any(|problem| problem.contains(error)),
            "{problems:?}"
        );
    }
    assert!(
        problems
            .iter()
            .all(|problem| !problem.contains("unknown destination path"))
    );
    let hub = root.join("site/wheel/0-hub.toml");
    fs::rename(hub, root.join("site/wheel/0-center.toml")).unwrap();
    for row in ["{{cards: quarter center}}", "{{cards: mix quarter:center}}"] {
        welcome(row);
        has(root, "quarter rows cannot name the Hub");
    }
}

#[test]
fn only_known_sections() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(s.path(), "entries/salt-and-void/notes.md", "x\n");
    has(
        s.path(),
        "entries/salt-and-void/notes.md: not a section an entry can hold",
    );
}

#[test]
fn a_second_date_is_a_field_the_schema_does_not_have() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("entries/salt-and-void/entry.toml");
    let facts = fs::read_to_string(&p).unwrap();
    fs::write(&p, format!("{facts}worn = 2026-11-01\n")).unwrap();
    has(s.path(), "unknown field `worn`");
}

#[test]
fn the_day_corrected_is_a_date_alone_no_earlier_than_the_day_published() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::fact(s.path(), "salt-and-void", "corrected = 2026-12-03");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::fact(
        s.path(),
        "salt-and-void",
        "corrected = 2026-12-03T10:00:00Z",
    );
    has(s.path(), "corrected must be a date alone");
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::fact(s.path(), "salt-and-void", "corrected = 2026-11-25");
    has(s.path(), "corrected is before published");
}

#[test]
fn the_day_published_is_a_date_alone() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("entries/salt-and-void/entry.toml");
    fs::write(
        &p,
        fs::read_to_string(&p)
            .unwrap()
            .replace("published = 2026-11-26", "published = 2026-11-26T09:00:00Z"),
    )
    .unwrap();
    has(
        s.path(),
        "entries/salt-and-void: published must be a date alone",
    );
}

#[test]
fn the_name_is_the_faces() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt and Void");
    has(
        s.path(),
        "its name \"Salt and Void\" is not its face's, \"Salt & Void\"",
    );
}

#[test]
fn an_entry_whose_code_is_not_kept_has_no_face_and_no_prayer() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"A\"\nfaces = [\"meniscus\"]\n",
            "Told.\n",
        )],
    );
    common::unkept_entry(s.path(), 0, "meniscus", "Meniscus");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let checked = check(s.path()).unwrap();
    assert!(checked.entries[0].1.is_none());
}

#[test]
fn the_tree_must_be_the_one_its_manifest_records() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(s.path(), "faces/salt-and-void/face/extra.txt", "x\n");
    has(
        s.path(),
        "faces/salt-and-void: its tree is not the one its manifest records (extra: face/extra.txt)",
    );
}

#[test]
fn sections_are_text_alone() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(
        s.path(),
        "entries/salt-and-void/reflections.md",
        "![the face](face.png)\n",
    );
    has(s.path(), "Reflections: it holds an image");
    write(
        s.path(),
        "entries/salt-and-void/reflections.md",
        "<div>x</div>\n",
    );
    has(s.path(), "Reflections: it holds raw HTML");
}

#[test]
fn each_prayer_is_its_faces_xml() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let h = hash(s.path(), "salt-and-void");
    fs::write(s.path().join(format!("wheel/{h}.xml")), "changed").unwrap();
    has(
        s.path(),
        &format!("wheel/{h}.xml: not byte for byte faces/salt-and-void/face/watchface.xml"),
    );
    fs::remove_file(s.path().join(format!("wheel/{h}.xml"))).unwrap();
    has(s.path(), &format!("wheel/{h}.xml: missing"));
}

#[test]
fn the_manifest_is_in_entry_order() {
    let s = site();
    entry(s.path(), 1, "panthera", "Panthera");
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    has(
        s.path(),
        "wheel/manifest: it must list each entry's prayer in the Wheel's order",
    );
}

#[test]
fn the_wheel_holds_no_unlisted_prayer() {
    let s = site();
    let h = hash(s.path(), "panthera");
    fs::copy(
        s.path().join("faces/panthera/face/watchface.xml"),
        s.path().join(format!("wheel/{h}.xml")),
    )
    .unwrap();
    has(
        s.path(),
        &format!("wheel/{h}.xml: the manifest does not list it"),
    );
}

#[test]
fn the_manifest_keeps_prayer_wheels_rules() {
    let s = site();
    let h = hash(s.path(), "salt-and-void");
    for (text, part) in [
        (
            format!("{h}  Salt & Void\r\n"),
            "ends with a carriage return",
        ),
        (
            format!("{h}  Salt & Void\n\n"),
            "not a hash, two spaces and a name",
        ),
        (
            format!("{h} Salt & Void\n"),
            "not a hash, two spaces and a name",
        ),
        (
            format!("{h}  Salt & Void\n{h}  Again\n"),
            "the hash appears twice",
        ),
        (
            format!("{h}  Salt & Void"),
            "the last line has no line feed",
        ),
        ("ABC  Salt\n".to_owned(), "64 lowercase hexadecimal"),
    ] {
        fs::write(s.path().join("wheel/manifest"), text).unwrap();
        has(s.path(), part);
    }
}

#[test]
fn a_face_is_named_plainly() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    fs::rename(
        s.path().join("faces/salt-and-void"),
        s.path().join("faces/salt&void"),
    )
    .unwrap();
    fs::rename(
        s.path().join("entries/salt-and-void"),
        s.path().join("entries/0-salt&void"),
    )
    .unwrap();
    let p = s.path().join("entries/0-salt&void/entry.toml");
    fs::write(
        &p,
        fs::read_to_string(&p)
            .unwrap()
            .replace("salt-and-void", "salt&void"),
    )
    .unwrap();
    has(
        s.path(),
        "entries/0-salt&void: salt&void is not a face's plain name",
    );
}

#[test]
fn the_copy_is_text_alone() {
    let s = site();
    write(s.path(), "site/copy/philosophy.md", "<div>x</div>\n");
    has(s.path(), "site/copy/philosophy.md: it holds raw HTML");
}

#[test]
fn the_door_is_text_alone_and_opens_on_the_pages_title() {
    let s = site();
    let refused = |heading: &str| {
        format!(
            "site/copy/door.md: a level-1 heading, {heading}; only the heading that opens the door is the page's title, and its others begin at level 2"
        )
    };
    write(s.path(), "site/copy/door.md", "<div>x</div>\n");
    has(s.path(), "site/copy/door.md: it holds raw HTML");
    // The operator's welcome opens on the page's title, and closes on a
    // heading over its ways in.
    write(
        s.path(),
        "site/copy/door.md",
        "# A welcome\n\nWhat the Wheel is.\n\n## Ways in\n\n- [The Wheel](/wheel/)\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // A level-1 heading anywhere but at the opening is refused.
    write(
        s.path(),
        "site/copy/door.md",
        "What the Wheel is.\n\n# Later\n\n[The Wheel](/wheel/)\n",
    );
    has(s.path(), &refused("Later"));
    write(
        s.path(),
        "site/copy/door.md",
        "# A welcome\n\n# Again\n\n[The Wheel](/wheel/)\n",
    );
    has(s.path(), &refused("Again"));
    write(
        s.path(),
        "site/copy/door.md",
        "What the Wheel is.\n\n[The Wheel](/wheel/)\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    fs::remove_file(s.path().join("site/copy/door.md")).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_door_leads_to_the_wheels_page() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    // The face beside the door is the newest entry's and a link of its own;
    // the copy leads to the Wheel's page, where the faces are browsed (the
    // operator's decision of 2026-12-06).
    let refused = "site/copy/door.md: it holds no link to /wheel/, the Wheel's page, where the faces are browsed";
    write(s.path(), "site/copy/door.md", "What the Wheel is.\n");
    has(s.path(), refused);
    write(
        s.path(),
        "site/copy/door.md",
        "What the Wheel is.\n\n[The first entry](/entries/salt-and-void/)\n",
    );
    has(s.path(), refused);
    write(
        s.path(),
        "site/copy/door.md",
        "What the Wheel is.\n\n[Explore the grimoire](/wheel/)\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_philosophy_copy_names_its_ideas_in_the_figures_form() {
    let refused = "site/copy/philosophy.md: its ideas are its first three paragraphs, each opening with its name in bold, and a paragraph follows them on what comes of them; no other paragraph opens in bold";
    let s = site();
    for copy in [
        // Two ideas, four, no paragraph after them, another named later,
        // or a plain paragraph before the three.
        "**A** one.\n\n**B** two.\n\nAfter.\n",
        "**A** one.\n\n**B** two.\n\n**C** three.\n\n**D** four.\n\nAfter.\n",
        "**A** one.\n\n**B** two.\n\n**C** three.\n",
        "**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\n**E** again.\n",
        "First.\n\n**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n",
    ] {
        write(s.path(), "site/copy/philosophy.md", copy);
        has(s.path(), refused);
    }
    // Three ideas and what comes of them, or none at all, pass.
    for copy in [
        "**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\nMore.\n",
        "First.\n\nAfter.\n",
    ] {
        write(s.path(), "site/copy/philosophy.md", copy);
        assert_eq!(problems(s.path()), Vec::<String>::new(), "{copy}");
    }
}

/// Where a destination of each kind keeps its claims in `claimable`: the
/// file, the claim's table header, and the location a problem names.
const PLACES: [(&str, &str, &str); 2] = [
    (
        "entries/salt-and-void/entry.toml",
        "claim",
        "entries/salt-and-void/entry.toml: claim 1",
    ),
    (
        "site/wheel/1-far.toml",
        "pass.station.claim",
        "site/wheel/1-far.toml: station Water: claim 1",
    ),
];
const WORKING: usize = 0;
const PAGELESS: usize = 1;

/// A site whose glossary holds one claimed term and one of the site's own,
/// with its lenses, an entry, and two parts whose stations have no account.
fn claimable() -> tempfile::TempDir {
    let s = site();
    let root = s.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    common::glossary(
        root,
        &format!("{}\n{}", common::claimed_tonos(), common::CARRIER_SEAL),
    );
    common::lenses(root, common::LENSES);
    common::readings(root, common::CLAIMED_READING);
    s
}

/// What the check finds with these claim bodies at the end of a place's
/// file, which is put back afterwards.
fn claimed_at(root: &Path, place: usize, bodies: &[&str]) -> Vec<String> {
    let (file, table, _) = PLACES[place];
    let before = fs::read_to_string(root.join(file)).unwrap();
    let mut after = before.clone();
    for body in bodies {
        after.push_str(&format!("\n[[{table}]]\n{body}\n"));
    }
    write(root, file, &after);
    let found = problems(root);
    write(root, file, &before);
    found
}

const SOURCE: &str = "source = { cite = \"A made-up book\", at = \"2. Chapter Two\" }";
const LINKED: &str = "source = { cite = \"A made-up page\", at = \"s.v. cord\", url = \"https://example.org/cord\" }";

#[test]
fn every_stance_rests_on_its_own_ground() {
    let s = claimable();
    let root = s.path();
    assert_eq!(problems(root), Vec::<String>::new());
    let valid = [
        "stance = \"takes\"\nterms = [\"Tonos\"]\nlenses = [\"tension\", \"cord\"]\ntext = \"One.\"".to_owned(),
        format!("stance = \"takes\"\ntext = \"A print source.\"\n{SOURCE}"),
        "stance = \"extends\"\nown = true\nterms = [\"Carrier seal\"]\nlenses = [\"cord\"]\ntext = \"Two.\"".to_owned(),
        "stance = \"sets-aside\"\nterms = [\"Tonos\"]\ntext = \"Three.\"".to_owned(),
        format!("stance = \"sets-aside\"\ntext = \"Four.\"\n{SOURCE}"),
        format!("stance = \"sets-aside\"\nown = true\nterms = [\"Carrier seal\"]\ntext = \"Five.\"\n{LINKED}"),
        "stance = \"figures\"\nown = true\nlenses = [\"cord\"]\ntext = \"A knotted cord\"".to_owned(),
        format!("stance = \"figures\"\ntext = \"A cited figure\"\n{SOURCE}"),
    ];
    let valid: Vec<&str> = valid.iter().map(String::as_str).collect();
    assert_eq!(claimed_at(root, WORKING, &valid), Vec::<String>::new());
    // Only a working has code or a recording to bear out a form.
    let form = "stance = \"figures\"\nform = true\ntext = \"A turning bezel\"";
    assert_eq!(claimed_at(root, WORKING, &[form]), Vec::<String>::new());
    assert_eq!(
        claimed_at(root, PAGELESS, &[form]),
        [format!(
            "{}: only a working's claim takes form",
            PLACES[PAGELESS].2
        )]
    );

    let refused: &[(&str, &str)] = &[
        (
            "stance = \"takes\"",
            "a takes claim names a term or gives a source",
        ),
        (
            "stance = \"takes\"\nterms = [\"Tonos\"]\nown = true",
            "a takes claim takes no own",
        ),
        (
            "stance = \"takes\"\nterms = [\"Tonos\"]\nform = true",
            "only a figures claim takes form",
        ),
        (
            "stance = \"takes\"\nterms = [\"Carrier seal\"]",
            "terms: a takes claim names no term of the site's own, as \"Carrier seal\" is",
        ),
        (
            "stance = \"extends\"",
            "an extends claim is marked own = true",
        ),
        ("stance = \"extends\"\nown = false", "own is true or absent"),
        (
            "stance = \"sets-aside\"",
            "a sets-aside claim names a term, gives a source or is marked own = true",
        ),
        (
            "stance = \"sets-aside\"\nown = true\nform = false",
            "form is true or absent",
        ),
        (
            "stance = \"figures\"",
            "a figures claim rests on exactly one of form = true, own = true or a source",
        ),
        (
            "stance = \"figures\"\nown = true\nform = true",
            "a figures claim rests on exactly one of",
        ),
        (
            "stance = \"figures\"\nown = true\nterms = [\"Tonos\"]",
            "a figures claim names no term",
        ),
        (
            "stance = \"sets-aside\"\nterms = [\"tonos\"]",
            "terms: unknown canonical term \"tonos\"",
        ),
        (
            "stance = \"sets-aside\"\nterms = [\"Tonos\", \"Tonos\"]",
            "terms: duplicate term \"Tonos\"",
        ),
        (
            "stance = \"extends\"\nown = true\nlenses = [\"cord\", \"cord\"]",
            "lenses: duplicate lens \"cord\"",
        ),
        (
            "stance = \"extends\"\nown = true\nlenses = [\"hearth\"]",
            "lenses: unknown lens \"hearth\"",
        ),
        (
            "stance = \"takes\"\nlenses = [\"cord\"]\nsource = { cite = \"C\", at = \"A\" }",
            "lenses: a takes claim with no term takes no lens",
        ),
        (
            "stance = \"takes\"\nsource = { cite = \"C\", at = \"A\", url = \"http://example.org\" }",
            "source: url: is not https",
        ),
        (
            "stance = \"takes\"\nsource = { cite = \"C\", at = \"A\\u2028B\" }",
            "source: at: must be plain text on one line",
        ),
        (
            "stance = \"takes\"\nsource = { cite = \"Cafe\\u0301\", at = \"A\" }",
            "source: cite: must be in NFC",
        ),
    ];
    for (i, (body, problem)) in refused.iter().enumerate() {
        let body = format!("{body}\ntext = \"Refused {i}.\"");
        let wanted = format!("{}: {problem}", PLACES[WORKING].2);
        let found = claimed_at(root, WORKING, &[&body]);
        assert!(
            found.iter().any(|p| p.starts_with(&wanted)),
            "{wanted:?} not in {found:#?}"
        );
    }
    for (text, problem) in [
        ("\"\"".to_owned(), "must be plain text on one line"),
        (
            "\"*Marked* up.\"".to_owned(),
            "must be plain text on one line",
        ),
        (
            "\"Two\\nlines.\"".to_owned(),
            "must be plain text on one line",
        ),
        (
            "\"Two\\u2029lines.\"".to_owned(),
            "must be plain text on one line",
        ),
        ("\"Cafe\\u0301.\"".to_owned(), "must be in NFC"),
        (
            format!("\"{}\"", "é".repeat(281)),
            "must have at most 280 characters",
        ),
    ] {
        let body = format!("stance = \"extends\"\nown = true\ntext = {text}");
        let found = claimed_at(root, PAGELESS, &[&body]);
        assert_eq!(found, [format!("{}: text: {problem}", PLACES[PAGELESS].2)]);
    }
    let longest = format!(
        "stance = \"extends\"\nown = true\ntext = \"{}\"",
        "é".repeat(280)
    );
    assert_eq!(
        claimed_at(root, PAGELESS, &[&longest]),
        Vec::<String>::new()
    );
    let twice = "stance = \"extends\"\nown = true\ntext = \"Said again.\"";
    let found = claimed_at(root, PAGELESS, &[twice, twice]);
    assert_eq!(
        found,
        ["site/wheel/1-far.toml: station Water: claim 2: duplicate claim of one stance and text"]
    );
    // The same words under another stance are another claim.
    let aside = "stance = \"sets-aside\"\nown = true\ntext = \"Said again.\"";
    assert_eq!(
        claimed_at(root, PAGELESS, &[twice, aside]),
        Vec::<String>::new()
    );

    for (body, problem) in [
        (
            "stance = \"likes\"\ntext = \"A.\"",
            "unknown variant `likes`",
        ),
        (
            "stance = \"figures\"\nown = true\ntext = \"A.\"\nnote = \"x\"",
            "unknown field `note`",
        ),
        (
            "stance = \"takes\"\ntext = \"A.\"\nsource = { cite = \"C\", at = \"A\", rung = 1 }",
            "unknown field `rung`",
        ),
    ] {
        let found = claimed_at(root, PAGELESS, &[body]);
        assert!(found.iter().any(|p| p.contains(problem)), "{found:#?}");
    }
    // A source's table may stand under its claim.
    let tabled =
        "stance = \"takes\"\ntext = \"A.\"\n[pass.station.claim.source]\ncite = \"C\"\nat = \"A\"";
    assert_eq!(claimed_at(root, PAGELESS, &[tabled]), Vec::<String>::new());
}

#[test]
fn a_takes_claims_lenses_are_its_terms_sealed_lenses() {
    let s = claimable();
    let root = s.path();
    // A lens the vocabulary holds and no term the claim names carries.
    common::lenses(
        root,
        &format!(
            "{}\n[[lens]]\nid = \"water\"\nkind = \"motif\"\nline = \"Water.\"\nown = true\n",
            common::LENSES
        ),
    );
    let at = PLACES[WORKING].2;
    let missing =
        format!("{at}: lenses: no sealed claim of a term it names carries the lens \"water\"");
    let body = "stance = \"takes\"\nterms = [\"Tonos\"]\nlenses = [\"water\"]\ntext = \"A.\"";
    let found = claimed_at(root, WORKING, &[body]);
    assert!(found.contains(&missing), "{found:#?}");
    // A source beside the term adds no ground for a lens.
    let body = format!("{body}\n{SOURCE}");
    let found = claimed_at(root, WORKING, &[&body]);
    assert!(found.contains(&missing), "{found:#?}");
    // Another stance's claim is its own word, and need not rest there.
    let body = "stance = \"extends\"\nown = true\nterms = [\"Tonos\"]\nlenses = [\"water\"]\ntext = \"A.\"";
    let found = claimed_at(root, WORKING, &[body]);
    assert!(!found.iter().any(|p| p.starts_with(at)), "{found:#?}");
}

#[test]
fn claims_keep_their_shape_where_the_glossary_or_the_lenses_cannot_be_read() {
    let body = "stance = \"takes\"\nlenses = [\"cord\"]\ntext = \"*A*\"\nsource = { cite = \"C\", at = \"A\" }";
    for broken in ["site/glossary.toml", "site/lenses.toml"] {
        let s = claimable();
        let root = s.path();
        write(root, broken, "[[broken]\n");
        let found = claimed_at(root, PAGELESS, &[body]);
        let at = PLACES[PAGELESS].2;
        for wanted in [
            format!("{broken}: "),
            format!("{at}: text: must be plain text on one line"),
            format!("{at}: lenses: a takes claim with no term takes no lens"),
        ] {
            assert!(
                found.iter().any(|p| p.starts_with(&wanted)),
                "{wanted:?} not in {found:#?}"
            );
        }
        // Nothing is called unknown by what could not be read.
        let body = "stance = \"takes\"\nterms = [\"Tonos\"]\nlenses = [\"cord\"]\ntext = \"A.\"";
        let found = claimed_at(root, PAGELESS, &[body]);
        assert!(!found.iter().any(|p| p.starts_with(at)), "{found:#?}");
    }
}

#[test]
fn claims_compute_concepts_lineages_and_lenses() {
    use site::destination::DestinationId;
    let s = claimable();
    let root = s.path();
    let path = "entries/salt-and-void/entry.toml";
    let facts = fs::read_to_string(root.join(path)).unwrap();
    let project = |claims: &str| {
        write(root, path, &format!("{facts}{claims}"));
        let checked = check(root).unwrap();
        let page = checked
            .destinations
            .get(&DestinationId::Working("salt-and-void".into()))
            .unwrap();
        let concepts: Vec<_> = page.concepts().iter().map(|t| t.name.clone()).collect();
        let lenses: Vec<_> = page.lenses().into_iter().map(str::to_owned).collect();
        (concepts, page.lineages(), lenses, page.description())
    };
    // A term set aside is no concept, its lineage none of the page's, and a
    // lens there joins nothing.
    let (concepts, lineages, lenses, description) = project(
        "[[claim]]\nstance = \"sets-aside\"\nterms = [\"Tonos\"]\nlenses = [\"cord\"]\ntext = \"Not this tension.\"\n",
    );
    assert!(concepts.is_empty() && lineages.is_empty() && lenses.is_empty());
    assert_eq!(description, "A quiet moment. Not this tension.");
    // Concepts follow the claims' first use of each term, a figure never
    // leads.
    let (concepts, lineages, lenses, description) = project(
        "[[claim]]\nstance = \"figures\"\nown = true\nlenses = [\"cord\"]\ntext = \"A cord\"\n\n[[claim]]\nstance = \"extends\"\nown = true\nterms = [\"Carrier seal\", \"Tonos\"]\ntext = \"The seal takes the tension.\"\n\n[[claim]]\nstance = \"takes\"\nterms = [\"Tonos\"]\nlenses = [\"tension\"]\ntext = \"Tension.\"\n",
    );
    assert_eq!(concepts, ["Carrier seal", "Tonos"]);
    assert_eq!(lineages, ["stoicism"]);
    assert_eq!(lenses, ["cord", "tension"]);
    assert_eq!(description, "A quiet moment. The seal takes the tension.");
}

/// A working and a station with a page meet on `tension`. On `cord` the
/// working stands alone: that station refuses it, and a station with no page
/// is no destination.
fn meeting() -> tempfile::TempDir {
    let s = claimed();
    let root = s.path();
    common::two_parts(root);
    common::unkept_entry(root, 0, "tryst", "Tryst");
    let edit = |path: &str, from: &str, to: &str| {
        let text = fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains(from), "{from}");
        write(root, path, &text.replacen(from, to, 1));
    };
    edit(
        "site/wheel/1-far.toml",
        "name = \"Water\"\n",
        "name = \"Water\"\nline = \"A line.\"\ntext = \"An account.\"\nclaim = [\n  { stance = \"takes\", terms = [\"Tonos\"], lenses = [\"tension\"], text = \"Held apart.\" },\n  { stance = \"sets-aside\", own = true, lenses = [\"cord\"], text = \"Not tied.\" },\n]\n",
    );
    edit(
        "site/wheel/0-hub.toml",
        "name = \"Clearing\"\n",
        "name = \"Clearing\"\nclaim = [{ stance = \"extends\", own = true, lenses = [\"cord\"], text = \"No page.\" }]\n",
    );
    edit(
        "entries/tryst/entry.toml",
        "line =",
        "claim = [\n  { stance = \"takes\", terms = [\"Tonos\"], lenses = [\"tension\"], text = \"Held.\" },\n  { stance = \"extends\", own = true, lenses = [\"cord\"], text = \"Tied.\" },\n]\nline =",
    );
    s
}

fn lens_report(root: &Path, args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_site"))
        .arg("lenses")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn claims_meet_on_their_lenses() {
    let s = meeting();
    let root = s.path();
    assert_eq!(problems(root), Vec::<String>::new());

    let output = lens_report(root, &["tension"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "tension (operation): The pull on a cord.\n  \
         Tonos: Claim text.\n  \
         /entries/tryst/ (Tryst), takes: Held.\n  \
         /wheel/stations/water/ (Water), takes: Held apart.\n"
    );
    // The whole report lists each lens in the order of its id, and a claim
    // that sets aside is listed under its stance.
    let whole = String::from_utf8(lens_report(root, &[]).stdout).unwrap();
    let cord = whole.split_once("\ntension (operation)").unwrap().0;
    assert!(cord.starts_with("cord (motif)"), "{whole}");
    assert!(cord.contains("/wheel/stations/water/ (Water), sets-aside: Not tied."));
    assert!(!whole.contains("No page."));
    // Neither the refusal nor the station with no page is a second holder.
    let notices: Vec<_> = check(root)
        .unwrap()
        .notices
        .into_iter()
        .filter(|notice| notice.starts_with("site/lenses.toml: "))
        .collect();
    assert_eq!(
        notices,
        ["site/lenses.toml: cord is carried by 1 destination, and joins nothing yet"]
    );
}

#[test]
fn the_lens_report_refuses_an_id_the_file_lacks() {
    let s = site();
    common::glossary(s.path(), common::TWO_TERMS);
    // With no lens there is nothing to list.
    let output = lens_report(s.path(), &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty());
    let output = lens_report(s.path(), &["parting"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "site lenses: site/lenses.toml holds no lens parting\n"
    );
}

#[test]
fn a_gap_names_its_kind_and_its_destination() {
    let s = site();
    let root = s.path();
    let at = "site/concept-gaps.toml";
    let gap = |kind: &str| {
        format!("[[gap]]\nkind = \"{kind}\"\npath = \"/wheel/hub/\"\ncandidate = \"A candidate\"\n")
    };
    write(
        root,
        at,
        &format!("{}{}{}", gap("concept"), gap("lens"), gap("split")),
    );
    let checked = check(root).unwrap();
    for (i, kind) in ["concept", "lens", "split"].into_iter().enumerate() {
        let notice = format!(
            "{at}: gap {}: /wheel/hub/ has a {kind} gap for \"A candidate\"",
            i + 1
        );
        assert!(checked.notices.contains(&notice), "{:#?}", checked.notices);
    }
    write(root, at, &format!("{}{}", gap("lens"), gap("lens")));
    has(root, "duplicate gap");
    write(root, at, &gap("term"));
    has(root, "unknown variant `term`");
    write(root, at, &gap("lens").replace("kind = \"lens\"\n", ""));
    has(root, "missing field `kind`");
}

#[test]
fn philosophy_metadata() {
    let site = site();
    let root = site.path();
    let copy = "Opening.\n\n# The first argument {#first}\n\n> A quotation belonging to the body.\n\n# A further idea {#first/further}\n\nA paragraph.\n";
    let parent = "[first]\nline = \"An opening argument.\"\n";
    let child = "[\"first/further\"]\nline = \"A further idea.\"\n";
    write(root, "site/copy/philosophy.md", copy);
    let at = "site/copy/philosophy.toml";
    write(root, at, &format!("{parent}{child}"));
    assert_eq!(problems(root), Vec::<String>::new());

    for (second, diagnostic) in [
        ("", "missing table for first/further"),
        (
            "[\"first/furthr\"]\nline = \"A further idea.\"\n",
            "no essay with ID first/furthr",
        ),
        ("[\"first/further\"]\n", "missing field `line`"),
        (
            "[\"first/further\"]\nline = \"A line.\"\ntitle = \"Title\"\n",
            "unknown field `title`",
        ),
        ("[\"first/further\"]\nline = \"\"\n", "first/further: line"),
        (
            "[\"first/further\"]\nline = \"Two\\nlines.\"\n",
            "first/further: line",
        ),
    ] {
        write(root, at, &format!("{parent}{second}"));
        let errors = problems(root);
        assert!(
            errors
                .iter()
                .any(|e| e.contains(at) && e.contains(diagnostic)),
            "{errors:?}"
        );
    }
    write(root, at, &format!("{parent}{child}"));
    write(
        root,
        "site/copy/philosophy.md",
        &format!("{copy}\n## Further\n\nA section.\n"),
    );
    has(
        root,
        "site/copy/philosophy.md: Further needs a unique level-2 or level-3 heading",
    );
}

#[test]
fn the_philosophy_index_and_its_essays_share_a_manuscript() {
    let parse = site::source::philosophy;
    let manuscript = parse("Introduction.\n\n# A\n\nOne.\n\n# B\n\nTwo.\n").unwrap();
    let essays = manuscript.essays;
    assert_eq!(manuscript.intro.trim(), "Introduction.");
    assert_eq!(essays[0].body, "One.");
    assert_eq!(essays[1].path, "/philosophy/b/");
    assert!(parse("# A\n\nOne.\n\n# A!\n\nTwo.").is_err());
    assert!(parse("# A\n\nOne.\n\n## B\n\n# B\n\nTwo.").is_err());
    assert!(parse("# A\n\n# B\n\nTwo.").is_err());
    assert!(parse("# A\n\n**A** only.").is_err());
}

#[test]
fn the_philosophy_manuscript_keeps_card_ids_when_titles_change() {
    let parse = site::source::philosophy;
    let input = "# A different title {#a}\n\nAn account.\n\n# B {#a/b}\n\nA concept.\n";
    let essays = parse(input).unwrap().essays;
    assert_eq!(essays[0].title, "A different title");
    assert_eq!(essays[0].path, "/philosophy/a/");
    assert_eq!(essays[0].body, "An account.");
    assert_eq!(essays[1].path, "/philosophy/a/b/");
    assert!(essays[0].explicit_id);
    assert!(parse(&input.replace("{#a/b}", "{#a/b/c}")).is_err());
    assert!(parse(&input.replace("{#a/b}", "{#missing/b}")).is_err());
}

#[test]
fn the_copy_does_not_set_its_pages_own_title() {
    let s = site();
    write(s.path(), "site/copy/colophon.md", "## Colophon\n\nText.\n");
    has(
        s.path(),
        "site/copy/colophon.md: its heading Colophon is the page's own title, which the page sets",
    );
    write(s.path(), "site/copy/colophon.md", "# How\n\nText.\n");
    has(
        s.path(),
        "site/copy/colophon.md: a level-1 heading, How; the page sets its own title, and its copy's headings begin at level 2",
    );
}

#[test]
fn the_repositorys_own_parts_pass() {
    let s = site();
    assert!(s.path().join("site/wheel/0-hub.toml").is_file());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let checked = check(s.path()).unwrap();
    assert_eq!(checked.parts[0].slug, "hub");
    assert_eq!(checked.parts.len(), 5);
}

#[test]
fn every_entry_has_its_place_in_the_wheel() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    has(
        s.path(),
        "entries/salt-and-void: neither a station nor apart.toml in site/wheel/ names its face, salt-and-void",
    );
}

#[test]
fn a_face_is_cast_at_one_station_once() {
    let s = site();
    entry(s.path(), 0, "panthera", "Panthera");
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"A\"\nfaces = [\"panthera\"]\n[[pass.station]]\nname = \"B\"\nfaces = [\"panthera\"]\n",
            "Told.\n",
        )],
    );
    assert_eq!(
        problems(s.path()),
        [
            "site/wheel/0-hub.toml: B lists panthera, which is listed already; a face is cast at one station, once"
        ]
    );
    // Nor twice by one station.
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"A\"\nfaces = [\"panthera\", \"panthera\"]\n",
            "Told.\n",
        )],
    );
    assert_eq!(
        problems(s.path()),
        [
            "site/wheel/0-hub.toml: A lists panthera, which is listed already; a face is cast at one station, once"
        ]
    );
}

#[test]
fn a_listed_face_has_an_entry() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::cast(s.path(), 0, "panthera");
    assert_eq!(
        problems(s.path()),
        [
            "site/wheel/0-hub.toml: Clearing lists panthera, which has no entry in entries/; a station lists a face in the change that publishes its entry"
        ]
    );
}

#[test]
fn a_station_lists_its_faces_and_names_no_face_alone() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"A\"\nface = \"panthera\"\n",
            "Told.\n",
        )],
    );
    has(s.path(), "unknown field `face`");
}

#[test]
fn a_parts_anchors_are_unique() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"The Gap\"\n[[pass.station]]\nname = \"The gap\"\n[[pass.station]]\nname = \"Other\"\n[[pass]]\nname = \"Later\"\n[[pass.station]]\nname = \"other!\"\n",
            "Told.\n",
        )],
    );
    has(
        s.path(),
        "site/wheel/0-hub.toml: The gap's anchor, the-gap, is another's on its page",
    );
    has(
        s.path(),
        "site/wheel/0-hub.toml: other!'s slug, other, is another station's; a station whose name another bears takes a slug of its own",
    );
}

/// Two stations may bear one name, as the Viriya of the bases of power and
/// the Viriya of the powers: the later takes a slug of its own, in a slug's
/// plain form, and no other's in the whole Wheel.
#[test]
fn a_station_takes_its_own_slug_where_its_name_stands_twice() {
    let twice = |slug: &str| {
        format!(
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Viriya\"\n[[pass]]\nname = \"Pass 2\"\n[[pass.station]]\nname = \"Viriya\"\n{slug}"
        )
    };
    let s = site();
    common::parts(s.path(), &[("0-hub", &twice(""), "Told.\n")]);
    has(
        s.path(),
        "site/wheel/0-hub.toml: Viriya's slug, viriya, is another station's; a station whose name another bears takes a slug of its own",
    );
    common::parts(
        s.path(),
        &[("0-hub", &twice("slug = \"viriya-bala\"\n"), "Told.\n")],
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    for (slug, problem) in [
        (
            "Viriya Bala",
            "Viriya's slug, \"Viriya Bala\", is not a slug's plain form, as \"viriya-bala\"",
        ),
        ("", "Viriya's slug, \"\", is not a slug's plain form"),
        ("main", "Viriya's slug, main, is kept for the page itself"),
        ("index", "Viriya's slug, index, is kept for the page itself"),
        (
            "pass-1",
            "Viriya's anchor, pass-1, is another's on its page",
        ),
    ] {
        common::parts(
            s.path(),
            &[("0-hub", &twice(&format!("slug = \"{slug}\"\n")), "Told.\n")],
        );
        has(s.path(), &format!("site/wheel/0-hub.toml: {problem}"));
    }
    // A slug is one station's in every domain, not on its own page alone.
    numbered(s.path(), &[], &[("name = \"Water\"", "name = \"Udāna\"")]);
    has(
        s.path(),
        "site/wheel/1-far.toml: Udāna's slug, udana, is another station's",
    );
}

/// A hub as the Hub is: an apex of two, and a first pass of eight; then a
/// far part of two. It lists no face: each test's entries list their own.
const NUMBERED: &str = "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"The apex\"\napex = true\n[[pass.station]]\nname = \"Banishing\"\n[[pass.station]]\nname = \"Strength\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Calcination\"\n[[pass.station]]\nname = \"Prāṇa\"\n[[pass.station]]\nname = \"Dissolution\"\n[[pass.station]]\nname = \"Apāna\"\n[[pass.station]]\nname = \"Separation\"\n[[pass.station]]\nname = \"Samāna\"\n[[pass.station]]\nname = \"Udāna\"\n[[pass.station]]\nname = \"Vyāna\"\n";
const FAR: &str = "label = \"Quarter I\"\nname = \"Far\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Water\"\n[[pass.station]]\nname = \"Block\"\n";

/// The site of these parts, with each `(from, to)` of `changes` made in the hub's
/// source and each of `far` in the far part's.
fn numbered(root: &Path, changes: &[(&str, &str)], far: &[(&str, &str)]) {
    let change = |text: &str, changes: &[(&str, &str)]| {
        changes.iter().fold(text.to_owned(), |text, (from, to)| {
            assert!(text.contains(from), "{from:?} is in the source");
            text.replacen(from, to, 1)
        })
    };
    common::parts(
        root,
        &[
            ("0-hub", &change(NUMBERED, changes), "Told.\n"),
            ("1-far", &change(FAR, far), "Told.\n"),
        ],
    );
}

#[test]
fn the_map_numbers_the_stations_as_the_files_list_them() {
    let s = site();
    numbered(s.path(), &[], &[]);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::unkept_entry(s.path(), 5, "nadir", "Nadir");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let seqs = |root: &Path| site::source::station_seqs(&site::source::parts(root).0);
    let before = seqs(s.path());
    assert_eq!(before.len(), 12);
    assert_eq!(
        (before["banishing"], before["apana"], before["block"]),
        (0, 5, 11)
    );
    // A station set between two others moves every later one, and no source
    // file but its own changes.
    numbered(
        s.path(),
        &[(
            "[[pass.station]]\nname = \"Dissolution\"",
            "[[pass.station]]\nname = \"Between\"\n[[pass.station]]\nname = \"Dissolution\"",
        )],
        &[],
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let after = seqs(s.path());
    assert_eq!(
        (after["prana"], after["between"], after["dissolution"]),
        (3, 4, 5)
    );
    assert_eq!(after["block"], 12);
}

#[test]
fn a_primer_opens_with_its_stations_name_and_number_and_its_addresses_hold() {
    let found = |text: &str| {
        let s = site();
        let hub = format!(
            "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Clearing\"\n[[pass.station]]\nname = \"Water\"\ncaption = \"Its caption.\"\ntext = '''\n{text}'''\n"
        );
        common::parts(s.path(), &[("0-hub", &hub, "")]);
        problems(s.path())
    };
    let place = "*№ 1 · The Hub, the first*";
    assert_eq!(
        found(&format!("# Water\n\n{place}\n\nIts text.\n")),
        Vec::<String>::new()
    );
    for own in ["*№ 11 · The Hub*", "*№ 1 · The Hub*\n**Its claim.**"] {
        assert_eq!(
            found(&format!("# Water\n\n{own}\n\nIts text.\n")),
            [format!(
                "site/wheel/0-hub.toml: Water's text gives its place as {own}; under its title it is one line that opens with *№ 1 · , with a blank line after it"
            )]
        );
    }
    // A number that would stay in an address, and names that give none.
    for (heading, address) in [("1 — A ring", "1-a-ring"), ("1 · —", ""), ("1 · 空", "空")]
    {
        assert_eq!(
            found(&format!(
                "# Water\n\n{place}\n\n## {heading}\n\nIts text.\n"
            )),
            [format!(
                "site/wheel/0-hub.toml: Water's section {heading} would stand at #{address}; an address opens with a letter and holds only a to z, digits, and hyphens, and a harmonic's heading is written 1 · Name"
            )]
        );
    }
    // Another name, a title with no blank line after it, and a second title.
    for text in [
        format!("# Fire\n\n{place}\n\nIts text.\n"),
        format!("# Water\n{place}\n\nIts text.\n"),
        format!("# Water\n\n{place}\n\nIts text.\n\n# Water\n"),
    ] {
        assert_eq!(
            found(&text),
            [
                "site/wheel/0-hub.toml: a level-1 heading in Water's text; only its name, on the first line with a blank line after it, is the page's title"
            ],
            "{text}"
        );
    }
}

#[test]
fn a_kept_address_and_a_wishs_are_each_one_of_a_kind_on_their_page() {
    let found = |body: &str| {
        let s = site();
        let hub = format!(
            "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Water\"\ncaption = \"Its caption.\"\ntext = '''\n# Water\n\n*№ 0 · The Hub*\n\n{body}'''\n"
        );
        common::parts(s.path(), &[("0-hub", &hub, "")]);
        problems(s.path())
    };
    let sections =
        "## 1 · Still Water\n\n> THIS MY WISH STILL WATER\n\n## 2 · A Ring\n\nIts text.\n";
    assert_eq!(
        found(&format!(
            "{{#opening}}\n\nIts claim.\n\n{{#the-still}}\n\n{sections}"
        )),
        Vec::<String>::new()
    );
    let at = "site/wheel/0-hub.toml: Water";
    // A kept address is no prose, and a Workings heading renamed keeps its
    // own.
    assert_eq!(
        found("{#zorp}\n\nIts claim.\n\n{#workings}\n\n## Castings\n\nIts text.\n"),
        Vec::<String>::new()
    );
    // One block takes one address.
    assert_eq!(
        found("{#a}\n\n{#b}\n\nIts claim.\n"),
        [format!(
            "{at}: the kept address #a opens with a letter, holds only a to z, digits, and hyphens, and stands over a heading or a paragraph"
        )]
    );
    // A wish's address, a section's, and the site's own.
    for address in ["still-water", "a-ring", "main"] {
        assert_eq!(
            found(&format!("{{#{address}}}\n\nIts claim.\n\n{sections}")),
            [format!(
                "{at}: the kept address #{address} is another id on its page"
            )]
        );
    }
    // One address twice.
    assert_eq!(
        found(&format!("{{#a}}\n\nIts claim.\n\n{{#a}}\n\n{sections}")),
        [format!(
            "{at}: the kept address #a is another id on its page"
        )]
    );
    // An address that is none, and one with nothing to lead to.
    for (line, address) in [
        ("{#1-a}\n\nIts claim.", "1-a"),
        ("{#A}\n\nIts claim.", "A"),
        ("{#a}\n\n- An item.", "a"),
        ("{#a}", "a"),
        ("{#a}\n\n#### A smaller head", "a"),
    ] {
        assert_eq!(
            found(&format!("Its claim.\n\n{line}\n")),
            [format!(
                "{at}: the kept address #{address} opens with a letter, holds only a to z, digits, and hyphens, and stands over a heading or a paragraph"
            )],
            "{line}"
        );
    }
    // Written into a line of the text, it would be shown; and without it, an
    // indented line would pass into the list above.
    for text in [
        "{#a}\nIts claim.\n",
        "- An item.\n\n{#a}\n\n  Its claim.\n\n## Its text\n",
    ] {
        assert_eq!(
            found(text),
            [format!(
                "{at}: a kept address is a line of its own, {{#the-address}}, in a primer, and the line it stands over is not indented"
            )],
            "{text}"
        );
    }
    // A wish that ran on, in its quote or past it, and one with a note apart.
    for below in ["> WATER", "WATER", "> A note."] {
        assert_eq!(
            found(&format!("> THIS MY WISH STILL\n{below}\n")),
            [format!(
                "site/wheel/0-hub.toml: Water's wish at #still is one line, and what follows it, {below}, comes after a blank line"
            )]
        );
    }
    assert_eq!(
        found("> THIS MY WISH STILL WATER\n>\n> A note.\n"),
        Vec::<String>::new()
    );
    // So in a station's short account.
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"Water\"\ncaption = \"Its caption.\"\ntext = '''\nIts account.\n\n> THIS MY WISH STILL\n> WATER\n'''\n",
            "",
        )],
    );
    assert_eq!(
        problems(s.path()),
        [
            "site/wheel/0-hub.toml: Water's wish at #still is one line, and what follows it, > WATER, comes after a blank line"
        ]
    );
    assert_eq!(
        found("> THIS MY WISH 3 RINGS\n"),
        [
            "site/wheel/0-hub.toml: a wish of Water's would stand at #3-rings; an address opens with a letter and holds only a to z, digits, and hyphens"
        ]
    );
}

#[test]
fn a_station_writes_no_track_and_no_number() {
    let s = site();
    for (line, problem) in [
        ("track = \"clearing\"", "unknown field `track`"),
        ("seq = 7", "unknown field `seq`"),
    ] {
        numbered(
            s.path(),
            &[(
                "name = \"Samāna\"\n",
                &format!("name = \"Samāna\"\n{line}\n"),
            )],
            &[],
        );
        has(s.path(), problem);
    }
}

#[test]
fn an_active_first_sequence_requires_the_first_working() {
    let s = site();
    let root = s.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    common::threaded(root, "salt-and-void", 2);
    assert!(
        check(root).is_ok(),
        "a missing number is only a notice without the archive"
    );

    write(
        root,
        "site/copy/first-sequence.md",
        "An earlier sequence.\n",
    );
    let errors = match check(root) {
        Ok(_) => panic!("an active archive cannot omit Thread #1"),
        Err(errors) => errors,
    };
    assert!(
        errors.iter().any(|error| error.contains("#1")),
        "{errors:#?}"
    );
}

/// The Thread: a working's number is its own, from 1, and never moves.
#[test]
fn a_workings_number_is_its_own_in_the_thread() {
    let s = site();
    let root = s.path();
    numbered(root, &[], &[]);
    entry(root, 0, "salt-and-void", "Salt & Void");
    entry(root, 1, "panthera", "Panthera");
    assert_eq!(problems(root), Vec::<String>::new());
    common::threaded(root, "panthera", 1);
    assert_eq!(
        problems(root),
        ["entries/panthera: its thread, 1, is salt-and-void's; no two workings share a number"]
    );
    common::threaded(root, "panthera", 0);
    assert_eq!(
        problems(root),
        ["entries/panthera: its thread is 0, and the Thread counts from 1"]
    );
    // A working still unpublished leaves its number free, and is said.
    common::threaded(root, "panthera", 4);
    let checked = check(root).unwrap();
    let gap = "entries: no published working is #2, #3 of the Thread";
    assert!(
        checked.notices.iter().any(|notice| notice == gap),
        "{:#?}",
        checked.notices
    );
    // An entry no longer carries its station's number.
    let p = root.join("entries/panthera/entry.toml");
    let facts = fs::read_to_string(&p).unwrap();
    fs::write(&p, format!("number = 1\n{facts}")).unwrap();
    has(root, "unknown field `number`");
}

#[test]
fn an_entrys_directory_is_its_faces() {
    let s = site();
    let root = s.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    fs::rename(
        root.join("entries/salt-and-void"),
        root.join("entries/0-salt-and-void"),
    )
    .unwrap();
    let found = problems(root);
    assert!(
        found
            .iter()
            .any(|p| p.starts_with("entries/0-salt-and-void: ") && p.contains("salt-and-void")),
        "{found:#?}"
    );
}

/// A station lists its faces first cast first, as the Thread numbers them.
#[test]
fn a_stations_faces_stand_in_the_order_they_were_cast() {
    let s = site();
    let root = s.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    entry(root, 0, "panthera", "Panthera");
    assert_eq!(problems(root), Vec::<String>::new());
    common::threaded(root, "salt-and-void", 3);
    assert_eq!(
        problems(root),
        [
            "site/wheel/0-hub.toml: Clearing lists its faces out of the order they were cast, which their threads give: #3, #2"
        ]
    );
}

/// The old addresses: each leads to an entry or a station's page that is
/// there, and is given once.
#[test]
fn an_old_address_leads_to_a_page_that_is_there() {
    let s = site();
    let root = s.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    let at = "site/redirects.toml";
    let entry_moved =
        "[[entry]]\nfrom = \"0-salt-and-void\"\nentry = \"salt-and-void\"\nlegacy_seq = 0\n";
    write(root, at, entry_moved);
    assert_eq!(problems(root), Vec::<String>::new());
    for (text, why) in [
        (
            entry_moved.replace("entry = \"salt-and-void\"", "entry = \"panthera\""),
            "panthera",
        ),
        (format!("{entry_moved}{entry_moved}"), "0-salt-and-void"),
        (
            format!("{entry_moved}card = \"card.png\"\n"),
            "is not named as card-<hash>.png",
        ),
        // A station's id takes no former one: the page gives those beside a
        // pass's heading.
        (
            "[[fragment]]\ndomain = \"hub\"\nfrom = \"clear\"\nto = \"clearing\"\n".to_owned(),
            "its page has no pass \"clearing\"",
        ),
        (
            "[[fragment]]\ndomain = \"hub\"\nfrom = \"main\"\nto = \"clearing\"\n".to_owned(),
            "its page still has that id of its own",
        ),
        // Strength has no page of its own.
        (
            "[[station]]\nfrom = 1\nstation = \"strength\"\n".to_owned(),
            "strength",
        ),
    ] {
        write(root, at, &text);
        let found = problems(root);
        assert!(
            found
                .iter()
                .any(|p| p.starts_with("site/redirects.toml: ") && p.contains(why)),
            "{text}\n{found:#?}"
        );
    }
}

#[test]
fn a_domain_cannot_take_an_indexs_address() {
    let s = site();
    common::two_parts(s.path());
    let wheel = s.path().join("site/wheel");
    fs::rename(wheel.join("1-far.toml"), wheel.join("1-stations.toml")).unwrap();
    fs::rename(wheel.join("1-far.md"), wheel.join("1-stations.md")).unwrap();
    assert_eq!(
        problems(s.path()),
        ["site/wheel/1-stations.toml: /wheel/stations/ is the station index"]
    );
    fs::rename(wheel.join("1-stations.toml"), wheel.join("1-thread.toml")).unwrap();
    fs::rename(wheel.join("1-stations.md"), wheel.join("1-thread.md")).unwrap();
    assert_eq!(
        problems(s.path()),
        ["site/wheel/1-thread.toml: /wheel/thread/ is the Thread"]
    );
    fs::rename(
        wheel.join("1-thread.toml"),
        wheel.join("1-first-sequence.toml"),
    )
    .unwrap();
    fs::rename(wheel.join("1-thread.md"), wheel.join("1-first-sequence.md")).unwrap();
    assert_eq!(
        problems(s.path()),
        ["site/wheel/1-first-sequence.toml: /wheel/first-sequence/ is the first sequence"]
    );
}

#[test]
fn a_station_lists_a_face_plainly() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\n[[pass.station]]\nname = \"A\"\nfaces = [\"No Such\"]\n",
            "Told.\n",
        )],
    );
    has(
        s.path(),
        "site/wheel/0-hub.toml: A lists No Such, which is not a face's plain name",
    );
}

#[test]
fn a_part_is_its_toml_with_a_telling_where_it_has_one_numbered_from_zero() {
    let s = site();
    common::two_parts(s.path());
    // A part may have no telling, as a Quarter not yet worked out has none.
    fs::remove_file(s.path().join("site/wheel/1-far.md")).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    common::two_parts(s.path());
    fs::remove_file(s.path().join("site/wheel/1-far.toml")).unwrap();
    has(
        s.path(),
        "site/wheel/1-far: a part is a .toml, with a .md where it has a telling",
    );
    common::two_parts(s.path());
    for ext in ["toml", "md"] {
        fs::rename(
            s.path().join(format!("site/wheel/1-far.{ext}")),
            s.path().join(format!("site/wheel/2-far.{ext}")),
        )
        .unwrap();
    }
    has(
        s.path(),
        "site/wheel/2-far: parts are numbered from 0 with no gap",
    );
    common::two_parts(s.path());
    write(s.path(), "site/wheel/notes.txt", "x");
    has(s.path(), "site/wheel/notes.txt: not a part's .toml or .md");
}

/// A part's aspect and its anchor seeds: its element and hour are plain
/// lines, and each seed has a plain name, a plain line where it has one,
/// and an anchor that is no other's on its page.
#[test]
fn a_parts_aspect_and_seeds_are_plain_and_a_seed_has_its_own_anchor() {
    let quarter =
        |more: &str| format!("label = \"Quarter I\"\nname = \"East\"\ntheme = \"T\"\n{more}");
    let s = site();
    let hub = fs::read_to_string(s.path().join("site/wheel/0-hub.toml")).unwrap();
    let with = |more: &str| {
        common::parts(
            s.path(),
            &[("0-hub", &hub, "Told.\n"), ("1-east", &quarter(more), "")],
        );
    };
    with(
        "element = \"Air\"\nhour = \"Dawn\"\n[[seed]]\nname = \"Raphael\"\nline = \"Air: precision.\"\n[[seed]]\nname = \"Sarasvatī\"\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    with("element = \" Air\"\n");
    has(s.path(), "site/wheel/1-east.toml: its element is empty");
    with("hour = \"\"\n");
    has(s.path(), "site/wheel/1-east.toml: its hour is empty");
    with("[[seed]]\nname = \"Raphael \"\n");
    has(
        s.path(),
        "site/wheel/1-east.toml: a seed's name \"Raphael \" is not plain",
    );
    with("[[seed]]\nname = \"Raphael\"\nline = \"\"\n");
    has(
        s.path(),
        "site/wheel/1-east.toml: Raphael's line is not plain",
    );
    with("[[seed]]\nname = \"Raphael\"\n[[seed]]\nname = \"Raphael\"\n");
    has(
        s.path(),
        "site/wheel/1-east.toml: Raphael's anchor, raphael, is another's on its page",
    );
    with("[[seed]]\nname = \"Raphael\"\nseq = 58\n");
    has(s.path(), "unknown field `seq`");
}

/// The layers are one file among the parts': a title, a text, a line for a
/// part with no pass yet, and each layer's name and line.
#[test]
fn the_layers_are_plain_lines_and_text_a_page_can_hold() {
    let s = site();
    assert!(s.path().join("site/wheel/layers.toml").is_file());
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let layers = |text: &str| write(s.path(), "site/wheel/layers.toml", text);
    layers("title = \"The layers\"\n[[layer]]\nname = \"One\"\nline = \"First.\"\n");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    layers("title = \"\"\n");
    has(s.path(), "site/wheel/layers.toml: its title is not plain");
    layers("title = \"T\"\ntext = \"<div>x</div>\"\n");
    has(
        s.path(),
        "site/wheel/layers.toml: its text: it holds raw HTML",
    );
    layers("title = \"T\"\npending = \" soon\"\n");
    has(
        s.path(),
        "site/wheel/layers.toml: its pending line is not plain",
    );
    layers("title = \"T\"\n[[layer]]\nname = \"One\"\nline = \"\"\n");
    has(
        s.path(),
        "site/wheel/layers.toml: a layer's name and line are plain: \"One\"",
    );
    layers("title = \"T\"\ncolour = \"red\"\n");
    has(s.path(), "site/wheel/layers.toml: TOML parse error");
    // A Wheel with no layers kept has none to show.
    fs::remove_file(s.path().join("site/wheel/layers.toml")).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_part_holds_only_its_fields_and_text() {
    let s = site();
    common::two_parts(s.path());
    let toml = fs::read_to_string(s.path().join("site/wheel/1-far.toml")).unwrap();
    write(
        s.path(),
        "site/wheel/1-far.toml",
        &format!("colour = \"red\"\n{toml}"),
    );
    has(s.path(), "site/wheel/1-far.toml: TOML parse error");
    has(s.path(), "unknown field `colour`");
    common::two_parts(s.path());
    write(s.path(), "site/wheel/1-far.md", "<div>x</div>\n");
    has(s.path(), "site/wheel/1-far.md: it holds raw HTML");
    common::two_parts(s.path());
    write(
        s.path(),
        "site/wheel/1-far.toml",
        "label = \" \"\nname = \"N\"\ntheme = \"T\"\n",
    );
    has(s.path(), "site/wheel/1-far.toml: its label is empty");
}

#[test]
fn the_glossarys_terms_are_unique_and_text() {
    let s = site();
    common::glossary(s.path(), common::TWO_TERMS);
    assert_eq!(problems(s.path()), Vec::<String>::new());
    common::glossary(
        s.path(),
        &format!(
            "{}{}",
            common::TWO_TERMS,
            "[[term]]\nname = \"Hub\"\nforms = [\"hub\"]\ndefinition = \"Again.\"\n"
        ),
    );
    has(s.path(), "site/glossary.toml: the term Hub appears twice");
    common::glossary(
        s.path(),
        &format!(
            "{}{}",
            common::TWO_TERMS,
            "[[term]]\nname = \"Axle\"\nforms = [\"Hub\"]\ndefinition = \"Again.\"\n"
        ),
    );
    has(
        s.path(),
        "site/glossary.toml: the form Hub belongs to two terms",
    );
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Axle\"\nforms = []\ndefinition = \"<b>x</b>\"\n",
    );
    has(s.path(), "site/glossary.toml: Axle has no form");
    has(s.path(), "site/glossary.toml: Axle: it holds raw HTML");
    fs::remove_file(s.path().join("site/glossary.toml")).unwrap();
    has(s.path(), "site/glossary.toml: cannot be read");
}

/// The glossary problems' prefix.
const GLOSSARY: &str = "site/glossary.toml: ";

/// Writes `terms` as the site's glossary and asserts the problem `part`,
/// which follows the file's prefix.
fn glossary_has(root: &Path, terms: &str, part: &str) {
    common::glossary(root, terms);
    has(root, &format!("{GLOSSARY}{part}"));
}

#[test]
fn every_term_has_a_shape() {
    let s = site();
    glossary_has(
        s.path(),
        common::SHAPELESS,
        "Hub has neither own = true nor a lineage",
    );
    common::glossary(s.path(), common::TWO_TERMS);
    assert_eq!(problems(s.path()), Vec::<String>::new());
    common::glossary(
        s.path(),
        &format!("{}\n{}", common::TWO_TERMS, common::CARRIER_SEAL),
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_term_is_its_own_or_of_a_lineage_and_never_both() {
    let s = site();
    common::glossary(s.path(), common::TONOS);
    common::readings(s.path(), common::TONOS_READING);
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let both = format!("{}\nlineage = \"stoicism\"\n", common::CARRIER_SEAL);
    glossary_has(
        s.path(),
        &both,
        "Carrier seal is the site's own and also carries a lineage, a source or a seal",
    );
    let sealed =
        common::CARRIER_SEAL.replace("own = true", "sealed = \"92e4626f94fa\"\nown = true");
    glossary_has(
        s.path(),
        &sealed,
        "Carrier seal is the site's own and also carries a lineage, a source or a seal",
    );
    let not_true = common::CARRIER_SEAL.replace("own = true", "own = false");
    glossary_has(s.path(), &not_true, "Carrier seal: own is true or absent");
    let seal_alone =
        "[[term]]\nname = \"X\"\nforms = [\"x\"]\ndefinition = \"Y.\"\nsealed = \"92e4626f94fa\"\n";
    glossary_has(s.path(), seal_alone, "X has no lineage");
    glossary_has(s.path(), seal_alone, "X has no source");
}

#[test]
fn a_lineage_is_one_of_the_list() {
    let s = site();
    let stoic = common::TONOS.replace("lineage = \"stoicism\"", "lineage = \"stoic\"");
    glossary_has(
        s.path(),
        &stoic,
        "Tonos's lineage stoic is not among the lineages",
    );
}

#[test]
fn a_source_is_whole() {
    let s = site();
    let cite = "cite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"";
    assert!(common::TONOS.contains(cite));
    glossary_has(
        s.path(),
        &common::TONOS.replace(cite, "cite = \"\""),
        "Tonos's source 1 has no cite",
    );
    glossary_has(
        s.path(),
        &common::TONOS.replace(
            "url = \"https://iep.utm.edu/stoicmind/\"",
            "url = \"http://iep.utm.edu/stoicmind/\"",
        ),
        "Tonos's source 1's url is not https",
    );
    glossary_has(
        s.path(),
        &common::TONOS.replace("at = \"2. The Stoic Theory of the Soul\"", "at = \"\""),
        "Tonos's source 1 has no place",
    );
    glossary_has(
        s.path(),
        &common::TONOS.replace("rung = 2", "rung = 3"),
        "Tonos's source 1's rung is 3, not 1 or 2",
    );
    // A source's field the file does not know is refused by the parser.
    common::glossary(s.path(), &format!("{}extra = 1\n", common::TONOS));
    has(s.path(), "unknown field `extra`");
}

#[test]
fn names_forms_and_definitions_are_in_nfc() {
    let s = site();
    // A decomposed macron, written as the file writes it: an escape.
    let term = |name: &str, form: &str, definition: &str| {
        format!(
            "[[term]]\nname = \"{name}\"\nforms = [\"{form}\"]\ndefinition = \"{definition}\"\nown = true\n"
        )
    };
    glossary_has(
        s.path(),
        &term("Vayu", "va\\u0304yu", "Wind."),
        "Vayu's form \"va\\u{304}yu\" is not in Unicode's NFC",
    );
    glossary_has(
        s.path(),
        &term("Va\\u0304yu", "vayu", "Wind."),
        "a term's name \"Va\\u{304}yu\" is not in Unicode's NFC",
    );
    glossary_has(
        s.path(),
        &term("Vayu", "vayu", "Wind: va\\u0304yu."),
        "Vayu's definition is not in Unicode's NFC",
    );
    // A term that carries a shape is held to the rule as well.
    glossary_has(
        s.path(),
        &common::TONOS.replace("forms = [\"tonos\"]", "forms = [\"to\\u0301nos\"]"),
        "Tonos's form \"to\\u{301}nos\" is not in Unicode's NFC",
    );
    // The composed letter passes.
    common::glossary(s.path(), &term("Vāyu", "vāyu", "Wind."));
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

/// What a rule about a definition's links says; none of it is said of a
/// definition whose links and sources agree.
const LINK_PROBLEMS: &[&str] = &[
    "is not linked in its definition",
    "which no source records",
    "which is not https or within the site",
];

#[test]
fn the_page_and_the_file_show_the_same_sources() {
    let s = site();
    let link = "](https://iep.utm.edu/stoicmind/)";
    let tail = "/stoicmind/)).";
    assert!(common::TONOS.contains(link) && common::TONOS.contains(tail));
    glossary_has(
        s.path(),
        &common::TONOS.replace(link, "]"),
        "Tonos's source https://iep.utm.edu/stoicmind/ is not linked in its definition",
    );
    glossary_has(
        s.path(),
        &common::TONOS.replace(tail, "/stoicmind/)), and [x](https://example.org/)."),
        "Tonos's definition links https://example.org/, which no source records",
    );
    // The host is compared in lowercase, and a root-relative link is free.
    common::glossary(
        s.path(),
        &common::TONOS.replace("](https://iep.utm.edu/", "](https://IEP.utm.edu/"),
    );
    lacks(s.path(), LINK_PROBLEMS);
    // So is the scheme: a link written in capitals is the same address.
    common::glossary(
        s.path(),
        &common::TONOS.replace("](https://iep.utm.edu/", "](HTTPS://iep.utm.edu/"),
    );
    lacks(s.path(), LINK_PROBLEMS);
    common::glossary(
        s.path(),
        &common::TONOS.replace(tail, "/stoicmind/)), see [the method](/method/)."),
    );
    lacks(s.path(), LINK_PROBLEMS);
    glossary_has(
        s.path(),
        &common::TONOS.replace(tail, "/stoicmind/)), and [x](mailto:a@example.org)."),
        "Tonos's definition links mailto:a@example.org, which is not https or within the site",
    );
    // A term of the site's own records no source, so it links none.
    glossary_has(
        s.path(),
        &common::CARRIER_SEAL.replace("The seal at", "The seal [at](https://example.org/)"),
        "Carrier seal's definition links https://example.org/, which no source records",
    );
}

#[test]
fn the_glossary_ignore_excludes_listed_lineages() {
    let s = site();
    common::glossary(
        s.path(),
        &format!("{}\n{}", common::TONOS, common::CARRIER_SEAL),
    );
    common::readings(s.path(), common::TONOS_READING);

    let ignore = "site/glossary.ignore";
    write(s.path(), ignore, "  # stoicism\n\ncomputing\n");
    assert_eq!(problems(s.path()), Vec::<String>::new());

    write(s.path(), ignore, "computing\n  stoicism  \n");
    has(
        s.path(),
        "site/glossary.toml: Tonos has lineage stoicism, which site/glossary.ignore excludes",
    );

    fs::remove_file(s.path().join(ignore)).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_glossary_ignore_reports_all_excluded_terms_with_other_problems() {
    let s = site();
    let other_term = common::TONOS.replace("Tonos", "Another term");
    common::glossary(s.path(), &format!("{}\n{other_term}", common::TONOS));
    common::readings(s.path(), common::TONOS_READING);
    write(s.path(), "site/glossary.ignore", "stoicism\n");

    let found = problems(s.path());
    for expected in [
        "site/glossary.toml: Tonos has lineage stoicism, which site/glossary.ignore excludes",
        "site/glossary.toml: Another term has lineage stoicism, which site/glossary.ignore excludes",
        "site/glossary.toml: the form tonos belongs to two terms",
    ] {
        assert!(
            found.iter().any(|problem| problem == expected),
            "{found:#?}"
        );
    }
}

#[test]
fn the_glossary_ignore_reports_unknown_lineages() {
    let s = site();
    write(s.path(), "site/glossary.ignore", "computng\n");
    has(
        s.path(),
        "site/glossary.ignore: computng is not among the lineages",
    );
}

#[test]
fn a_sealed_term_has_its_reading() {
    let s = site();
    common::glossary(s.path(), common::TONOS);
    has(
        s.path(),
        "site/glossary.toml: Tonos has no reading under its seal in site/glossary-readings.md",
    );
    common::readings(s.path(), common::TONOS_READING);
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_term_changed_after_its_reading_is_refused() {
    let s = site();
    let changed = common::TONOS.replace("Greek,", "Latin,");
    assert_ne!(changed, common::TONOS);
    common::glossary(s.path(), &changed);
    common::readings(s.path(), common::TONOS_READING);
    // Exactly the one problem: the reading is still found under the field
    // as written, so no second problem is made of the same change.
    assert_eq!(
        problems(s.path()),
        vec![
            "site/glossary.toml: Tonos was changed after its reading: read it again, by the glossary pass that the craft keeps"
                .to_owned()
        ]
    );
    // The problem does not name the term's new seal, which would hand a
    // reader the value to write in place of reading.
    let term = site::source::glossary(s.path()).unwrap().remove(0);
    let new = site::glossary::seal(&term, &site::glossary::Lenses::new())
        .unwrap()
        .unwrap();
    assert_ne!(new, "92e4626f94fa");
    assert!(problems(s.path()).iter().all(|p| !p.contains(&new)));
}

#[test]
fn a_reading_answers_a_sealed_term_as_it_stands() {
    let s = site();
    let glossary = format!("{}\n{}", common::TONOS, common::TWO_TERMS);
    let answers = |heading: &str| {
        common::glossary(s.path(), &glossary);
        common::readings(
            s.path(),
            &format!("{}\n## {heading}\n\nRead.\n", common::TONOS_READING),
        );
    };
    answers("Tonos (000000000000)");
    has(
        s.path(),
        "site/glossary-readings.md: the reading Tonos (000000000000) answers no sealed term as it stands",
    );
    // A term that carries no seal is answered by no reading.
    answers("Hub (92e4626f94fa)");
    has(
        s.path(),
        "site/glossary-readings.md: the reading Hub (92e4626f94fa) answers no sealed term as it stands",
    );
    // The right reading alone answers.
    common::readings(s.path(), common::TONOS_READING);
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_lineage_term_is_sealed() {
    let s = site();
    let unsealed = common::TONOS.replace("sealed = \"92e4626f94fa\"\n", "");
    assert_ne!(unsealed, common::TONOS);
    glossary_has(s.path(), &unsealed, "Tonos is not sealed");
}

#[test]
fn a_term_of_the_sites_own_takes_no_seal() {
    let s = site();
    let sealed =
        common::CARRIER_SEAL.replace("own = true", "sealed = \"92e4626f94fa\"\nown = true");
    glossary_has(
        s.path(),
        &sealed,
        "Carrier seal is the site's own and also carries a lineage, a source or a seal",
    );
}

/// A site whose glossary is one claimed term, its two lenses and its reading.
fn claimed() -> tempfile::TempDir {
    let s = site();
    common::glossary(s.path(), &common::claimed_tonos());
    common::lenses(s.path(), common::LENSES);
    common::readings(s.path(), common::CLAIMED_READING);
    s
}

const CHANGED: &str = "Tonos was changed after its reading";
const UNCARRIED: &str = "is carried by no claim of a sourced term";

#[test]
fn a_lens_stands_on_a_sealed_claim() {
    let s = claimed();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // With no claim on them, the lenses ground nothing.
    common::glossary(s.path(), common::TONOS);
    common::readings(s.path(), common::TONOS_READING);
    for id in ["cord", "tension"] {
        has(s.path(), &format!("site/lenses.toml: {id} {UNCARRIED}"));
    }
    // A site with no lenses' file, and a commented empty one, hold no lens.
    fs::remove_file(s.path().join("site/lenses.toml")).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    common::lenses(s.path(), "# [[lens]]\n# id = \"cord\"\n");
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn a_changed_lens_line_sends_its_term_to_be_read_again() {
    let s = claimed();
    common::lenses(
        s.path(),
        &common::LENSES.replace("\"A cord.\"", "\"A rope.\""),
    );
    has(s.path(), CHANGED);
}

#[test]
fn a_lens_the_file_lacks_is_named_and_no_seal_is_compared() {
    let s = claimed();
    let (cord, tension) = common::LENSES.split_once("\n\n").unwrap();
    assert!(cord.contains("\"cord\""));
    common::lenses(s.path(), tension);
    has(
        s.path(),
        "site/glossary.toml: Tonos's claim 1 names the lens cord, which site/lenses.toml lacks",
    );
    lacks(s.path(), &[CHANGED]);
}

#[test]
fn an_own_terms_claim_takes_no_lens() {
    let s = site();
    let claim = "\n[[term.claim]]\ntext = \"The seal holds one statement.\"\n";
    let own = format!("{}{claim}", common::CARRIER_SEAL);
    common::glossary(s.path(), &own);
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // A lens there would stand under no seal, and grounds nothing.
    common::glossary(s.path(), &format!("{own}lenses = [\"cord\"]\n"));
    common::lenses(s.path(), common::LENSES);
    has(
        s.path(),
        "site/glossary.toml: Carrier seal's claim 1 names a lens, and a claim of the site's own term takes none",
    );
    has(s.path(), &format!("site/lenses.toml: cord {UNCARRIED}"));
}

#[test]
fn a_lens_has_a_shape() {
    let s = claimed();
    let long = "a".repeat(41);
    for (from, to, problem) in [
        (
            "id = \"cord\"",
            "id = \"Cord\"",
            "site/lenses.toml: the id \"Cord\" is not lowercase words joined by hyphens".to_owned(),
        ),
        (
            "id = \"cord\"",
            "id = \"a--cord\"",
            "site/lenses.toml: the id \"a--cord\" is not lowercase words joined by hyphens"
                .to_owned(),
        ),
        (
            "id = \"cord\"",
            &format!("id = \"{long}\""),
            format!("site/lenses.toml: the id \"{long}\" is longer than 40 characters"),
        ),
        (
            "id = \"tension\"",
            "id = \"cord\"",
            "site/lenses.toml: the lens cord appears twice".to_owned(),
        ),
        (
            "own = true\n\n",
            "own = false\n\n",
            "site/lenses.toml: cord: own is true".to_owned(),
        ),
        ("own = true\n\n", "\n", "missing field `own`".to_owned()),
        (
            "kind = \"motif\"",
            "kind = \"bucket\"",
            "unknown variant `bucket`".to_owned(),
        ),
        (
            "kind = \"motif\"",
            "kind = \"motif\"\nnote = \"x\"",
            "unknown field `note`".to_owned(),
        ),
    ] {
        let edited = common::LENSES.replacen(from, to, 1);
        assert_ne!(edited, common::LENSES, "{from}");
        common::lenses(s.path(), &edited);
        has(s.path(), &problem);
    }
    common::lenses(
        s.path(),
        &common::LENSES.replace("\"A cord.\"", "\"*A* cord.\""),
    );
    has(
        s.path(),
        "site/lenses.toml: cord: line: must be plain text on one line",
    );
}

#[test]
fn a_terms_claim_has_a_shape() {
    let s = claimed();
    let glossary = common::claimed_tonos();
    let with = |text: &str| {
        common::glossary(s.path(), &glossary.replace("\"Claim text.\"", text));
        common::readings(s.path(), common::CLAIMED_READING);
    };
    with(&format!("\"{}\"", "a".repeat(281)));
    has(
        s.path(),
        "site/glossary.toml: Tonos's claim 1: text: must have at most 280 characters",
    );
    with(&format!("\"{}\"", "a".repeat(280)));
    lacks(s.path(), &["Tonos's claim 1: text"]);
    common::glossary(
        s.path(),
        &glossary.replace("[\"tension\", \"cord\"]", "[\"cord\", \"cord\"]"),
    );
    has(
        s.path(),
        "site/glossary.toml: Tonos's claim 1 names the lens cord twice",
    );
    common::glossary(s.path(), &format!("{glossary}note = \"x\"\n"));
    has(s.path(), "unknown field `note`");
}

#[test]
fn a_vocabulary_that_cannot_be_read_still_lets_claims_be_checked() {
    let s = claimed();
    common::glossary(
        s.path(),
        &common::claimed_tonos().replace("\"Claim text.\"", "\"\""),
    );
    // A broken file leaves no vocabulary to call a lens unknown by, or to
    // compare a seal with.
    common::lenses(s.path(), "[[lens]\n");
    has(s.path(), "site/lenses.toml: ");
    has(s.path(), "Tonos's claim 1: text: must be plain text");
    lacks(
        s.path(),
        &[CHANGED, "which site/lenses.toml lacks", UNCARRIED],
    );
}

#[test]
fn the_voice_reads_lens_lines_and_claims() {
    let s = claimed();
    common::lenses(
        s.path(),
        &common::LENSES.replace("A cord.", "A blick cord."),
    );
    common::glossary(
        s.path(),
        &common::claimed_tonos().replace("Claim text.", "K claims quim."),
    );
    has(
        s.path(),
        "site/glossary.toml: Tonos's claim 1: text: \"K\" breaks clause 3",
    );
    common::glossary(
        s.path(),
        &common::claimed_tonos().replace("Claim text.", "Claim zorp."),
    );
    has(
        s.path(),
        "site/glossary.toml: Tonos's claim 1: text: \"zorp\" breaks clause 1",
    );
    common::lenses(s.path(), &common::LENSES.replace("A cord.", "A quim cord."));
    has(
        s.path(),
        "site/lenses.toml: cord: line: \"quim\" breaks clause 3",
    );
}

#[test]
fn a_tag_is_a_facet_and_a_value_under_the_facets_rules() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    // Made-up tags that pass: every facet, a value of several words, a
    // marked letter, a digit, and the same value under two facets.
    common::fact(
        s.path(),
        "salt-and-void",
        "tags = [\"condition:made-up\", \"condition:fixture\", \"state:made-up\", \"state:suññatā\", \"lineage:test-3\", \"element:void\", \"element:earth\", \"body:fixture\"]",
    );
    common::fact(s.path(), "panthera", "tags = [\"condition:made-up\"]");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let checked = check(s.path()).unwrap();
    assert_eq!(checked.entries[1].0.facts.tags, ["condition:made-up"]);
    // An entry need carry no tag at all.
    let untagged = site();
    entry(untagged.path(), 0, "salt-and-void", "Salt & Void");
    assert_eq!(problems(untagged.path()), Vec::<String>::new());

    for (tags, problem) in [
        // A tag is a facet and a value.
        (
            "[\"made-up\"]",
            "entries/panthera: the tag \"made-up\" is not a facet and a value, as condition:rumination",
        ),
        (
            "[\"condition:made:up\"]",
            "entries/panthera: the tag \"condition:made:up\": its value is not lowercase words joined by hyphens",
        ),
        // The facets are a closed set.
        (
            "[\"mood:made-up\"]",
            "entries/panthera: the tag \"mood:made-up\": mood is not a facet; the facets are condition, state, lineage, element and body",
        ),
        (
            "[\"Condition:made-up\"]",
            "entries/panthera: the tag \"Condition:made-up\": Condition is not a facet",
        ),
        // A value is lowercase words joined by hyphens.
        (
            "[\"condition:Made-up\"]",
            "entries/panthera: the tag \"condition:Made-up\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:made up\"]",
            "entries/panthera: the tag \"condition:made up\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition: made\"]",
            "entries/panthera: the tag \"condition: made\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:made--up\"]",
            "entries/panthera: the tag \"condition:made--up\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:-made\"]",
            "entries/panthera: the tag \"condition:-made\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:made-\"]",
            "entries/panthera: the tag \"condition:made-\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:\"]",
            "entries/panthera: the tag \"condition:\": its value is not lowercase words joined by hyphens",
        ),
        (
            "[\"condition:a-value-that-runs-on-for-far-longer-than-a-few-words-do\"]",
            "its value is longer than 40 characters",
        ),
        // An element is from a closed set.
        (
            "[\"element:aether\"]",
            "entries/panthera: the tag \"element:aether\": an element is void, earth, water, fire or air",
        ),
        // No tag twice.
        (
            "[\"body:fixture\", \"body:fixture\"]",
            "entries/panthera: the tag \"body:fixture\" is listed twice",
        ),
        // No tag says which force a working works by, under any name that
        // key has had.
        (
            "[\"condition:made-up\", \"direction:clearing\"]",
            "entries/panthera: the tag \"direction:clearing\": the force a working works by is not tagged",
        ),
        (
            "[\"track:third-force\"]",
            "entries/panthera: the tag \"track:third-force\": the force a working works by is not tagged",
        ),
        (
            "[\"strand:charging\"]",
            "entries/panthera: the tag \"strand:charging\": the force a working works by is not tagged",
        ),
        // Two values that would share a page are one value written two ways.
        (
            "[\"state:sunnata\"]",
            "entries/panthera: the tag \"state:sunnata\" has the page /tags/state/sunnata/, which is the tag \"state:suññatā\"'s",
        ),
    ] {
        let p = s.path().join("entries/panthera/entry.toml");
        let facts = fs::read_to_string(&p).unwrap();
        let kept: String = facts
            .lines()
            .filter(|l| !l.starts_with("tags"))
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(&p, format!("{kept}tags = {tags}\n")).unwrap();
        has(s.path(), problem);
    }
}

#[test]
fn the_wheels_own_entries_carry_tags_the_check_accepts() {
    // Salt & Void's tags are the operator's, in the facets' order. Station 0
    // holds a chord, so the entry is found by its face and not its number.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (entries, problems) = site::source::entries(&root);
    assert_eq!(problems, Vec::<String>::new());
    let zero = entries
        .iter()
        .find(|e| e.face() == Some("salt-and-void"))
        .unwrap();
    assert_eq!(
        zero.facts.tags,
        [
            "condition:mental-noise",
            "condition:obsession",
            "condition:rumination",
            "condition:stagnation",
            "state:vacuity",
            "state:clarity",
            "state:boundary",
            "lineage:chaos-magic",
            "lineage:spare",
            "element:void",
            "element:earth",
            "body:nervous-system",
        ]
    );
}

#[test]
fn the_table_of_shown_words_holds_only_what_the_tags_use() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::fact(
        s.path(),
        "salt-and-void",
        "tags = [\"lineage:five-fixtures\", \"lineage:made-up\"]",
    );
    // A word of a value in use, whichever facet holds it, with its form.
    common::words(
        s.path(),
        "[shown]\nfixtures = \"fixtūres\"\nmade = \"Made\"\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    assert_eq!(
        check(s.path()).unwrap().words.shown("five-fixtures"),
        "five fixtūres"
    );
    // A whole value in use may have its own form, as one whose hyphen is
    // its own: `non-attachment`, not `non attachment`.
    common::words(s.path(), "[shown]\nmade-up = \"made-up\"\n");
    assert_eq!(problems(s.path()), Vec::<String>::new());
    assert_eq!(check(s.path()).unwrap().words.shown("made-up"), "made-up");
    // With no table, every word is shown as written.
    fs::remove_file(s.path().join("site/tags.toml")).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    assert_eq!(check(s.path()).unwrap().words.shown("made-up"), "made up");

    for (table, problem) in [
        (
            "[shown]\nunused = \"Unused\"\n",
            "site/tags.toml: shown.unused: no tag in use holds the word unused",
        ),
        // A facet's name is no word of a value.
        (
            "[shown]\nlineage = \"Lineage\"\n",
            "site/tags.toml: shown.lineage: no tag in use holds the word lineage",
        ),
        (
            "[shown]\nfive-made = \"Five made\"\n",
            "site/tags.toml: shown.five-made: no tag in use holds the value five-made",
        ),
        (
            "[shown]\nMade = \"made\"\n",
            "site/tags.toml: shown.Made: a key is one word of a tag's value, in lowercase letters and digits",
        ),
        (
            "[shown]\nmade = \"\"\n",
            "site/tags.toml: shown.made: the form shown is not empty, does not begin or end with a space, and holds no control character",
        ),
        (
            "[shown]\nmade = \" Made\"\n",
            "site/tags.toml: shown.made: the form shown is not empty",
        ),
        (
            "[shown]\nmade = \"made\"\n",
            "site/tags.toml: shown.made: the form shown is the word as written, which needs no line",
        ),
        ("[shown]\nmade = 3\n", "site/tags.toml: "),
        ("[other]\nmade = \"Made\"\n", "site/tags.toml: "),
    ] {
        common::words(s.path(), table);
        has(s.path(), problem);
    }
}

#[test]
fn the_repositorys_own_table_of_shown_words_passes() {
    // Every key it names is a word of a tag the Wheel's own entries carry,
    // or a whole value of one.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let words = site::source::words(&root).unwrap();
    let (entries, _) = site::source::entries(&root);
    for word in words.0.keys() {
        assert!(
            entries.iter().flat_map(|e| &e.facts.tags).any(|t| t
                .split_once(':')
                .is_some_and(|(_, v)| v == word || v.split('-').any(|w| w == word))),
            "{word}"
        );
    }
    assert_eq!(words.shown("spare"), "Spare");
    assert_eq!(words.shown("non-attachment"), "non-attachment");
}

/// No entry links its face's page in Pujie's library: a search in Pujie's
/// app finds every face, and the repository is each face's one home
/// (ADR 0042). An address set in an entry is refused, not left unshown.
#[test]
fn an_entry_carries_no_library_address() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("entries/salt-and-void/entry.toml");
    let facts = fs::read_to_string(&p).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // A made-up address, for the test alone.
    fs::write(
        &p,
        format!("{facts}library = \"https://example.org/library/made-up\"\n"),
    )
    .unwrap();
    has(s.path(), "unknown field `library`");
}

#[test]
fn a_sign_is_plain_and_names_the_station_once_at_most() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"L\"\nname = \"N\"\ntheme = \"T\"\n[[pass]]\nname = \"Pass 1\"\nsign = \"Solve · {} {}\"\n[[pass.station]]\nname = \"A\"\n[[pass]]\nname = \"Pass 2\"\nsign = \" Alchemical\"\n",
            "Told.\n",
        )],
    );
    let found = problems(s.path());
    for problem in [
        "site/wheel/0-hub.toml: pass \"Pass 1\": a sign \"Solve · {} {}\" is not plain, or names the station more than once",
        "site/wheel/0-hub.toml: pass \"Pass 2\": a sign \" Alchemical\" is not plain, or names the station more than once",
    ] {
        assert!(found.iter().any(|p| p == problem), "{problem}\n{found:?}");
    }
}

#[test]
fn the_security_contact_is_a_uri_and_its_expiry_a_moment() {
    let s = site();
    let p = s.path().join("site/site.toml");
    let settings = fs::read_to_string(&p).unwrap();
    let line = settings
        .lines()
        .find(|l| l.starts_with("security = "))
        .unwrap()
        .to_owned();
    let with = |contact: &str, expires: &str| {
        settings.replace(
            &line,
            &format!("security = {{ contact = {contact:?}, expires = {expires} }}"),
        )
    };
    for contact in [
        "contact@example.org",
        "mailto:",
        "mailto:a b@example.org",
        "mailto:a@example",
        "mailto:a@example.org\nPolicy: x",
        "http://example.org/report",
    ] {
        fs::write(&p, with(contact, "2030-01-01T00:00:00Z")).unwrap();
        has(
            s.path(),
            "site/site.toml: security.contact must be a mailto: or https URI",
        );
    }
    for expires in ["2030-01-01", "2030-01-01T00:00:00", "2030-01-01T00:00Z"] {
        fs::write(&p, with("mailto:a@example.org", expires)).unwrap();
        has(
            s.path(),
            "site/site.toml: security.expires must be a date, a time with its seconds, and an offset",
        );
    }
}

#[test]
fn the_installation_pages_copy_keeps_the_copys_rules() {
    let s = site();
    write(
        s.path(),
        "site/copy/install.md",
        "## Installation\n\nText.\n",
    );
    has(
        s.path(),
        "site/copy/install.md: its heading Installation is the page's own title, which the page sets",
    );
    fs::remove_file(s.path().join("site/copy/install.md")).unwrap();
    has(s.path(), "site/copy/install.md: cannot be read");
}

#[test]
fn the_statistics_copy_keeps_the_copys_rules() {
    let s = site();
    for (copy, error) in [
        (
            "## Statistics\n\nText.\n",
            "its heading Statistics is the page's own title, which the page sets",
        ),
        (
            "# Counts\n\nText.\n",
            "a level-1 heading, Counts; the page sets its own title, and its copy's headings begin at level 2",
        ),
    ] {
        write(s.path(), "site/copy/statistics.md", copy);
        has(s.path(), &format!("site/copy/statistics.md: {error}"));
    }
    fs::remove_file(s.path().join("site/copy/statistics.md")).unwrap();
    has(s.path(), "site/copy/statistics.md: cannot be read");
}

#[test]
fn the_approaches_copy_holds_the_sentence_checked() {
    let refused = "site/copy/approaches.md: its quotation is not the sentence checked against its source on 2026-12-02; read https://www.lamayeshe.com/advice/benefits-prayer-wheels again, and change the check with the copy";
    let s = site();
    // The repository's own copy passes.
    assert!(s.path().join("site/copy/approaches.md").exists());
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let copy = |quotes: &str| format!("Text.\n\n{quotes}\n");
    let sentence = "> A prayer wheel blesses all the insects on the ground and in the area,\n> besides all the people who turn it.\n";
    // The sentence checked, set across two lines, passes.
    write(s.path(), "site/copy/approaches.md", &copy(sentence));
    lacks(s.path(), &[refused]);
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // Another sentence, two quotations, or none, is refused alike.
    for quotes in [
        "> A prayer wheel blesses all the insects on the ground.\n",
        &format!("{sentence}\nBetween.\n\n{sentence}"),
        "",
    ] {
        write(s.path(), "site/copy/approaches.md", &copy(quotes));
        has(s.path(), refused);
    }
    // Its headings are held as the others' copy's are.
    write(
        s.path(),
        "site/copy/approaches.md",
        &format!("# How\n\n{}", copy(sentence)),
    );
    has(
        s.path(),
        "site/copy/approaches.md: a level-1 heading, How; the page sets its own title, and its copy's headings begin at level 2",
    );
    write(
        s.path(),
        "site/copy/approaches.md",
        &format!("## Approaches\n\n{}", copy(sentence)),
    );
    has(
        s.path(),
        "site/copy/approaches.md: its heading Approaches is the page's own title, which the page sets",
    );
    fs::remove_file(s.path().join("site/copy/approaches.md")).unwrap();
    has(s.path(), "site/copy/approaches.md: cannot be read");
}

#[test]
fn a_face_the_installation_page_cannot_state_truly_is_refused() {
    // A package kept beside the face: the repository keeps none (ADR 0043).
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(s.path(), "faces/salt-and-void/package.apk", "a package");
    has(
        s.path(),
        "faces/salt-and-void: its tree is not the one its manifest records (extra: package.apk)",
    );

    // A package anywhere under faces/, in a face's evidence or beside the
    // faces, whether or not an entry names its face.
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(
        s.path(),
        "faces/salt-and-void/evidence/copy.apk",
        "a package",
    );
    write(s.path(), "faces/stray.APK", "a package");
    has(
        s.path(),
        "faces/salt-and-void/evidence/copy.apk: the repository keeps no face's package (ADR 0043)",
    );
    has(
        s.path(),
        "faces/stray.APK: the repository keeps no face's package (ADR 0043)",
    );

    // A record without the package's hash.
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("faces/salt-and-void/manifest.toml");
    let manifest = fs::read_to_string(&p).unwrap();
    let line = manifest
        .lines()
        .find(|l| l.starts_with("sha256 = "))
        .unwrap()
        .to_owned();
    fs::write(&p, manifest.replacen(&line, "sha256 = \"not a hash\"", 1)).unwrap();
    has(
        s.path(),
        "faces/salt-and-void/manifest.toml: its sha256 \"not a hash\" is not the package's SHA-256 in lowercase hex",
    );

    // A record of a package that someone else signed.
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let p = s.path().join("faces/salt-and-void/manifest.toml");
    let manifest = fs::read_to_string(&p).unwrap();
    assert!(manifest.contains("\nsigner = \"Pujie\"\n"), "{manifest}");
    fs::write(
        &p,
        manifest.replace("\nsigner = \"Pujie\"\n", "\nsigner = \"Someone\"\n"),
    )
    .unwrap();
    has(
        s.path(),
        "faces/salt-and-void/manifest.toml: its package was signed by \"Someone\", not Pujie, who the Installation page says signed it",
    );

    // Code that reads what the page has no word for.
    let s = site();
    entry(s.path(), 1, "panthera", "Panthera");
    let p = s.path().join("faces/panthera/face/watchface.xml");
    let xml = fs::read_to_string(&p).unwrap();
    assert!(
        xml.contains("[HEART_RATE]"),
        "the face reads the heart rate"
    );
    fs::write(
        &p,
        xml.replace("[HEART_RATE]", "[BLOOD_OXYGEN]")
            .replace("[STEP_COUNT]", "[COMPLICATION.TEXT]"),
    )
    .unwrap();
    has(
        s.path(),
        "faces/panthera: its code reads [BLOOD_OXYGEN], and the Installation page has no word for it (tools/site/src/package.rs); its code reads [COMPLICATION.TEXT], and the Installation page has no word for it (tools/site/src/package.rs)",
    );
}

#[test]
fn a_later_castings_prayer_stands_after_its_stations_earlier_faces() {
    let s = site();
    common::chords(s.path());
    assert_eq!(problems(s.path()), Vec::<String>::new());
    // Panthera's prayer appended at the end, as `add` would put it.
    common::manifest(
        s.path(),
        &[
            ("salt-and-void", "Salt & Void"),
            ("datum-zero", "Datum Zero"),
            ("tide-basin", "Tide Basin"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
            ("athanor", "Athanor"),
            ("panthera", "Panthera"),
        ],
    );
    let found = problems(s.path());
    assert_eq!(found.len(), 1, "{found:?}");
    let want = found[0]
        .strip_prefix("wheel/manifest: it must list each entry's prayer in the Wheel's order, under the entry's name: ")
        .unwrap_or_else(|| panic!("{found:?}"));
    let names: Vec<&str> = want.split(" | ").map(|l| &l[66..]).collect();
    assert_eq!(names[..2], ["Salt & Void", "Panthera"], "{want}");
}

const SALT: &str = "salt-and-void";

/// A made-up site with Salt & Void and its song, whose lyrics are given.
fn sung() -> tempfile::TempDir {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::song(
        s.path(),
        SALT,
        Some("One line\nand another\n\nA second stanza\n"),
    );
    s
}

/// Replaces `from` with `to` in the entry's `entry.toml`.
fn amend(root: &Path, from: &str, to: &str) {
    let p = root.join(format!("entries/{SALT}/entry.toml"));
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains(from), "{from:?} not in {text}");
    fs::write(p, text.replace(from, to)).unwrap();
}

#[test]
fn an_entry_may_have_a_song() {
    let s = sung();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    let silent = site();
    entry(silent.path(), 0, "salt-and-void", "Salt & Void");
    assert_eq!(problems(silent.path()), Vec::<String>::new());
}

#[test]
fn the_morphology_is_held_by_no_rule_of_the_page() {
    // No surface shows the Morphology, so what the page asks of a section
    // is not asked of it: its Markdown, its Engine, the song's making in
    // it, and the voice.
    let file = format!("entries/{SALT}/crafting.md");
    for crafting in [
        "![the face](face.png)\n",
        "<div>x</div>\n",
        "- Engine: Another method.\n",
        "- Symbolic Reduction\n  - Clauses: made up.\n",
        "K chose copper for the hands.\n",
    ] {
        let s = sung();
        write(s.path(), &file, crafting);
        assert_eq!(problems(s.path()), Vec::<String>::new(), "{crafting}");
        assert_eq!(
            site::check::voice(s.path()),
            Vec::<String>::new(),
            "{crafting}"
        );
    }
    let s = sung();
    fs::remove_file(s.path().join(&file)).ok();
    assert_eq!(
        problems(s.path()),
        Vec::<String>::new(),
        "a song needs no Morphology"
    );
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(
        s.path(),
        &file,
        "- Sonic Transmutation\n  - Made up: for the tests.\n",
    );
    assert_eq!(
        problems(s.path()),
        Vec::<String>::new(),
        "nor its absence one"
    );
    write(
        s.path(),
        &format!("entries/{SALT}/function.md"),
        "K chose copper for the hands.\n",
    );
    assert!(
        site::check::voice(s.path())
            .iter()
            .any(|p| p.contains("breaks clause 3")),
        "a shown section is still held"
    );
}

#[test]
fn a_songs_table_is_held() {
    let at = format!("entries/{SALT}");
    let zeros = "0".repeat(64);
    let cases = [
        (
            "title = \"A made-up song\"",
            "title = \"\"".to_owned(),
            format!("{at}: a song's title is not empty"),
        ),
        // The title of the next song is set on a line of the song before it.
        (
            "title = \"A made-up song\"",
            "title = \"one\\ntwo\"".to_owned(),
            format!("{at}: a song's title is one line"),
        ),
        (
            "title = \"A made-up song\"",
            "title = \"one\\rtwo\"".to_owned(),
            format!("{at}: a song's title is one line"),
        ),
        (
            "credit = \"Made up for the tests\"",
            "credit = \"one\\ntwo\"".to_owned(),
            format!("{at}: a song's credit is one line"),
        ),
        (
            "credit = \"Made up for the tests\"",
            "credit = \"one\\rtwo\"".to_owned(),
            format!("{at}: a song's credit is one line"),
        ),
        (
            "sha256 = \"",
            "sha256 = \"ABC".to_owned(),
            format!("{at}: a song's sha256 is 64 lowercase hex digits, the SHA-256 of its file"),
        ),
        (
            "sha256 = \"",
            format!("sha256 = \"{zeros}0"),
            format!("{at}: a song's sha256 is 64 lowercase hex digits, the SHA-256 of its file"),
        ),
        (
            "bytes = 8332",
            "bytes = 0".to_owned(),
            format!("{at}: a song's bytes are its file's size, above nothing and at most 20 MiB"),
        ),
        (
            "bytes = 8332",
            "bytes = 20971521".to_owned(),
            format!("{at}: a song's bytes are its file's size, above nothing and at most 20 MiB"),
        ),
    ];
    for (from, to, said) in cases {
        let s = sung();
        amend(s.path(), from, &to);
        has(s.path(), &said);
    }
    // Sixty-four characters, none lowercase hex: only the digits' kind is wrong.
    let real = site::source::sha256(
        &fs::read(common::repo().join("tools/test/song/silence.mp3")).unwrap(),
    );
    for wrong in ["A".repeat(64), "g".repeat(64)] {
        let s = sung();
        amend(s.path(), &real, &wrong);
        has(
            s.path(),
            &format!("{at}: a song's sha256 is 64 lowercase hex digits, the SHA-256 of its file"),
        );
    }
}

#[test]
fn a_songs_table_names_no_other_field() {
    let s = sung();
    amend(s.path(), "bytes = 8332", "bytes = 8332\nlength = 1");
    has(s.path(), "unknown field `length`");
}

#[test]
fn lyrics_stand_beside_a_song_alone() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    write(s.path(), &format!("entries/{SALT}/song.md"), "A line\n");
    has(
        s.path(),
        &format!(
            "entries/{SALT}/song.md: lyrics stand beside a [song] in entry.toml, and this entry has none"
        ),
    );
}

#[test]
fn a_lyrics_file_with_no_verse_is_refused() {
    // Words or vowel lines give verse; blank lines and invisible Markdown
    // would render an empty Lyrics section.
    for empty in ["\n  \n\n", "[unused]: https://example.org/\n"] {
        let s = sung();
        write(s.path(), &format!("entries/{SALT}/song.md"), empty);
        has(
            s.path(),
            &format!(
                "entries/{SALT}/song.md: holds no verse; lyrics give words or a wordless vocalise"
            ),
        );
    }
}

#[test]
fn audio_is_never_kept_in_the_repository() {
    let said = |file: &str| {
        format!(
            "entries/{SALT}/{file}: audio is never kept in the repository; a song's file is placed on WeForge's own server and named in entry.toml by its hash"
        )
    };
    for (file, bytes) in [
        ("song.mp3", &b"not really"[..]),
        ("song.wav", &b"RIFF"[..]),
        ("song.ogg", &b"x"[..]),
        ("sound.bin", &b"ID3\x04\x00\x00\x00\x00\x00\x00"[..]),
        ("frame.bin", &b"\xff\xfb\x90"[..]),
        ("deeper/song.flac", &b"x"[..]),
    ] {
        let s = sung();
        let p = s.path().join(format!("entries/{SALT}/{file}"));
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
        has(s.path(), &said(file));
    }
}

#[test]
fn the_audio_setting_is_a_path_the_site_writes_nothing_under() {
    let said = "site/site.toml: audio is a path under the site's origin, as /audio, which the site writes nothing under";
    for bad in [
        "https://x/audio",
        "audio/",
        "/audio/",
        "/a/../b",
        "/entries",
        "/feed.xml",
        "/index.html",
        "/card-0123456789ab.png",
        "/.site-render",
        "/a?b",
        "/a#b",
        "/a:b",
    ] {
        let s = site();
        let p = s.path().join("site/site.toml");
        let kept: String = fs::read_to_string(&p)
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with("audio = "))
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(&p, format!("{kept}audio = \"{bad}\"\n")).unwrap();
        let found = problems(s.path());
        assert!(found.iter().any(|p| p.contains(said)), "{bad}: {found:#?}");
    }
    let s = site();
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_counts_setting_is_a_path_the_site_writes_nothing_under() {
    let said = "site/site.toml: counts is a path under the site's origin, as /counts, which the site writes nothing under and which is not the audio path";
    let s = site();
    let path = s.path().join("site/site.toml");
    let settings = fs::read_to_string(&path).unwrap();
    let kept: String = settings
        .lines()
        .filter(|line| !line.starts_with("counts = ") && !line.starts_with("audio = "))
        .map(|line| format!("{line}\n"))
        .collect();
    let set = |audio: &str, counts: &str| {
        fs::write(
            &path,
            format!("{kept}audio = \"{audio}\"\ncounts = \"{counts}\"\n"),
        )
        .unwrap();
        problems(s.path())
    };

    for (audio, counts) in [
        ("/audio", "/counts"),
        ("/media/audio", "/media/audio-counts"),
    ] {
        assert_eq!(set(audio, counts), Vec::<String>::new(), "{counts}");
    }

    for audio in ["", "/"] {
        let found = set(audio, "/counts");
        assert_eq!(
            found,
            [
                "site/site.toml: audio is a path under the site's origin, as /audio, which the site writes nothing under"
            ]
        );
    }

    for (audio, counts) in [
        ("/audio", "https://x/counts"),
        ("/audio", "counts"),
        ("/audio", "/"),
        ("/audio", "//counts"),
        ("/audio", "/counts/"),
        ("/audio", "/a/../counts"),
        ("/audio", "/counts?query"),
        ("/audio", "/counts#fragment"),
        ("/audio", "/a:b"),
        ("/audio", "/statistics"),
        ("/audio", "/./entries/counts"),
        ("/audio", "/%65ntries/counts"),
        ("/audio", "/entries/counts"),
        ("/audio", "/feed.xml"),
        ("/audio", "/audio"),
        ("/audio", "/audio/counts"),
        ("/media/audio", "/media"),
    ] {
        let found = set(audio, counts);
        assert!(
            found.iter().any(|problem| problem == said),
            "{counts}: {found:#?}"
        );
    }
}

#[test]
fn the_dedication_is_one_paragraph_that_links_nothing() {
    let s = site();
    let path = "site/copy/dedication.md";
    let refused =
        "site/copy/dedication.md: a dedication is one paragraph, with no heading and no link";
    assert_eq!(problems(&common::repo()), Vec::<String>::new());
    write(
        s.path(),
        path,
        "For E.J. Gold, who planted the seeds that grew into this work.\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());

    for text in [
        "For E.J. Gold.\n\nA second paragraph.\n",
        "# For E.J. Gold\n",
        "[For E.J. Gold](https://example.org/)\n",
        "For <em>E.J. Gold</em>.\n",
        "<p>For E.J. Gold.</p>\n",
        "> For E.J. Gold.\n",
        "- For E.J. Gold.\n",
        "    For E.J. Gold.\n",
        "![E.J. Gold](/portrait.png)\n",
        "For <https://example.org/>.\n",
    ] {
        write(s.path(), path, text);
        has(s.path(), refused);
    }

    for text in ["", " \n\t\n"] {
        write(s.path(), path, text);
        assert_eq!(problems(s.path()), Vec::<String>::new());
    }
    fs::remove_file(s.path().join(path)).unwrap();
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

/// A sentence each rule of the made-up voice refuses, its word, and its
/// clause.
const VOICE_REFUSALS: [(&str, &str, u8); 4] = [
    ("The face is zorps.", "zorps", 1),
    ("The face is blicks.", "blicks", 2),
    ("The face is quim.", "quim", 3),
    ("The face is live¤", "¤", 12),
];

#[test]
fn each_refusal_is_held_in_every_kind_of_source() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for (file, field, place) in [
        ("site/copy/install.md", "paragraph", "site/copy/install.md"),
        ("site/wheel/0-hub.md", "paragraph", "site/wheel/0-hub.md"),
        (
            "site/wheel/0-hub.toml",
            "theme",
            "site/wheel/0-hub.toml: its theme",
        ),
        ("site/wheel/0-hub.toml", "station", "site/wheel/0-hub.toml:"),
        (
            "site/wheel/layers.toml",
            "title",
            "site/wheel/layers.toml: its title",
        ),
        ("site/site.toml", "summary", "site/site.toml: its summary"),
        ("site/glossary.toml", "definition", "site/glossary.toml:"),
        (
            "entries/salt-and-void/function.md",
            "entry",
            "entries/salt-and-void/function.md",
        ),
    ] {
        let path = s.path().join(file);
        let original = fs::read_to_string(&path).ok();
        for (sentence, word, clause) in VOICE_REFUSALS {
            match field {
                "paragraph" => write(
                    s.path(),
                    file,
                    &format!("{}\n\n{sentence}\n", original.as_deref().unwrap()),
                ),
                "entry" => write(s.path(), file, sentence),
                "definition" => common::glossary(
                    s.path(),
                    &format!(
                        "[[term]]\nname = \"A made-up term\"\nforms = [\"made-up term\"]\ndefinition = {sentence:?}\nown = true\n"
                    ),
                ),
                _ => {
                    let mut data: toml::Value =
                        toml::from_str(original.as_deref().unwrap()).unwrap();
                    if field == "station" {
                        data["pass"][0]["station"][0]["line"] = sentence.into();
                    } else {
                        data[field] = sentence.into();
                    }
                    write(s.path(), file, &toml::to_string(&data).unwrap());
                }
            }
            let refusal = format!("\"{word}\" breaks clause {clause} of the voice reference");
            has(s.path(), &refusal);
            let found = problems(s.path());
            assert!(
                found.iter().any(|p| p.contains(place)
                    && p.contains(&refusal)
                    && (field != "station" || p.contains("Banishing"))
                    && (field != "definition" || p.contains("A made-up term"))),
                "{file}, {field}, {sentence:?}: {found:#?}"
            );
            if let Some(text) = &original {
                write(s.path(), file, text);
            } else {
                fs::remove_file(&path).unwrap();
            }
        }
    }
}

#[test]
fn the_door_is_read_at_its_own_place() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let words = "# Welcome\n\nZorp is welcome here. K read it the other way around.\n\n[Explore](/wheel/)\n";
    write(s.path(), "site/copy/door.md", words);
    let gathered = site::check::texts(s.path());
    let door = gathered
        .iter()
        .find(|t| t.at == "site/copy/door.md")
        .unwrap();
    assert_eq!(door.words, words);
    assert!(door.markdown);
    assert_eq!(door.place, site::voice::Place::Door);
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn the_door_keeps_the_rules_that_hold_there() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for (sentence, word, clause) in [
        ("Blick keep each face as its code.", "Blick", 2),
        ("The faces are blicks.", "blicks", 2),
        ("Zorp is welcome¤", "¤", 12),
    ] {
        write(
            s.path(),
            "site/copy/door.md",
            &format!("# Welcome\n\n{sentence}\n\n[Explore](/wheel/)\n"),
        );
        assert_eq!(
            site::check::voice(s.path()),
            [format!(
                "site/copy/door.md: \"{word}\" breaks clause {clause} of the voice reference"
            )]
        );
    }
}

#[test]
fn each_refusal_is_held_in_the_apart_faces() {
    use site::check::{texts, voiced};
    use site::voice::Place;

    let s = site();
    for (field, at, markdown) in [
        ("heading", "its heading", false),
        ("line", "face tide-basin: its line", false),
        ("text", "face tide-basin: its text", true),
        ("note", "face tide-basin: its note", true),
    ] {
        let at = format!("site/wheel/apart.toml: {at}");
        for (sentence, word, clause) in VOICE_REFUSALS {
            let mut data: toml::Value = toml::from_str(APART).unwrap();
            if field == "heading" {
                data[field] = sentence.into();
            } else {
                data["face"][0][field] = sentence.into();
            }
            apart(s.path(), &toml::to_string(&data).unwrap());
            let gathered = texts(s.path());
            let found: Vec<_> = gathered.iter().filter(|t| t.at == at).collect();
            assert_eq!(found.len(), 1, "{at}: {gathered:#?}");
            let text = found[0];
            assert_eq!(text.words, sentence);
            assert_eq!(text.markdown, markdown);
            assert_eq!(text.place, Place::Elsewhere);
            let judged = voiced(text, &made_up());
            assert_eq!(judged.len(), 1, "{at}: {judged:#?}");
            assert!(judged[0].starts_with(&format!(
                "{at}: \"{word}\" breaks clause {clause} of the voice reference"
            )));
        }
    }
}

#[test]
fn each_refusal_is_held_in_a_passs_name() {
    use site::check::{texts, voiced};
    use site::voice::Place;

    let s = site();
    let file = "site/wheel/0-hub.toml";
    let original = fs::read_to_string(s.path().join(file)).unwrap();
    let at = "site/wheel/0-hub.toml: pass 1: its name";
    for (sentence, word, clause) in VOICE_REFUSALS {
        let mut data: toml::Value = toml::from_str(&original).unwrap();
        data["pass"][0]["name"] = sentence.into();
        write(s.path(), file, &toml::to_string(&data).unwrap());
        let gathered = texts(s.path());
        let found: Vec<_> = gathered.iter().filter(|t| t.at == at).collect();
        assert_eq!(found.len(), 1, "{at}: {gathered:#?}");
        let text = found[0];
        assert_eq!(text.words, sentence);
        assert!(!text.markdown);
        assert_eq!(text.place, Place::Elsewhere);
        let judged = voiced(text, &made_up());
        assert_eq!(judged.len(), 1, "{at}: {judged:#?}");
        assert!(judged[0].starts_with(&format!(
            "{at}: \"{word}\" breaks clause {clause} of the voice reference"
        )));
    }
}

#[test]
fn the_facets_notes_are_read_and_judged_as_any_text() {
    use site::check::{Text, texts, voiced};
    use site::voice::Place;

    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let gathered = texts(s.path());
    for facet in site::source::FACETS {
        let at = format!("tools/site/src/source.rs: the note of {}", facet.key);
        let notes: Vec<_> = gathered.iter().filter(|t| t.at == at).collect();
        assert_eq!(notes.len(), 1, "{at}: {notes:#?}");
        assert_eq!(notes[0].words, facet.note);
        assert!(!notes[0].markdown);
        assert_eq!(notes[0].place, Place::Elsewhere);
        for (sentence, word, clause) in VOICE_REFUSALS {
            let found = voiced(
                &Text {
                    at: at.clone(),
                    words: sentence.to_owned(),
                    markdown: false,
                    research: false,
                    place: Place::Elsewhere,
                },
                &made_up(),
            );
            assert_eq!(found.len(), 1, "{found:#?}");
            assert!(found[0].starts_with(&at), "{found:#?}");
            assert!(
                found[0].contains(&format!(
                    "\"{word}\" breaks clause {clause} of the voice reference"
                )),
                "{found:#?}"
            );
        }
    }
}

#[test]
fn the_notes_and_the_reflections_are_read_as_a_witness() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for (file, label) in site::source::SECTIONS {
        if label == site::source::RECORD {
            continue;
        }
        let rel = format!("entries/salt-and-void/{file}");
        let witness = matches!(file, "field-notes.md" | "reflections.md");
        write(s.path(), &rel, "K watched the second hand.\n");
        if witness {
            lacks(s.path(), &["the voice reference"]);
            for (sentence, word, clause) in VOICE_REFUSALS.into_iter().filter(|(_, _, n)| *n != 3) {
                write(s.path(), &rel, sentence);
                has(
                    s.path(),
                    &format!("{rel}: \"{word}\" breaks clause {clause} of the voice reference"),
                );
            }
        } else {
            has(
                s.path(),
                &format!("{rel}: \"K\" breaks clause 3 of the voice reference"),
            );
        }
        write(s.path(), &rel, "The second hand turns.\n");
    }
}

#[test]
fn what_a_page_does_not_show_as_prose_is_not_read() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for text in [
        "> Zorp turn it.\n",
        "The code is `zorp turn it`.\n",
        "[The face](/zorps-own/) turns.\n",
        "The source says \"zorp turn it\".\n",
        "The source says 'zorp turn it'.\n",
    ] {
        write(s.path(), "entries/salt-and-void/synthesis.md", text);
        lacks(s.path(), &["the voice reference"]);
    }
    let mut glossary: toml::Value = toml::from_str(common::TONOS).unwrap();
    glossary["term"][0]["source"][0]["cite"] = "The source says zorp turn it".into();
    glossary["term"][0]["source"][0]["at"] = "Where zorp turn it".into();
    common::glossary(s.path(), &toml::to_string(&glossary).unwrap());
    lacks(s.path(), &["the voice reference"]);
}

#[test]
fn the_references_rules_and_cases_are_held_by_the_check() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let voice = || site::check::voice(s.path());
    assert_eq!(voice(), Vec::<String>::new());
    let path = s.path().join(site::check::REFERENCE);
    let original = common::REFERENCE;
    // A case its own rules judge otherwise than it is marked.
    fs::write(
        &path,
        original.replacen("refuse 3 | K chose", "pass | K chose", 1),
    )
    .unwrap();
    assert!(
        voice()
            .iter()
            .any(|p| p.starts_with("the voice reference: its case \"K chose")),
        "{:#?}",
        voice()
    );
    // No block of cases, no block of rules, and no reference at all.
    let (before, block) = original.split_once("```cases\n").unwrap();
    let (_, after) = block.split_once("```").unwrap();
    fs::write(&path, format!("{before}{after}")).unwrap();
    assert_eq!(voice(), ["the voice reference: no cases block"]);
    fs::write(&path, original.replacen("```rules", "```other", 1)).unwrap();
    assert_eq!(voice(), ["the voice reference: no rules block"]);
    fs::remove_file(&path).unwrap();
    let found = voice();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("the voice reference (craft/voice/voice.md) cannot be read"),
        "{found:#?}"
    );
}

#[test]
fn the_companions_passages_are_held_by_the_check() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let voice = || site::check::voice(s.path());
    assert_eq!(voice(), Vec::<String>::new());
    let path = s.path().join(site::check::COMPANION);
    let original = common::COMPANION;

    // A word the voice refuses in a passage is a problem that names the
    // passage and its line.
    let note = "At first sight on the wrist,";
    fs::write(
        &path,
        original.replacen(note, "At first sight on zorp wrist,", 1),
    )
    .unwrap();
    assert_eq!(
        voice(),
        [
            "the voice reference's companion: its field-notes passage at line 27: \"zorp\" breaks clause 1 of the voice reference"
        ]
    );

    // A section with no passage, and a companion that cannot be read.
    fs::write(
        &path,
        original.replacen("```reflections\n", "```fails\n", 1),
    )
    .unwrap();
    assert_eq!(
        voice(),
        ["the voice reference's companion: it has no reflections passage"]
    );
    fs::remove_file(&path).unwrap();
    let found = voice();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with(
            "the voice reference's companion (craft/voice/voice-passages.md) cannot be read"
        ),
        "{found:#?}"
    );
}

#[test]
fn a_songs_credit_keeps_the_voice_its_title_the_marks_and_its_lyrics_pass() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::song(
        s.path(),
        SALT,
        Some("Zorp is the wheel¤\nK turn zorp\n\nBlick turn\n"),
    );
    // The lyrics are verse, and break every rule on purpose.
    lacks(s.path(), &["the voice reference"]);

    // A title is the song's own words, read at its own place: the rules of
    // person do not name it, and the rule of the mark does. A credit is the
    // site's prose, held to every rule.
    for (field, made_up) in [
        ("title", "A made-up song"),
        ("credit", "Made up for the tests"),
    ] {
        let place = format!("entries/{SALT}/entry.toml: its song's {field}");
        let written = format!("{field} = {made_up:?}");
        for (sentence, word, clause) in VOICE_REFUSALS {
            amend(s.path(), &written, &format!("{field} = {sentence:?}"));
            let refusal = format!("\"{word}\" breaks clause {clause} of the voice reference");
            if field == "title" && clause != 12 {
                lacks(s.path(), &["the voice reference"]);
            } else {
                let found = problems(s.path());
                assert!(
                    found
                        .iter()
                        .any(|p| p.contains(&place) && p.contains(&refusal)),
                    "{field}, {sentence:?}: {found:#?}"
                );
            }
            amend(s.path(), &format!("{field} = {sentence:?}"), &written);
        }
    }
    lacks(s.path(), &["the voice reference"]);
}

#[test]
fn a_wordless_vocalise_is_a_lyric_and_keeps_its_song() {
    let s = sung();
    write(
        s.path(),
        &format!("entries/{SALT}/song.md"),
        "Ah oh\nEe ah\n\nOo\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn destination_metadata_projects_wheel_relationships() {
    use site::destination::{DestinationId, DestinationKind, PassKey};
    let site = site();
    let root = site.path();
    common::chords(root);
    common::quarters(root);
    let at = "site/wheel/0-hub.toml";
    let hub = fs::read_to_string(root.join(at)).unwrap();
    // Keep the chord fixture's interleaving and give only one station a page.
    write(
        root,
        at,
        &hub.replacen(
            "name = \"Banishing\"",
            "name = \"Banishing\"\ntext = \"A station account.\"",
            1,
        ),
    );
    write(
        root,
        "site/copy/philosophy.md",
        "# An essay {#an-essay}\n\nBody.\n\n# Another {#an-essay/another}\n\nAnother paragraph.\n",
    );
    write(
        root,
        "site/copy/philosophy.toml",
        "[an-essay]\nline = \"First.\"\n[\"an-essay/another\"]\nline = \"Second.\"\n",
    );
    let checked = check(root).unwrap();
    let destinations = &checked.destinations;
    let station = |slug: &str| &destinations.stations[slug];
    let page = |slug: &str| destinations.get(&DestinationId::Station(slug.into()));
    let chord = station("calcination");
    assert_eq!((chord.domain.as_str(), chord.seq), ("hub", 2));
    assert_eq!(
        chord.faces,
        [
            DestinationId::Working("tide-basin".into()),
            DestinationId::Working("meniscus".into()),
            DestinationId::Working("nadir".into()),
        ]
    );
    let held: Vec<(u32, usize)> = [
        "banishing",
        "strength",
        "calcination",
        "prana",
        "dissolution",
        "conjunction",
        "fermentation",
    ]
    .map(|slug| {
        let facts = station(slug);
        (facts.seq, facts.pass.index)
    })
    .into();
    assert_eq!(
        held,
        [(0, 0), (1, 0), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1),]
    );
    let pass = |index| {
        &destinations.passes[&PassKey {
            domain: "hub".into(),
            index,
        }]
    };
    assert!(pass(0).apex && !pass(1).apex);
    assert_eq!(
        (pass(1).name.as_str(), pass(1).short.as_str()),
        ("Pass 1 · The body", "Pass 1")
    );
    assert!(station("dissolution").faces.is_empty());
    // Only a station with an account has a page.
    for slug in ["strength", "calcination", "prana", "dissolution"] {
        assert!(page(slug).is_none(), "{slug}");
    }
    let banishing = page("banishing").unwrap();
    assert_eq!(banishing.path, "/wheel/stations/banishing/");
    assert!(matches!(&banishing.kind, DestinationKind::Station(slug) if slug == "banishing"));
    let membership = |slug: &str| {
        let working = destinations
            .get(&DestinationId::Working(slug.into()))
            .unwrap();
        let DestinationKind::Working { station, .. } = &working.kind else {
            panic!("working record")
        };
        station.clone()
    };
    assert_eq!(membership("tide-basin").as_deref(), Some("calcination"));
    assert_eq!(membership("athanor"), None);
    let domain = |slug: &str| {
        let page = destinations
            .get(&DestinationId::Quarter(slug.into()))
            .unwrap();
        let DestinationKind::Domain(domain) = &page.kind else {
            panic!("domain record")
        };
        domain
    };
    let east = domain("east");
    assert_eq!(east.aspect.as_deref(), Some("Air · Dawn"));
    assert_eq!(east.station_count, 0);
    assert_eq!(east.published_face_count, 0);
    assert_eq!(domain("hub").station_count, 7);
    assert_eq!(domain("hub").published_face_count, 7);
    let essay = destinations
        .get(&DestinationId::Philosophy("an-essay/another".into()))
        .unwrap();
    assert!(
        matches!(&essay.kind, DestinationKind::Philosophy { parent: Some(parent), position: 1 } if parent == "an-essay")
    );

    common::unkept_entry(root, 4, "uncast-proof", "Uncast proof");
    let with_proof = check(root).unwrap();
    let proof = DestinationId::Working("uncast-proof".into());
    assert_eq!(
        with_proof.destinations.stations["dissolution"].faces,
        std::slice::from_ref(&proof)
    );
    assert!(matches!(
        &with_proof.destinations.get(&proof).unwrap().kind,
        DestinationKind::Working { station: Some(station), .. } if station == "dissolution"
    ));
    let hub = with_proof
        .destinations
        .get(&DestinationId::Quarter("hub".into()))
        .unwrap();
    assert!(
        matches!(&hub.kind, DestinationKind::Domain(domain) if domain.published_face_count == 7)
    );

    let mut parts = checked.parts;
    parts[0].facts.element = Some("Spirit".into());
    for (element, hour, expected) in [
        (Some("Air"), None, Some("Air")),
        (None, Some("Dawn"), Some("Dawn")),
        (None, None, None),
    ] {
        parts[1].facts.element = element.map(str::to_owned);
        parts[1].facts.hour = hour.map(str::to_owned);
        let got = site::destination::resolve(
            &parts,
            &checked.entries,
            &checked.philosophy,
            Some(&checked.terms),
            None,
            None,
        );
        let destinations = got.destinations;
        for (slug, expected) in [("east", expected), ("hub", Some("Spirit"))] {
            let DestinationKind::Domain(domain) = &destinations
                .get(&DestinationId::Quarter(slug.into()))
                .unwrap()
                .kind
            else {
                panic!("domain record")
            };
            assert_eq!(domain.aspect.as_deref(), expected);
        }
    }
}

#[test]
fn destination_metadata_notices_and_errors_are_distinct() {
    let site = site();
    let root = site.path();
    let invoke = || {
        std::process::Command::new(env!("CARGO_BIN_EXE_site"))
            .arg("check")
            .current_dir(root)
            .output()
            .unwrap()
    };
    let at = "site/concept-gaps.toml";
    let gap =
        "[[gap]]\nkind = \"concept\"\npath = \"/wheel/hub/\"\ncandidate = \"A candidate term\"\n";
    write(root, at, gap);
    let output = invoke();
    assert!(output.status.success(), "{:?}", output);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(
        "site check: notice: site/concept-gaps.toml: gap 1: /wheel/hub/ has a concept gap"
    ));
    assert!(stdout.contains("every rule holds"));
    assert!(output.stderr.is_empty());

    write(root, at, &format!("{gap}{gap}"));
    has(root, "duplicate gap");
    write(root, at, &gap.replace("/wheel/hub/", "/elsewhere/"));
    let hub_path = "site/wheel/0-hub.toml";
    let hub = fs::read_to_string(root.join(hub_path)).unwrap();
    write(
        root,
        hub_path,
        &format!(
            "{hub}\n[[claim]]\nstance = \"sets-aside\"\nterms = [\"A missing concept\"]\ntext = \"A.\"\n"
        ),
    );
    let output = invoke();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("unknown destination path"), "{stderr}");
    assert!(stderr.contains("unknown canonical term"), "{stderr}");

    fs::remove_file(root.join(at)).unwrap();
    write(root, hub_path, &hub);
    for (row, why) in [
        ("{{cards: quarter hub}}", "quarter rows cannot name the Hub"),
        ("{{cards: quarter nowhere}}", "no destination"),
        ("{{cards: station banishing}}", "no destination"),
        ("{{cards: stations 0}}", "invalid card row"),
    ] {
        write(
            root,
            "site/copy/door.md",
            &format!("# Welcome\n\nA paragraph.\n\n---\n\n[The Wheel](/wheel/)\n\n---\n\n{row}\n"),
        );
        has(root, why);
    }
}

#[test]
fn destination_metadata_checks_unshown_records_when_glossary_parsing_fails() {
    let site = site();
    let root = site.path();
    let quarter = "site/wheel/1-east.toml";
    let text = fs::read_to_string(root.join(quarter)).unwrap();
    write(
        root,
        quarter,
        &format!("{text}\n[[claim]]\nstance = \"extends\"\nown = true\ntext = \"*Marked up.*\"\n"),
    );
    let philosophy = "site/copy/philosophy.toml";
    write(
        root,
        "site/copy/philosophy.md",
        "# An essay {#an-essay}\n\nIts body.\n",
    );
    write(
        root,
        philosophy,
        "[an-essay]\nline = \"An essay's line.\"\n[[an-essay.claim]]\nstance = \"sets-aside\"\nterms = [\"A missing concept\"]\ntext = \"\"\n",
    );
    write(
        root,
        "site/concept-gaps.toml",
        "[[gap]]\nkind = \"concept\"\npath = \"/no-destination/\"\ncandidate = \"A candidate term\"\n",
    );
    has(
        root,
        "site/copy/philosophy.toml: an-essay: claim 1: terms: unknown canonical term",
    );

    write(root, "site/glossary.toml", "[[term]\n");
    let errors = problems(root);
    for wanted in [
        "site/glossary.toml:",
        "site/wheel/1-east.toml: claim 1: text: must be plain text",
        "site/copy/philosophy.toml: an-essay: claim 1: text: must be plain text",
        "site/concept-gaps.toml: gap 1: unknown destination path",
    ] {
        assert!(
            errors.iter().any(|error| error.contains(wanted)),
            "{errors:#?}"
        );
    }
    assert!(
        !errors
            .iter()
            .any(|error| error.contains("unknown canonical term")),
        "{errors:#?}"
    );
}

#[test]
fn destination_metadata_style_and_unshown_text_take_the_voice_check() {
    let site = site();
    let root = site.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    common::fact(
        root,
        "salt-and-void",
        "[[claim]]\nstance = \"figures\"\nform = true\ntext = \"A zorps.\"",
    );
    common::song(root, "salt-and-void", None);
    let at = "entries/salt-and-void/entry.toml";
    let entry = fs::read_to_string(root.join(at)).unwrap();
    write(root, at, &format!("{entry}style = \"A zorps.\"\n"));
    write(
        root,
        "site/copy/philosophy.md",
        "# An essay {#an-essay}\n\nBody.\n",
    );
    write(
        root,
        "site/copy/philosophy.toml",
        "[an-essay]\nline = \"A zorps.\"\n[[an-essay.claim]]\nstance = \"extends\"\nown = true\ntext = \"A zorps.\"\n",
    );
    // A station with no page has its claims read all the same.
    let station = "site/wheel/4-north.toml";
    let north = fs::read_to_string(root.join(station)).unwrap();
    write(
        root,
        station,
        &format!(
            "{north}\n[[seed]]\nname = \"Made\"\n\n[[pass]]\nname = \"Pass 1\"\n\n[[pass.station]]\nname = \"Pageless\"\n[[pass.station.claim]]\nstance = \"extends\"\nown = true\ntext = \"A zorps.\"\n"
        ),
    );
    write(
        root,
        "site/wheel/3-west.toml",
        &format!(
            "{}\n[[claim]]\nstance = \"extends\"\nown = true\ntext = \"A zorps.\"\n",
            fs::read_to_string(root.join("site/wheel/3-west.toml")).unwrap()
        ),
    );
    let errors = problems(root);
    for field in [
        "entry.toml: claim 1: text",
        "song.style",
        "an-essay: line",
        "an-essay: claim 1: text",
        "4-north.toml: station Pageless: claim 1: text",
        "3-west.toml: claim 1: text",
    ] {
        assert!(
            errors
                .iter()
                .any(|e| e.contains(field) && e.contains("clause 1") && e.contains("zorps")),
            "{errors:?}"
        );
    }
    for count in [48, 49] {
        let style = "é".repeat(count);
        write(root, at, &format!("{entry}style = \"{style}\"\n"));
        let errors = problems(root);
        assert_eq!(
            errors
                .iter()
                .any(|e| e.contains("song.style") && e.contains("48")),
            count == 49
        );
    }
}

#[test]
fn destination_metadata_lineage_follows_resolved_concepts_in_glossary_order() {
    use site::destination::DestinationId;
    let site = site();
    let root = site.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    let path = "entries/salt-and-void/entry.toml";
    let entry = fs::read_to_string(root.join(path)).unwrap();
    let terms = site::source::glossary(&common::repo()).unwrap();
    let yoga: Vec<_> = terms
        .iter()
        .filter(|term| term.lineage.as_deref() == Some("yoga"))
        .take(2)
        .collect();
    let spare = terms
        .iter()
        .find(|term| term.lineage.as_deref() == Some("spare"))
        .unwrap();
    let own = terms.iter().find(|term| term.own == Some(true)).unwrap();
    for (concepts, tags, expected, mismatch) in [
        (
            vec![&yoga[0].name, &spare.name, &yoga[1].name, &own.name],
            "tags = [\"lineage:yoga\", \"lineage:spare\"]\n",
            vec!["spare", "yoga"],
            false,
        ),
        (
            vec![&spare.name],
            "tags = [\"lineage:yoga\"]\n",
            vec!["spare"],
            true,
        ),
        (vec![&own.name], "", vec![], false),
        (vec![], "tags = [\"lineage:spare\"]\n", vec![], false),
    ] {
        let claim = if concepts.is_empty() {
            String::new()
        } else {
            format!(
                "[[claim]]\nstance = \"extends\"\nown = true\ntext = \"A claim.\"\nterms = {}\n",
                serde_json::to_string(&concepts).unwrap()
            )
        };
        write(root, path, &format!("{entry}{tags}{claim}"));
        let got = check(root).unwrap();
        let page = got
            .destinations
            .get(&DestinationId::Working("salt-and-void".into()))
            .unwrap();
        assert_eq!(page.lineages(), expected);
        for (record, name) in page.concepts().into_iter().zip(&concepts) {
            let term = terms.iter().find(|term| &term.name == *name).unwrap();
            assert_eq!(record.anchor, term.anchor());
            assert_eq!(record.own, term.own == Some(true));
        }
        assert_eq!(
            got.notices
                .iter()
                .any(|notice| notice.contains("differ from concept lineages")),
            mismatch
        );
        if mismatch {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_site"))
                .arg("check")
                .current_dir(root)
                .output()
                .unwrap();
            assert!(output.status.success());
            let stdout = String::from_utf8(output.stdout).unwrap();
            assert!(stdout.contains("differ from concept lineages"));
        }
    }
}

#[test]
fn a_pass_names_its_operations_by_the_glossarys_terms() {
    use site::destination;
    let repo = common::repo();
    let mut parts = site::source::parts(&repo).0;
    let terms = site::source::glossary(&repo).unwrap();
    let philosophy = site::source::Philosophy::default();
    let resolve = |parts: &[site::source::Part]| {
        destination::resolve(parts, &[], &philosophy, Some(&terms), None, None)
    };
    let got = resolve(&parts);
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    // The apex names none, and every other pass at least one.
    assert!(
        got.destinations
            .passes
            .values()
            .all(|pass| pass.operations.is_empty() == pass.apex)
    );
    let operations: Vec<_> = got
        .destinations
        .passes
        .values()
        .flat_map(|pass| &pass.operations)
        .collect();
    assert_eq!(operations.len(), 16);
    let madhya = operations
        .iter()
        .find(|term| term.name == "Madhya")
        .unwrap();
    assert_eq!(madhya.lineage, None);
    assert!(madhya.own);

    for (pass, names, reason) in [
        (0, vec!["Solve"], "the apex names no operation"),
        (4, vec!["Stoics' calm"], "unknown canonical term"),
        (7, vec!["madhya"], "unknown canonical term"),
        (2, vec!["Solve", "Solve"], "duplicate term \"Solve\""),
    ] {
        let names = names.into_iter().map(str::to_owned).collect();
        let saved = std::mem::replace(&mut parts[0].facts.passes[pass].operations, names);
        let got = resolve(&parts);
        assert!(
            got.problems
                .iter()
                .any(|e| e.contains("operations") && e.contains(reason)),
            "{:?}",
            got.problems
        );
        parts[0].facts.passes[pass].operations = saved;
    }
    parts[0].facts.passes[1].operations.clear();
    let got = resolve(&parts);
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    assert!(
        got.notices
            .iter()
            .any(|n| n.contains("Pass 1") && n.ends_with("operations: it names no term")),
        "{:?}",
        got.notices
    );
}

/// Adds `markdown` at the end of the file at `rel`.
fn append(root: &Path, rel: &str, markdown: &str) {
    let text = fs::read_to_string(root.join(rel)).unwrap();
    write(root, rel, &format!("{text}\n{markdown}\n"));
}

const APPROACHES: &str = "site/copy/approaches.md";
const TURN: &str = "site/copy/first-turn.md";

/// A site with the made-up offer page, its checkout open.
fn turned() -> tempfile::TempDir {
    let s = site();
    common::first_turn(s.path(), true);
    s
}

#[test]
fn first_turn_stands_open_paused_or_absent() {
    let s = site();
    assert_eq!(problems(s.path()), Vec::<String>::new());
    for open in [true, false] {
        common::first_turn(s.path(), open);
        assert_eq!(problems(s.path()), Vec::<String>::new(), "open: {open}");
    }
}

#[test]
fn first_turn_takes_its_copy_its_settings_and_one_link_together() {
    let s = turned();
    fs::remove_file(s.path().join(TURN)).unwrap();
    has(
        s.path(),
        "site/site.toml: [first_turn] and site/copy/first-turn.md come together",
    );

    let s = turned();
    append(s.path(), APPROACHES, "[Again](/first-turn/)");
    has(
        s.path(),
        "site/copy/approaches.md: link to The First Turn once",
    );
}

#[test]
fn first_turn_copy_is_text_under_the_pages_own_title() {
    for (copy, part) in [
        ("# Buy\n", "a level-1 heading"),
        ("## The Invented Turn\n", "the page's own title"),
        ("<em>Buy</em>\n", "raw HTML"),
    ] {
        let s = turned();
        write(s.path(), TURN, copy);
        has(s.path(), "site/copy/first-turn.md:");
        has(s.path(), part);
    }
}

#[test]
fn first_turn_copy_links_within_the_site_and_to_its_checkout_alone() {
    let s = turned();
    for link in [
        "[The Wheel](/wheel/)",
        "[Below](#the-songs)",
        "[Write](mailto:contact@escapewheel.org)",
    ] {
        append(s.path(), TURN, link);
    }
    assert_eq!(problems(s.path()), Vec::<String>::new());
    for link in ["https://shop.example.com/kit", "wheel/"] {
        append(s.path(), TURN, &format!("[Elsewhere]({link})"));
        has(
            s.path(),
            &format!("site/copy/first-turn.md: link within the site by path, not {link}"),
        );
    }
}

#[test]
fn an_open_first_turn_checkout_stands_in_its_copy() {
    let s = turned();
    change(
        s.path(),
        TURN,
        "[Buy the invented kit](/first-turn/checkout)",
        "Buy it.",
    );
    has(
        s.path(),
        "site/copy/first-turn.md: an open checkout needs a link to /first-turn/checkout",
    );
    common::first_turn_settings(s.path(), common::FIRST_TURN_FACTS);
    assert_eq!(problems(s.path()), Vec::<String>::new());
}

#[test]
fn an_open_first_turn_leaves_approaches_no_link_to_the_merchant() {
    // The checkout itself, and one it has replaced.
    for link in [
        common::FIRST_TURN_CHECKOUT,
        "https://checkout.example.org/earlier",
    ] {
        let s = turned();
        append(s.path(), APPROACHES, &format!("[Buy]({link})"));
        has(
            s.path(),
            "site/copy/approaches.md: a link to the merchant belongs on The First Turn's page",
        );
    }
}

#[test]
fn first_turn_checkout_is_a_plain_https_address() {
    for invalid in [
        "http://checkout.example.org/first-turn",
        "https://checkout.example.org/first-turn?utm_source=trial",
        "https://checkout.example.org/first-turn#buy",
        "https://key@checkout.example.org/first-turn",
    ] {
        let s = turned();
        common::first_turn_settings(
            s.path(),
            &format!("{}checkout = \"{invalid}\"\n", common::FIRST_TURN_FACTS),
        );
        has(s.path(), "site/site.toml: first_turn.checkout");
    }
}

#[test]
fn first_turn_settings_are_held_to_the_voice() {
    let s = turned();
    common::first_turn_settings(
        s.path(),
        &common::FIRST_TURN_FACTS.replace("An invented kit", "A zorp kit"),
    );
    has(
        s.path(),
        "site/site.toml: first_turn.description: \"zorp\" breaks clause 1",
    );
}

#[test]
fn current_destination_projection_keeps_each_workings_historical_station() {
    use site::destination::{DestinationId, DestinationKind, resolve};
    let s = site();
    common::chords(s.path());
    let checked = check(s.path()).unwrap();
    let projected = resolve(
        &checked.parts,
        &checked.entries,
        &checked.philosophy,
        Some(&checked.terms),
        None,
        Some(5),
    );
    let destinations = &projected.destinations;
    assert_eq!(
        destinations.stations["banishing"].faces,
        [DestinationId::Working("panthera".into())]
    );
    assert_eq!(
        destinations.stations["calcination"].faces,
        [
            DestinationId::Working("meniscus".into()),
            DestinationId::Working("nadir".into())
        ]
    );
    let hub = destinations
        .get(&DestinationId::Quarter("hub".into()))
        .unwrap();
    assert!(
        matches!(&hub.kind, DestinationKind::Domain(domain) if domain.published_face_count == 3)
    );
    let old = destinations
        .get(&DestinationId::Working("salt-and-void".into()))
        .unwrap();
    assert!(
        matches!(&old.kind, DestinationKind::Working { station: Some(station), .. } if station == "banishing")
    );
    let old = destinations
        .get(&DestinationId::Working("tide-basin".into()))
        .unwrap();
    assert!(
        matches!(&old.kind, DestinationKind::Working { station: Some(station), .. } if station == "calcination")
    );
}

#[test]
fn first_sequence_copy_is_checked_as_page_prose() {
    let s = site();
    let root = s.path();
    let path = "site/copy/first-sequence.md";
    for (copy, message) in [
        ("  \n", "it is empty"),
        ("# Another heading\n", "level-1 heading"),
        ("## The first sequence\n", "page's own title"),
        ("<div>Raw HTML</div>\n", "HTML"),
    ] {
        write(root, path, copy);
        let errors = match check(root) {
            Ok(_) => panic!("expected a refusal for {copy:?}"),
            Err(errors) => errors,
        };
        assert!(
            errors
                .iter()
                .any(|e| e.contains(path) && e.contains(message)),
            "{errors:#?}"
        );
    }
    write(root, path, "The face is zorp.\n");
    let voiced = site::check::voice(root);
    assert!(
        voiced
            .iter()
            .any(|e| e.contains(path) && e.contains("breaks clause 1")),
        "{voiced:#?}"
    );
    fs::remove_file(root.join(path)).unwrap();
    fs::create_dir(root.join(path)).unwrap();
    let errors = match check(root) {
        Ok(_) => panic!("expected unreadable copy"),
        Err(errors) => errors,
    };
    assert!(
        errors
            .iter()
            .any(|e| e.contains(path) && e.contains("cannot be read")),
        "{errors:#?}"
    );
}

#[test]
fn research_voice_reads_separate_cells_notes_and_corrections() {
    let s = site();
    common::studies(s.path());
    change(
        s.path(),
        "site/studies/lamp-list.toml",
        "No other record settles it.",
        "blicks.\n\n| First | Second |\n| --- | --- |\n| \"quoted | zorps |",
    );
    change(
        s.path(),
        "site/studies/lamp-oil.toml",
        "The oil was corrected.",
        "The oil is quim.",
    );
    let found: Vec<_> = site::check::texts(s.path())
        .iter()
        .flat_map(|text| site::check::voiced(text, &made_up()))
        .collect();
    for word in ["zorps", "blicks", "quim"] {
        assert!(found.iter().any(|p| p.contains(word)), "{word}: {found:?}");
    }
}
