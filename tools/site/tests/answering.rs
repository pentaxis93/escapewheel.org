//! A working that answers a face: the song cast for a face that was closed
//! without one (`docs/superpowers/specs/2026-12-23-answering-song-design.md`).
//! Each rule `site check` holds of its entry, and each surface the site
//! gives it.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;

use common::{
    FakeCards, alter, answering_entry, apart, cast, entry, keep, published, site, song, threaded,
    two_parts, write,
};
use site::check::check;
use site::render::{Mode, render};

fn problems(root: &Path) -> Vec<String> {
    match check(root) {
        Ok(_) => Vec::new(),
        Err(p) => p,
    }
}

fn has(root: &Path, part: &str) {
    let found = problems(root);
    assert!(
        found.iter().any(|p| p.contains(part)),
        "{part:?} not in {found:#?}"
    );
}

/// Salt & Void at № 0, Panthera at № 1, and a song answering Salt & Void.
fn answered() -> (tempfile::TempDir, String) {
    let s = site();
    two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let slug = answering_entry(s.path(), "salt-and-void", "Low Water");
    (s, slug)
}

#[test]
fn an_entry_holds_a_face_or_answers_one_and_not_both() {
    let (s, slug) = answered();
    alter(
        s.path(),
        &slug,
        "answers = \"salt-and-void\"\n",
        "answers = \"salt-and-void\"\nface = \"panthera\"\n",
    );
    has(s.path(), "exactly one of face and answers");
    let (s, slug) = answered();
    alter(s.path(), &slug, "answers = \"salt-and-void\"\n", "");
    has(s.path(), "exactly one of face and answers");
}

#[test]
fn it_answers_the_face_of_a_published_entry_that_has_no_song() {
    let (s, slug) = answered();
    alter(s.path(), &slug, "\"salt-and-void\"", "\"calx\"");
    has(s.path(), "answers calx, which no entry has");
    let (s, _) = answered();
    song(s.path(), "salt-and-void", None);
    has(
        s.path(),
        "answers salt-and-void, whose entry has its own song",
    );
}

#[test]
fn a_face_is_answered_by_one_song() {
    let (s, _) = answered();
    answering_entry(s.path(), "salt-and-void", "Second Water");
    has(s.path(), "salt-and-void is answered already");
}

#[test]
fn an_answer_holds_its_song_and_bears_its_title() {
    let (s, slug) = answered();
    let path = s.path().join(format!("entries/{slug}/entry.toml"));
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.split("\n[song]").next().unwrap()).unwrap();
    fs::remove_file(s.path().join(format!("entries/{slug}/song.md"))).unwrap();
    has(s.path(), "answers a face, so it holds its [song]");
    let (s, slug) = answered();
    alter(
        s.path(),
        &slug,
        "name = \"Low Water\"",
        "name = \"High Water\"",
    );
    has(
        s.path(),
        "its name \"High Water\" is not its song's title, \"Low Water\"",
    );
}

#[test]
fn an_answers_directory_is_its_name() {
    let (s, slug) = answered();
    fs::rename(
        s.path().join("entries").join(&slug),
        s.path().join("entries/salt-and-void-song"),
    )
    .unwrap();
    has(
        s.path(),
        "the directory must be named low-water, by its name",
    );
}

#[test]
fn an_answers_address_holds_plain_letters() {
    let s = site();
    two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let slug = answering_entry(s.path(), "salt-and-void", "Fluß");
    has(
        s.path(),
        &format!("entries/{slug}: an address holds the letters a to z"),
    );
    // A directory already in plain letters is told the same, not only to take
    // the name's letters.
    let entries = s.path().join("entries");
    std::fs::rename(entries.join(&slug), entries.join("fluss")).unwrap();
    has(
        s.path(),
        "entries/fluss: an address holds the letters a to z",
    );
}

#[test]
fn an_answers_name_is_no_faces() {
    let s = site();
    two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    answering_entry(s.path(), "salt-and-void", "Panthera");
    has(s.path(), "panthera is a face's directory");
}

#[test]
fn an_answer_is_cast_and_published_after_its_face() {
    let (s, slug) = answered();
    threaded(s.path(), "salt-and-void", 7);
    has(
        s.path(),
        &format!("entries/{slug}: its thread is 3, before #7, the working it answers"),
    );
    let (s, slug) = answered();
    published(s.path(), &slug, "2026-11-25");
    has(s.path(), "published before the entry it answers");
}

#[test]
fn no_station_and_no_apart_record_names_an_answer() {
    let (s, _) = answered();
    let hub = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub).unwrap();
    fs::write(
        &hub,
        text.replace(
            "faces = [\"salt-and-void\"]",
            "faces = [\"salt-and-void\", \"low-water\"]",
        ),
    )
    .unwrap();
    has(s.path(), "lists low-water, which has no entry");
}

#[test]
fn an_answer_holds_only_its_lyrics_its_making_and_its_field_notes() {
    let (s, slug) = answered();
    write(s.path(), &format!("entries/{slug}/crafting.md"), "Made.\n");
    write(
        s.path(),
        &format!("entries/{slug}/field-notes.md"),
        "Heard.\n",
    );
    assert_eq!(problems(s.path()), Vec::<String>::new());
    write(s.path(), &format!("entries/{slug}/function.md"), "No.\n");
    has(
        s.path(),
        "function.md: a working that answers holds no such section",
    );
}

fn rendered(root: &Path, out: &Path) {
    render(
        root,
        out,
        &Mode {
            preview: false,
            cards: &FakeCards,
        },
    )
    .unwrap_or_else(|p| panic!("{p:#?}"));
}

fn read(out: &Path, rel: &str) -> String {
    fs::read_to_string(out.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The feed's item of the entry at `slug`, whole.
fn item(out: &Path, slug: &str) -> String {
    let feed = read(out, "feed.xml");
    let id = format!("<id>https://escapewheel.org/entries/{slug}/</id>");
    let at = feed.find(&id).unwrap_or_else(|| panic!("{id} in {feed}"));
    let from = feed[..at].rfind("<entry>").unwrap();
    let to = at + feed[at..].find("</entry>").unwrap();
    feed[from..to].to_owned()
}

/// Between the first `from` and the `to` after it.
fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let at = text
        .find(from)
        .unwrap_or_else(|| panic!("{from:?} in {text}"));
    let end = at
        + text[at..]
            .find(to)
            .unwrap_or_else(|| panic!("{to:?} in {text}"));
    &text[at..end]
}

/// A chord at № 0 of Salt & Void and Calx, Panthera at № 1 with a song of
/// its own, and Unison apart, cast for № 1.
fn wheel() -> tempfile::TempDir {
    let s = site();
    keep(s.path(), "calx");
    keep(s.path(), "unison");
    two_parts(s.path());
    apart(
        s.path(),
        "heading = \"Apart\"\n\n[[face]]\nface = \"unison\"\ncast_at = \"strength\"\nline = \"Alone.\"\ntext = \"It stands apart.\"\nnote = \"A note of the face.\"\n",
    );
    cast(s.path(), 0, "salt-and-void");
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 0, "calx", "Calx");
    entry(s.path(), 1, "panthera", "Panthera");
    entry(s.path(), 1, "unison", "Unison");
    alter(
        s.path(),
        "salt-and-void",
        "line = \"A quiet moment.\"\n",
        "line = \"A quiet moment.\"\ntags = [\"state:stillness\"]\n",
    );
    write(
        s.path(),
        "entries/salt-and-void/function.md",
        "The vessel waits at Slack Tide.\n",
    );
    write(
        s.path(),
        "entries/salt-and-void/formulation.md",
        "> A statement\n\nMade up.\n",
    );
    song(s.path(), "panthera", Some("A line\n"));
    s
}

/// [`wheel`] with a song answering Salt & Void and another answering
/// Unison.
fn answered_wheel() -> (tempfile::TempDir, String, String) {
    let s = wheel();
    let low = answering_entry(s.path(), "salt-and-void", "Slack Tide");
    alter(
        s.path(),
        &low,
        "line = \"A song heard after.\"\n",
        "line = \"A song heard after.\"\ntags = [\"state:stillness\"]\n",
    );
    write(
        s.path(),
        &format!("entries/{low}/field-notes.md"),
        "Heard.\n",
    );
    let far = answering_entry(s.path(), "unison", "Far Bell");
    (s, low, far)
}

#[test]
fn an_answer_changes_nothing_of_a_face_entrys_page_twin_or_feed_item() {
    let before = wheel();
    let (after, _, _) = answered_wheel();
    let (a, b) = (before.path().join("out"), after.path().join("out"));
    rendered(before.path(), &a);
    rendered(after.path(), &b);
    for slug in ["salt-and-void", "calx", "panthera", "unison"] {
        for file in ["index.html", "index.md"] {
            let rel = format!("entries/{slug}/{file}");
            assert_eq!(read(&a, &rel), read(&b, &rel), "{rel}");
        }
        assert_eq!(item(&a, slug), item(&b, slug), "{slug}");
    }
    for face in ["salt-and-void", "unison"] {
        let rel = format!("faces/{face}/index.html");
        assert_eq!(read(&a, &rel), read(&b, &rel), "{rel}");
    }
}

/// Where the dial's hand points, and what its key says it points at.
fn hand(out: &Path) -> (String, String) {
    let page = read(out, "wheel/index.html");
    let figure = between(&page, "<figure class=\"wheel-figure\">", "</figure>");
    let line = between(figure, "<line class=\"hand\"", "/>").to_owned();
    let key = between(figure, "Latest working: ", "</li>").to_owned();
    (line, key)
}

#[test]
fn the_hand_follows_an_answer_to_its_faces_station_and_the_thread_lists_it() {
    let s = wheel();
    let before = s.path().join("before");
    rendered(s.path(), &before);
    let (at_panthera, _) = hand(&before);
    let low = answering_entry(s.path(), "salt-and-void", "Slack Tide");
    let out = s.path().join("out");
    rendered(s.path(), &out);
    let (at_salt, key) = hand(&out);
    assert_ne!(at_panthera, at_salt);
    assert!(
        key.contains(&format!("<a href=\"/entries/{low}/\">#5 Slack Tide</a>"))
            && key.contains("№ 0 Clearing"),
        "{key}"
    );
    // A chord's marks count its faces alone.
    let marks = |out: &Path| {
        read(out, "wheel/index.html")
            .matches("class=\"tick")
            .count()
    };
    assert_eq!(marks(&before), marks(&out));

    // An answer to a face with no station is the latest working too, and
    // moves the hand not at all.
    let far = answering_entry(s.path(), "unison", "Far Bell");
    let apart = s.path().join("apart");
    rendered(s.path(), &apart);
    let (line, key) = hand(&apart);
    assert_eq!(line, at_salt);
    assert!(key.contains("#6 Far Bell"), "{key}");

    let thread = read(&apart, "wheel/thread/index.html");
    let row = |slug: &str| {
        between(&thread, &format!("<a href=\"/entries/{slug}/\">"), "</li>").to_owned()
    };
    assert!(row(&low).contains("#5 Slack Tide</a>"), "{thread}");
    assert!(row(&low).contains("№ 0 Clearing"), "{thread}");
    assert!(row(&far).contains("href=\"/wheel/#apart\""), "{thread}");
    assert!(thread.find("#1 Salt").unwrap() < thread.find("#5 Slack Tide").unwrap());
    let twin = read(&apart, "wheel/thread/index.md");
    assert!(
        twin.contains(&format!("[#5 Slack Tide](/entries/{low}/index.md)")),
        "{twin}"
    );
}

#[test]
fn an_answer_published_before_the_cutover_keeps_its_identity() {
    let (s, low, _) = answered_wheel();
    write(
        s.path(),
        "site/redirects.toml",
        &format!("[[entry]]\nfrom = \"0-{low}\"\nentry = \"{low}\"\nlegacy_seq = 0\n"),
    );
    let out = s.path().join("out");
    rendered(s.path(), &out);
    let feed = read(&out, "feed.xml");
    let item = between(
        &feed,
        &format!("<id>https://escapewheel.org/entries/0-{low}/</id>"),
        "</entry>",
    );
    assert!(
        item.contains(&format!("href=\"https://escapewheel.org/entries/{low}/\"")),
        "{item}"
    );
    assert!(item.contains("<published>2026-11-27T00:00:00Z"), "{item}");
    let old = read(&out, &format!("entries/0-{low}/index.html"));
    assert!(old.contains(&format!("/entries/{low}/")), "{old}");
}

#[test]
fn an_answering_page_is_its_song_and_the_face_it_answers() {
    let (s, low, _) = answered_wheel();
    let out = s.path().join("out");
    rendered(s.path(), &out);
    let page = read(&out, &format!("entries/{low}/index.html"));
    let art = between(
        &page,
        "<div class=\"entry-face\">",
        "<div class=\"entry-body\">",
    );
    assert!(
        art.starts_with("<div class=\"entry-face\">\n<section class=\"song\""),
        "{art}"
    );
    assert!(
        !art.contains("well-large") && !art.contains("data-form"),
        "{art}"
    );
    let answers = between(art, "id=\"answers\"", "</section>");
    assert!(
        answers.contains("href=\"/entries/salt-and-void/\""),
        "{answers}"
    );
    assert!(
        answers.contains("data-face=\"/faces/salt-and-void/\""),
        "{answers}"
    );
    assert_eq!(page.matches("data-face=").count(), 1, "{page}");
    // The statement is the answered entry's.
    assert!(art.contains("id=\"statement-of-intent\""), "{art}");
    assert!(art.contains("A statement"), "{art}");
    assert!(
        art.find("id=\"answers\"") < art.find("id=\"lyrics\""),
        "{art}"
    );
    // Its Next song is the one after its face on the walk.
    assert!(art.contains("href=\"/entries/panthera/#song\""), "{art}");
    assert!(page.contains("id=\"field-notes\""), "{page}");
    assert!(!page.contains("class=\"section chord\""), "{page}");
    assert!(
        !page.contains("rel=\"prev\"") && !page.contains("rel=\"next\""),
        "{page}"
    );
    assert!(page.contains("Share this entry"), "{page}");
    assert!(!page.contains("is not kept yet"), "{page}");
    assert!(!page.contains("horological sigil for"), "{page}");

    let twin = read(&out, &format!("entries/{low}/index.md"));
    assert!(
        twin.contains("- Answers: [Salt & Void](/entries/salt-and-void/index.md)"),
        "{twin}"
    );
    assert!(!twin.contains("Code:"), "{twin}");
    assert!(twin.contains("> A statement"), "{twin}");

    let item = item(&out, &low);
    assert!(
        item.contains("Answers &lt;a href=\"https://escapewheel.org/entries/salt-and-void/\"")
            || item.contains(
                "Answers &lt;a href=&quot;https://escapewheel.org/entries/salt-and-void/&quot;"
            ),
        "{item}"
    );
    assert!(!item.contains("Chord at"), "{item}");
}

#[test]
fn an_answer_stands_under_its_face_and_adds_nothing_to_its_station() {
    let (s, low, far) = answered_wheel();
    let out = s.path().join("out");
    rendered(s.path(), &out);
    let link = format!("href=\"/entries/{low}/\"");
    let domain = read(&out, "wheel/hub/index.html");
    let cell = between(&domain, "id=\"clearing\"", "</li></ul>");
    assert!(
        cell.contains("made chord") || domain.contains("made chord"),
        "{domain}"
    );
    let under = between(
        cell,
        "class=\"face-name\" href=\"/entries/salt-and-void/\"",
        "</li>",
    );
    assert!(under.contains(&link), "{cell}");
    assert_eq!(cell.matches("class=\"face-name\"").count(), 2, "{cell}");
    let domain_md = read(&out, "wheel/hub/index.md");
    assert!(
        domain_md.contains(&format!("/entries/{low}/index.md")),
        "{domain_md}"
    );

    let wheel_page = read(&out, "wheel/index.html");
    let apart = between(&wheel_page, "<section class=\"apart\"", "</section>");
    assert!(
        apart.contains(&format!("href=\"/entries/{far}/\"")),
        "{apart}"
    );
    let far_page = read(&out, &format!("entries/{far}/index.html"));
    assert!(far_page.contains("href=\"/wheel/#apart\""), "{far_page}");
    assert!(!far_page.contains("A note of the face."), "{far_page}");
    // It has no tag, and keeps its Share key.
    assert!(far_page.contains("Share this entry"), "{far_page}");
}

#[test]
fn an_answer_is_listed_as_an_entry_and_pictured_by_its_face() {
    let (s, low, _) = answered_wheel();
    published(s.path(), &low, "2026-11-28");
    write(
        s.path(),
        "site/copy/door.md",
        "# Welcome\n\n[The Wheel](/wheel/) is here.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out);
    for listing in [
        "sitemap.xml",
        "llms.txt",
        "feed.xml",
        "tags/state/stillness/index.html",
    ] {
        assert!(
            read(&out, listing).contains(&format!("/entries/{low}/")),
            "{listing}"
        );
    }
    let tag = read(&out, "tags/state/stillness/index.html");
    assert_eq!(
        tag.matches("data-face=\"/faces/salt-and-void/\"").count(),
        2,
        "{tag}"
    );
    // Published the day after its face, it is the door's latest working.
    let home = read(&out, "index.html");
    let latest = between(&home, "class=\"latest\"", "</section>");
    assert!(
        latest.contains(&format!("href=\"/entries/{low}/\"")),
        "{latest}"
    );
    assert!(
        latest.contains("data-face=\"/faces/salt-and-void/\""),
        "{latest}"
    );
    // Its card is drawn from the face it answers, under its own name.
    let card_dir = out.join(format!("entries/{low}"));
    let card = fs::read_dir(card_dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "png"))
        .expect("a card");
    let card = fs::read_to_string(card).unwrap();
    assert!(
        card.contains("faces/salt-and-void") && card.contains("Slack Tide"),
        "{card}"
    );
}

#[test]
fn an_answer_to_a_face_with_no_station_is_introduced_by_its_own_line() {
    let (s, _, far) = answered_wheel();
    alter(
        s.path(),
        &far,
        "line = \"A song heard after.\"\n",
        "line = \"A song heard after.\"\ntags = [\"state:stillness\"]\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out);
    // The apart record's line tells of the face, not of the song.
    let page = read(&out, &format!("entries/{far}/index.html"));
    let standfirst = between(&page, "class=\"standfirst\"", "</p>");
    assert!(standfirst.contains("A song heard after."), "{standfirst}");
    let head = between(&page, "<head>", "</head>");
    assert!(!head.contains("Alone."), "{head}");
    let twin = read(&out, &format!("entries/{far}/index.md"));
    assert!(
        twin.contains("A song heard after.") && !twin.contains("Alone."),
        "{twin}"
    );
    let tag = read(&out, "tags/state/stillness/index.html");
    let row = between(
        &tag,
        &format!("class=\"entry-link name\" href=\"/entries/{far}/\""),
        "</li>",
    );
    assert!(row.contains("A song heard after."), "{row}");
}

#[test]
fn an_answers_title_takes_no_word_from_the_wheels_search_record() {
    let s = wheel();
    answering_entry(s.path(), "unison", "Stands");
    let out = s.path().join("out");
    rendered(s.path(), &out);
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let record = index
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/wheel/")
        .unwrap();
    assert!(
        record["text"]
            .as_str()
            .unwrap()
            .contains("It stands apart."),
        "{record}"
    );
}
