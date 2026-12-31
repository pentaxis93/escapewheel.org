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

const ATOM: &str = "http://www.w3.org/2005/Atom";

fn atom_text<'a>(node: roxmltree::Node<'a, '_>, name: &str) -> &'a str {
    node.children()
        .find(|child| child.has_tag_name((ATOM, name)))
        .and_then(|child| child.text())
        .unwrap()
}

fn atom_entries<'a, 'input>(feed: roxmltree::Node<'a, 'input>) -> Vec<roxmltree::Node<'a, 'input>> {
    feed.children()
        .filter(|n| n.has_tag_name((ATOM, "entry")))
        .collect()
}

#[test]
fn research_description_and_pass_links_follow_the_site_labels() {
    let site = wheel();
    let read = rendered(site.path());
    let description = site::study::DESCRIPTION;
    assert!(read("research/index.html").contains(description));
    let xml = read("research/feed.xml");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    assert_eq!(atom_text(doc.root_element(), "subtitle"), description);
    let label = site::study::AT_PASS;
    assert!(read("wheel/hub/index.html").contains(&format!(
        "{label}: <a href=\"/research/lamp-list/\">Where the made-up lamp list comes from</a>"
    )));
    assert!(read("wheel/hub/index.md").contains(&format!(
        "{label}: [Where the made-up lamp list comes from](/research/lamp-list/index.md)"
    )));
}

#[test]
fn research_feed_items_and_discovery_follow_corrections() {
    let site = wheel();
    let root = site.path();
    let read = rendered(root);
    let site_feed = read("feed.xml");
    let xml = read("research/feed.xml");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let feed = doc.root_element();
    assert_eq!(feed.tag_name().namespace(), Some(ATOM));
    assert_eq!(feed.tag_name().name(), "feed");
    assert_eq!(atom_text(feed, "title"), "Research · escapewheel.org");
    assert_eq!(atom_text(feed, "id"), "https://escapewheel.org/research/");
    assert_eq!(atom_text(feed, "subtitle"), site::study::DESCRIPTION);
    let author = feed
        .children()
        .find(|n| n.has_tag_name((ATOM, "author")))
        .unwrap();
    assert_eq!(
        author
            .children()
            .find(|n| n.has_tag_name((ATOM, "name")))
            .and_then(|n| n.text()),
        Some("escapewheel.org")
    );
    for (rel, href) in [
        ("alternate", "https://escapewheel.org/research/"),
        ("self", "https://escapewheel.org/research/feed.xml"),
    ] {
        assert!(feed.children().any(|n| n.has_tag_name((ATOM, "link"))
            && n.attribute("rel") == Some(rel)
            && n.attribute("href") == Some(href)));
    }
    let entries = atom_entries(feed);
    assert_eq!(
        entries
            .iter()
            .map(|n| atom_text(*n, "id"))
            .collect::<Vec<_>>(),
        [
            "https://escapewheel.org/research/wicks/",
            "https://escapewheel.org/research/lamp-list/",
            "https://escapewheel.org/research/lamp-oil/"
        ]
    );
    assert_eq!(atom_text(entries[0], "published"), "2027-01-20T00:00:00Z");
    assert_eq!(atom_text(entries[0], "updated"), "2027-01-20T00:00:00Z");
    assert_eq!(atom_text(entries[2], "published"), "2027-01-05T00:00:00Z");
    assert_eq!(atom_text(entries[2], "updated"), "2027-02-01T00:00:01Z");
    assert_eq!(
        atom_text(entries[1], "title"),
        "Where the made-up lamp list comes from"
    );
    assert!(entries[1].children().any(|n| n.has_tag_name((ATOM, "link"))
        && n.attribute("rel") == Some("alternate")
        && n.attribute("href") == Some("https://escapewheel.org/research/lamp-list/")));
    assert_eq!(atom_text(feed, "updated"), "2027-02-01T00:00:01Z");
    assert!(atom_text(entries[1], "summary").starts_with("Two made-up books name"));
    assert!(entries[1].children().any(|n| n.has_tag_name((ATOM, "link"))
        && n.attribute("rel") == Some("alternate")
        && n.attribute("type") == Some("text/markdown")
        && n.attribute("href") == Some("https://escapewheel.org/research/lamp-list/index.md")));
    for file in ["research/index.html", "research/lamp-list/index.html"] {
        holds(
            file,
            &read(file),
            "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"Research · escapewheel.org\" href=\"/research/feed.xml\">
<link rel=\"alternate\" type=\"application/atom+xml\" title=\"escapewheel.org\" href=\"/feed.xml\">
class=\"feed\" href=\"/feed.xml\"",
        );
    }
    assert!(
        read("research/index.html")
            .contains("Follow new research by <a href=\"/research/feed.xml\">its own feed</a>.")
    );
    assert!(
        read("research/index.md")
            .contains("Follow new research by [its own feed](/research/feed.xml).")
    );
    assert!(!read("index.html").contains("Research · escapewheel.org"));
    let llms = read("llms.txt");
    let research = llms
        .split_once("## Research\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    assert!(research.contains("[Research feed](https://escapewheel.org/research/feed.xml)"));
    change(
        root,
        "site/studies/lamp-oil.toml",
        "corrections = [{ day = 2027-02-01, changed = \"The oil was corrected.\" }]",
        "corrections = [{ day = 2027-02-01, changed = \"First.\" }, { day = 2027-02-01, changed = \"Second.\" }]",
    );
    let read = rendered(root);
    let xml = read("research/feed.xml");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let feed = doc.root_element();
    let entries = atom_entries(feed);
    assert_eq!(
        entries
            .iter()
            .map(|n| atom_text(*n, "id"))
            .collect::<Vec<_>>(),
        [
            "https://escapewheel.org/research/wicks/",
            "https://escapewheel.org/research/lamp-list/",
            "https://escapewheel.org/research/lamp-oil/",
        ]
    );
    assert_eq!(atom_text(entries[2], "published"), "2027-01-05T00:00:00Z");
    assert_eq!(atom_text(entries[2], "updated"), "2027-02-01T00:00:02Z");
    assert_eq!(atom_text(feed, "updated"), "2027-02-01T00:00:02Z");
    assert_eq!(site_feed, read("feed.xml"));
    change(
        root,
        "site/studies/lamp-oil.toml",
        "corrections = [{ day = 2027-02-01, changed = \"First.\" }, { day = 2027-02-01, changed = \"Second.\" }]\n",
        "",
    );
    let read = rendered(root);
    let xml = read("research/feed.xml");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let feed = doc.root_element();
    let entries = atom_entries(feed);
    assert_eq!(
        atom_text(entries[2], "id"),
        "https://escapewheel.org/research/lamp-oil/"
    );
    assert_eq!(atom_text(entries[2], "published"), "2027-01-05T00:00:00Z");
    assert_eq!(atom_text(entries[2], "updated"), "2027-01-05T00:00:00Z");
    assert_eq!(atom_text(feed, "updated"), "2027-01-20T00:00:00Z");
    assert_eq!(site_feed, read("feed.xml"));
    fs::remove_dir_all(root.join("site/studies")).unwrap();
    let read = rendered(root);
    assert_eq!(site_feed, read("feed.xml"));
    assert!(!root.join("out/research/feed.xml").exists());
}

#[test]
fn a_study_has_its_page_and_its_place() {
    let site = wheel();
    let read = rendered(site.path());
    for (file, held) in [
        (
            "research/index.html",
            r#"<h1>Research</h1>
               <a href="/research/wicks/">Wicks</a>
               No made-up book says where its wicks were cut.
               2027-01-20
               <a href="/research/lamp-list/">
               2027-01-10
               <a href="/research/lamp-oil/">
               2027-01-05"#,
        ),
        (
            "research/index.md",
            "## [Wicks](/research/wicks/index.md)
             [Where the made-up lamp list comes from](/research/lamp-list/index.md)
             [What the made-up lamps burn](/research/lamp-oil/index.md)",
        ),
        (
            "research/lamp-list/index.html",
            r#"<h1>Where the made-up lamp list comes from</h1>
               Published <time datetime="2027-01-10">2027-01-10</time> · About <a href="/wheel/hub/#pass-1-the-body">Pass 1 · The body</a>
               <a href="/library/made-book/#two">in its second part</a>
               <h2 id="lists">The two lists</h2>
               <a rel="prev" href="/research/wicks/">
               <a rel="up" href="/research/">Research</a>
               <a rel="next" href="/research/lamp-oil/">"#,
        ),
        (
            "research/lamp-list/index.md",
            "# Where the made-up lamp list comes from
             Published 2027-01-10 · About [Pass 1 · The body](/wheel/hub/index.md#pass-1-the-body)
             [in its second part](/library/made-book/index.md#two)
             ## The two lists {#lists}
             ← [Wicks](/research/wicks/index.md) · [Research](/research/index.md) · [What the made-up lamps burn](/research/lamp-oil/index.md) →",
        ),
        (
            "research/lamp-oil/index.html",
            r#"Published <time datetime="2027-01-05">2027-01-05</time> · About
               <p>Corrected <time datetime="2027-02-01">2027-02-01</time>: The oil was corrected.</p>"#,
        ),
        (
            "research/lamp-oil/index.md",
            "Published 2027-01-05 · About [Pass 1
             Corrected 2027-02-01: The oil was corrected.",
        ),
        (
            "wheel/hub/index.html",
            r#"<section class="pass" id="pass-1-the-body">
               Its source texts</a></p>
               <a href="/research/lamp-list/">Where the made-up lamp list comes from</a>
               <a href="/research/lamp-oil/">What the made-up lamps burn</a>
               Calcination"#,
        ),
        (
            "wheel/hub/index.md",
            "## Pass 1 · The body
             [Where the made-up lamp list comes from](/research/lamp-list/index.md)
             [What the made-up lamps burn](/research/lamp-oil/index.md)
             Calcination",
        ),
        (
            "research/index.html",
            r#"<a href="/research/" aria-current="page">Research</a>"#,
        ),
        (
            "search/index.html",
            r#"<a href="/research/">Research</a> lead to every page"#,
        ),
        (
            "statistics/index.html",
            "href=\"/research/\"\nhref=\"/research/lamp-list/\"",
        ),
        (
            "llms.txt",
            "/research/index.md
             /research/wicks/index.md
             /research/lamp-list/index.md
             /research/lamp-oil/index.md",
        ),
        (
            "sitemap.xml",
            "/research/</loc></url>
             /research/lamp-list/</loc><lastmod>2027-01-10</lastmod>
             /research/lamp-oil/</loc><lastmod>2027-02-01</lastmod>",
        ),
    ] {
        holds(file, &read(file), held);
    }
    let out = site.path().join("out");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    for held in [
        r#""path":"/research/""#,
        r#""path":"/research/lamp-list/""#,
        "Whether either maker had seen",
    ] {
        assert!(index.contains(held), "the search index holds no {held}");
    }
}

#[test]
fn corrections_appear_in_order_and_set_the_last_change_day() {
    let site = wheel();
    change(
        site.path(),
        "site/studies/lamp-oil.toml",
        "corrections = [{ day = 2027-02-01, changed = \"The oil was corrected.\" }]",
        "corrections = [\n  { day = 2027-02-02, changed = \"First *detail* corrected.\" },\n  { day = 2027-02-02, changed = \"Second detail corrected.\\n\" },\n]",
    );
    let read = rendered(site.path());
    holds(
        "research/lamp-oil/index.html",
        &read("research/lamp-oil/index.html"),
        r#"<p>Corrected <time datetime="2027-02-02">2027-02-02</time>: First <em>detail</em> corrected.</p>
           <p>Corrected <time datetime="2027-02-02">2027-02-02</time>: Second detail corrected.</p>"#,
    );
    holds(
        "research/lamp-oil/index.md",
        &read("research/lamp-oil/index.md"),
        "Corrected 2027-02-02: First *detail* corrected.

Corrected 2027-02-02: Second detail corrected.",
    );
    assert!(read("research/lamp-oil/index.md").contains("Second detail corrected.\n\n"));
    assert!(!read("research/lamp-oil/index.md").contains("Second detail corrected.\n\n\n"));
    assert!(read("sitemap.xml").contains("/research/lamp-oil/</loc><lastmod>2027-02-02</lastmod>"));
}

#[test]
fn a_site_with_no_study_leads_to_none() {
    let site = common::site();
    common::chords(site.path());
    let read = rendered(site.path());
    assert!(!site.path().join("out/research").exists());
    assert!(!site.path().join("out/research/feed.xml").exists());
    for file in [
        "index.html",
        "wheel/hub/index.html",
        "wheel/hub/index.md",
        "search/index.html",
        "statistics/index.html",
        "llms.txt",
        "sitemap.xml",
    ] {
        let page = read(file);
        assert!(!page.contains("/research/"), "{file}");
        assert!(!page.contains("research/feed.xml"), "{file}");
        assert!(!page.contains("Research · escapewheel.org"), "{file}");
    }
}

#[test]
fn a_file_that_is_no_study_is_refused() {
    for (old, new, why) in [
        ("title = ", "heading = ", "unknown field `heading`"),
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
            "Two made-up books",
            "## Books\n\nTwo made-up books",
            "open with a paragraph",
        ),
        (
            "## The two lists",
            "# The two lists",
            "headings begin at level 2",
        ),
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
fn hidden_unaccounted_study_file_is_refused_until_removed() {
    let site = wheel();
    let root = site.path();
    assert!(check(root).is_ok());

    let path = "site/studies/lamp-list/.unaccounted";
    write(root, path, "A stray file.\n");
    let problems = check(root).err().unwrap_or_default();
    assert!(
        problems.iter().any(|problem| problem.contains(path)),
        "unaccounted file was not reported: {problems:#?}"
    );

    fs::remove_file(root.join(path)).unwrap();
    assert!(check(root).is_ok());
}

#[test]
fn the_voice_reads_a_studys_title_and_text() {
    let site = wheel();
    let read: Vec<String> = texts(site.path()).into_iter().map(|t| t.at).collect();
    for at in [format!("{LIST}: title"), format!("{LIST}: text")] {
        assert!(read.contains(&at), "{at}");
    }
}

#[test]
fn invalid_corrections_are_refused() {
    for correction in [
        "{ day = 2027-01-04, changed = 'Early.' }",
        "{ day = 2027-02-01T12:00:00Z, changed = 'Timed.' }",
        "{ day = 2027-02-02, changed = 'Later.' }, { day = 2027-02-01, changed = 'Earlier.' }",
        "{ day = 2027-02-01, changed = ' ' }",
        "{ day = 2027-02-01, changed = \"First.\\n\\nSecond.\" }",
        "{ day = 2027-02-01, changed = '![image](image.png)' }",
        "{ day = 2027-02-01, changed = 'A note[^one].' }",
        "{ day = 2027-02-01, changed = 'A note[^sources].' }",
        "{ day = 2027-02-01, changed = '# Heading' }",
        "{ day = 2027-02-01, changed = '<b>Raw</b>' }",
        "{ day = 2027-02-01, changed = '[bad](javascript:alert)' }",
    ] {
        let site = wheel();
        change(
            site.path(),
            "site/studies/lamp-oil.toml",
            "corrections = [{ day = 2027-02-01, changed = \"The oil was corrected.\" }]",
            &format!("corrections = [{correction}]"),
        );
        change(
            site.path(),
            "site/studies/lamp-oil.toml",
            "Every made-up lamp burns the same oil, and the books differ only in the wick.",
            "Every made-up lamp burns the same oil, and the books differ only in the wick.\n\n[^sources]: A definition in the body.",
        );
        let problems = check(site.path()).err().unwrap_or_default();
        assert!(
            problems
                .iter()
                .any(|p| p.contains("site/studies/lamp-oil.toml: correction")),
            "accepted {correction}: {problems:?}"
        );
    }
}

#[test]
fn research_reads_notes_and_table_cells_in_outputs_and_search() {
    let site = wheel();
    change(
        site.path(),
        LIST,
        "No other record settles it.",
        "Noteword remains.\n\n| First | Second |\n| --- | --- |\n| \"quoted | cellword |",
    );
    let read = rendered(site.path());
    let page = read("research/lamp-list/index.html");
    assert!(page.contains("<table>"));
    assert!(page.contains("footnote-reference"));
    let list = read("research/index.html");
    assert!(list.contains("Two made-up books name"));
    let opening = "Two made-up books name the seven lamps, and no two places agree on which comes first. The Made Book lights the sill lamp in its second part.";
    assert!(page.contains(opening), "metadata lacks the plain opening");
    assert!(read("llms.txt").contains(opening));
    let out = site.path().join("out");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|line| line.contains("/research/lamp-list/"))
        .unwrap();
    assert!(record.contains("cellword"));
    assert!(record.contains("Noteword"));
    assert!(record.contains("books name"), "{record}");
    assert!(!record.contains("books 1"), "{record}");
    assert!(!record.contains("1 The names"), "{record}");
}

#[test]
fn offered_evidence_is_rendered_and_versioned_unchanged() {
    let site = wheel();
    let root = site.path();
    let read = rendered(root);
    let manifest: serde_json::Value = serde_json::from_str(&read(".site-assets.json")).unwrap();
    let html = read("research/lamp-list/index.html");
    let twin = read("research/lamp-list/index.md");
    for file in ["lamps.csv", "notes.txt", "lamp.png"] {
        let source = fs::read(root.join("site/studies/lamp-list").join(file)).unwrap();
        let key = format!("assets/research/lamp-list/{file}");
        let address = manifest[&key].as_str().unwrap();
        assert_eq!(fs::read(root.join("out").join(address)).unwrap(), source);
        assert_eq!(
            site::assets::hash_in_name(address),
            Some(&site::source::sha256(&source)[..12])
        );
        assert!(html.contains(&format!("/{address}")), "{file}");
        assert!(twin.contains(&format!("/{address}")), "{file}");
        if file == "notes.txt" {
            assert!(
                source
                    .windows(b"/assets/missing.css".len())
                    .any(|w| w == b"/assets/missing.css")
            );
        }
        if file == "lamp.png" {
            assert!(html.contains(&format!("src=\"/{address}\" alt=\"A made-up lamp\"")));
        }
    }
    assert!(html.contains("<div class=\"table-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Scrollable table\"><table>"));
    assert!(html.contains("</table>\n</div>"));
}

#[cfg(unix)]
#[test]
fn evidence_directory_symlink_is_never_followed() {
    use std::os::unix::fs::symlink;
    let site = wheel();
    let root = site.path();
    change(
        root,
        LIST,
        "No other record settles it.",
        "See [data](/assets/research/lamp-list/data.txt).",
    );
    write(root, "outside/data.txt", "must not be read");
    fs::remove_dir_all(root.join("site/studies/lamp-list")).unwrap();
    symlink(root.join("outside"), root.join("site/studies/lamp-list")).unwrap();
    let problems = check(root).err().unwrap();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("site/studies/lamp-list/data.txt")
                && p.contains("not a regular file")),
        "{problems:?}"
    );
}

#[test]
fn unaccounted_folders_are_rejected_and_removal_restores_check() {
    for folder in ["site/studies/orphan", "site/studies/lamp-list/nested"] {
        let site = wheel();
        fs::create_dir_all(site.path().join(folder)).unwrap();
        assert!(
            check(site.path())
                .err()
                .unwrap()
                .iter()
                .any(|p| p.contains(folder))
        );
        fs::remove_dir(site.path().join(folder)).unwrap();
        assert!(check(site.path()).is_ok());
    }
}

#[test]
fn png_extra_chunks_and_trailing_bytes_are_rejected() {
    for chunk in [false, true] {
        let site = wheel();
        let path = site.path().join("site/studies/lamp-list/lamp.png");
        if chunk {
            let mut encoder = png::Encoder::new(fs::File::create(&path).unwrap(), 1, 1);
            encoder
                .add_text_chunk("Author".to_owned(), "A name".to_owned())
                .unwrap();
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&[0])
                .unwrap();
        } else {
            let mut bytes = fs::read(&path).unwrap();
            bytes.extend_from_slice(b"trailing");
            fs::write(&path, bytes).unwrap();
        }
        let expected = if chunk {
            "its tEXt chunk"
        } else {
            "bytes after its end"
        };
        let problems = check(site.path()).err().unwrap();
        assert!(
            problems.iter().any(|p| p.contains(expected)),
            "{problems:?}"
        );
    }
}

#[test]
fn corrections_may_only_reference_text_offered_by_the_body() {
    for (url, accepted) in [
        ("/assets/research/lamp-list/notes.txt", true),
        ("/assets/research/lamp-list/other.txt", false),
        ("/assets/research/lamp-oil/notes.txt", false),
    ] {
        let site = wheel();
        change(
            site.path(),
            LIST,
            "published = 2027-01-10",
            &format!(
                "published = 2027-01-10\ncorrections = [{{ day = 2027-01-11, changed = '[Notes]({url}).' }}]"
            ),
        );
        assert_eq!(check(site.path()).is_ok(), accepted, "{url}");
    }
}

#[test]
fn nested_picture_checks_every_destination() {
    let site = wheel();
    change(
        site.path(),
        LIST,
        "No other record settles it.",
        "![![inner](/assets/research/lamp-list/lamp.png)](https://example.com/remote.png)",
    );
    let problems = check(site.path()).err().unwrap();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("https://example.com/remote.png")
                && p.contains("no picture evidence")),
        "{problems:?}"
    );
}

#[cfg(unix)]
#[test]
fn sibling_folder_requires_a_regular_validly_named_record() {
    use std::os::unix::fs::symlink;
    let site = wheel();
    let dir = site.path().join("site/studies");
    symlink("lamp-list.toml", dir.join("linked.toml")).unwrap();
    fs::create_dir(dir.join("linked")).unwrap();
    fs::copy(dir.join("lamp-list.toml"), dir.join("Bad.toml")).unwrap();
    fs::create_dir(dir.join("Bad")).unwrap();
    let (_, problems) = site::study::load(site.path());
    for path in ["site/studies/linked", "site/studies/Bad"] {
        assert!(
            problems.iter().any(|p| p.contains(&format!("{path}:"))),
            "{problems:?}"
        );
    }
}

#[test]
fn evidence_reference_errors_are_specific() {
    for (reference, file, bytes, expected) in [
        (
            "[x](/assets/research/lamp-list/missing.csv)",
            "",
            &b""[..],
            "evidence is missing",
        ),
        (
            "[x](/assets/research/lamp-oil/foreign.txt)",
            "site/studies/lamp-oil/foreign.txt",
            &b"foreign"[..],
            "no text evidence",
        ),
        (
            "[x](/assets/research/lamp-list/lamp.png)",
            "",
            &b""[..],
            "no text evidence",
        ),
        (
            "![x](/assets/research/lamp-list/notes.txt)",
            "",
            &b""[..],
            "no picture evidence",
        ),
        (
            "[x](/assets/research/lamp-list/Bad.txt)",
            "",
            &b""[..],
            "no text evidence",
        ),
        (
            "[x](/assets/research/lamp-list/notes.txt?x)",
            "",
            &b""[..],
            "no text evidence",
        ),
        (
            "[x](/assets/research/lamp-list/notes.txt#frag)",
            "",
            &b""[..],
            "no text evidence",
        ),
        (
            "![ ](/assets/research/lamp-list/lamp.png)",
            "",
            &b""[..],
            "has no description",
        ),
        (
            "![x](https://example.com/a.png)",
            "",
            &b""[..],
            "no picture evidence",
        ),
        (
            "[x](/assets/research/lamp-list/data.txt)",
            "site/studies/lamp-list/data.txt",
            &b"\xff"[..],
            "invalid utf-8",
        ),
        (
            "![x](/assets/research/lamp-list/data.png)",
            "site/studies/lamp-list/data.png",
            &b"bad"[..],
            "data.png: unexpected end of file",
        ),
    ] {
        let site = wheel();
        change(site.path(), LIST, "No other record settles it.", reference);
        if !file.is_empty() {
            let path = site.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        let (_, problems) = site::study::load(site.path());
        assert!(
            problems.iter().any(|p| p.contains(expected)),
            "{reference}: {problems:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn symlinked_research_paths_are_never_read() {
    use std::os::unix::fs::symlink;
    for target in ["missing", "notes.txt"] {
        let site = wheel();
        let path = site.path().join("site/studies/lamp-list/link.txt");
        symlink(target, &path).unwrap();
        let (_, problems) = site::study::load(site.path());
        assert!(
            problems.iter().any(|p| p.contains("lamp-list/link.txt")),
            "{problems:?}"
        );
    }
    let site = wheel();
    let dir = site.path().join("site/studies");
    fs::remove_file(dir.join("lamp-list.toml")).unwrap();
    symlink("lamp-oil.toml", dir.join("lamp-list.toml")).unwrap();
    assert!(
        !texts(site.path())
            .iter()
            .any(|t| t.at.starts_with("site/studies/lamp-list.toml"))
    );
    let (_, problems) = site::study::load(site.path());
    assert!(
        problems
            .iter()
            .any(|p| p.contains("site/studies/lamp-list.toml"))
    );
    let site = wheel();
    let dir = site.path().join("site/studies");
    fs::rename(&dir, site.path().join("saved-studies")).unwrap();
    symlink(site.path().join("saved-studies"), &dir).unwrap();
    let (records, problems) = site::study::load(site.path());
    assert!(
        records.is_empty() && problems.iter().any(|p| p.contains("site/studies")),
        "{problems:?}"
    );
    assert!(
        !texts(site.path())
            .iter()
            .any(|t| t.at.starts_with("site/studies/"))
    );
}

#[test]
fn invalid_root_entry_is_reported_once() {
    let site = wheel();
    write(site.path(), "site/studies/Bad.toml", "invalid");
    let (_, problems) = site::study::load(site.path());
    assert_eq!(
        problems
            .iter()
            .filter(|p| p.contains("site/studies/Bad.toml:"))
            .count(),
        1,
        "{problems:?}"
    );
}
