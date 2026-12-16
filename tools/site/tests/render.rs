//! `site render`, with cards drawn as made-up files.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use common::{FakeCards, entry, hash, site};
use site::render::{Mode, render, weigh};
use site::source::sha256;

/// The repository's id on the forge, and where the forge serves its files'
/// bytes, as the site's settings give it.
const RID: &str = "rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6";
const RAW: &str = "https://seed.weforge.build/raw/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/head";

fn rendered(root: &Path, out: &Path, preview: bool) {
    render(
        root,
        out,
        &Mode {
            preview,
            cards: &FakeCards,
        },
    )
    .unwrap();
}

/// The card a page names, as its address and the made-up file drawn there.
/// The card is named by its bytes, as `card-<hash>.png`.
fn card_of(out: &Path, page: &str) -> (String, String) {
    let html = fs::read_to_string(out.join(page)).unwrap();
    let tag = "<meta property=\"og:image\" content=\"https://escapewheel.org";
    let at = html.find(tag).unwrap() + tag.len();
    let address = html[at..].split('"').next().unwrap().to_owned();
    let name = address.rsplit('/').next().unwrap();
    let hash = name
        .strip_prefix("card-")
        .unwrap()
        .strip_suffix(".png")
        .unwrap();
    assert!(
        hash.len() == 12 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "{address}"
    );
    let drawn = fs::read_to_string(out.join(address.trim_start_matches('/'))).unwrap();
    assert_eq!(hash, &sha256(drawn.as_bytes())[..12], "{address}");
    (address, drawn)
}

fn files(dir: &Path, base: &Path, found: &mut Vec<(String, Vec<u8>)>) {
    let mut items: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|i| i.unwrap().path())
        .collect();
    items.sort();
    for p in items {
        if p.is_dir() {
            files(&p, base, found);
        } else {
            found.push((
                p.strip_prefix(base).unwrap().display().to_string(),
                fs::read(&p).unwrap(),
            ));
        }
    }
}

#[test]
fn the_philosophy_pages_block_of_lines_is_set_line_by_line() {
    let s = site();
    let out = s.path().join("out");
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\nFirst line.\\\nSecond line.\n\nLast.\n",
    );
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    assert!(
        home.contains("<p class=\"lines\"><span class=\"line\">First line.</span><br />\n<span class=\"line\">Second line.</span></p>"),
        "{home}"
    );
    assert!(home.contains("<p>Last.</p>"), "{home}");
    let twin = fs::read_to_string(out.join("philosophy/index.md")).unwrap();
    assert!(twin.contains("First line.\\\nSecond line."), "{twin}");
}

#[test]
fn an_empty_site_renders() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    for rel in [
        "index.html",
        "colophon/index.html",
        "feed.xml",
        "assets/site.css",
        "assets/face.js",
        "assets/wff_web.js",
    ] {
        assert!(common::asset(&out, rel).is_file(), "{rel}");
    }
    assert!(card_of(&out, "index.html").1.starts_with("Home"));
    assert!(!out.join("card.png").exists(), "a card keeps only its name");
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    // The directory of the zones stands on the Wheel's own page, which the
    // navigation names.
    let wheel = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(wheel.contains("<h2 class=\"zone-head\"><a href=\"/wheel/hub/\">"));
    for part in [
        "<header class=\"part-head wheel-head\"><div class=\"part-label\">The five domains</div><h1>The Wheel</h1></header>\n<figure class=\"wheel-figure\">",
        "<a href=\"/wheel/\" aria-current=\"page\">The Wheel</a>",
        "<title>The Wheel · escapewheel.org</title>",
    ] {
        assert!(wheel.contains(part), "{part:?} in {wheel}");
    }
    for part in [
        // A site with no door's copy has its name, and the way to the Wheel.
        "<main id=\"main\">\n<h1 class=\"label\">escapewheel.org</h1>\n<p><a href=\"/wheel/\">The Wheel</a></p>\n\n</main>",
        "<meta property=\"og:type\" content=\"website\">",
        "<nav aria-label=\"Site\"><a href=\"/wheel/\">The Wheel</a><a href=\"/glossary/\">Glossary</a><a href=\"/statistics/\">Statistics</a><a href=\"/search/\">Search</a></nav>",
        "<title>escapewheel.org · a horological grimoire</title>",
        // The description tells a stranger what is inside, and does not
        // repeat the title.
        "<meta name=\"description\" content=\"A sequence of watch faces, each holding one innate and timeless state: the strength of a tiger, wu wei, the stillness of equanimity. Every face is drawn live from its own code.\">",
        "<meta property=\"og:description\" content=\"A sequence of watch faces, each holding one innate and timeless state: the strength of a tiger, wu wei, the stillness of equanimity. Every face is drawn live from its own code.\">",
        // What the site is stands apart from its name, so that a narrow
        // screen can set it on a line of its own, without the point between.
        "<a class=\"site\" href=\"/\">escapewheel.org <span class=\"what\"><span class=\"sep\">· </span>a horological grimoire</span></a>",
        // The small mark as a tab's icon, as an .ico for a browser that
        // reads no SVG, and as a home screen's icon.
        "<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"32x32\">\n<link rel=\"icon\" href=\"/assets/mark-small.svg\" type=\"image/svg+xml\">\n<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">",
        "<p>Notes from the escapement</p>",
    ] {
        assert!(
            home.contains(&common::versioned(&out, part)),
            "{part:?} in {home}"
        );
    }
    assert!(!home.contains("<section class=\"lead\">"), "{home}");
    // The essay the home page once opened with opens the Philosophy page,
    // with its figure.
    let philosophy = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    assert!(
        philosophy.contains("<article class=\"philosophy\">\n<h1>Philosophy</h1>\n<section class=\"lead\">\n<div class=\"genesis\">"),
        "{philosophy}"
    );
    assert!(common::asset(&out, "assets/mark-small.svg").is_file());
    // The two images are the design system's own, byte for byte: a 32 px
    // .ico that holds one PNG, and a 180 px PNG.
    let kept = |name: &str| fs::read(common::repo().join("design").join(name)).unwrap();
    let ico = fs::read(out.join("favicon.ico")).unwrap();
    assert_eq!(ico, kept("favicon.ico"));
    assert_eq!(ico[..8], [0, 0, 1, 0, 1, 0, 32, 32]);
    assert_eq!(ico[22..30], *b"\x89PNG\r\n\x1a\n");
    let touch = fs::read(out.join("apple-touch-icon.png")).unwrap();
    assert_eq!(touch, kept("apple-touch-icon.png"));
    assert_eq!(touch[..8], *b"\x89PNG\r\n\x1a\n");
    // Its width and height, in the PNG's header.
    assert_eq!(touch[16..24], [0, 0, 0, 180, 0, 0, 0, 180]);
    let colophon = fs::read_to_string(out.join("colophon/index.html")).unwrap();
    assert!(colophon.contains("<article class=\"colophon\">\n<h1>Colophon</h1>"));
    assert!(colophon.contains(
        "<meta name=\"description\" content=\"How each face is kept as Watch Face Format code, and drawn live from it.\">"
    ));
    // The footer marks the page one is on; the header does not carry the
    // Colophon, which the footer's Site group holds.
    assert_eq!(colophon.matches("aria-current=\"page\"").count(), 1);
    assert!(
        colophon.contains("/tree/site/wheel\">site/wheel/ in the repository</a>"),
        "{colophon}"
    );
    assert!(!colophon.contains("docs/wheel"), "{colophon}");
    let twin = fs::read_to_string(out.join("colophon/index.md")).unwrap();
    assert!(twin.contains("[site/wheel/ in the repository]("), "{twin}");
    assert!(!twin.contains("docs/wheel"), "{twin}");
    assert_eq!(twin.matches("Colophon\n").count(), 1, "{twin}");
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    for part in [
        "<a href=\"/wheel/\" aria-current=\"true\">The Wheel</a>",
        "<a href=\"/wheel/hub/\" aria-current=\"page\">The Hub</a>",
        "<meta name=\"description\" content=\"Clearing and ignition\">",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }
    // The method and the glossary are described by what they hold, and
    // nothing is described by how or when a face is made.
    let method = fs::read_to_string(out.join("method/index.html")).unwrap();
    assert!(
        method.contains("<meta name=\"description\" content=\"How the Wheel makes a sigil in two operations, renders it in a face and a song, and gives each working its cognitive instructions.\">"),
        "{method}"
    );
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(
        glossary.contains("<meta name=\"description\" content=\"The Wheel&#39;s technical vocabulary, with its sources in the traditions.\">"),
        "{glossary}"
    );
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    for line in [
        "/index.md): the latest working and ways into the collection\n",
        "/wheel/index.md): a map of the Wheel's five domains, each leading to its page of stations and faces\n",
        "/method/index.md): the rule, the two operations, Spare Direct, and the letter wheel, with cognitive instructions beside the two renderings\n",
        "/philosophy/index.md): Chora, Zoe, and the Braid, the Wheel's five domains, and magic as technique\n",
        "/glossary/index.md): the technical vocabulary, with its sources in the traditions\n",
        "/colophon/index.md): how the faces are kept and drawn\n",
        "/install/index.md): how a face reaches a watch, and each face's package\n",
    ] {
        assert!(llms.contains(line), "{line:?} in {llms}");
    }
    // With no entry the Installation page is its copy alone: it lists no
    // package, and says nothing of every package.
    let install = fs::read_to_string(out.join("install/index.html")).unwrap();
    assert!(
        install.contains("<article class=\"colophon install\">\n<h1>Installation</h1>\n<p>"),
        "{install}"
    );
    assert!(!install.contains("Every package"), "{install}");
    assert_eq!(
        fs::read_to_string(out.join("install/index.md")).unwrap(),
        format!(
            "# Installation\n\n{}",
            fs::read_to_string(s.path().join("site/copy/install.md")).unwrap()
        )
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(feed.contains("<updated>2026-11-25T00:00:00Z</updated>"));
    assert!(!out.join("design").exists());
}

#[test]
fn a_quarter_shares_its_line_and_cites_a_seed_beside_its_bookmark() {
    let s = site();
    common::write(
        s.path(),
        "site/wheel/1-east.toml",
        r#"label = "Quarter I"
name = "East"
element = "Air"
hour = "Dawn"
theme = "Lucidity"
line = "Sound coming into focus."

[[seed]]
name = "Raphael"
line = "Air: precision."
source = { cite = "Liber O, IV", url = "https://example.org/liber-o#iv" }
"#,
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let html = fs::read_to_string(out.join("wheel/east/index.html")).unwrap();
    let twin = fs::read_to_string(out.join("wheel/east/index.md")).unwrap();
    let guide = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert!(html.contains("name=\"description\" content=\"Sound coming into focus.\""));
    assert!(html.contains("id=\"raphael\""));
    assert!(
        html.contains(
            "Air: precision. (<a href=\"https://example.org/liber-o#iv\">Liber O, IV</a>)"
        )
    );
    assert!(twin.contains("<a id=\"raphael\"></a>**Raphael**: Air: precision. ([Liber O, IV](<https://example.org/liber-o#iv>))"));
    assert!(guide.contains("wheel/east/index.md): Sound coming into focus."));
}

/// The Wheel as the sources have it: the Hub at the center and four
/// Quarters round it. The home page draws them as one dial, with a tick for
/// each of the Hub's workings and a lozenge for each anchor seed, and names
/// each under it; a Quarter's page gives its aspect, its seeds and the
/// layers, and says that its passes are still to be worked out.
#[test]
fn the_wheel_is_five_domains_drawn_as_one_dial() {
    let s = site();
    let telling = "site/wheel/1-east.md";
    fs::copy(common::repo().join(telling), s.path().join(telling)).unwrap();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let figure = home
        .split("<figure class=\"wheel-figure\">")
        .nth(1)
        .and_then(|f| f.split("</figure>").next())
        .unwrap();
    // No entry is published here, so no working is made and no hand stands.
    // The key, under the dial, holds one tick and one lozenge of its own.
    assert_eq!(
        figure.matches("<line class=\"tick\"").count(),
        59,
        "{figure}"
    );
    assert_eq!(figure.matches("class=\"tick made\"").count(), 0);
    assert_eq!(figure.matches("<path class=\"seed\"").count(), 16);
    assert_eq!(figure.matches("class=\"hand\"").count(), 0);
    // The course crosses out to the ring and back in, and no arrow leads
    // from the last Quarter into the first.
    assert_eq!(figure.matches("class=\"handoff\"").count(), 2);
    assert_eq!(figure.matches("class=\"bound\"").count(), 3);
    for part in [
        "role=\"group\" aria-label=\"The Wheel&#39;s five domains: The Hub; Quarter I · East; Quarter II · South; Quarter III · West; Quarter IV · North\"",
        "<a class=\"center\" href=\"/wheel/hub/\">",
        "<a href=\"/wheel/east/\">",
        ">Quarter I</text>",
        ">East</text>",
        ">Air · Dawn</text>",
        ">Earth · Midnight</text>",
        // The key names the marks the figure holds, and no other.
        "<span>A station still to come</span>",
        "<span>An anchor seed</span>",
    ] {
        assert!(figure.contains(part), "{part:?} in {figure}");
    }
    assert!(!figure.contains("A station with a face"), "{figure}");
    assert!(!figure.contains("Where the Wheel stands"), "{figure}");
    // The figure holds no color of its own: the stylesheet inks it.
    for ink in ["fill=", "stroke=", "style=", "=\"#"] {
        assert!(!figure.contains(ink), "{ink:?} in {figure}");
    }
    for part in [
        "<h2 class=\"zone-head\"><a href=\"/wheel/east/\"><span class=\"zone-kicker\">Quarter I · Air · Dawn</span><span class=\"zone-name\">East</span><span class=\"zone-arrow\" aria-hidden=\"true\">→</span></a></h2>\n<p class=\"theme\">Lucidity, craft, and discernment</p>\n<ul class=\"seeds\"><li><span class=\"seed-mark\" aria-hidden=\"true\"></span><a href=\"/wheel/east/#raphael\">Raphael</a></li>",
        // Each domain's name is a heading that leads to its page.
        "<h2 class=\"zone-head\"><a href=\"/wheel/hub/\"><span class=\"zone-kicker\">The Hub · Spirit</span>",
    ] {
        assert!(home.contains(part), "{part:?} in {home}");
    }
    // The directory sets no pass of the Hub: its page does.
    for part in ["Pass 8", "The bridge", "class=\"ledger", "strand-head"] {
        assert!(!home.contains(part), "{part:?} in {home}");
    }
    let east = fs::read_to_string(out.join("wheel/east/index.html")).unwrap();
    for part in [
        "<title>Quarter I · East · escapewheel.org</title>",
        "<header class=\"part-head\"><div class=\"part-label\">Quarter I · Air · Dawn</div><h1>East</h1>\n<p class=\"theme\">Lucidity, craft, and discernment</p></header>",
        "<div class=\"telling\">\n<p>In the first light, the outlines come back.",
        "<section class=\"seeds-of\">\n<h2 class=\"label\">Anchor seeds</h2>",
        "id=\"raphael\"",
        "Air: precision. (<a href=\"https://keepsilence.org/the-equinox/1.2/liber-o_low.pdf#page=10\">Placement in Liber O, IV</a>)",
        "id=\"sarasvati\"",
        "Rig Veda 1.3.10–12</a>)",
        "<section class=\"layers-of\">\n<h2 class=\"label\">The four layers</h2>",
        "<p class=\"pending\"><a class=\"term\" href=\"/glossary/#pass\">Its passes</a> are worked out when the Wheel reaches it.</p>\n<ol class=\"layers\">\n<li><div class=\"what\"><span class=\"name\">Somatic and material</span>",
        "<a rel=\"prev\" href=\"/wheel/hub/\"><span class=\"dir\">←</span> The Hub</a><a rel=\"up\" href=\"/wheel/\">The Wheel</a><a rel=\"next\" href=\"/wheel/south/\">Quarter II <span class=\"dir\">→</span></a>",
    ] {
        assert!(east.contains(part), "{part:?} in {east}");
    }
    let twin = fs::read_to_string(out.join("wheel/east/index.md")).unwrap();
    assert!(twin.starts_with(
        "# Quarter I · East\n\nAir · Dawn. Lucidity, craft, and discernment\n\nIn the first light"
    ));
    assert!(
        twin.contains("## Anchor seeds\n\n- <a id=\"raphael\"></a>**Raphael**: Air: precision.")
    );
    assert!(twin.contains(
        "<a id=\"sarasvati\"></a>**Sarasvatī**: The thought that finds its voice in song."
    ));
    assert!(twin.contains("\n## The four layers\n"));
    assert!(
        twin.contains("\nIts passes are worked out when the Wheel reaches it.\n\n1. **Somatic and material**: The element"),
        "{twin}"
    );
    // The Hub is the center: it has no seeds, and the layers are not its.
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        !hub.contains("layers-of") && !hub.contains("seeds-of"),
        "{hub}"
    );
    assert!(
        hub.contains("<div class=\"part-label\">The Hub · Spirit</div>"),
        "{hub}"
    );
    // The Pantheons' addresses are gone.
    for gone in ["daoist", "hermetic", "tantric", "brahmaviharas"] {
        assert!(!out.join("wheel").join(gone).exists(), "{gone}");
    }
    let home_twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    for part in [
        "\n## The five domains\n\n- [The Hub · The vessel and the engine](/wheel/hub/index.md): Spirit. Clearing and ignition\n",
        "- [Quarter IV · North](/wheel/north/index.md): Earth · Midnight. Structure, containment, and grounded stillness\n  - Anchor seeds: Pu; Uriel; Gaṇeśa; Upekkhā\n",
    ] {
        assert!(home_twin.contains(part), "{part:?} in {home_twin}");
    }
}

/// A Quarter that is reached: its first pass is written out, in the Hub's
/// form, and one working of it is made. Its page sets the pass as a ledger
/// under its seeds and the layers, and no longer says its passes are to
/// come; the map sets the pass so too, though it is the Quarter's only
/// group; and the dial gives the Quarter a track of its own in place of its
/// seeds' lozenges, with the hand on its made working.
#[test]
fn a_quarter_with_a_pass_shows_it_as_the_hub_shows_its_own() {
    let s = site();
    common::parts(
        s.path(),
        &[
            (
                "0-hub",
                "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"T\"\n[[set]]\ngroup = \"The apex\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"Banishing\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set]]\ngroup = \"The apex\"\nheading = \"Charging\"\n[[set.station]]\nname = \"Strength\"\nseq = 1\nfaces = [\"panthera\"]\n",
                "Told.\n",
            ),
            (
                "1-east",
                "label = \"Quarter I\"\nname = \"East\"\nelement = \"Air\"\nhour = \"Dawn\"\ntheme = \"T\"\n[[seed]]\nname = \"Raphael\"\n[[set]]\ngroup = \"Pass 1 · Breath\"\nheading = \"Clearing, by hush\"\n[[set.station]]\nname = \"Hush\"\nseq = 2\nfaces = [\"meniscus\"]\n[[set]]\ngroup = \"Pass 1 · Breath\"\nheading = \"Charging, by draw\"\n[[set.station]]\nname = \"Draw\"\nseq = 3\n",
                "",
            ),
        ],
    );
    common::write(
        s.path(),
        "site/wheel/layers.toml",
        "title = \"The layers\"\npending = \"Still to come.\"\n[[layer]]\nname = \"One\"\nline = \"First.\"\n",
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::unkept_entry(s.path(), 2, "meniscus", "Meniscus");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let east = fs::read_to_string(out.join("wheel/east/index.html")).unwrap();
    for part in [
        // Its seeds stay, and the layers; the pass follows them.
        "<li id=\"raphael\"><span class=\"seed-mark\" aria-hidden=\"true\"></span>",
        "<section class=\"layers-of\">\n<h2 class=\"label\">The layers</h2>\n<ol class=\"layers\">",
        "<section class=\"pass\" id=\"pass-1-breath\">\n<h2 class=\"group\">Pass 1 · Breath</h2>\n<div class=\"ledger\">\n<h3 class=\"strand-head a\"><span class=\"breath a\" aria-hidden=\"true\"></span><a class=\"term\" href=\"/glossary/#clearing\">Clearing</a>, by hush</h3>",
        "<li class=\"turn a made\" id=\"hush\"><span class=\"breath a\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 2</span> <span class=\"name\">Hush</span><span class=\"strand-of\">Clearing, by hush</span></div>",
        "<li class=\"turn b\" id=\"draw\"><span class=\"breath b\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"name\">Draw</span><span class=\"soon\">Coming soon</span><span class=\"strand-of\">Charging, by draw</span></div></div></li>",
    ] {
        assert!(east.contains(part), "{part:?} in {east}");
    }
    assert!(!east.contains("Still to come."), "{east}");
    let twin = fs::read_to_string(out.join("wheel/east/index.md")).unwrap();
    assert!(
        twin.contains("\n## The layers\n\n1. **One**: First.\n\n## Pass 1 · Breath\n\n- № 2 **Hush** (Clearing, by hush): [Meniscus](/entries/2-meniscus/index.md)\n- № 3 **Draw** (Charging, by draw)\n"),
        "{twin}"
    );
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The Wheel's page sets no pass: the Quarter's cell says where the
    // Wheel stands in it, with its pass, and leads to its page, which holds
    // the pass and the mark of what is coming.
    assert!(
        home.contains("<p class=\"standing\">Standing at <a href=\"/wheel/east/#hush\">№ 2 Hush</a> · <a href=\"/wheel/east/#pass-1-breath\">Pass 1 · Breath</a></p>"),
        "{home}"
    );
    for part in ["class=\"ledger", "#draw", "Coming soon", "group-name"] {
        assert!(!home.contains(part), "{part:?} in {home}");
    }
    let figure = home
        .split("<figure class=\"wheel-figure\">")
        .nth(1)
        .and_then(|f| f.split("</figure>").next())
        .unwrap();
    // Three workings made, the dial's ticks and the key's one; one still to
    // come, and the key's; no lozenge, since the one Quarter has its track.
    assert_eq!(figure.matches("class=\"tick made\"").count(), 4, "{figure}");
    assert_eq!(
        figure.matches("<line class=\"tick\"").count(),
        2,
        "{figure}"
    );
    assert_eq!(figure.matches("class=\"seed\"").count(), 0, "{figure}");
    assert!(
        figure.contains("Where the Wheel stands: <a href=\"/wheel/east/#hush\">№ 2 Hush</a>, in Quarter I · Pass 1 · <a href=\"/entries/2-meniscus/\">Meniscus</a>"),
        "{figure}"
    );
    let home_twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    assert!(
        home_twin.contains(
            "- [Quarter I · East](/wheel/east/index.md): Air · Dawn. T\n  - Anchor seeds: Raphael\n"
        ),
        "{home_twin}"
    );
}

#[test]
fn renders_byte_for_byte_alike() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let (a, b) = (s.path().join("a"), s.path().join("b"));
    rendered(s.path(), &a, false);
    rendered(s.path(), &b, false);
    let (mut fa, mut fb) = (Vec::new(), Vec::new());
    files(&a, &a, &mut fa);
    files(&b, &b, &mut fb);
    assert!(!fa.is_empty());
    assert_eq!(fa, fb);
}

#[test]
fn an_entrys_page_loads_no_script_to_open_a_disclosure() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(s.path(), "entries/0-salt-and-void/function.md", "First.\n");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(!page.contains("unfold.js"), "{page}");
    assert!(
        !common::asset(&out, "assets/unfold.js").exists(),
        "no page loads it, so the render writes none"
    );
}

#[test]
fn an_entry_page_carries_its_facts_links_and_sections() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(s.path(), "entries/0-salt-and-void/function.md", "First.\n");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let h = hash(s.path(), "salt-and-void");
    for part in [
        "<title>№ 0 Banishing · Salt &amp; Void · escapewheel.org</title>",
        "<meta name=\"description\" content=\"The clearing of the vessel and the dissolving of its residue. The zero point from which every subsequent form proceeds, and to which the Wheel returns.\">",
        "<meta property=\"og:type\" content=\"article\">\n<meta property=\"article:published_time\" content=\"2026-11-26\">",
        "<a class=\"skip\" href=\"#main\">Skip to the text</a>",
        "<main id=\"main\">",
        "<nav aria-label=\"Site\"><a href=\"/wheel/\" aria-current=\"true\">The Wheel</a><a href=\"/glossary/\">Glossary</a><a href=\"/statistics/\">Statistics</a><a href=\"/search/\">Search</a></nav>",
        // The feed is found from the head, and named in the footer.
        "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"escapewheel.org\" href=\"/feed.xml\">",
        "<a class=\"feed\" href=\"/feed.xml\" type=\"application/atom+xml\"><svg ",
        "</svg>Feed</a>",
        "<nav class=\"foot-path\" aria-label=\"Site map\"><section aria-labelledby=\"foot-wheel\"><h2 id=\"foot-wheel\">Wheel</h2><ul><li><a href=\"/wheel/\" aria-current=\"true\">The Wheel</a></li><li><a href=\"/wheel/hub/\" aria-current=\"true\">The Hub</a></li><li><a href=\"/wheel/east/\">Quarter I</a></li>",
        "<link rel=\"icon\" href=\"/assets/mark-small.svg\" type=\"image/svg+xml\">",
        "<link rel=\"canonical\" href=\"https://escapewheel.org/entries/0-salt-and-void/\">",
        "data-face=\"/faces/salt-and-void/\"",
        // The control of the face's two forms names both, and starts active.
        "<div class=\"forms\" role=\"group\" aria-label=\"Form\" hidden><button type=\"button\" data-form=\"active\" aria-pressed=\"true\">Active</button><button type=\"button\" data-form=\"ambient\" aria-pressed=\"false\">Ambient</button></div>",
        "<dt>Code</dt><dd><a href=\"/faces/salt-and-void/watchface.xml\">watchface.xml</a>",
        "<div class=\"published\">Published <time datetime=\"2026-11-26\">2026-11-26</time></div>",
        // A section's heading is its own anchor, with a quiet link to itself.
        "<section class=\"section\" aria-labelledby=\"function\"><h2 class=\"label\" id=\"function\">Function and role <a class=\"anchor\" href=\"#function\" aria-label=\"Link to Function and role\">#</a></h2>",
        "<h2 class=\"label\" id=\"formulation\">Formulation <a class=\"anchor\" href=\"#formulation\" aria-label=\"Link to Formulation\">#</a></h2>",
        "<dt><a class=\"term\" href=\"/glossary/#prayer\">Prayer</a></dt>",
        "in the <a class=\"term\" href=\"/glossary/#escape-wheel\">Escape Wheel</a></dd>",
        "https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/tree/faces/salt-and-void",
        &format!(
            "https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/tree/wheel/{h}.xml"
        ),
    ] {
        assert!(page.contains(&common::versioned(&out, part)), "{part:?}");
    }
    // The face stands without a caption, and the code's link carries its
    // lineage: the page says neither that it is drawn live nor by what. Its
    // description, which a share shows away from the page, may.
    let body = &page[page.find("<body").unwrap()..];
    for gone in ["dial-note", "drawn live", "Drawn by", "Always-on"] {
        assert!(!body.contains(gone), "{gone:?} in {body}");
    }
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(!twin.contains("Drawn by"), "{twin}");
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        !home.contains("class=\"forms\"") && !home.contains("dial-note"),
        "a small face has no control and no caption: {home}"
    );
    // The colophon keeps its own account of how the faces are drawn.
    let colophon = fs::read_to_string(out.join("colophon/index.html")).unwrap();
    assert!(
        colophon.contains("<dt>Drawn by</dt><dd>wff_web at "),
        "{colophon}"
    );
    let head = page.find("<header class=\"entry-head\">").unwrap();
    let dial = page.find("data-face=").unwrap();
    assert!(head < dial, "the head comes before the face");
    assert!(
        !page.contains("class=\"contents\"") && !page.contains("aria-label=\"Sections\""),
        "the head does not list the sections its headings name: {page}"
    );
    let function = page.find("Function and role").unwrap();
    let formulation = page.find("id=\"formulation\"").unwrap();
    assert!(function < formulation, "sections keep their fixed order");
    assert!(
        !page.contains("Morphology"),
        "a section with no file leaves no gap"
    );
    assert!(!page.contains("Worn") && !page.contains("class=\"worn\""));
    assert_eq!(
        page.matches("<time ").count(),
        1,
        "the page carries one date, the day published"
    );
    // The card draws the face on the day its entry was published.
    let (address, card) = card_of(&out, "entries/0-salt-and-void/index.html");
    assert!(
        address.starts_with("/entries/0-salt-and-void/card-"),
        "{address}"
    );
    assert!(card.contains("instant: \"2026-11-26T10:09:15Z\""), "{card}");
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(feed.contains("<updated>2026-11-26T00:00:00Z</updated>"));
}

#[test]
fn a_card_that_changes_takes_a_new_address_and_its_page_keeps_its_own() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let a = s.path().join("a");
    rendered(s.path(), &a, false);
    common::write(
        s.path(),
        "entries/0-salt-and-void/entry.toml",
        "number = 0\nname = \"Salt & Void\"\nface = \"salt-and-void\"\nline = \"A quiet moment.\"\npublished = 2026-11-25\n",
    );
    let b = s.path().join("b");
    rendered(s.path(), &b, false);

    let entry = "entries/0-salt-and-void/index.html";
    let (before, _) = card_of(&a, entry);
    let (after, drawn) = card_of(&b, entry);
    assert!(
        drawn.contains("instant: \"2026-11-25T10:09:15Z\""),
        "{drawn}"
    );
    assert_ne!(before, after, "the changed card has a new address");
    assert!(!b.join(before.trim_start_matches('/')).exists());
    let other = "entries/1-panthera/index.html";
    assert_eq!(
        card_of(&a, other).0,
        card_of(&b, other).0,
        "an entry's card, unchanged, keeps its address"
    );
    assert_eq!(
        card_of(&a, "index.html").0,
        card_of(&b, "index.html").0,
        "the home card, unchanged, keeps its address"
    );
    assert_ne!(card_of(&b, "index.html").0, after);
    let page = fs::read_to_string(b.join(entry)).unwrap();
    for part in [
        "<meta property=\"og:url\" content=\"https://escapewheel.org/entries/0-salt-and-void/\">",
        "<link rel=\"canonical\" href=\"https://escapewheel.org/entries/0-salt-and-void/\">",
        &format!("<meta property=\"og:image\" content=\"https://escapewheel.org{after}\">"),
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    // Every page that shows the home card names it at its one address.
    let home = card_of(&b, "index.html").0;
    for other in [
        "colophon/index.html",
        "glossary/index.html",
        "search/index.html",
        "404.html",
    ] {
        assert_eq!(card_of(&b, other).0, home, "{other}");
    }
}

#[test]
fn the_home_card_carries_the_doors_heading_or_first_paragraph() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "site/copy/door.md",
        "# Welcome to the Escape Wheel\n\n[The Wheel](/wheel/)\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "index.html");
    assert!(
        card.contains("Home { hook: \"Welcome to the Escape Wheel\" }"),
        "{card}"
    );
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains("<meta property=\"og:image:alt\" content=\"The mark of escapewheel.org, an escape wheel, in a watch dial on a dark ground, over the words “Welcome to the Escape Wheel” and the site&#39;s name\">"),
        "{home}"
    );

    // A door that opens on a paragraph gives that paragraph.
    common::write(
        s.path(),
        "site/copy/door.md",
        "Door opening.\n\n## Later\n\n[The Wheel](/wheel/)\n",
    );
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "index.html");
    assert!(card.contains("Home { hook: \"Door opening.\" }"), "{card}");

    // With no door the site's description supplies the hook.
    fs::remove_file(s.path().join("site/copy/door.md")).unwrap();
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "index.html");
    assert!(
        card.contains("Home { hook: \"A horological grimoire\" }"),
        "{card}"
    );
}

#[test]
fn the_home_card_names_the_copy_that_has_no_first_paragraph() {
    let s = site();
    common::write(
        s.path(),
        "site/copy/door.md",
        "---\n\n- [The Wheel](/wheel/)\n",
    );
    let problems = render(
        s.path(),
        &s.path().join("out"),
        &Mode {
            preview: false,
            cards: &FakeCards,
        },
    )
    .unwrap_err();
    assert_eq!(
        problems,
        vec![
            "site/copy/door.md: its heading, or its first paragraph, is the home card's words, and it has neither"
                .to_owned()
        ]
    );
}

#[test]
fn an_entrys_share_keeps_its_meaning_outside_the_site() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/entry.toml",
        "number = 0\nname = \"Salt & Void\"\nface = \"salt-and-void\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\ntags = [\"lineage:chaos-magic\", \"lineage:spare\", \"condition:mental-noise\", \"state:vacuity\", \"condition:rumination\", \"state:clarity\", \"condition:stagnation\", \"condition:obsession\"]\n",
    );
    common::write(
        s.path(),
        "entries/0-salt-and-void/formulation.md",
        "> THIS MY WISH A BANISHING *DEEP* AND TRUE\n\nThe statement of intent is verbless.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    for part in [
        // The page's own title keeps the site's numbering; the share does
        // without it.
        "<title>№ 0 Banishing · Salt &amp; Void · escapewheel.org</title>",
        // The shared title names what the face is for, its first state.
        "<meta property=\"og:title\" content=\"Salt &amp; Void, a horological sigil for vacuity\">",
        // The description is the working's own line, as the page gives it.
        "<meta property=\"og:description\" content=\"The clearing of the vessel and the dissolving of its residue. The zero point from which every subsequent form proceeds, and to which the Wheel returns.\">",
        "<meta name=\"description\" content=\"The clearing of the vessel and the dissolving of its residue. The zero point from which every subsequent form proceeds, and to which the Wheel returns.\">",
        // The alt text names only the face and its name: no statement of
        // intent stands beside a sigil in a feed.
        "<meta property=\"og:image:alt\" content=\"The watch face Salt &amp; Void on a dark ground, over its name\">",
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    assert!(!page.contains("THIS MY WISH A BANISHING DEEP AND TRUE”"));
    // The card names the working's lineage and operation, as its set's sign
    // gives them.
    let (_, card) = card_of(&out, "entries/0-salt-and-void/index.html");
    assert!(card.contains("sign: Some(\"Spare · Banishing\")"), "{card}");
    assert!(!card.contains("THIS MY WISH"), "{card}");

    // With no sign in its set, the set's heading names the tradition, or
    // else the entry's first lineage.
    let hub = fs::read_to_string(s.path().join("site/wheel/0-hub.toml")).unwrap();
    let unsigned: String = hub
        .lines()
        .filter(|l| !l.starts_with("sign = "))
        .map(|l| format!("{l}\n"))
        .collect();
    common::write(s.path(), "site/wheel/0-hub.toml", &unsigned);
    let out = s.path().join("out2");
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "entries/0-salt-and-void/index.html");
    assert!(
        card.contains("sign: Some(\"Chaos magic · Banishing\")"),
        "{card}"
    );
}

#[test]
fn a_face_serves_only_what_drawing_it_needs() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let served = out.join("faces/salt-and-void");
    assert!(served.join("watchface.xml").is_file());
    assert!(!served.join("assets/drawable/preview.png").exists());
    let map = fs::read_to_string(served.join("resources.json")).unwrap();
    assert!(!map.contains("preview"));
    assert!(
        !out.join("faces/panthera").exists(),
        "a face with no entry is not served"
    );
}

#[test]
fn a_kept_face_has_a_page_of_its_own() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("faces/salt-and-void/index.html")).unwrap();
    for part in [
        "<html lang=\"en\" class=\"theme-dark alone\">",
        "<title>№ 0 Banishing · Salt &amp; Void · escapewheel.org</title>",
        "<meta name=\"description\" content=\"Salt &amp; Void, alone and live, drawn from its code.\">",
        "<link rel=\"canonical\" href=\"https://escapewheel.org/entries/0-salt-and-void/\">",
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"/entries/0-salt-and-void/index.md\">",
        "<meta name=\"robots\" content=\"noindex\">",
        "<meta name=\"theme-color\" content=\"#000000\">",
        "<main class=\"alone\">",
        "</main>",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    assert_eq!(
        page.matches("<canvas data-face=\"/faces/salt-and-void/\"")
            .count(),
        1
    );
    assert!(!page.contains("well-large"), "{page}");
    // The one <h1> holds the entry's number and name, as a link to it.
    assert_eq!(page.matches("<h1").count(), 1, "{page}");
    let h1 = &page[page.find("<h1").unwrap()..page.find("</h1>").unwrap()];
    assert!(
        h1.contains("<a href=\"/entries/0-salt-and-void/\"><span class=\"number\">№ 0</span> Banishing · Salt &amp; Void</a>"),
        "{h1}"
    );
    // Inside the well, after the dial, stands the line: the name, the forms'
    // control, and the Full screen key, hidden until the script shows it.
    let at = |part: &str| {
        page.find(part)
            .unwrap_or_else(|| panic!("{part:?} in {page}"))
    };
    assert!(
        at("<div class=\"well\">") < at("<div class=\"dial\">")
            && at("<div class=\"dial\">") < at("<div class=\"alone-line\">")
            && at("<div class=\"alone-line\">") < at("<h1 class=\"alone-name\">")
            && at("<h1 class=\"alone-name\">") < at("<div class=\"forms\"")
            && at("<div class=\"forms\"")
                < at("<button type=\"button\" class=\"full\" hidden>Full screen</button>")
            && at("<button type=\"button\" class=\"full\" hidden>Full screen</button>")
                < at("</main>")
    );
    // It is shared under its entry's title, and with its entry's card.
    let entry_page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let og_title = |html: &str| {
        let at = html.find("<meta property=\"og:title\"").unwrap();
        html[at..at + html[at..].find('>').unwrap()].to_string()
    };
    assert_eq!(og_title(&page), og_title(&entry_page));
    assert!(og_title(&page).contains("a horological sigil"), "{page}");
    let (card, _) = card_of(&out, "faces/salt-and-void/index.html");
    assert_eq!(card, card_of(&out, "entries/0-salt-and-void/index.html").0);
    // It has no frame.
    for part in ["<header", "<footer", "<nav"] {
        assert!(!page.contains(part), "{part:?} in {page}");
    }
    // The face's own files are as before.
    let served = out.join("faces/salt-and-void");
    assert!(served.join("watchface.xml").is_file());
    assert!(served.join("resources.json").is_file());
}

#[test]
fn a_face_without_a_kept_code_has_no_page() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Clearing\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set.station]]\nname = \"Melting\"\nseq = 1\nfaces = [\"meniscus\"]\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::unkept_entry(s.path(), 1, "meniscus", "Meniscus");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    assert!(out.join("faces/salt-and-void/index.html").is_file());
    assert!(!out.join("faces/meniscus").exists());
}

#[test]
fn the_faces_page_is_in_no_index() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    assert!(out.join("faces/salt-and-void/index.html").is_file());
    for file in ["sitemap.xml", "llms.txt", "assets/search.json"] {
        let text = fs::read_to_string(common::asset(&out, file)).unwrap();
        assert!(!text.contains("/faces/"), "{file}: {text}");
    }
    assert!(!out.join("faces/salt-and-void/index.md").exists());
}

#[test]
fn an_entry_names_its_faces_address_as_typed() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    // The row stands after Code, the origin as a reader types it.
    assert!(
        page.contains(
            " in the repository</dd>\n<dt>Full screen</dt><dd><a href=\"/faces/salt-and-void/\">escapewheel.org/faces/salt-and-void/</a></dd>\n<dt>"
        ),
        "{page}"
    );
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(
        twin.contains(
            " in the repository\n- Full screen: [escapewheel.org/faces/salt-and-void/](/faces/salt-and-void/)\n- Prayer: "
        ),
        "{twin}"
    );
}

#[test]
fn the_preview_adds_the_specimen_and_draws_no_cards() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    assert!(out.join("design/index.html").is_file());
    let specimen = fs::read_to_string(out.join("design/index.html")).unwrap();
    assert!(
        specimen.contains("<nav class=\"section chord\""),
        "{specimen}"
    );
    assert!(out.join("faces/panthera/resources.json").is_file());
    assert!(!out.join("card.png").exists());
    // Its pages name each card at the path it would be drawn at.
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains("<meta property=\"og:image\" content=\"https://escapewheel.org/card.png\">"),
        "{home}"
    );
    assert!(out.join("favicon.ico").is_file() && out.join("apple-touch-icon.png").is_file());
}

#[test]
fn the_specimen_shows_the_named_statement_and_no_disclosure() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let specimen = fs::read_to_string(out.join("design/index.html")).unwrap();
    // The specimen shows the statement's section and the current reading
    // order, before the standfirst and published date.
    let at = |needle: &str| {
        specimen
            .find(needle)
            .unwrap_or_else(|| panic!("the specimen lacks {needle:?}: {specimen}"))
    };
    let standfirst = at("class=\"standfirst\"");
    let statement = at("<blockquote class=\"statement\">");
    let published = at("class=\"published\"");
    assert!(
        at("id=\"statement-of-intent\"") < statement
            && statement < standfirst
            && standfirst < published,
        "the statement's heading and quotation precede the standfirst and date"
    );
    // Nothing on the site is folded, so the specimen shows no disclosure.
    assert!(
        !specimen.contains("<details"),
        "the specimen shows a disclosure: {specimen}"
    );
}

#[test]
fn the_specimen_shows_the_song_and_the_morphologys_lists_open() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let specimen = fs::read_to_string(out.join("design/index.html")).unwrap();
    // The art stands as an entry's page sets it: a dial with the song's
    // block under it, with the fixture's title and no audio file.
    let block = specimen
        .find("<section class=\"song\" aria-label=\"Song\">")
        .unwrap_or_else(|| panic!("the specimen lacks the song's block: {specimen}"));
    let art = &specimen[..block];
    let art = &art[art
        .rfind("<div class=\"entry-face\"")
        .expect("the art's container")..];
    assert!(art.contains("<div class=\"well well-large\">"), "{art}");
    let song = &specimen[block..];
    let song = &song[..song.find("</section>").expect("the song's block ends")];
    assert!(
        song.contains("<h2 class=\"song-title\" id=\"song\">A made-up song <a class=\"anchor\" href=\"#song\" aria-label=\"Link to the song\">#</a></h2>"),
        "{song}"
    );
    assert!(
        song.contains("<audio controls preload=\"none\" aria-label=\"A made-up song\"></audio>"),
        "the specimen names no audio file: {song}"
    );
    assert!(!song.contains("class=\"lyrics\""), "{song}");
    // The specimen shows the art, the lyrics in a section of their own,
    // the chord with its own heading, and the metadata with its lists and key.
    assert_in_order(
        &specimen,
        &[
            "<div class=\"entry-face\"",
            "<section class=\"song\" aria-label=\"Song\">",
            "<section class=\"section\" aria-labelledby=\"lyrics\"",
            "<h2 class=\"label\" id=\"lyrics\">Lyrics ",
            "<div class=\"lyrics\">",
            "<blockquote class=\"instructions\">",
            "<nav class=\"section chord\" aria-labelledby=\"chord\"><h2 class=\"label\" id=\"chord\">Chord ",
            "<section class=\"section\" aria-labelledby=\"metadata\"><h2 class=\"label\" id=\"metadata\">Metadata ",
            "<dl class=\"data\">",
            "<dl class=\"tags\" aria-label=\"Tags\">",
            "<p class=\"share\">",
        ],
    );
    assert!(
        !specimen.contains("<details") && !specimen.contains("<summary"),
        "{specimen}"
    );
    // The Morphology shows both makings' lists open, as the list under
    // "Symbolic Reduction" is. The lists are judged inside the Morphology's
    // section alone.
    let at = specimen
        .find("<h2 class=\"label\">Morphology</h2>")
        .unwrap_or_else(|| panic!("the specimen lacks the Morphology: {specimen}"));
    let morphology = &specimen[at..];
    let morphology = &morphology[..morphology
        .find("</section>")
        .expect("the Morphology's section ends")];
    assert!(
        !morphology.contains("<details") && !morphology.contains("<summary"),
        "{morphology}"
    );
    for making in ["Horological Transmutation", "Sonic Transmutation"] {
        assert!(
            morphology.contains(&format!("<li>{making}\n<ul>\n<li>")),
            "the {making}'s list is not open: {morphology}"
        );
    }
}

#[test]
fn refuses_a_directory_it_did_not_make() {
    let s = site();
    let out = s.path().join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("keep.txt"), "mine").unwrap();
    let err = render(
        s.path(),
        &out,
        &Mode {
            preview: false,
            cards: &FakeCards,
        },
    )
    .unwrap_err();
    assert!(
        err[0].contains("holds files site render did not make"),
        "{err:?}"
    );
    assert!(out.join("keep.txt").exists());
    fs::remove_file(out.join("keep.txt")).unwrap();
    rendered(s.path(), &out, false);
    rendered(s.path(), &out, false);
}

#[test]
fn a_source_problem_stops_the_render() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    fs::write(s.path().join("wheel/manifest"), "").unwrap();
    let out = s.path().join("out");
    assert!(
        render(
            s.path(),
            &out,
            &Mode {
                preview: false,
                cards: &FakeCards
            }
        )
        .is_err()
    );
    assert!(!out.exists());
}

#[test]
fn the_path_runs_from_the_map_to_the_method() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);

    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    for part in [
        "<h2 class=\"zone-head\"><a href=\"/wheel/hub/\">",
        "<h2 class=\"zone-head\"><a href=\"/wheel/far/\">",
    ] {
        assert!(home.contains(part), "home: {part:?}");
    }
    // The directory holds no station and no face: each zone's page does.
    for part in [
        "data-face=\"/faces/salt-and-void/\"",
        "#strength\"",
        "#water\"",
        "map-face",
    ] {
        assert!(!home.contains(part), "home: {part:?}");
    }
    // The figure's key names where the Wheel stands: the station, number
    // first, of the last face made, its place, and the face.
    assert!(
        home.contains("<span>Where the Wheel stands: <a href=\"/wheel/hub/#clearing\">№ 0 Clearing</a>, in The Hub · The apex · <a href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a></span>"),
        "{home}"
    );
    // And so does its zone, once, with the station's pass.
    assert!(
        home.contains("<p class=\"standing\">Standing at <a href=\"/wheel/hub/#clearing\">№ 0 Clearing</a> · <a href=\"/wheel/hub/#the-apex\">The apex</a></p>"),
        "{home}"
    );
    assert_eq!(home.matches("class=\"standing\"").count(), 1, "{home}");
    assert_eq!(home.matches("class=\"tick made\"").count(), 2, "{home}");
    assert_eq!(home.matches("<line class=\"hand\"").count(), 2, "{home}");
    assert!(
        home.contains("<nav class=\"foot-path\" aria-label=\"Site map\"><section aria-labelledby=\"foot-wheel\"><h2 id=\"foot-wheel\">Wheel</h2><ul><li><a href=\"/wheel/\" aria-current=\"page\">The Wheel</a></li>"),
        "the footer repeats the header and maps the pages: {home}"
    );
    assert!(
        !home.contains("data-face=\"/faces/panthera/\""),
        "no face without an entry"
    );

    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    for part in [
        "<h1>The vessel</h1>",
        "The hub's telling.",
        "<section class=\"pass\" id=\"the-apex\">\n<h2 class=\"group\">The apex</h2>",
        "data-face=\"/faces/salt-and-void/\"",
        "<li class=\"station made\" id=\"clearing\"><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 0</span> <span class=\"name\">Clearing</span></div>",
        "<a class=\"face-link\" href=\"/entries/0-salt-and-void/\" tabindex=\"-1\" aria-hidden=\"true\"><div class=\"well\">",
        "<a class=\"face-name\" href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a>",
        "A made-up line.",
        "<li class=\"station\" id=\"strength\"><div class=\"what\"><div class=\"station-head\"><span class=\"name\">Strength</span><span class=\"soon\">Coming soon</span></div>",
        "<nav class=\"path-nav\" aria-label=\"The path\"><span></span><a rel=\"up\" href=\"/wheel/\">The Wheel</a><a rel=\"next\" href=\"/wheel/far/\">Quarter I <span class=\"dir\">→</span></a></nav>",
    ] {
        assert!(hub.contains(part), "hub: {part:?}");
    }
    let far = fs::read_to_string(out.join("wheel/far/index.html")).unwrap();
    assert!(
        far.contains(
            "<nav class=\"path-nav\" aria-label=\"The path\"><a rel=\"prev\" href=\"/wheel/hub/\"><span class=\"dir\">←</span> The Hub</a><a rel=\"up\" href=\"/wheel/\">The Wheel</a><a rel=\"next\" href=\"/method/\">The method <span class=\"dir\">→</span></a></nav>"
        ),
        "{far}"
    );
    assert!(
        far.contains("<h2 class=\"label\">Stations</h2>\n<ol class=\"stations\">"),
        "{far}"
    );
    let hub_twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        hub_twin.ends_with("\n[The Wheel](/wheel/index.md) · [Quarter I](/wheel/far/index.md) →\n"),
        "{hub_twin}"
    );
    let far_twin = fs::read_to_string(out.join("wheel/far/index.md")).unwrap();
    assert!(
        far_twin.ends_with(
            "\n← [The Hub](/wheel/hub/index.md) · [The Wheel](/wheel/index.md) · [The method](/method/index.md) →\n"
        ),
        "{far_twin}"
    );
    assert!(
        !far.contains("class=\"strand\"") && !far.contains("class=\"passes\""),
        "a part with one set has no strands and no index"
    );

    let method = fs::read_to_string(out.join("method/index.html")).unwrap();
    assert!(method.contains("<h1>The method</h1>"));
    assert!(
        method.contains("<li><a href=\"/method/\" aria-current=\"page\">The method</a></li><li><a href=\"/philosophy/\">Philosophy</a></li>"),
        "the footer marks the method on its own page: {method}"
    );
    assert!(
        method.contains("<nav class=\"path-nav\" aria-label=\"The path\"><a rel=\"prev\" href=\"/wheel/far/\"><span class=\"dir\">←</span> Quarter I</a><a rel=\"up\" href=\"/wheel/\">The Wheel</a><span></span></nav>"),
        "the method leads back into the Wheel: {method}"
    );
    let method_twin = fs::read_to_string(out.join("method/index.md")).unwrap();
    assert!(
        method_twin
            .ends_with("\n← [Quarter I](/wheel/far/index.md) · [The Wheel](/wheel/index.md)\n"),
        "{method_twin}"
    );
    for page in ["index.html", "colophon/index.html", "wheel/hub/index.html"] {
        let html = fs::read_to_string(out.join(page)).unwrap();
        let nav = &html[html.find("<nav aria-label=\"Site\">").unwrap()..];
        let nav = &nav[..nav.find("</nav>").unwrap()];
        assert!(
            !nav.contains("/method/"),
            "{page}: the navigation does not name the method"
        );
    }

    let entry = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    for part in [
        "<nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#the-apex\">The apex</a></nav>",
        "<div class=\"station-id\"><span class=\"number\">№ 0</span> · <a href=\"/wheel/hub/#clearing\">Clearing</a></div>",
        "<p class=\"standfirst\">A made-up line.</p>",
        "<nav class=\"path-nav\" aria-label=\"The path\"><span></span><a rel=\"up\" href=\"/wheel/hub/#clearing\">The Hub · The apex</a><span></span></nav>",
    ] {
        assert!(entry.contains(part), "{part:?} in {entry}");
    }
}

#[test]
fn the_site_serves_no_rule_of_its_voice() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::fact(
        s.path(),
        "0-salt-and-void",
        "tags = [\"condition:made-up\"]",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);

    assert!(!out.join("voice.md").exists());
    assert!(!out.join("voice-passages.md").exists());
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert!(!llms.contains("voice"), "{llms}");

    let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
    assert!(!sitemap.contains("voice"), "{sitemap}");
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    for record in index.as_array().unwrap() {
        assert!(
            !record["path"].as_str().unwrap().contains("voice"),
            "{record}"
        );
    }
    assert!(!out.join("voice").exists());
    assert!(!out.join("voice-passages").exists());
    // The made-up site keeps its voice reference under craft/, as the
    // repository does, and the rendering holds nothing of that directory.
    assert!(s.path().join(site::check::REFERENCE).is_file());
    assert!(!out.join("craft").exists());
    let mut output = Vec::new();
    files(&out, &out, &mut output);
    for (path, bytes) in output {
        if path.ends_with(".html") {
            let page = String::from_utf8(bytes).unwrap();
            assert!(!page.contains("voice.md"), "{path}");
            assert!(!page.contains("voice-passages.md"), "{path}");
        }
    }
    assert!(!site::check::written_at_top("voice.md"));
    assert!(!site::check::written_at_top("voice-passages.md"));
}

#[test]
fn every_page_has_a_markdown_twin_and_llms_txt_lists_them() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(s.path(), "entries/0-salt-and-void/function.md", "First.\n");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    for page in [
        "",
        "wheel/",
        "colophon/",
        "method/",
        "philosophy/",
        "wheel/hub/",
        "wheel/far/",
        "entries/0-salt-and-void/",
    ] {
        let html = fs::read_to_string(out.join(format!("{page}index.html"))).unwrap();
        assert!(
            html.contains(&format!(
                "<link rel=\"alternate\" type=\"text/markdown\" href=\"/{page}index.md\">"
            )),
            "{page}"
        );
        assert!(out.join(format!("{page}index.md")).is_file(), "{page}");
    }
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    for part in [
        "# Salt & Void\n",
        "# Salt & Void\n\nA made-up line.\n\n- Place: [The Hub](/wheel/hub/index.md) / The apex / № 0 Clearing\n- Published: 2026-11-26\n- Code: ",
        "## Function and role\n\nFirst.\n",
        "> A statement\n",
    ] {
        assert!(twin.contains(part), "{part:?} in {twin}");
    }
    let hub = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        hub.contains(
            "- № 0 **Clearing**: [Salt & Void](/entries/0-salt-and-void/index.md) — A made-up line."
        ),
        "{hub}"
    );
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    // Its summary is the site's own line, as the home page's description.
    let settings = fs::read_to_string(s.path().join("site/site.toml")).unwrap();
    let line = settings
        .lines()
        .find_map(|l| l.strip_prefix("description = \""))
        .and_then(|l| l.strip_suffix('"'))
        .unwrap();
    assert!(
        llms.starts_with(&format!(
            "# escapewheel.org\n\n> {line}. Each link below is a page's Markdown twin.\n"
        )),
        "{llms}"
    );
    let hub_at = llms
        .find("(https://escapewheel.org/wheel/hub/index.md)")
        .unwrap();
    let far_at = llms
        .find("(https://escapewheel.org/wheel/far/index.md)")
        .unwrap();
    let method_at = llms
        .find("(https://escapewheel.org/method/index.md)")
        .unwrap();
    let philosophy_at = llms
        .find("(https://escapewheel.org/philosophy/index.md)")
        .unwrap();
    assert!(
        hub_at < far_at && far_at < method_at && method_at < philosophy_at,
        "the path's order"
    );
    assert!(
        llms.contains("- [Welcome](https://escapewheel.org/index.md): the latest working and ways into the collection\n- [The Wheel](https://escapewheel.org/wheel/index.md): a map of the Wheel's two domains, each leading to its page of stations and faces\n"),
        "{llms}"
    );
    assert!(
        llms.contains("- [№ 0 Clearing · Salt & Void](https://escapewheel.org/entries/0-salt-and-void/index.md): A quiet moment.\n"),
        "{llms}"
    );
    assert!(llms.contains("- [Feed](https://escapewheel.org/feed.xml): "));
    assert!(
        llms.ends_with(&common::versioned(&out, "- [Search index](https://escapewheel.org/assets/search.json): the path, title, and text of the pages and the glossary's terms, and each entry's tags, as JSON\n")),
        "{llms}"
    );
    let home = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    // The heading counts the domains the sources hold, and the twin says in
    // words what the page's figure shows: where the Wheel stands.
    assert!(
        home.starts_with("# The Wheel\n\n## The two domains\n\nThe Wheel stands at № 0 **Clearing**, in The Hub · The apex: [Salt & Void](/entries/0-salt-and-void/index.md).\n\n- [The Hub · The vessel]"),
        "{home}"
    );
}

/// Agents are first-class visitors (the operator's decision of
/// 2026-12-02): an entry's twin carries every section it holds, each
/// under its label, whole, whatever the page folds.
#[test]
fn an_entrys_twin_holds_every_section_it_holds() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for (file, _) in site::source::SECTIONS {
        common::write(
            s.path(),
            &format!("entries/0-salt-and-void/{file}"),
            &format!("The {file} section's first line.\n\nIts second paragraph, of {file}.\n"),
        );
    }
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    for (file, label) in site::source::SECTIONS {
        assert!(
            twin.contains(&format!("\n## {label}\n")),
            "{label} is a heading: {twin}"
        );
        for line in [
            format!("The {file} section's first line."),
            format!("Its second paragraph, of {file}."),
        ] {
            assert!(twin.contains(&line), "{line} is in the twin: {twin}");
        }
    }
}

#[test]
fn the_feed_says_what_each_entry_is_and_keeps_one_days_entries_in_order() {
    let s = site();
    braided(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    for part in [
        "<title>escapewheel.org</title>\n<subtitle>A horological grimoire</subtitle>",
        "<updated>2026-11-26T00:00:03Z</updated>\n<author>",
        "<entry>\n<title>№ 1 Intake · Panthera</title>\n<id>https://escapewheel.org/entries/1-panthera/</id>\n<link rel=\"alternate\" href=\"https://escapewheel.org/entries/1-panthera/\"/>\n<link rel=\"alternate\" type=\"text/markdown\" href=\"https://escapewheel.org/entries/1-panthera/index.md\"/>\n<published>2026-11-26T00:00:01Z</published>\n<updated>2026-11-26T00:00:01Z</updated>\n<category term=\"The Hub\"/>\n<summary>The Hub, Pass 1 · The body: Intake.</summary>\n<content type=\"html\">&lt;h2&gt;Formulation&lt;/h2&gt;\n&lt;p&gt;Made up for the tests.&lt;/p&gt;\n&lt;blockquote&gt;\n&lt;p&gt;A statement&lt;/p&gt;\n&lt;/blockquote&gt;\n</content>\n</entry>",
    ] {
        assert!(feed.contains(part), "{part:?} in {feed}");
    }
}

#[test]
fn the_feed_carries_each_entrys_sections_in_full() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "The zero point & [its place](/wheel/hub/#clearing), [here](#formulation).\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(
        feed.contains(
            "<summary>The Hub, The apex: Clearing. A made-up line.</summary>\n<content type=\"html\">&lt;h2&gt;Function and role&lt;/h2&gt;\n&lt;p&gt;The &lt;a href=&quot;https://escapewheel.org/glossary/#zero-point&quot;&gt;zero point&lt;/a&gt; &amp;amp; "
        ),
        "{feed}"
    );
    // The feed is well-formed, and a reader that unescapes its content has
    // the entry's sections, the formulation among them, with every link
    // leading back to the site by its whole address.
    let doc = roxmltree::Document::parse(&feed).unwrap();
    let content: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name(("http://www.w3.org/2005/Atom", "content")))
        .map(|n| n.text().unwrap())
        .collect();
    assert_eq!(
        content,
        [
            "<h2>Function and role</h2>\n<p>The <a href=\"https://escapewheel.org/glossary/#zero-point\">zero point</a> &amp; <a href=\"https://escapewheel.org/wheel/hub/#clearing\">its place</a>, <a href=\"https://escapewheel.org/entries/0-salt-and-void/#formulation\">here</a>.</p>\n<h2>Formulation</h2>\n<p>Made up for the tests.</p>\n<blockquote>\n<p>A statement</p>\n</blockquote>\n"
        ]
    );
    // The glossary's locators are the pages' own, not the feed's.
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert_eq!(
        glossary
            .matches("href=\"/entries/0-salt-and-void/\"")
            .count(),
        1
    );
}

#[test]
fn a_missing_page_leads_back_to_the_map_and_crawlers_have_a_sitemap() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let missing = fs::read_to_string(out.join("404.html")).unwrap();
    for part in [
        "<h1>Not here</h1>",
        "<meta name=\"robots\" content=\"noindex\">",
        "<h2 class=\"zone-head\"><a href=\"/wheel/hub/\">",
    ] {
        assert!(missing.contains(part), "{part:?} in {missing}");
    }
    // The host serves this one file for a missing address at any depth, so
    // each address in it is given from the site's root, or whole, or is a
    // place on the page itself.
    for attr in [" href=\"", " src=\"", " data-face=\""] {
        for rest in missing.split(attr).skip(1) {
            let url = rest.split('"').next().unwrap();
            assert!(
                url.starts_with('/') || url.starts_with("https://") || url.starts_with('#'),
                "{url} in {missing}"
            );
        }
    }
    assert!(!out.join("404.md").exists());
    let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
    assert_eq!(
        sitemap,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<url><loc>https://escapewheel.org/</loc></url>\n<url><loc>https://escapewheel.org/wheel/</loc></url>\n<url><loc>https://escapewheel.org/wheel/hub/</loc></url>\n<url><loc>https://escapewheel.org/wheel/far/</loc></url>\n<url><loc>https://escapewheel.org/method/</loc></url>\n<url><loc>https://escapewheel.org/philosophy/</loc></url>\n<url><loc>https://escapewheel.org/entries/0-salt-and-void/</loc><lastmod>2026-11-26</lastmod></url>\n<url><loc>https://escapewheel.org/glossary/</loc></url>\n<url><loc>https://escapewheel.org/colophon/</loc></url>\n<url><loc>https://escapewheel.org/install/</loc></url>\n<url><loc>https://escapewheel.org/approaches/</loc></url>\n<url><loc>https://escapewheel.org/statistics/</loc></url>\n</urlset>\n"
    );
}

#[test]
fn robots_txt_admits_every_crawler_and_names_the_sitemap() {
    let s = site();
    let out = s.path().join("out");
    for preview in [false, true] {
        rendered(s.path(), &out, preview);
        assert_eq!(
            fs::read_to_string(out.join("robots.txt")).unwrap(),
            "User-agent: *\nAllow: /\n\nSitemap: https://escapewheel.org/sitemap.xml\n"
        );
        assert!(out.join("sitemap.xml").is_file());
    }
}

#[test]
fn the_glossary_is_linked_from_each_terms_first_use() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "The zero point of the Hub, and the Hub again.\n\n> THE Hub IN A QUOTE\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    for part in [
        "<h1>Glossary</h1>",
        "<dt id=\"zero-point\"><a href=\"#zero-point\">Zero point</a></dt>",
        "<dt id=\"hub\"><a href=\"#hub\">Hub</a></dt><dd><p>The first part, the Hub, and its <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>.</p>\n<p class=\"locators\"><a href=",
        "<nav class=\"letters\" aria-label=\"Letters\"><a href=\"#hub\">H</a><a href=\"#zero-point\">Z</a></nav>",
        "<dd><p>Where the <a class=\"term\" href=\"/glossary/#hub\">Hub</a> begins",
    ] {
        assert!(glossary.contains(part), "{part:?} in {glossary}");
    }
    assert!(
        glossary.find("id=\"hub\"").unwrap() < glossary.find("id=\"zero-point\"").unwrap(),
        "terms are in alphabetical order"
    );
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(
        page.contains("<p>The <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a> of the <a class=\"term\" href=\"/glossary/#hub\">Hub</a>, and the Hub again.</p>"),
        "{page}"
    );
    assert!(
        page.contains("<p>THE Hub IN A QUOTE</p>"),
        "a block quote stays bare"
    );
    let nav_at = page.find("<nav aria-label=\"Site\">").unwrap();
    assert!(page[nav_at..].contains("<a href=\"/glossary/\">Glossary</a>"));
    assert!(out.join("glossary/index.md").is_file());
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(
        twin.contains("The zero point of the Hub"),
        "a twin is not linked"
    );
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert!(llms.contains("(https://escapewheel.org/glossary/index.md)"));
}

#[test]
fn a_term_links_once_on_a_page_and_in_each_definition() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[set]]\ngroup = \"The apex\"\n\n[[set.station]]\nname = \"Clearing\"\nseq = 0\nline = \"Back to the Hub.\"\nfaces = [\"salt-and-void\"]\n",
            "The Hub's telling, of the Hub.\n",
        )],
    );
    common::glossary(
        s.path(),
        &format!(
            "{}\n[[term]]\nname = \"Quarter\"\nforms = [\"Quarter\"]\ndefinition = \"A part beside the Hub.\"\nown = true\n",
            common::TWO_TERMS
        ),
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "The Hub, and the Hub again.\n",
    );
    common::write(
        s.path(),
        "entries/0-salt-and-void/synthesis.md",
        "The Hub, at its zero point.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let hub = "<a class=\"term\" href=\"/glossary/#hub\">";
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    // The page takes the Hub once, at the standfirst above the sections.
    assert_eq!(page.matches(hub).count(), 1, "{page}");
    assert!(
        page.contains(&format!(
            "<p class=\"standfirst\">Back to the {hub}Hub</a>.</p>"
        )),
        "the standfirst, above the sections, takes the link: {page}"
    );
    assert!(
        page.contains("<p>The Hub, and the Hub again.</p>"),
        "{page}"
    );
    assert!(
        page.contains("<p>The Hub, at its <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>.</p>"),
        "the synthesis links only the term not used above: {page}"
    );
    let domain = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert_eq!(domain.matches(hub).count(), 1, "{domain}");
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(
        glossary
            .contains("<dd><p>Where the <a class=\"term\" href=\"/glossary/#hub\">Hub</a> begins"),
        "a definition links on its own: {glossary}"
    );
    assert!(
        glossary.contains(&format!("<dd><p>A part beside the {hub}Hub</a>.</p>")),
        "and so does each other definition: {glossary}"
    );
}

#[test]
fn the_morphologys_lists_stand_open() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/crafting.md",
        "The name.\n\n- Symbolic Reduction\n  - Clauses: A B.\n- Horological Transmutation\n  - Palette and material: black (#000000).\n  - Kinetic choreography: a turn.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let crafting = section_of(&page, "crafting");
    assert!(
        crafting.contains("<li>Symbolic Reduction\n<ul>\n<li>Clauses: A B.</li>"),
        "the reduction stands open in a plain list: {crafting}"
    );
    assert!(
        crafting.contains("<li>Horological Transmutation\n<ul>\n<li>Palette and material: black (#000000).</li>\n<li>Kinetic choreography: a turn.</li>"),
        "the transmutation stands open in a plain list: {crafting}"
    );
    for marker in ["<details", "<summary"] {
        assert!(
            !crafting.contains(marker),
            "{marker} is in the Morphology: {crafting}"
        );
    }
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(!feed.contains("details"), "the feed keeps the record open");
}

#[test]
fn a_sections_label_links_to_its_term_where_the_glossary_has_one() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(
        s.path(),
        &format!(
            "{}\n[[term]]\nname = \"Morphology\"\nforms = [\"Morphology\"]\ndefinition = \"A face's form.\"\nown = true\n",
            common::TWO_TERMS
        ),
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/crafting.md",
        "Made up.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    for part in [
        "<h2 class=\"label\" id=\"crafting\"><a class=\"term\" href=\"/glossary/#morphology\">Morphology</a> <a class=\"anchor\" href=\"#crafting\" aria-label=\"Link to Morphology\">#</a></h2>",
        "<h2 class=\"label\" id=\"formulation\">Formulation <a class=\"anchor\" href=\"#formulation\" aria-label=\"Link to Formulation\">#</a></h2>",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    let at = glossary.find("<dt id=\"morphology\">").unwrap();
    assert!(
        glossary[at..].contains("<p class=\"locators\"><a href=\"/entries/0-salt-and-void/\">"),
        "the label's use is among the term's locators: {glossary}"
    );
}

#[test]
fn an_entry_links_the_workings_and_faces_it_names_but_not_its_own() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::write(
        s.path(),
        "entries/1-panthera/reflections.md",
        "Panthera, Strength, follows Salt & Void and Clearing at the Hub.\n\nWater, and Salt & Void again.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/1-panthera/index.html")).unwrap();
    assert!(
        page.contains(
            "<p>Panthera, Strength, follows <a class=\"term\" href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a> and <a class=\"term\" href=\"/wheel/hub/#clearing\">Clearing</a> at the <a class=\"term\" href=\"/glossary/#hub\">Hub</a>.</p>\n<p><a class=\"term\" href=\"/wheel/far/#water\">Water</a>, and Salt &amp; Void again.</p>"
        ),
        "{page}"
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(
        feed.contains(
            "&lt;a href=&quot;https://escapewheel.org/wheel/far/#water&quot;&gt;Water&lt;/a&gt;"
        ),
        "{feed}"
    );
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    let at = glossary.find("<dt id=\"hub\">").unwrap();
    assert!(
        glossary[at..].contains("<a href=\"/entries/1-panthera/\">"),
        "the entry's use of a term is among its locators: {glossary}"
    );
}

#[test]
fn a_transliterated_name_keeps_a_plain_anchor_and_its_place_in_the_alphabet() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Suññatā\"\nseq = 0\n[[set.station]]\nname = \"Fanāʼ\"\nseq = 1\n[[set.station]]\nname = \"Gaṇeśa\"\nseq = 2\n",
            "Told of the vāyus.\n",
        )],
    );
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Verbless\"\nforms = [\"verbless\"]\ndefinition = \"Without a verb.\"\nown = true\n\n[[term]]\nname = \"Vāyus\"\nforms = [\"vāyus\"]\ndefinition = \"The winds.\"\nown = true\n\n[[term]]\nname = \"Taḥliya\"\nforms = [\"taḥliya\"]\ndefinition = \"Adorning.\"\nown = true\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    for part in [
        "id=\"sunnata\"",
        "id=\"fana\"",
        "id=\"ganesa\"",
        "<a class=\"term\" href=\"/glossary/#vayus\">vāyus</a>",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(
        glossary.contains("<dt id=\"tahliya\"><a href=\"#tahliya\">Taḥliya</a></dt>"),
        "{glossary}"
    );
    assert!(
        glossary.find("id=\"vayus\"").unwrap() < glossary.find("id=\"verbless\"").unwrap(),
        "a marked letter is ordered as its plain letter"
    );
}

#[test]
fn an_entry_whose_code_is_not_kept_shows_no_face_and_is_not_published() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Clearing\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set.station]]\nname = \"Melting\"\nseq = 1\nfaces = [\"meniscus\"]\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::unkept_entry(s.path(), 1, "meniscus", "Meniscus");
    let out = s.path().join("out");
    let err = render(
        s.path(),
        &out,
        &Mode {
            preview: false,
            cards: &FakeCards,
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        ["entries/1-meniscus: its face's code is not kept yet, so it cannot be published"]
    );
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/1-meniscus/index.html")).unwrap();
    assert!(
        page.contains(
            "<p class=\"dial-note\">This face's code is not kept yet, so it is not drawn.</p>"
        ),
        "{page}"
    );
    assert!(!page.contains("data-face="), "no face is drawn");
    // It has no package to state, so the Installation page leaves it out.
    let install = fs::read_to_string(out.join("install/index.html")).unwrap();
    assert!(
        install.contains("id=\"salt-and-void\"") && !install.contains("meniscus"),
        "{install}"
    );
    assert!(
        page.contains("<meta name=\"description\" content=\"A sequence of watch faces, each holding one innate and timeless state: the strength of a tiger, wu wei, the stillness of equanimity. Every face is drawn live from its own code.\">"),
        "{page}"
    );
    assert!(
        page.contains("<div class=\"well well-unkept\">") && !page.contains("well-large"),
        "{page}"
    );
    assert!(
        !page.contains("<dl class=\"data\">"),
        "the note says it once"
    );
    assert!(
        !page.contains("class=\"standfirst\""),
        "a working with no line gives its entry none"
    );
    assert!(
        page.contains("<a rel=\"prev\" href=\"/entries/0-salt-and-void/\"><span class=\"dir\">←</span> Salt &amp; Void</a><a rel=\"up\" href=\"/wheel/hub/#melting\">The Hub</a><span></span></nav>"),
        "{page}"
    );
    assert!(!out.join("faces/meniscus").exists());
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        hub.contains("<span class=\"station-num\">№ 1</span>")
            && hub.contains("<a class=\"face-name\" href=\"/entries/1-meniscus/\">Meniscus</a>"),
        "{hub}"
    );
    assert!(
        hub.contains(
            "<div class=\"dial dial-empty\" role=\"img\" aria-label=\"Face not kept yet\"></div>"
        ),
        "{hub}"
    );
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        home.contains("Where the Wheel stands: <a href=\"/wheel/hub/#melting\">№ 1 Melting</a>, in The Hub · <a href=\"/entries/1-meniscus/\">Meniscus</a>"),
        "{home}"
    );
    let twin = fs::read_to_string(out.join("entries/1-meniscus/index.md")).unwrap();
    assert!(twin.contains("- Code: not kept yet\n"), "{twin}");
    assert!(
        twin.ends_with(
            "\n← [Salt & Void](/entries/0-salt-and-void/index.md) · [The Hub](/wheel/hub/index.md)\n"
        ),
        "{twin}"
    );
}

#[test]
fn the_philosophy_page_sets_its_three_ideas_and_what_comes_of_them_as_one_figure() {
    // The repository's own essay, and its glossary.
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    let lead =
        &home[home.find("<section class=\"lead\">").unwrap()..home.find("</section>").unwrap()];
    let at = |part: &str| {
        lead.find(part)
            .unwrap_or_else(|| panic!("{part:?} in {lead}"))
    };
    // The figure opens the lead, and the remaining copy follows it.
    let order = [
        at("<section class=\"lead\">\n<div class=\"genesis\">"),
        // Chora stands beside the open mark, and Zoe beside the closed one,
        // as a clearing and a charging are marked.
        at(
            "<div class=\"pole a\">\n<span class=\"breath a\" aria-hidden=\"true\"></span><p><strong><a class=\"term\" href=\"/glossary/#chora\">Chora</a></strong>",
        ),
        at(
            "<div class=\"pole b\">\n<span class=\"breath b\" aria-hidden=\"true\"></span><p><strong><a class=\"term\" href=\"/glossary/#zoe\">Zoe</a></strong>",
        ),
        // Beside the Braid the two marks take turns.
        at(
            "<div class=\"alternation\">\n<span class=\"breaths\"><span class=\"breath a\" aria-hidden=\"true\"></span><span class=\"breath b\" aria-hidden=\"true\"></span><span class=\"breath a\" aria-hidden=\"true\"></span><span class=\"breath b\" aria-hidden=\"true\"></span></span>\n<p><strong><a class=\"term\" href=\"/glossary/#the-braid\">The Braid</a></strong>",
        ),
        at("<div class=\"issue\">\n<span class=\"issue-mark\" aria-hidden=\"true\"><svg "),
        at("<p>Out of these three turns the Wheel"),
        at("</div>\n</div>\n<p>"),
    ];
    assert!(order.is_sorted(), "{lead}");
    // The mark takes the figure's ink, not the head's own.
    assert!(!lead.contains("<style>"), "{lead}");
    // Nothing in the figure crosses: the page draws no stroke in it but the
    // mark's own.
    assert_eq!(lead.matches("<svg").count(), 1, "{lead}");
    assert!(!lead.contains("class=\"cross"), "{lead}");
    // A term is linked once across the whole copy, figure or not.
    assert_eq!(
        lead.matches("href=\"/glossary/#charging\"").count(),
        1,
        "{lead}"
    );
    // The figure is drawn, not told: the twin and the search index keep the
    // copy's words alone.
    let twin = fs::read_to_string(out.join("philosophy/index.md")).unwrap();
    assert!(
        twin.starts_with("# Philosophy\n\n**Chora** is the receptacle"),
        "{twin}"
    );
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    assert!(!index.contains("mark-small"), "{index}");
    // Nor is the dial's key searched: the map under it names the domains.
    assert!(!index.contains("A station still to come"), "{index}");
    assert!(
        index.contains("Lucidity, craft, and discernment"),
        "{index}"
    );
}

#[test]
fn the_door_sets_the_welcome_beside_its_newest_entrys_face() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::write(
        s.path(),
        "site/copy/door.md",
        "# Welcome to the Escape Wheel\n\n[The Wheel](/wheel/) has a Hub.\n",
    );
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Hub\"\nforms = [\"Hub\"]\ndefinition = \"A made-up definition.\"\nown = true\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    // It is the whole page: the map stands on the Wheel's own page.
    let from = home
        .find("<main id=\"main\">\n<div class=\"door\">\n")
        .unwrap_or_else(|| panic!("{home}"));
    let to = home
        .find("</div>\n\n</main>")
        .unwrap_or_else(|| panic!("{home}"));
    let door = &home[from..to];
    assert!(!home.contains("<section class=\"lead\">"), "{home}");
    assert!(!home.contains("wheel-figure"), "{home}");
    assert_eq!(home.matches("<h1").count(), 1, "{home}");
    // The newest entry's face and name lead to its entry. The name is
    // the keyboard stop. Of two published on one day, take the higher number.
    assert!(
        door.contains(
            "<a class=\"face-link\" href=\"/entries/1-panthera/\" tabindex=\"-1\" aria-hidden=\"true\"><div class=\"well\">\n<div class=\"dial\"><canvas data-face=\"/faces/panthera/\""
        ),
        "{door}"
    );
    assert_eq!(door.matches("data-face=").count(), 1, "{door}");
    assert!(door.contains("<p><a href=\"/wheel/\">The Wheel</a> has a Hub.</p>"));
    assert!(!door.contains("class=\"term\""), "{door}");
    // An entry published on a later day is the newest, whatever its number.
    let toml = s.path().join("entries/0-salt-and-void/entry.toml");
    let later = fs::read_to_string(&toml)
        .unwrap()
        .replace("published = 2026-11-26", "published = 2026-11-27");
    fs::write(&toml, later).unwrap();
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains(
            "<h2 id=\"latest\"><a href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a>"
        ),
        "{home}"
    );
}

#[test]
fn a_station_account_keeps_the_ledger_bookmark_and_links_its_workings() {
    let s = common::site();
    common::parts(
        s.path(),
        &[
            (
                "0-hub",
                r#"label = "The Hub"
name = "The vessel"
theme = "Clearing"

[[set]]
[[set.station]]
name = "Banishing"
anchor = "banishing-at-the-hub"
seq = 0
line = "The shutters stand open."
caption = "A clear room."
text = "The window opens."

[[set.station]]
name = "Strength"
seq = 1
line = "The body steadies."
text = "The work can begin."

[[set.station]]
name = "Breath"
seq = 2
"#,
                "",
            ),
            (
                "1-far",
                r#"label = "Quarter I"
name = "Far currents"
theme = "Made up"

[[set]]
[[set.station]]
name = "Banishing"
seq = 3
line = "The room clears."
text = "The room is quiet."
"#,
                "",
            ),
        ],
    );
    common::entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::entry(s.path(), 0, "panthera", "Panthera");
    common::keep(s.path(), "marrow");
    common::entry(s.path(), 2, "marrow", "Marrow");
    common::write(
        s.path(),
        "site/copy/door.md",
        "# The welcome\n\n[The Wheel](/wheel/)\n\n---\n\n## More workings\n\n---\n\n## Stations\n\n{{cards: station 0}}\n",
    );
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    rendered(s.path(), &out, false);
    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    let hub = read("wheel/hub/index.html");
    assert!(hub.contains("id=\"banishing-at-the-hub\""));
    assert!(hub.contains("href=\"/wheel/stations/0/\">Banishing</a>"));
    assert!(hub.contains("The shutters stand open."));
    let ledger_md = read("wheel/hub/index.md");
    assert!(ledger_md.contains("<a id=\"banishing-at-the-hub\"></a>"));
    assert!(ledger_md.contains("[Banishing](/wheel/stations/0/index.md)"));
    assert!(ledger_md.contains("The shutters stand open."));
    let working = read("entries/0-salt-and-void/index.html");
    assert!(working.contains("name=\"description\" content=\"The shutters stand open.\""));
    assert!(entry_head(&working).contains("href=\"/wheel/stations/0/\">Banishing</a>"));
    assert!(working.contains("rel=\"up\" href=\"/wheel/stations/0/\""));
    assert!(
        read("entries/0-salt-and-void/index.md")
            .contains("[№ 0 Banishing](/wheel/stations/0/index.md)")
    );
    let html = read("wheel/stations/0/index.html");
    for expected in [
        "<title>№ 0 Banishing · escapewheel.org</title>",
        "<h1>Banishing</h1>",
        "property=\"og:description\" content=\"A clear room.\"",
        "A clear room.",
        "<p>The window opens.</p>",
        "href=\"/wheel/hub/#banishing-at-the-hub\"",
        "href=\"/entries/0-salt-and-void/\"",
        "rel=\"up\" href=\"/wheel/stations/\"",
        "rel=\"next\" href=\"/wheel/stations/1/\"",
    ] {
        assert!(html.contains(expected), "{expected} in {html}");
    }
    let md = read("wheel/stations/0/index.md");
    assert!(!html.contains("rel=\"prev\""));
    assert!(md.contains(
        "[Stations](/wheel/stations/index.md) · [№ 1 Strength](/wheel/stations/1/index.md) →"
    ));
    assert!(md.contains("A clear room.\n\nThe window opens."));
    assert!(md.contains("[The Hub](/wheel/hub/index.md#banishing-at-the-hub)"));
    assert!(md.contains("- [Salt & Void](/entries/0-salt-and-void/index.md)\n- [Panthera](/entries/0-panthera/index.md)"));
    assert!(
        html.find("href=\"/entries/0-salt-and-void/\"").unwrap()
            < html.find("href=\"/entries/0-panthera/\"").unwrap()
    );
    let middle = read("wheel/stations/1/index.html");
    assert!(middle.contains("rel=\"prev\" href=\"/wheel/stations/0/\""));
    assert!(middle.contains("rel=\"next\" href=\"/wheel/stations/3/\""));
    let last = read("wheel/stations/3/index.html");
    assert!(last.contains("rel=\"prev\" href=\"/wheel/stations/1/\""));
    assert!(!last.contains("rel=\"next\""));
    let ledger_working = read("entries/2-marrow/index.html");
    assert!(entry_head(&ledger_working).contains("href=\"/wheel/hub/#breath\">Breath</a>"));
    assert!(ledger_working.contains("rel=\"up\" href=\"/wheel/hub/#breath\""));
    assert!(
        read("entries/2-marrow/index.md").contains("[The Hub](/wheel/hub/index.md) / № 2 Breath")
    );
    let wheel = read("wheel/index.html");
    assert!(
        wheel
            .split("</main>")
            .next()
            .unwrap()
            .contains("href=\"/wheel/stations/\">Stations</a>")
    );
    assert!(read("wheel/index.md").contains("[Stations](/wheel/stations/index.md)"));
    let index = read("wheel/stations/index.html");
    assert!(index.contains("<h1>Stations</h1>"));
    assert!(index.contains("<a class=\"up\" href=\"/wheel/\">The Wheel</a>"));
    assert!(index.contains("<a href=\"/wheel/\" aria-current=\"true\">The Wheel</a>"));
    assert!(index.contains("<a href=\"/wheel/stations/\" aria-current=\"page\">Stations</a>"));
    let search: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    assert!(search.as_array().unwrap().iter().any(|record| {
        record["path"] == "/wheel/stations/"
            && record["text"].as_str().is_some_and(|text| !text.is_empty())
    }));
    let directory = read("wheel/stations/index.md");
    let mut at = 0;
    for (number, name) in [(0, "Banishing"), (1, "Strength"), (3, "Banishing")] {
        assert!(index.contains(&format!(
            "href=\"/wheel/stations/{number}/\">№ {number} {name}</a>"
        )));
        let link = format!("[№ {number} {name}](/wheel/stations/{number}/index.md)");
        at += directory[at..].find(&link).unwrap() + link.len();
    }
    let sitemap = read("sitemap.xml");
    assert!(sitemap.contains("/wheel/stations/0/</loc>"));
    assert!(sitemap.contains("/wheel/stations/</loc>"));
    assert!(
        read("llms.txt").contains("[Stations](https://escapewheel.org/wheel/stations/index.md)")
    );
    assert!(read("llms.txt").contains(
        "[№ 0 Banishing](https://escapewheel.org/wheel/stations/0/index.md): A clear room."
    ));
    assert!(
        read("wheel/stations/1/index.md").contains("The body steadies.\n\nThe work can begin.")
    );
    assert!(read("index.html").contains("href=\"/wheel/stations/0/\">Banishing</a>"));
    assert!(read("index.html").contains("A clear room."));
    assert!(read("index.md").contains("[Banishing](/wheel/stations/0/index.md)"));
    assert!(read("index.md").contains("A clear room."));

    let hub_source = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub_source).unwrap();
    fs::write(
        &hub_source,
        text.replace("A clear room.", "# A window opens."),
    )
    .unwrap();
    rendered(s.path(), &out, false);
    let home = read("index.html");
    assert!(home.contains("<h3><a href=\"/wheel/stations/0/\">Banishing</a></h3>"));
    assert!(home.contains("<p class=\"home-card-summary\"># A window opens.</p>"));
    let twin = site::markdown::render(&read("index.md")).unwrap();
    assert!(twin.contains("# A window opens."));
    assert!(!home.contains("A clear room."));
    assert!(!twin.contains("A clear room."));
    assert!(!home.contains("class=\"card-row workings\""));
    assert!(!home.contains("/assets/songs-"));
}

#[test]
fn the_door_can_lead_with_a_silent_face_and_one_earlier_song() {
    let (s, out) = songful(None);
    entry(s.path(), 1, "panthera", "Panthera");
    common::write(
        s.path(),
        "site/copy/door.md",
        "# A wish\n\n---\n\n## More workings\n\n---\n\n[The Wheel](/wheel/)\n",
    );
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    let latest = elements(&home, "<section class=\"latest\"", "section")[0];
    assert!(latest.contains("Panthera"), "{latest}");
    assert!(latest.contains("<p>A quiet moment.</p>"), "{latest}");
    assert!(!latest.contains("<audio"), "{latest}");
    let songs = elements(&home, "<ul class=\"card-row workings\">", "ul")[0];
    assert_eq!(songs.matches("<audio").count(), 1, "{songs}");
    assert!(songs.contains("Salt &amp; Void"), "{songs}");
    let twin = fs::read_to_string(out.join("index.md")).unwrap();
    assert_in_order(
        &twin,
        &[
            "[Panthera](/entries/1-panthera/index.md)",
            "[Salt & Void](/entries/0-salt-and-void/index.md)",
            "[Play ",
        ],
    );
}

#[test]
fn the_welcome_keeps_prose_links_beside_mixed_cards() {
    let s = site();
    let root = s.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    let manuscript = root.join("site/copy/philosophy.md");
    let opening = fs::read_to_string(&manuscript).unwrap();
    fs::write(
        manuscript,
        format!("{opening}\n# Magic as technique {{#magic-as-technique}}\n\nBody.\n\n# Meeting the integers {{#magic-as-technique/meeting-the-integers}}\n\nAnother paragraph.\n"),
    ).unwrap();
    common::write(
        root,
        "site/copy/philosophy.toml",
        "[magic-as-technique]\nline = \"First.\"\n[\"magic-as-technique/meeting-the-integers\"]\nline = \"Second.\"\n",
    );
    common::write(
        root,
        "site/copy/door.md",
        "# Welcome\n\n[The Wheel](/wheel/)\n\n---\n\nMore workings\n\n---\n\n[An old route](/philosophy/#meeting-the-integers)\n\n{{cards: mix working:0-salt-and-void philosophy:magic-as-technique/meeting-the-integers domain:hub}}\n\n---\n\nAfter the row.\n",
    );
    let out = s.path().join("out");
    rendered(root, &out, false);
    for (name, suffix) in [("index.html", ""), ("index.md", "index.md")] {
        let copy = fs::read_to_string(out.join(name)).unwrap();
        let html = if suffix.is_empty() {
            copy
        } else {
            site::markdown::render(&copy).unwrap()
        };
        assert_in_order(
            &html,
            &[
                &format!(
                    "href=\"/philosophy/magic-as-technique/meeting-the-integers/{suffix}\">An old route"
                ),
                &format!("href=\"/entries/0-salt-and-void/{suffix}\">Salt"),
                &format!(
                    "href=\"/philosophy/magic-as-technique/meeting-the-integers/{suffix}\">Meeting"
                ),
                &format!("href=\"/wheel/hub/{suffix}\""),
                "<hr />",
                "After the row.",
            ],
        );
    }
}

#[test]
fn the_welcome_offers_the_latest_working_then_three_earlier_songs() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    rendered(&common::repo(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    let main = elements(&home, "<main id=\"main\">", "main")[0];
    assert!(main.contains("<h1>A wish you can wear</h1>"));
    assert!(!main.contains("class=\"term\""));
    assert_eq!(main.matches("href=\"/feed.xml\"").count(), 2);
    assert_eq!(main.matches("data-face=").count(), 4);
    assert_eq!(main.matches("Press play for <cite>").count(), 1);
    let twin = fs::read_to_string(out.join("index.md")).unwrap();
    assert!(twin.starts_with("# A wish you can wear\n"));
    let twin_html = site::markdown::render(&twin).unwrap();
    let paths = [
        "/wheel/stations/1/",
        "/wheel/stations/6/",
        "/wheel/stations/7/",
        "/wheel/east/",
        "/wheel/south/",
        "/wheel/west/",
        "/wheel/north/",
        "/philosophy/chora-zoe-and-the-braid/",
        "/philosophy/the-five-domains/",
        "/philosophy/magic-as-technique/",
    ];
    let html_links: Vec<String> = paths
        .iter()
        .map(|path| format!("href=\"{path}\""))
        .collect();
    let md_links: Vec<String> = paths
        .iter()
        .map(|path| format!("]({path}index.md)"))
        .collect();
    assert_in_order(
        main,
        &html_links.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    assert_in_order(
        &twin,
        &md_links.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    for aspect in [
        "Air · Dawn",
        "Fire · Noon",
        "Water · Dusk",
        "Earth · Midnight",
    ] {
        assert!(main.contains(&format!(" · {aspect}</p>")));
        assert!(twin_html.contains(&format!(" · {aspect}<br />")));
    }
    let script = common::asset(&out, "assets/songs.js");
    assert!(main.contains(&format!(
        "src=\"/assets/{}\"",
        script.file_name().unwrap().to_str().unwrap()
    )));
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let items = feed_items(&feed);
    let songs = items
        .iter()
        .skip(1)
        .filter(|item| item.contains("rel=\"enclosure\""));
    let expected = items.iter().take(1).chain(songs.take(3));
    let entries = site::source::entries(&common::repo()).0;
    let mut html_rest = main;
    let mut md_rest = twin_html.as_str();
    for (index, item) in expected.enumerate() {
        let slug = &entry_order(item)[0];
        let path = format!("/entries/{slug}/");
        html_rest = html_rest.split_once(&format!("href=\"{path}\"")).unwrap().1;
        md_rest = md_rest
            .split_once(&format!("href=\"{path}index.md\""))
            .unwrap()
            .1;
        let entry = entries.iter().find(|e| e.slug == *slug).unwrap();
        let line = if index == 0 {
            &entry.facts.line
        } else {
            entry.facts.summary.as_ref().unwrap_or(&entry.facts.line)
        };
        let class = if index == 0 {
            ""
        } else {
            " class=\"home-card-summary\""
        };
        let caption = format!("<p{class}>{}</p>", site::html::escape(line));
        html_rest = html_rest.split_once(&caption).unwrap().1;
        md_rest = md_rest.split_once(&site::html::escape(line)).unwrap().1;
        if index == 0 {
            let day = entry.facts.published.date.unwrap().to_string();
            assert!(main.contains(&format!("<time datetime=\"{day}\">{day}</time>")));
            assert!(twin.contains(&format!("]({path}index.md) · {day}")));
        }
        if let Some((_, audio)) = item.split_once("rel=\"enclosure\"") {
            let (_, url) = audio.split_once("https://escapewheel.org").unwrap();
            let (audio, _) = url.split_once('"').unwrap();
            html_rest = html_rest.split_once(&format!("src=\"{audio}\"")).unwrap().1;
            md_rest = md_rest.split_once(&format!("href=\"{audio}\"")).unwrap().1;
        }
    }
    let (_, card) = card_of(&out, "index.html");
    assert!(card.contains("Home { hook: \"A wish you can wear\" }"));
    let search: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let home = search.iter().find(|record| record["path"] == "/").unwrap();
    let text = home["text"].as_str().unwrap();
    assert!(text.contains("The song gives it away."));
    assert!(text.contains("Strength"));
    assert!(text.contains("The poised strength of a living body."));
}

#[test]
fn home_cards_render_fallbacks_and_metadata_in_both_editions() {
    let s = site();
    let root = s.path();
    common::chords(root);
    common::quarters(root);
    common::song(root, "0-salt-and-void", None);
    common::published(root, "0-salt-and-void", "2026-12-01");
    common::glossary(
        root,
        &format!(
            "{}\n[[term]]\nname = \"SALT & VOID\"\nforms = [\"salt and void\"]\ndefinition = \"A made-up definition.\"\nown = true\n\n[[term]]\nname = \"Meter\"\nforms = [\"meter\"]\ndefinition = \"The measure of a verse.\"\nown = true\n",
            common::TWO_TERMS,
        ),
    );
    let hub = root.join("site/wheel/0-hub.toml");
    let hub_facts = fs::read_to_string(&hub).unwrap();
    fs::write(
        hub,
        hub_facts
            .replace(
                "seq = 2",
                "seq = 2\ncaption = \"A caption for this station.\"\ntext = \"Its account.\"",
            )
            .replace(
                "seq = 4",
                "seq = 4\ncaption = \"1. A [literal] *mark* with an _edge_.\"\ntext = \"Its account.\"",
            ),
    )
    .unwrap();
    let hub = root.join("site/wheel/0-hub.toml");
    let hub_facts = fs::read_to_string(&hub).unwrap();
    // Give Calcination a fourth sibling, with the manifest still in casting order.
    fs::write(
        hub,
        hub_facts.replace("faces = [\"cupel\"]", "").replace(
            "\"meniscus\", \"nadir\"",
            "\"meniscus\", \"nadir\", \"cupel\"",
        ),
    )
    .unwrap();
    fs::rename(root.join("entries/3-cupel"), root.join("entries/2-cupel")).unwrap();
    let cupel = root.join("entries/2-cupel/entry.toml");
    let cupel_facts = fs::read_to_string(&cupel).unwrap();
    fs::write(cupel, cupel_facts.replace("number = 3", "number = 2")).unwrap();
    let east = root.join("site/wheel/1-east.toml");
    let east_facts = fs::read_to_string(&east).unwrap();
    fs::write(
        &east,
        east_facts.replace("line = \"The first clear look at what is there.\"\n", "")
            + "\n[[set]]\nheading = \"A heading outside a braid\"\n\n[[set.station]]\nname = \"An unbraided station\"\nseq = 5\ncaption = \"Its caption.\"\ntext = \"Its account.\"\n",
    ).unwrap();
    common::keep(root, "calx");
    entry(root, 5, "calx", "Calx");
    common::manifest(
        root,
        &[
            ("salt-and-void", "Salt & Void"),
            ("panthera", "Panthera"),
            ("datum-zero", "Datum Zero"),
            ("tide-basin", "Tide Basin"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
            ("calx", "Calx"),
            ("athanor", "Athanor"),
        ],
    );
    let manuscript = root.join("site/copy/philosophy.md");
    let mut essays = fs::read_to_string(&manuscript).unwrap();
    essays.push_str("\n# Magic as technique {#magic-as-technique}\n\nBody.\n\n# An essay {#an-essay}\n\nAnother body.\n");
    let mut facts = String::from(
        "[magic-as-technique]\nline = \"A means of working.\"\n[an-essay]\nline = \"A separate thought.\"\n",
    );
    for i in 1..=6 {
        let id = format!("magic-as-technique/page-{i}");
        essays.push_str(&format!("\n# Page {i} {{#{id}}}\n\nA child page.\n"));
        facts.push_str(&format!("[\"{id}\"]\nline = \"A child account.\"\n"));
    }
    fs::write(manuscript, essays).unwrap();
    common::write(root, "site/copy/philosophy.toml", &facts);
    common::write(
        root,
        "site/copy/door.md",
        "# Welcome\n\n[The Wheel](/wheel/)\n\n---\n\nMore workings\n\n---\n\n{{cards: mix working:0-salt-and-void station:2 domain:hub philosophy:magic-as-technique/page-2 working:2-athanor}}\n\n{{cards: station 4 5}}\n\n{{cards: working 2-athanor 5-calx}}\n\n{{cards: philosophy magic-as-technique an-essay}}\n\n{{cards: quarter east}}\n",
    );
    let out = s.path().join("out");
    let output = || {
        rendered(root, &out, false);
        let html = fs::read_to_string(out.join("index.html")).unwrap();
        let twin = fs::read_to_string(out.join("index.md")).unwrap();
        (html, site::markdown::render(&twin).unwrap())
    };
    let (before, before_md) = output();
    let mixed = elements(&before, "<ul class=\"card-row mix-cards\">", "ul")[0];
    assert_in_order(
        mixed,
        &[
            "Working · № 0 Banishing · Clearing",
            "/entries/0-salt-and-void/",
            "A quiet moment.",
            "Station · № 2 · Clearing, by solve",
            "/wheel/stations/2/",
            "A caption for this station.",
            "4 faces · Tide Basin, Meniscus, Nadir, Cupel",
            "The Hub · Spirit",
            "/wheel/hub/",
            "Clearing and ignition",
            "5 stations · 7 published faces",
            "Philosophy · Magic as technique · 2 of 6",
            "/philosophy/magic-as-technique/page-2/",
            "A child account.",
            "/entries/2-athanor/",
        ],
    );
    assert!(mixed.contains(">Working</p>\n<h3><a href=\"/entries/2-athanor/\">Athanor"));
    assert!(before.contains(">Essay</p>\n<h3><a href=\"/philosophy/an-essay/\">An essay"));
    assert!(before_md.contains(">Working<br />\n<a href=\"/entries/2-athanor/index.md\">Athanor"));
    assert!(before_md.contains(">Essay<br />\n<a href=\"/philosophy/an-essay/index.md\">An essay"));
    for page in [&before, &before_md] {
        assert!(page.contains("1. A [literal] *mark* with an _edge_."));
        assert!(page.contains("Magic as technique · 2 of 6"));
        assert!(page.contains("Essay · 6 pages"));
        assert!(page.contains("4 faces · Tide Basin, Meniscus, Nadir, Cupel"));
    }
    let stations = elements(&before, "<ul class=\"card-row station-cards\">", "ul")[0];
    let stations = elements(stations, "<li class=\"home-card", "li");
    assert!(!stations[0].contains("home-card-footing"));
    assert!(stations[1].contains(">№ 5</p>"));
    assert!(!stations[1].contains("class=\"breath"));
    let workings = elements(&before, "<ul class=\"card-row working-cards\">", "ul")[0];
    let workings = elements(workings, "<li class=\"home-card", "li");
    assert!(!workings[0].contains("home-card-kicker"));
    assert!(!workings[0].contains("home-card-footing"));
    assert!(!workings[0].contains("<audio"));
    assert!(workings[1].contains(">№ 5 An unbraided station</p>"));
    assert!(!workings[1].contains("class=\"breath"));
    assert!(!before.contains("A heading outside a braid"));
    for page in [&before, &before_md] {
        assert_eq!(page.matches("Lucidity, craft, and discernment").count(), 1);
        assert!(page.contains("<em>Lucidity, craft, and discernment</em>"));
        assert!(page.contains("Raphael · Sarasvatī"));
    }
    let east_facts = fs::read_to_string(&east).unwrap();
    fs::write(
        east,
        east_facts.replacen(
            "[[seed]]",
            "summary = \"A distinct account of East.\"\nimages = [\"A morning sky\"]\n\n[[seed]]",
            1,
        ),
    )
    .unwrap();
    let entry = root.join("entries/0-salt-and-void/entry.toml");
    let fields = fs::read_to_string(&entry).unwrap();
    fs::write(
        &entry,
        fields.replace(
            "[song]",
            "summary = \"A dial & a song.\"\nimages = [\"Hour marks\", \"Pitch pins\"]\nconcepts = [\"SALT & VOID\", \"Zero point\", \"Hub\", \"Meter\"]\n[song]\nstyle = \"Chamber duet\"",
        ),
    ).unwrap();
    let (after, after_md) = output();
    let latest = |page: &str| elements(page, "<section class=\"latest\"", "section")[0].to_owned();
    assert_eq!(latest(&before), latest(&after));
    assert!(latest(&after).contains("A quiet moment."));
    assert!(latest(&after).contains("Press play for <cite>A made-up song</cite>."));
    assert!(latest(&after).contains("<time datetime=\"2026-12-01\">"));
    for page in [&after, &after_md] {
        assert_in_order(
            page,
            &[
                "A dial &amp; a song.",
                "Hour marks · Pitch pins · Zero point",
                "A made-up song · Chamber duet",
            ],
        );
        assert!(!page.contains("Hour marks · Pitch pins · Hub"));
        assert_in_order(
            page,
            &[
                "<em>Lucidity, craft, and discernment</em>",
                "A distinct account of East.",
                "Raphael · Sarasvatī",
                "A morning sky",
            ],
        );
    }
    let cards = elements(&after, "<ul class=\"card-row mix-cards\">", "ul");
    let working = elements(cards[0], "<li class=\"home-card", "li")[0];
    assert_eq!(working.matches("/entries/0-salt-and-void/").count(), 2);
    assert!(working.contains("tabindex=\"-1\" aria-hidden=\"true\""));
    assert!(working.contains("home-card-footing"));
    assert!(!working.contains("class=\"term\""));
    let audio = working
        .split_once("src=\"/audio/")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert!(after_md.contains(&format!("href=\"/audio/{audio}\"")));
    let no_images = fs::read_to_string(&entry)
        .unwrap()
        .replace("images = [\"Hour marks\", \"Pitch pins\"]\n", "");
    fs::write(&entry, no_images).unwrap();
    let (concepts, concepts_md) = output();
    for page in [&concepts, &concepts_md] {
        assert!(page.contains("Zero point · Hub · Meter"));
        assert!(!page.contains("Hour marks · Pitch pins"));
    }
}

#[test]
fn home_cards_load_the_player_module_for_each_possible_source() {
    let welcome = "# Welcome\n\n[The Wheel](/wheel/)\n\n---\n\nMore workings\n\n---\n\n";
    for (opening, silent_newest, curated) in [
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (false, false, false),
    ] {
        let (s, out) = if opening {
            songful(None)
        } else {
            let s = site();
            entry(s.path(), 0, "salt-and-void", "Salt & Void");
            let out = s.path().join("out");
            (s, out)
        };
        let root = s.path();
        if silent_newest {
            entry(root, 1, "panthera", "Panthera");
        }
        let row = if curated {
            "{{cards: working 0-salt-and-void}}\n"
        } else {
            ""
        };
        common::write(root, "site/copy/door.md", &format!("{welcome}{row}"));
        rendered(root, &out, false);
        let html = fs::read_to_string(out.join("index.html")).unwrap();
        assert_eq!(
            html.matches("/assets/songs-").count(),
            usize::from(opening),
            "opening={opening}, silent_newest={silent_newest}, curated={curated}",
        );
        assert_eq!(
            html.matches("<audio ").count(),
            usize::from(opening) + usize::from(curated)
        );
        assert_eq!(html.contains("class=\"card-row workings\""), silent_newest);
        if curated {
            let row = elements(&html, "<ul class=\"card-row working-cards\">", "ul")[0];
            assert!(row.contains("preload=\"none\""));
            assert!(row.contains("aria-label=\"A made-up song\""));
            let audio = row
                .split_once("src=\"/audio/")
                .unwrap()
                .1
                .split('"')
                .next()
                .unwrap();
            let twin = fs::read_to_string(out.join("index.md")).unwrap();
            assert_eq!(twin.matches(&format!("](/audio/{audio})")).count(), 2);
        }
    }
}

#[test]
fn destination_metadata_drives_descriptions_and_listings() {
    let site = site();
    let root = site.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    let edit = |path: &str, old: &str, new: &str| {
        let text = fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains(old), "{path}: {old}");
        common::write(root, path, &text.replacen(old, new, 1));
    };
    let hub = "site/wheel/0-hub.toml";
    edit(
        hub,
        "theme = \"Made up\"",
        "theme = \"Made up\"\nline = \"Hub phrase.\"\nsummary = \"Hub summary.\"",
    );
    edit(
        hub,
        "seq = 0",
        "seq = 0\ncaption = \"Station caption.\"\nsummary = \"Station summary.\"\ntext = \"A station account.\"",
    );
    let quarter = "site/wheel/1-far.toml";
    edit(
        quarter,
        "theme = \"Made up\"",
        "theme = \"Made up\"\nline = \"Quarter phrase.\"\nsummary = \"Quarter summary.\"",
    );
    edit(
        quarter,
        "seq = 2",
        "seq = 2\nline = \"Ledger phrase.\"\nsummary = \"Further station summary.\"\ntext = \"Another station account.\"",
    );
    let essay = "site/copy/philosophy.toml";
    common::write(
        root,
        "site/copy/philosophy.md",
        "Opening.\n\n# An essay {#an-essay}\n\nA paragraph.\n",
    );
    common::write(
        root,
        essay,
        "[an-essay]\nline = \"Essay phrase.\"\nsummary = \"Essay summary.\"\n",
    );
    common::write(
        root,
        "site/copy/door.md",
        "# Welcome\n\nThe opening.\n\n---\n\n[The Wheel](/wheel/)\n\n---\n\n{{cards: station 0 2}}\n\n{{cards: quarter far}}\n\n{{cards: philosophy an-essay}}\n",
    );
    edit(
        "entries/0-salt-and-void/entry.toml",
        "line =",
        "summary = \"Working summary.\"\nline =",
    );
    let out = root.join("out");
    rendered(root, &out, false);
    let read = |path: &str| fs::read_to_string(out.join(path)).unwrap();
    let llms = read("llms.txt");
    for (path, summary) in [
        ("wheel/hub/", "Hub summary."),
        ("wheel/far/", "Quarter summary."),
        ("wheel/stations/0/", "Station summary."),
        ("wheel/stations/2/", "Further station summary."),
        ("philosophy/an-essay/", "Essay summary."),
    ] {
        let html = read(&format!("{path}index.html"));
        assert!(
            html.contains(&format!("name=\"description\" content=\"{summary}\"")),
            "{path}"
        );
        assert!(
            llms.contains(&format!("{path}index.md): {summary}")),
            "{path}"
        );
    }
    let working = read("entries/0-salt-and-void/index.html");
    assert!(working.contains("A made-up line."));
    assert!(!working.contains("Working summary."));
    assert!(llms.contains("/entries/0-salt-and-void/index.md): Working summary."));
    for path in ["index.html", "index.md"] {
        let welcome = read(path);
        for phrase in [
            "A quiet moment.",
            "Station summary.",
            "Further station summary.",
            "Quarter summary.",
            "Essay summary.",
        ] {
            assert!(welcome.contains(phrase), "{path}: {phrase}");
        }
        assert!(!welcome.contains("/wheel/stations/1/"));
        assert!(!welcome.contains("Working summary."));
        assert!(!welcome.contains("Essay phrase."));
        assert!(read(&format!("philosophy/an-essay/{path}")).contains("Essay phrase."));
    }
    assert!(
        read("wheel/stations/0/index.html").contains("rel=\"next\" href=\"/wheel/stations/2/\"")
    );
    assert!(!read("wheel/stations/index.html").contains("/wheel/stations/1/"));
    assert!(!llms.contains("/wheel/stations/1/"));
    edit(essay, "summary = \"Essay summary.\"\n", "");
    edit(
        quarter,
        "line = \"Quarter phrase.\"\nsummary = \"Quarter summary.\"\n",
        "",
    );
    rendered(root, &out, false);
    assert!(read("llms.txt").contains("/philosophy/an-essay/index.md): Essay phrase."));
    assert!(read("llms.txt").contains("/wheel/far/index.md): Made up"));
    assert!(read("wheel/far/index.html").contains("name=\"description\" content=\"Made up\""));
}

#[test]
fn philosophy_and_wheel_destinations_have_their_own_pages() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    rendered(&common::repo(), &out, false);
    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    let index = read("philosophy/index.html");
    let md = read("philosophy/index.md");
    let map = read("sitemap.xml");
    let llms = read("llms.txt");
    let search = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let (parts, problems) = site::source::parts(&common::repo());
    assert!(problems.is_empty(), "{problems:?}");
    for part in &parts {
        if !part.center() {
            assert!(part.facts.line.is_some() && !part.telling.trim().is_empty());
            let html = read(&format!("wheel/{}/index.html", part.slug));
            let twin = read(&format!("wheel/{}/index.md", part.slug));
            for seed in &part.facts.seeds {
                let source = seed.source.as_ref().unwrap();
                assert!(html.contains(&format!(">{}</a>)", source.cite)));
                assert!(twin.contains(&format!("[{}](<{}>)", source.cite, source.url)));
            }
        }
        for station in part.facts.sets.iter().flat_map(|set| &set.stations) {
            let seq = station.seq.unwrap();
            let path = format!("wheel/stations/{seq}/");
            let html = read(&format!("{path}index.html"));
            let twin = read(&format!("{path}index.md"));
            assert!(twin.contains(station.caption.as_deref().unwrap()), "{seq}");
            assert!(
                station.text.as_deref().unwrap().contains("https://"),
                "{seq}"
            );
            assert!(html.contains("href=\"/glossary/#"), "{seq}");
            assert!(twin.contains("](/glossary/index.md#"), "{seq}");
            assert!(map.contains(&format!("/{path}</loc>")), "{seq}");
            assert!(llms.contains(&format!("/{path}index.md)")), "{seq}");
            assert!(search.contains(&format!("\"/{path}\"")), "{seq}");
        }
    }
    assert!(!index.contains("class=\"genesis\""));
    let paths = [
        "chora-zoe-and-the-braid",
        "the-five-domains",
        "magic-as-technique",
        "magic-as-technique/an-idea-met-again",
        "magic-as-technique/meeting-the-integers",
        "magic-as-technique/a-song-all-at-once",
        "magic-as-technique/one-mind",
        "magic-as-technique/a-meeting-in-time",
        "magic-as-technique/the-way-through",
    ];
    let opening = read("philosophy/magic-as-technique/index.html");
    let integer_md = read("philosophy/magic-as-technique/meeting-the-integers/index.md");
    assert!(integer_md.contains("](/entries/6-interval/index.md#crafting)"));
    assert!(
        read("entries/6-interval/index.md").contains("<a id=\"crafting\"></a>\n\n## Morphology")
    );
    let opening_md = read("philosophy/magic-as-technique/index.md");
    for (i, slug) in paths.iter().enumerate() {
        let path = format!("philosophy/{slug}/");
        let page = read(&format!("{path}index.html"));
        let twin = read(&format!("{path}index.md"));
        let id = slug.rsplit('/').next().unwrap();
        assert!(index.contains(&format!("id=\"{id}\" href=\"/{path}\"")));
        assert!(md.contains(&format!("](/{path}index.md)")));
        assert!(map.contains(&format!("/{path}</loc>")));
        assert!(llms.contains(&format!("/{path}index.md)")));
        assert!(search.contains(&format!("\"/{path}\"")));
        assert!(page.contains("rel=\"up\" href=\"/philosophy/\""));
        assert!(twin.contains("[Philosophy](/philosophy/index.md)"));
        if i > 0 {
            assert!(page.contains(&format!(
                "rel=\"prev\" href=\"/philosophy/{}/\"",
                paths[i - 1]
            )));
        }
        if let Some(after) = paths.get(i + 1) {
            assert!(page.contains(&format!("rel=\"next\" href=\"/philosophy/{after}/\"")));
        }
        if i > 2 {
            assert!(opening.contains(&format!("id=\"{id}\" href=\"/{path}\"")));
            assert!(opening_md.contains(&format!("<a id=\"{id}\"></a>")));
            assert!(opening_md.contains(&format!("](/{path}index.md)")));
        }
    }
    let braid = read("philosophy/chora-zoe-and-the-braid/index.html");
    assert!(braid.contains("class=\"genesis\""));
    for entry in ["0-isobar", "1-marrow"] {
        assert!(braid.contains(&format!("href=\"/entries/{entry}/#song\"")));
    }
    let domains = read("philosophy/the-five-domains/index.html");
    assert!(domains.contains("class=\"dial-figure\""));
    assert_eq!(domains.matches("<span class=\"line\">").count(), 8);
    let statistics = read("statistics/index.html");
    for (old, to) in [
        ("clarke-read-backwards", "magic-as-technique"),
        ("engineering", "magic-as-technique/an-idea-met-again"),
        ("one-mind", "magic-as-technique/one-mind"),
    ] {
        let path = format!("philosophy/{old}/");
        assert!(index.contains(&format!("id=\"{old}\"")));
        assert!(md.contains(&format!("id=\"{old}\"")));
        let page = read(&format!("{path}index.html"));
        let to = format!("/philosophy/{to}/");
        assert!(page.contains(&format!("http-equiv=\"refresh\" content=\"0; url={to}\"")));
        assert!(page.contains(&format!("href=\"{to}\"")));
        assert!(page.contains("name=\"robots\" content=\"noindex\""));
        assert!(
            !page.contains("class=\"count\""),
            "{path} has a witness link"
        );
        assert!(read(&format!("{path}index.md")).contains(&format!("{to}index.md")));
        for listing in [&index, &md, &map, &llms, &search, &statistics] {
            assert!(!listing.contains(&format!("/{path}")), "{path} is listed");
        }
    }
}

#[test]
fn a_site_with_no_door_copy_has_no_door_and_one_with_no_entry_no_face() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains("<main id=\"main\">\n<h1 class=\"label\">escapewheel.org</h1>\n<p><a href=\"/wheel/\">The Wheel</a></p>\n\n</main>"),
        "{home}"
    );
    // A door that opens on no title of its own stands under the site's name.
    common::write(
        s.path(),
        "site/copy/door.md",
        "What the Wheel is.\n\n[The Wheel](/wheel/)\n",
    );
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains(
            "<main id=\"main\">\n<h1 class=\"label\">escapewheel.org</h1>\n<div class=\"door\">\n<div class=\"door-copy\">\n<p>What the Wheel is.</p>\n<p><a href=\"/wheel/\">The Wheel</a></p>\n</div>\n</div>\n\n</main>"
        ),
        "{home}"
    );
    // A door's copy with no word in it is no door.
    common::write(s.path(), "site/copy/door.md", "\n");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(!home.contains("class=\"door\""), "{home}");
    let twin = fs::read_to_string(out.join("index.md")).unwrap();
    assert_eq!(twin, "# escapewheel.org\n\n[The Wheel](/wheel/index.md)\n");
}

#[test]
fn the_philosophy_page_sets_its_essay_in_the_lead_and_the_rest_after_it() {
    let s = site();
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\n## Magic as technique\n\nThe rest.\n\n### Clarke, read *backwards*\n\nMore.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    for part in [
        "<title>Philosophy · escapewheel.org</title>",
        "<article class=\"philosophy\">\n<h1>Philosophy</h1>\n<section class=\"lead\">\n<div class=\"genesis\">",
        // Each heading after the essay has an id made of its words, so
        // that a link lands on its section, as the welcome's does.
        "</div>\n</div>\n</section>\n<h2 id=\"magic-as-technique\">Magic as technique</h2>\n<p>The rest.</p>\n<h3 id=\"clarke-read-backwards\">Clarke, read <em>backwards</em></h3>\n<p>More.</p>\n</article>",
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"/philosophy/index.md\">",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    // A copy that opens on a heading has no essay to set apart.
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "## Magic\n\nThe rest.\n",
    );
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    assert!(
        page.contains(
            "<h1>Philosophy</h1>\n<h2 id=\"magic\">Magic</h2>\n<p>The rest.</p>\n</article>"
        ),
        "{page}"
    );
    // Each heading's id is its own, whatever its words: one taken already
    // takes a number, one with no letter or digit is a section, and a
    // heading over two lines keeps its words apart.
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "## A b\n\n### A-b\n\n## Main\n\n## …\n\nTwo\nwords\n---\n",
    );
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    for part in [
        "<h2 id=\"a-b\">A b</h2>",
        "<h3 id=\"a-b-2\">A-b</h3>",
        "<h2 id=\"main-2\">Main</h2>",
        "<h2 id=\"section\">…</h2>",
        "<h2 id=\"two-words\">Two\nwords</h2>",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    // The colophon leads to it, as it leads to Installation and Approaches.
    let colophon = fs::read_to_string(out.join("colophon/index.html")).unwrap();
    assert!(
        colophon.contains("<dt>Philosophy</dt><dd><a href=\"/philosophy/\">The ideas the Wheel rests on, and magic as technique</a></dd>\n</dl>"),
        "{colophon}"
    );
    let twin = fs::read_to_string(out.join("colophon/index.md")).unwrap();
    assert!(
        twin.contains("- Philosophy: [The ideas the Wheel rests on, and magic as technique](/philosophy/index.md)\n"),
        "{twin}"
    );
}

#[test]
fn a_copy_with_no_ideas_has_no_figure() {
    let s = site();
    common::write(s.path(), "site/copy/philosophy.md", "Home.\n\nMore.\n");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let home = fs::read_to_string(out.join("philosophy/index.html")).unwrap();
    assert!(
        home.contains("<section class=\"lead\">\n<p>Home.</p>\n<p>More.</p>\n</section>"),
        "{home}"
    );
}

#[test]
fn the_wheel_page_sets_no_group_but_says_which_pass_the_wheel_stands_in() {
    let s = site();
    braided(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The Hub's cell says where the Wheel stands, and in which pass: the
    // pass is the group's full name, linked to its place on the Hub's page.
    assert!(
        home.contains("<p class=\"standing\">Standing at <a href=\"/wheel/hub/#release\">№ 3 Release</a> · <a href=\"/wheel/hub/#pass-1-the-body\">Pass 1 · The body</a></p>"),
        "{home}"
    );
    // It sets no group, strand or face: the Hub's page holds each.
    for part in [
        "class=\"ledger",
        "strand-head",
        "group-name",
        "#the-return",
        "class=\"number\"",
        "Coming soon",
    ] {
        assert!(!home.contains(part), "{part:?} in {home}");
    }
    assert!(
        !home.contains("<ul class=\"names\">"),
        "no station is named: {home}"
    );
    // The first group with no face after the last face says that more are
    // coming, on the Hub's page, once.
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert_eq!(hub.matches("Coming soon").count(), 1, "{hub}");
    assert!(
        cell_of(&hub, "still").contains("<span class=\"soon\">Coming soon</span>"),
        "{hub}"
    );
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    assert!(!twin.contains("Pass 1 · The body"), "{twin}");
    assert!(!twin.contains("coming soon"), "{twin}");
}

#[test]
fn the_marker_after_the_last_face_stands_on_its_domains_page_and_moves_on() {
    let s = site();
    first_pass(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The Wheel's page sets no pass and no marker: its directory leads to
    // the Hub's page, which holds them.
    for part in [
        "class=\"ledger",
        "map-faces",
        "group-name",
        "#separation",
        "Coming soon",
    ] {
        assert!(!home.contains(part), "{part:?} in {home}");
    }
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    // The first working not made after the last face, Separation's, says
    // that more are coming, and only it.
    assert!(
        cell_of(&hub, "separation").contains("<span class=\"name\">Separation</span><span class=\"soon\">Coming soon</span><span class=\"strand-of\">Clearing, by solve</span>"),
        "{hub}"
    );
    assert_eq!(hub.matches("Coming soon").count(), 1, "{hub}");
    // The figure draws a tick for each working, heavier for the six that
    // are made, and the hand on the last of them, which the key names by
    // its station, number first, and the Wheel's cell for the Hub says too.
    assert_eq!(home.matches("class=\"tick made\"").count(), 7, "{home}");
    assert!(
        home.contains("Where the Wheel stands: <a href=\"/wheel/hub/#apana\">№ 5 Apana</a>, in The Hub · Pass 1 · <a href=\"/entries/5-nadir/\">Nadir</a>"),
        "{home}"
    );
    assert!(
        home.contains("<p class=\"standing\">Standing at <a href=\"/wheel/hub/#apana\">№ 5 Apana</a> · <a href=\"/wheel/hub/#pass-1\">Pass 1</a></p>"),
        "{home}"
    );
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    assert!(
        twin.contains("The Wheel stands at № 5 **Apana**, in The Hub · Pass 1: [Nadir](/entries/5-nadir/index.md).\n"),
        "{twin}"
    );
    assert!(!twin.contains("coming soon"), "{twin}");

    // Once Separation's face is made, the mark moves on to the next.
    common::unkept_entry(s.path(), 6, "cupel", "Cupel");
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        cell_of(&hub, "samana")
            .contains("<span class=\"name\">Samana</span><span class=\"soon\">Coming soon</span>"),
        "{hub}"
    );
    assert_eq!(hub.matches("Coming soon").count(), 1, "{hub}");
}

/// A hub of one pass in two strands, as the Hub's passes are, and a group of
/// one list after it: the clearing set names the faces of entries 0 and 2,
/// the charging set those of 1 and 3, and each working carries its number.
fn braided(root: &Path) {
    common::parts(
        root,
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"Pass 1 · The body\"\ntext = \"The pass's line.\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"Burning\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set.station]]\nname = \"Melting\"\nseq = 2\nfaces = [\"meniscus\"]\n[[set]]\ngroup = \"Pass 1 · The body\"\nheading = \"Charging\"\n[[set.station]]\nname = \"Intake\"\nseq = 1\nfaces = [\"panthera\"]\n[[set.station]]\nname = \"Release\"\nseq = 3\nfaces = [\"nadir\"]\n[[set]]\ngroup = \"The return\"\n[[set.station]]\nname = \"Still\"\nseq = 4\n",
            "Told.\n",
        )],
    );
    entry(root, 0, "salt-and-void", "Salt & Void");
    entry(root, 1, "panthera", "Panthera");
    common::unkept_entry(root, 2, "meniscus", "Meniscus");
    common::unkept_entry(root, 3, "nadir", "Nadir");
}

#[test]
fn a_pass_is_set_as_a_ledger_on_its_domains_page_in_the_entries_order() {
    let s = site();
    braided(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The Wheel's page sets no pass: its directory names no face, and its
    // twin lists the domains alone, after the line on where the Wheel stands.
    let zones = elements(&home, "<section class=\"zones\"", "section");
    assert_eq!(zones.len(), 1, "{home}");
    assert!(
        !zones[0].contains("class=\"number\"") && !zones[0].contains("/entries/"),
        "{}",
        zones[0]
    );
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    let list = &twin[twin.find("\n- [").unwrap()..];
    assert!(
        !list.contains("/entries/") && !list.contains("[№ "),
        "{twin}"
    );
    assert!(
        twin.contains("The Wheel stands at № 3 **Release**, in The Hub · Pass 1: [Nadir](/entries/3-nadir/index.md).\n"),
        "{twin}"
    );

    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    // A pass of two strands is set as a ledger; a group of one list is not.
    assert_eq!(hub.matches("<section class=\"pass\" ").count(), 2, "{hub}");
    assert_eq!(hub.matches("<div class=\"ledger\">").count(), 1, "{hub}");
    // Each strand's heading stays a heading, at the head of its column; the
    // workings stand in one list, in the order of their numbers.
    assert_eq!(hub.matches("<h3 class=\"strand-head ").count(), 2, "{hub}");
    assert_eq!(hub.matches("<ol class=\"turns\">").count(), 1, "{hub}");
    assert_eq!(
        sequence(&hub, "pass-1-the-body"),
        sides(&[
            ("a", "burning"),
            ("b", "intake"),
            ("a", "melting"),
            ("b", "release"),
        ]),
        "{hub}"
    );
    // The braid is shown, not told: the page adds no word to the source's.
    for word in ["then", "braid<", "Braid"] {
        assert!(
            !hub[hub.find("<main").unwrap()..hub.find("</main>").unwrap()].contains(word),
            "{word}: {hub}"
        );
    }
    // A face not kept yet leads to its entry too.
    assert!(
        hub.contains("<li class=\"turn b made\" id=\"release\"><span class=\"breath b\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 3</span> <span class=\"name\">Release</span><span class=\"strand-of\">Charging</span></div>")
            && hub.contains("<a class=\"face-link\" href=\"/entries/3-nadir/\" tabindex=\"-1\" aria-hidden=\"true\"><div class=\"well\"><div class=\"dial dial-empty\""),
        "{hub}"
    );
    // Nothing is drawn between two workings: the page holds no stroke of
    // its own in a pass.
    assert!(!hub.contains("class=\"cross"), "{hub}");
    for part in [
        "<nav class=\"passes\" aria-label=\"On this page\"><ol><li><a href=\"#pass-1-the-body\">Pass 1 · The body</a></li><li><a href=\"#the-return\">The return</a></li></ol></nav>",
        "<section class=\"pass\" id=\"pass-1-the-body\">\n<h2 class=\"group\">Pass 1 · The body</h2>\n<div class=\"pass-theme\"><p>The pass's line.</p>\n</div>\n<div class=\"ledger\">\n<h3 class=\"strand-head a\"><span class=\"breath a\" aria-hidden=\"true\"></span><a class=\"term\" href=\"/glossary/#clearing\">Clearing</a></h3>\n<h3 class=\"strand-head b\"><span class=\"breath b\" aria-hidden=\"true\"></span><a class=\"term\" href=\"/glossary/#charging\">Charging</a></h3>\n<ol class=\"turns\">\n<li class=\"turn a made\" id=\"burning\"><span class=\"breath a\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 0</span> <span class=\"name\">Burning</span><span class=\"strand-of\">Clearing</span></div>",
        // Each working names its strand to a reader who cannot see its
        // column, once, with no colon.
        "<span class=\"name\">Release</span><span class=\"strand-of\">Charging</span>",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }

    // The strand's hidden names are no part of what a reader searches for.
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    assert!(!index.contains("Release Charging"), "{index}");
    assert!(!index.contains("Charging: Release"), "{index}");
    // The twin lists the pass in the same sequence, the strand named on
    // each line.
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        twin.contains("\n## Pass 1 · The body\n\nThe pass's line.\n\n- № 0 **Burning** (Clearing): [Salt & Void](/entries/0-salt-and-void/index.md)\n- № 1 **Intake** (Charging): [Panthera](/entries/1-panthera/index.md)\n- № 2 **Melting** (Clearing): [Meniscus](/entries/2-meniscus/index.md)\n- № 3 **Release** (Charging): [Nadir](/entries/3-nadir/index.md)\n"),
        "{twin}"
    );
    assert!(
        twin.contains("\n## The return\n\n- № 4 **Still**\n"),
        "{twin}"
    );

    // An entry's foot names its neighbours, with arrows, and between them
    // its place: its part and its pass.
    let page = fs::read_to_string(out.join("entries/1-panthera/index.html")).unwrap();
    assert!(
        page.contains("<nav class=\"path-nav\" aria-label=\"The path\"><a rel=\"prev\" href=\"/entries/0-salt-and-void/\"><span class=\"dir\">←</span> Salt &amp; Void</a><a rel=\"up\" href=\"/wheel/hub/#intake\">The Hub · Pass 1</a><a rel=\"next\" href=\"/entries/2-meniscus/\">Meniscus <span class=\"dir\">→</span></a></nav>"),
        "{page}"
    );
    for word in ["Before", "After"] {
        assert!(!page.contains(&format!(">{word}<")), "{word}");
    }
    let twin = fs::read_to_string(out.join("entries/1-panthera/index.md")).unwrap();
    assert!(
        twin.ends_with("\n← [Salt & Void](/entries/0-salt-and-void/index.md) · [The Hub · Pass 1](/wheel/hub/index.md) · [Meniscus](/entries/2-meniscus/index.md) →\n"),
        "{twin}"
    );
}

#[test]
fn a_strands_heading_links_its_terms_once_on_the_page() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Clearing, by solve\"\n[[set.station]]\nname = \"Burning\"\nseq = 0\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Charging, by the five vayus\"\n[[set.station]]\nname = \"Intake\"\nseq = 1\n[[set]]\ngroup = \"Pass 2\"\nheading = \"Clearing, by wu\"\n[[set.station]]\nname = \"Still\"\nseq = 2\n",
            "Told.\n",
        )],
    );
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Clearing\"\nforms = [\"Clearing\"]\ndefinition = \"Making space.\"\nown = true\n\n[[term]]\nname = \"Solve\"\nforms = [\"solve\"]\ndefinition = \"Dissolving.\"\nown = true\n\n[[term]]\nname = \"Vayus\"\nforms = [\"five vayus\"]\ndefinition = \"Winds.\"\nown = true\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    for part in [
        // A term is linked in the heading that names it,
        "<h3 class=\"strand-head a\"><span class=\"breath a\" aria-hidden=\"true\"></span><a class=\"term\" href=\"/glossary/#clearing\">Clearing</a>, by <a class=\"term\" href=\"/glossary/#solve\">solve</a></h3>",
        "<h3 class=\"strand-head b\"><span class=\"breath b\" aria-hidden=\"true\"></span>Charging, by the <a class=\"term\" href=\"/glossary/#vayus\">five vayus</a></h3>",
        // and a term the headings repeat is linked in the first alone.
        "<h3 class=\"label\">Clearing, by wu</h3>",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }
    // The glossary's locators count a heading's terms as the page's.
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(
        glossary.contains("<dd><p>Dissolving.</p>\n<p class=\"locators\"><a href=\"/wheel/hub/\">The Hub</a></p></dd>"),
        "{glossary}"
    );
    // A twin links no term.
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        twin.contains(
            "\n- № 0 **Burning** (Clearing, by solve)\n- № 1 **Intake** (Charging, by the five vayus)\n"
        ),
        "{twin}"
    );
    // A set alone under its heading keeps the heading.
    assert!(
        twin.contains("\n### Clearing, by wu\n\n- № 2 **Still**\n"),
        "{twin}"
    );
}

/// A working with an anchor of its own stands under it on its part's page,
/// and its entry's foot leads to it there.
#[test]
fn a_working_stands_under_its_own_anchor() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"Pass 1\"\n[[set.station]]\nname = \"Viriya\"\nseq = 0\n[[set]]\ngroup = \"Pass 2\"\n[[set.station]]\nname = \"Viriya\"\nanchor = \"viriya-bala\"\nseq = 1\nfaces = [\"panthera\"]\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 1, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    for part in [
        "<li class=\"station\" id=\"viriya\">",
        "<li class=\"station made\" id=\"viriya-bala\">",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }
    let page = fs::read_to_string(out.join("entries/1-panthera/index.html")).unwrap();
    assert!(
        page.contains("<a rel=\"up\" href=\"/wheel/hub/#viriya-bala\">The Hub · Pass 2</a>"),
        "{page}"
    );
}

#[test]
fn a_pass_of_one_list_stands_between_two_ledgers_as_a_list() {
    // A pass of two strands, a group of one list, and a pass of two
    // strands: each pass is a ledger of its own, and the list between them
    // is a list. Nothing joins one pass to the next.
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"One\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"A1\"\nseq = 0\n[[set]]\ngroup = \"One\"\nheading = \"Charging\"\n[[set.station]]\nname = \"B1\"\nseq = 1\n[[set]]\ngroup = \"Between\"\n[[set.station]]\nname = \"M\"\nseq = 2\n[[set]]\ngroup = \"Two\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"A2\"\nseq = 3\n[[set]]\ngroup = \"Two\"\nheading = \"Charging\"\n[[set.station]]\nname = \"B2\"\nseq = 4\n",
            "Told.\n",
        )],
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        hub.contains(
            "<section class=\"pass\" id=\"two\">\n<h2 class=\"group\">Two</h2>\n<div class=\"ledger\">\n<h3 class=\"strand-head a\"><span class=\"breath a\" aria-hidden=\"true\"></span>Clearing</h3>"
        ),
        "{hub}"
    );
    assert!(
        hub.contains(
            "<section class=\"pass\" id=\"between\">\n<h2 class=\"group\">Between</h2>\n<ol class=\"stations\">\n<li class=\"station\" id=\"m\">"
        ),
        "{hub}"
    );
    assert_eq!(hub.matches("<div class=\"ledger\">").count(), 2, "{hub}");
    let main = &hub[hub.find("<main").unwrap()..hub.find("</main>").unwrap()];
    assert!(!main.contains("<svg"), "{main}");
}

#[test]
fn the_mark_after_the_last_face_passes_on_to_the_next_part() {
    // The hub's faces are all made, so the next part's page says that more
    // are coming, beside its first station; the Wheel's page and its twin
    // say nothing of it.
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let far = fs::read_to_string(out.join("wheel/far/index.html")).unwrap();
    assert!(
        cell_of(&far, "water")
            .contains("<span class=\"name\">Water</span><span class=\"soon\">Coming soon</span>"),
        "{far}"
    );
    assert_eq!(far.matches("Coming soon").count(), 1, "{far}");
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert_eq!(hub.matches("Coming soon").count(), 0, "{hub}");
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert_eq!(home.matches("Coming soon").count(), 0, "{home}");
    assert!(!home.contains("#water"), "{home}");
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    assert!(
        !twin.contains("oming soon") && !twin.contains("Water"),
        "{twin}"
    );
}

/// The workings of the pass at `anchor` on a part's page, in the page's
/// order: each one's side, `a` for the first strand and `b` for the second,
/// and its anchor.
fn sequence(page: &str, anchor: &str) -> Vec<(String, String)> {
    let from = page
        .find(&format!("<section class=\"pass\" id=\"{anchor}\">"))
        .unwrap();
    let pass = &page[from..from + page[from..].find("</section>").unwrap()];
    pass.split("<li class=\"turn ")
        .skip(1)
        .map(|item| {
            let (classes, rest) = item.split_once("\" id=\"").unwrap();
            let side = classes.split(' ').next().unwrap();
            (side.to_owned(), rest[..rest.find('"').unwrap()].to_owned())
        })
        .collect()
}

fn sides(order: &[(&str, &str)]) -> Vec<(String, String)> {
    order
        .iter()
        .map(|(side, name)| ((*side).to_owned(), (*name).to_owned()))
        .collect()
}

/// A hub as the Hub is: an apex of two made workings, then a first pass
/// whose clearing strand has three workings and whose charging strand five,
/// the first two of each made, as entries 2 to 5 in turn; and a second pass
/// with nothing made. Each working carries its number in the Wheel's
/// canonical sequence, as the Hub's own do.
fn first_pass(root: &Path) {
    common::parts(
        root,
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"The apex\"\n[[set.station]]\nname = \"Banishing\"\nseq = 0\n[[set.station]]\nname = \"Strength\"\nseq = 1\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Clearing, by solve\"\n[[set.station]]\nname = \"Calcination\"\nseq = 2\nline = \"Burning off.\"\n[[set.station]]\nname = \"Dissolution\"\nseq = 4\n[[set.station]]\nname = \"Separation\"\nseq = 6\nline = \"Signal from noise.\"\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Charging, by the five winds\"\n[[set.station]]\nname = \"Prana\"\nseq = 3\n[[set.station]]\nname = \"Apana\"\nseq = 5\n[[set.station]]\nname = \"Samana\"\nseq = 7\n[[set.station]]\nname = \"Udana\"\nseq = 8\n[[set.station]]\nname = \"Vyana\"\nseq = 9\n[[set]]\ngroup = \"Pass 2\"\nheading = \"Clearing, by the doors\"\n[[set.station]]\nname = \"Sunnata\"\nseq = 10\n[[set.station]]\nname = \"Animitta\"\nseq = 12\n[[set.station]]\nname = \"Appanihita\"\nseq = 14\n[[set]]\ngroup = \"Pass 2\"\nheading = \"Charging, by the bases\"\n[[set.station]]\nname = \"Chanda\"\nseq = 11\n[[set.station]]\nname = \"Viriya\"\nseq = 13\n[[set.station]]\nname = \"Citta\"\nseq = 15\n[[set.station]]\nname = \"Vimamsa\"\nseq = 16\n",
            "Told.\n",
        )],
    );
    entry(root, 0, "salt-and-void", "Salt & Void");
    entry(root, 1, "panthera", "Panthera");
    common::unkept_entry(root, 2, "datum-zero", "Datum Zero");
    common::unkept_entry(root, 3, "tide-basin", "Tide Basin");
    common::unkept_entry(root, 4, "meniscus", "Meniscus");
    common::unkept_entry(root, 5, "nadir", "Nadir");
}

#[test]
fn a_braided_pass_stands_in_the_order_of_its_workings_numbers() {
    let s = site();
    first_pass(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    // The first pass stands as its numbers have it, 2 to 9: a clearing and
    // a charge by turns, and then the rest of the longer strand.
    assert_eq!(
        sequence(&hub, "pass-1"),
        sides(&[
            ("a", "calcination"),
            ("b", "prana"),
            ("a", "dissolution"),
            ("b", "apana"),
            ("a", "separation"),
            ("b", "samana"),
            ("b", "udana"),
            ("b", "vyana"),
        ]),
        "{hub}"
    );
    // A pass with nothing made stands by its numbers as well.
    assert_eq!(
        sequence(&hub, "pass-2"),
        sides(&[
            ("a", "sunnata"),
            ("b", "chanda"),
            ("a", "animitta"),
            ("b", "viriya"),
            ("a", "appanihita"),
            ("b", "citta"),
            ("b", "vimamsa"),
        ]),
        "{hub}"
    );
    // A working keeps what it showed: its face's link, its name, its line
    // and its entry's link; one not made yet, its name and its line.
    for part in [
        "<li class=\"turn a made\" id=\"calcination\"><span class=\"breath a\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 2</span> <span class=\"name\">Calcination</span><span class=\"strand-of\">Clearing, by solve</span></div><span class=\"line\">Burning off.</span><ul class=\"station-faces\"><li><a class=\"face-link\" href=\"/entries/2-datum-zero/\" tabindex=\"-1\" aria-hidden=\"true\">",
        "<a class=\"face-name\" href=\"/entries/2-datum-zero/\">Datum Zero</a></li></ul></div></li>",
        "<li class=\"turn a\" id=\"separation\"><span class=\"breath a\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"name\">Separation</span><span class=\"soon\">Coming soon</span><span class=\"strand-of\">Clearing, by solve</span></div><span class=\"line\">Signal from noise.</span></div></li>",
        // Every working has the one form, whatever stands before it.
        "<li class=\"turn b\" id=\"vyana\"><span class=\"breath b\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"name\">Vyana</span><span class=\"strand-of\">Charging, by the five winds</span></div></div></li>",
    ] {
        assert!(hub.contains(part), "{part:?} in {hub}");
    }
    // A pass with a face and a pass with none are both ledgers, in the one
    // form.
    assert!(
        hub.contains(
            "<section class=\"pass\" id=\"pass-1\">\n<h2 class=\"group\">Pass 1</h2>\n<div class=\"ledger\">\n<h3 class=\"strand-head a\">"
        ),
        "{hub}"
    );
    assert!(
        hub.contains(
            "<section class=\"pass\" id=\"pass-2\">\n<h2 class=\"group\">Pass 2</h2>\n<div class=\"ledger\">\n<h3 class=\"strand-head a\">"
        ),
        "{hub}"
    );
    // The apex, one list, names no strand.
    let apex = &hub[hub.find("id=\"the-apex\"").unwrap()..hub.find("id=\"pass-1\"").unwrap()];
    assert!(!apex.contains("strand"), "{apex}");
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        twin.contains("\n## Pass 1\n\n- № 2 **Calcination** (Clearing, by solve): [Datum Zero](/entries/2-datum-zero/index.md) — Burning off.\n- № 3 **Prana** (Charging, by the five winds): [Tide Basin](/entries/3-tide-basin/index.md)\n- № 4 **Dissolution** (Clearing, by solve): [Meniscus](/entries/4-meniscus/index.md)\n- № 5 **Apana** (Charging, by the five winds): [Nadir](/entries/5-nadir/index.md)\n- № 6 **Separation** (Clearing, by solve): Signal from noise.\n- № 7 **Samana** (Charging, by the five winds)\n- № 8 **Udana** (Charging, by the five winds)\n- № 9 **Vyana** (Charging, by the five winds)\n\n## Pass 2\n\n- № 10 **Sunnata** (Clearing, by the doors)\n- № 11 **Chanda** (Charging, by the bases)\n"),
        "{twin}"
    );
}

#[test]
fn a_new_entry_leaves_the_braid_in_its_order() {
    let s = site();
    first_pass(s.path());
    // Separation's face is made, as entry 6, its working's number: the
    // sources of the Wheel's parts are as they were, and so is the order.
    common::unkept_entry(s.path(), 6, "cupel", "Cupel");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert_eq!(
        sequence(&hub, "pass-1"),
        sides(&[
            ("a", "calcination"),
            ("b", "prana"),
            ("a", "dissolution"),
            ("b", "apana"),
            ("a", "separation"),
            ("b", "samana"),
            ("b", "udana"),
            ("b", "vyana"),
        ]),
        "{hub}"
    );
    assert!(
        hub.contains("<li class=\"turn a made\" id=\"separation\"><span class=\"breath a\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 6</span> <span class=\"name\">Separation</span>")
            && hub.contains("<a class=\"face-link\" href=\"/entries/6-cupel/\""),
        "{hub}"
    );
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        twin.contains("\n- № 6 **Separation** (Clearing, by solve): [Cupel](/entries/6-cupel/index.md) — Signal from noise.\n- № 7 **Samana** (Charging, by the five winds)\n"),
        "{twin}"
    );
}

#[test]
fn a_domain_twin_names_its_made_stations_number_first_with_their_faces() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Clearing, by solve\"\n[[set.station]]\nname = \"Banishing\"\nseq = 0\nline = \"Where it begins.\"\n[[set.station]]\nname = \"Dissolution\"\nseq = 2\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Charging, by draw\"\n[[set.station]]\nname = \"Strength\"\nseq = 1\nline = \"Held.\"\n[[set.station]]\nname = \"Draw\"\nseq = 3\n",
            "Told.\n",
        )],
    );
    // A chord of two at № 0, one face at № 1 and at № 2.
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 0, "panthera", "Panthera");
    common::keep(s.path(), "marrow");
    entry(s.path(), 1, "marrow", "Marrow");
    common::unkept_entry(s.path(), 2, "meniscus", "Meniscus");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    // The station's number stands with the station; its faces follow the
    // strand, each a link by its name alone, a chord's joined by a comma;
    // the station's line comes after them, set off by a dash.
    assert!(
        twin.contains("\n- № 0 **Banishing** (Clearing, by solve): [Salt & Void](/entries/0-salt-and-void/index.md), [Panthera](/entries/0-panthera/index.md) — Where it begins.\n"),
        "{twin}"
    );
    assert!(
        twin.contains("\n- № 1 **Strength** (Charging, by draw): [Marrow](/entries/1-marrow/index.md) — Held.\n"),
        "{twin}"
    );
    // A station with a face and no line ends on its face.
    assert!(
        twin.contains("\n- № 2 **Dissolution** (Clearing, by solve): [Meniscus](/entries/2-meniscus/index.md)\n"),
        "{twin}"
    );
    // No face's link carries a number.
    assert!(!twin.contains("[№ "), "{twin}");
}

#[test]
fn an_unmade_station_keeps_its_line_in_the_twin() {
    let s = site();
    first_pass(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    // Neither a face nor its dash stands on a station that holds none.
    for line in [
        "\n- № 6 **Separation** (Clearing, by solve): Signal from noise.\n",
        "\n- № 7 **Samana** (Charging, by the five winds)\n",
        "\n- № 8 **Udana** (Charging, by the five winds)\n",
    ] {
        assert!(twin.contains(line), "{line:?} in {twin}");
    }
}

#[test]
fn a_workings_strand_is_said_by_its_place_alone() {
    let s = site();
    first_pass(s.path());
    common::fact(s.path(), "5-nadir", "tags = [\"element:earth\"]");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    // Apana stands in the charging strand. Its entry's place says so, as the
    // Hub's ledger does, and no tag says otherwise beside it.
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        hub.contains("<li class=\"turn b made\" id=\"apana\">")
            && hub.contains("<span class=\"name\">Apana</span><span class=\"strand-of\">Charging, by the five winds</span>"),
        "{hub}"
    );
    let page = fs::read_to_string(out.join("entries/5-nadir/index.html")).unwrap();
    assert!(
        page.contains("<nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#pass-1\">Pass 1</a> / Charging, by the five winds</nav>"),
        "{page}"
    );
    let twin = fs::read_to_string(out.join("entries/5-nadir/index.md")).unwrap();
    assert!(
        twin.contains("\n- Place: [The Hub](/wheel/hub/index.md) / Pass 1 / Charging, by the five winds: № 5 Apana\n"),
        "{twin}"
    );
    // A station in a group of one set stands in no strand, and its place
    // names none.
    let zero = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(
        zero.contains("<nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#the-apex\">The apex</a></nav>"),
        "{zero}"
    );
}

#[test]
fn a_braids_order_is_its_numbers_whatever_a_rule_would_make_of_it() {
    let s = site();
    // Numbers that no rule of alternation gives: three charges together, a
    // working not yet made before a made one, a strand listed out of its
    // numbers' order, and a pass that opens on a charge.
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"Late\"\nseq = 4\nfaces = [\"meniscus\"]\n[[set.station]]\nname = \"Early\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set.station]]\nname = \"Open\"\nseq = 5\n[[set]]\ngroup = \"Pass 1\"\nheading = \"Charging\"\n[[set.station]]\nname = \"First\"\nseq = 2\n[[set.station]]\nname = \"Mid\"\nseq = 1\nfaces = [\"panthera\"]\n[[set.station]]\nname = \"Second\"\nseq = 3\n[[set.station]]\nname = \"Third\"\nseq = 6\n[[set]]\ngroup = \"Pass 2\"\nheading = \"Clearing\"\n[[set.station]]\nname = \"Still\"\nseq = 9\n[[set.station]]\nname = \"Made\"\nseq = 8\nfaces = [\"nadir\"]\n[[set]]\ngroup = \"Pass 2\"\nheading = \"Charging\"\n[[set.station]]\nname = \"Wind\"\nseq = 7\n[[set]]\ngroup = \"Pass 3\"\nheading = \"One\"\n[[set.station]]\nname = \"Uno\"\nseq = 10\n[[set]]\ngroup = \"Pass 3\"\nheading = \"Two\"\n[[set.station]]\nname = \"Due\"\nseq = 11\n[[set]]\ngroup = \"Pass 3\"\nheading = \"Three\"\n[[set.station]]\nname = \"Tre\"\nseq = 12\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::unkept_entry(s.path(), 4, "meniscus", "Meniscus");
    common::unkept_entry(s.path(), 8, "nadir", "Nadir");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    // The pass stands by its numbers, 0 to 6, and by nothing else.
    assert_eq!(
        sequence(&hub, "pass-1"),
        sides(&[
            ("a", "early"),
            ("b", "mid"),
            ("b", "first"),
            ("b", "second"),
            ("a", "late"),
            ("a", "open"),
            ("b", "third"),
        ]),
        "{hub}"
    );
    // So does the next, 7 to 9: its charge first, though it is not made
    // and the made clearing is.
    assert_eq!(
        sequence(&hub, "pass-2"),
        sides(&[("b", "wind"), ("a", "made"), ("a", "still")]),
        "{hub}"
    );
    // No number shows for a working with no entry, and none but its
    // entry's for one that has one.
    let pass = &hub[hub.find("id=\"pass-1\"").unwrap()..hub.find("id=\"pass-2\"").unwrap()];
    assert_eq!(pass.matches("class=\"station-num\"").count(), 3, "{pass}");
    for n in [0, 1, 4] {
        assert!(
            pass.contains(&format!("<span class=\"station-num\">№ {n}</span>")),
            "{pass}"
        );
    }
    let twin = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(
        twin.contains("\n## Pass 1\n\n- № 0 **Early** (Clearing): [Salt & Void](/entries/0-salt-and-void/index.md)\n- № 1 **Mid** (Charging): [Panthera](/entries/1-panthera/index.md)\n- № 2 **First** (Charging)\n- № 3 **Second** (Charging)\n- № 4 **Late** (Clearing): [Meniscus](/entries/4-meniscus/index.md)\n- № 5 **Open** (Clearing)\n- № 6 **Third** (Charging)\n\n## Pass 2\n\n- № 7 **Wind** (Charging)\n- № 8 **Made** (Clearing): [Nadir](/entries/8-nadir/index.md)\n- № 9 **Still** (Clearing)\n"),
        "{twin}"
    );
    // A group of three headed sets is no pass of two strands: each keeps
    // its own list.
    assert_eq!(hub.matches("<ol class=\"turns\">").count(), 2, "{hub}");
    assert_eq!(
        hub.matches("<div class=\"strand\"><h3 class=\"label\">")
            .count(),
        3,
        "{hub}"
    );
    assert!(
        twin.contains("\n## Pass 3\n\n### One\n\n- № 10 **Uno**\n\n### Two\n\n- № 11 **Due**\n\n### Three\n\n- № 12 **Tre**\n"),
        "{twin}"
    );
}

#[test]
fn the_glossary_is_a_second_way_through_the_method_included() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\"]\ndefinition = \"Where it begins.\"\nown = true\n\n[[term]]\nname = \"Carrier seal\"\nforms = [\"carrier seal\"]\ndefinition = \"A seal.\"\nown = true\n\n[[term]]\nname = \"The Braid\"\nforms = [\"the Braid\"]\ndefinition = \"Two in turn.\"\nown = true\n",
    );
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "Philosophy, with the Braid.\n",
    );
    common::write(
        s.path(),
        "site/copy/method.md",
        "The zero point and a carrier seal.\n",
    );
    common::write(s.path(), "site/copy/colophon.md", "Kept.\n");
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "The zero point.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    let at = |id: &str| glossary.find(&format!("<dt id=\"{id}\">")).unwrap();
    assert!(
        at("the-braid") < at("carrier-seal") && at("carrier-seal") < at("zero-point"),
        "The Braid stands under B"
    );
    assert!(
        !glossary.contains("Used in"),
        "the locators stand unlabelled"
    );
    for part in [
        "<nav class=\"letters\" aria-label=\"Letters\"><a href=\"#the-braid\">B</a><a href=\"#carrier-seal\">C</a><a href=\"#zero-point\">Z</a></nav>",
        "<dd><p>Two in turn.</p>\n<p class=\"locators\"><a href=\"/philosophy/\">Philosophy</a></p></dd>",
        "<dd><p>Where it begins.</p>\n<p class=\"locators\"><a href=\"/method/\">The method</a>, <a href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a></p></dd>",
        "<dd><p>A seal.</p>\n<p class=\"locators\"><a href=\"/method/\">The method</a></p></dd>",
    ] {
        assert!(glossary.contains(part), "{part:?} in {glossary}");
    }
    let twin = fs::read_to_string(out.join("glossary/index.md")).unwrap();
    assert!(
        twin.contains("## Zero point\n\nWhere it begins.\n\n[The method](/method/index.md), [Salt & Void](/entries/0-salt-and-void/index.md)\n"),
        "{twin}"
    );
    assert!(
        twin.find("## The Braid").unwrap() < twin.find("## Carrier seal").unwrap(),
        "{twin}"
    );
}

#[test]
fn a_link_to_the_method_leads_to_it_and_in_a_twin_to_its_twin() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\"]\ndefinition = \"Where it begins, by [the method](/method/).\"\nown = true\n",
    );
    common::write(
        s.path(),
        "site/copy/philosophy.md",
        "Home: [the method](/method/), [a term](/glossary/#zero-point), [the code](/faces/salt-and-void/watchface.xml) and [elsewhere](https://example.org/method/).\n",
    );
    common::write(
        s.path(),
        "site/wheel/0-hub.md",
        "Told by [the method](/method/).\n",
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "Made by [the method](/method/) in [the Hub](/wheel/hub/).\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();
    for page in [
        "philosophy/index.html",
        "wheel/hub/index.html",
        "glossary/index.html",
        "entries/0-salt-and-void/index.html",
    ] {
        let html = read(page);
        let main = &html[html.find("<main").unwrap()..html.find("</main>").unwrap()];
        assert!(
            main.contains("<a href=\"/method/\">the method</a>"),
            "{page}: {main}"
        );
    }
    let home = read("philosophy/index.md");
    assert!(
        home.contains("Home: [the method](/method/index.md), [a term](/glossary/index.md#zero-point), [the code](/faces/salt-and-void/watchface.xml) and [elsewhere](https://example.org/method/).\n"),
        "{home}"
    );
    assert!(read("wheel/hub/index.md").contains("Told by [the method](/method/index.md).\n"));
    assert!(
        read("glossary/index.md").contains("Where it begins, by [the method](/method/index.md).\n")
    );
    assert!(
        read("entries/0-salt-and-void/index.md").contains(
            "Made by [the method](/method/index.md) in [the Hub](/wheel/hub/index.md).\n"
        )
    );
    let feed = read("feed.xml");
    assert!(
        feed.contains(
            "&lt;a href=&quot;https://escapewheel.org/method/&quot;&gt;the method&lt;/a&gt;"
        ),
        "{feed}"
    );
}

#[test]
fn with_no_tags_there_are_no_tag_pages() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    assert!(!out.join("tags").exists());
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(
        !page.contains("class=\"tags\"") && !page.contains("/tags/"),
        "{page}"
    );
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(
        !twin.contains("Tags") && !twin.contains("Condition"),
        "{twin}"
    );
    assert!(
        !fs::read_to_string(common::asset(&out, "assets/search.json"))
            .unwrap()
            .contains("\"tags\""),
        "no record carries tags"
    );
    for file in ["llms.txt", "sitemap.xml", "feed.xml", "index.html"] {
        let text = fs::read_to_string(common::asset(&out, file)).unwrap();
        assert!(!text.contains("/tags/"), "{file}: {text}");
    }
}

#[test]
fn a_tag_has_its_page_under_its_facet_and_the_tags_their_index() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    // Made-up tags, for the test alone, listed out of the facets' order.
    common::fact(
        s.path(),
        "0-salt-and-void",
        "tags = [\"element:void\", \"condition:made-up\", \"state:made-up\", \"condition:fixture\"]",
    );
    common::fact(
        s.path(),
        "1-panthera",
        "tags = [\"element:earth\", \"condition:made-up\"]",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();

    // The entry groups its tags by facet, in the facets' order, each facet
    // labelled and each value a link, its hyphens shown as spaces. The
    // list stands in the entry's facts, after the face's data and before
    // the key.
    let page = read("entries/0-salt-and-void/index.html");
    assert_in_order(
        &page,
        &[
            "<div class=\"entry-end\">\n<section class=\"section\" aria-labelledby=\"metadata\"",
            "</dl>\n<dl class=\"tags\" aria-label=\"Tags\">",
            "</dl>\n<p class=\"share\">",
        ],
    );
    assert!(
        page.contains(concat!(
            "<dl class=\"tags\" aria-label=\"Tags\">\n",
            "<div><dt>Condition</dt><dd><a rel=\"tag\" href=\"/tags/condition/made-up/\">made up</a>, <a rel=\"tag\" href=\"/tags/condition/fixture/\">fixture</a></dd></div>\n",
            "<div><dt>State</dt><dd><a rel=\"tag\" href=\"/tags/state/made-up/\">made up</a></dd></div>\n",
            "<div><dt>Element</dt><dd><a rel=\"tag\" href=\"/tags/element/void/\">void</a></dd></div>\n",
            "</dl>\n",
        )),
        "{page}"
    );
    let twin = read("entries/0-salt-and-void/index.md");
    assert!(
        twin.contains(concat!(
            "- Condition: [made up](/tags/condition/made-up/index.md), [fixture](/tags/condition/fixture/index.md)\n",
            "- State: [made up](/tags/state/made-up/index.md)\n",
            "- Element: [void](/tags/element/void/index.md)\n",
        )),
        "{twin}"
    );

    // A tag's page lists its entries in the Wheel's order, each with its
    // face, its working and its line. Its facet is named over it, and
    // leads up to the facet's page.
    let tag = read("tags/condition/made-up/index.html");
    for part in [
        "<title>made up · Condition · escapewheel.org</title>",
        "<meta name=\"description\" content=\"The Wheel&#39;s entries tagged condition: made up.\">",
        "<a class=\"up\" href=\"/tags/condition/\">Condition</a>",
        "<h1>made up</h1>",
        "<li class=\"station made\">\n<a class=\"face-link\" href=\"/entries/0-salt-and-void/\" tabindex=\"-1\" aria-hidden=\"true\"><div class=\"well\">",
        "<span class=\"name\"><span class=\"number\">№ 0</span> Clearing</span><span class=\"line\">A made-up line.</span><a class=\"entry-link\" href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a>",
        "<a class=\"entry-link\" href=\"/entries/1-panthera/\">Panthera</a>",
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"/tags/condition/made-up/index.md\">",
    ] {
        assert!(tag.contains(part), "{part:?} in {tag}");
    }
    assert!(
        tag.find("/entries/0-salt-and-void/").unwrap() < tag.find("/entries/1-panthera/").unwrap()
    );
    // The same value under another facet is another tag, with its own page.
    let state = read("tags/state/made-up/index.html");
    assert!(
        state.contains("<a class=\"up\" href=\"/tags/state/\">State</a>")
            && state.contains("/entries/0-salt-and-void/")
            && !state.contains("/entries/1-panthera/"),
        "{state}"
    );
    assert_eq!(
        read("tags/condition/made-up/index.md"),
        "# made up\n\n[Condition](/tags/condition/index.md)\n\n- [№ 0 Clearing · Salt & Void](/entries/0-salt-and-void/index.md): The Hub, The apex: Clearing. A made-up line.\n- [№ 1 Strength · Panthera](/entries/1-panthera/index.md): The Hub, The apex: Strength.\n"
    );

    // A facet's page says what the facet is and names its values in use,
    // in alphabetical order, as one list. Nothing counts a tag's entries.
    let facet = read("tags/condition/index.html");
    for part in [
        "<title>Conditions · Tags · escapewheel.org</title>",
        "<a class=\"up\" href=\"/tags/\">Tags</a>",
        "<h1>Conditions</h1>",
        "<p class=\"facet-note\">What a face meets: the condition its working is set against, by association in its tradition or in the Wheel&#39;s reading of it.</p>",
        "<ul class=\"tag-index\"><li><a href=\"/tags/condition/fixture/\">fixture</a></li><li><a href=\"/tags/condition/made-up/\">made up</a></li></ul>",
    ] {
        assert!(facet.contains(part), "{part:?} in {facet}");
    }
    assert_eq!(
        read("tags/condition/index.md"),
        "# Conditions\n\n[Tags](/tags/index.md)\n\nWhat a face meets: the condition its working is set against, by association in its tradition or in the Wheel's reading of it.\n\n- [fixture](/tags/condition/fixture/index.md)\n- [made up](/tags/condition/made-up/index.md)\n"
    );
    for page in [
        "tags/index.html",
        "tags/condition/index.html",
        "tags/index.md",
        "tags/condition/index.md",
    ] {
        let page = read(page);
        // The footer's Witnesses link is outside the tag listing.
        let listing = page.split("</main>").next().unwrap();
        assert!(
            !listing.contains("class=\"count\"") && !listing.contains("(2)"),
            "{listing}"
        );
    }
    // A closed facet's values stand in the facet's own order.
    assert!(
        read("tags/element/index.html").contains("<ul class=\"tag-index\"><li><a href=\"/tags/element/void/\">void</a></li><li><a href=\"/tags/element/earth/\">earth</a></li></ul>"),
        "{}",
        read("tags/element/index.html")
    );
    // No facet says whether a working clears or charges: its strand does.
    assert!(!out.join("tags/direction").exists());
    // A facet no entry uses has no page.
    assert!(!out.join("tags/lineage").exists());
    assert!(!out.join("tags/body").exists());

    // The index groups the tags by facet, in the facets' order, each facet
    // under its name, which leads to its page.
    let index = read("tags/index.html");
    for part in [
        "<title>Tags · escapewheel.org</title>",
        "<h1>Tags</h1>",
        "<meta name=\"description\" content=\"The tags of the Wheel&#39;s entries, by facet.\">",
        "<section class=\"facet\" aria-labelledby=\"condition\"><h2 class=\"label\" id=\"condition\"><a href=\"/tags/condition/\">Conditions</a></h2>",
        "<li><a href=\"/tags/state/made-up/\">made up</a></li>",
    ] {
        assert!(index.contains(part), "{part:?} in {index}");
    }
    let at = |id: &str| index.find(&format!("id=\"{id}\"")).unwrap();
    assert!(at("condition") < at("state") && at("state") < at("element"));
    assert!(
        !index.contains("id=\"lineage\"") && !index.contains("id=\"body\""),
        "{index}"
    );
    assert_eq!(
        read("tags/index.md"),
        concat!(
            "# Tags\n\n",
            "## Conditions\n\nWhat a face meets: the condition its working is set against, by association in its tradition or in the Wheel's reading of it.\n\n- [fixture](/tags/condition/fixture/index.md)\n- [made up](/tags/condition/made-up/index.md)\n\n",
            "## States\n\nThe state a working names, as already so.\n\n- [made up](/tags/state/made-up/index.md)\n\n",
            "## Elements\n\nA face's element: void, earth, water, fire, or air.\n\n- [void](/tags/element/void/index.md)\n- [earth](/tags/element/earth/index.md)\n",
        )
    );

    // Crawlers, agents and feed readers have them too.
    let sitemap = read("sitemap.xml");
    let mut last = 0;
    for path in [
        "/tags/",
        "/tags/condition/",
        "/tags/condition/fixture/",
        "/tags/condition/made-up/",
        "/tags/state/",
        "/tags/state/made-up/",
        "/tags/element/",
        "/tags/element/void/",
        "/tags/element/earth/",
    ] {
        let at = sitemap
            .find(&format!(
                "<url><loc>https://escapewheel.org{path}</loc></url>"
            ))
            .unwrap_or_else(|| panic!("{path}: {sitemap}"));
        assert!(at > last, "{path} stands in its order: {sitemap}");
        last = at;
    }
    let llms = read("llms.txt");
    assert!(
        llms.contains("- [Tags](https://escapewheel.org/tags/index.md): the entries by tag, in five facets: condition, state, lineage, element, and body\n"),
        "{llms}"
    );
    // A feed's category carries the tag as written, and a label to read.
    let feed = read("feed.xml");
    assert!(
        feed.contains(concat!(
            "<category term=\"The Hub\"/>\n",
            "<category term=\"condition:made-up\" label=\"Condition: made up\"/>\n",
            "<category term=\"condition:fixture\" label=\"Condition: fixture\"/>\n",
            "<category term=\"state:made-up\" label=\"State: made up\"/>\n",
            "<category term=\"element:void\" label=\"Element: void\"/>\n",
        )),
        "{feed}"
    );
}

#[test]
fn a_tags_words_are_shown_as_the_table_gives_them_and_written_as_they_are() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    // Made-up tags, for the test alone.
    common::fact(
        s.path(),
        "0-salt-and-void",
        "tags = [\"condition:fixtural-loops\", \"lineage:five-fixtures\", \"lineage:made\"]",
    );
    common::words(
        s.path(),
        "[shown]\nfixtures = \"fixtūres\"\nfixtural = \"fixturale\"\nmade = \"Made\"\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();

    // The entry, and its twin: the form shown, at the address as written.
    let page = read("entries/0-salt-and-void/index.html");
    for part in [
        "<a rel=\"tag\" href=\"/tags/condition/fixtural-loops/\">fixturale loops</a>",
        "<a rel=\"tag\" href=\"/tags/lineage/five-fixtures/\">five fixtūres</a>, <a rel=\"tag\" href=\"/tags/lineage/made/\">Made</a>",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    assert!(
        read("entries/0-salt-and-void/index.md").contains("- Lineage: [five fixtūres](/tags/lineage/five-fixtures/index.md), [Made](/tags/lineage/made/index.md)\n"),
        "{}",
        read("entries/0-salt-and-void/index.md")
    );
    // The tag's own page, and its twin.
    let tag = read("tags/lineage/five-fixtures/index.html");
    for part in [
        "<title>five fixtūres · Lineage · escapewheel.org</title>",
        "<meta name=\"description\" content=\"The Wheel&#39;s entries tagged lineage: five fixtūres.\">",
        "<link rel=\"canonical\" href=\"https://escapewheel.org/tags/lineage/five-fixtures/\">",
        "<h1>five fixtūres</h1>",
    ] {
        assert!(tag.contains(part), "{part:?} in {tag}");
    }
    assert!(
        read("tags/lineage/five-fixtures/index.md").starts_with("# five fixtūres\n"),
        "{}",
        read("tags/lineage/five-fixtures/index.md")
    );
    // Its facet's page and the index, and their twins. The order is the
    // words' as written.
    for rel in ["tags/lineage/index.html", "tags/index.html"] {
        assert!(
            read(rel).contains("<ul class=\"tag-index\"><li><a href=\"/tags/lineage/five-fixtures/\">five fixtūres</a></li><li><a href=\"/tags/lineage/made/\">Made</a></li></ul>"),
            "{}",
            read(rel)
        );
    }
    for rel in ["tags/lineage/index.md", "tags/index.md"] {
        assert!(
            read(rel).contains("- [five fixtūres](/tags/lineage/five-fixtures/index.md)\n- [Made](/tags/lineage/made/index.md)\n"),
            "{}",
            read(rel)
        );
    }
    // The feed's category keeps the tag as written, under a label as shown.
    let feed = read("feed.xml");
    for part in [
        "<category term=\"condition:fixtural-loops\" label=\"Condition: fixturale loops\"/>\n",
        "<category term=\"lineage:five-fixtures\" label=\"Lineage: five fixtūres\"/>\n",
        "<category term=\"lineage:made\" label=\"Lineage: Made\"/>\n",
    ] {
        assert!(feed.contains(part), "{part:?} in {feed}");
    }
    // The search index carries both, so that a result shows the one and a
    // word asked either way finds the tag.
    assert!(
        read("assets/search.json").contains(",\"tags\":[[\"Condition\",\"fixturale loops\",\"fixtural-loops\"],[\"Lineage\",\"five fixtūres\",\"five-fixtures\"],[\"Lineage\",\"Made\",\"made\"]]}"),
        "{}",
        read("assets/search.json")
    );
    // No address takes the form shown.
    assert!(!read("sitemap.xml").contains("fixtūres") && !out.join("tags/lineage/Made").exists());
}

#[test]
fn the_site_is_searched_in_the_browser_from_an_index_of_its_own() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "The zero point, \"quoted\" & a < b as text.\n",
    );
    common::fact(
        s.path(),
        "0-salt-and-void",
        "tags = [\"condition:made-up\", \"element:void\"]",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();

    // The search page: a field its title labels, a place for the results,
    // a line for a reader without script, and the script, from the site.
    let page = read("search/index.html");
    for part in [
        "<title>Search · escapewheel.org</title>",
        "<a href=\"/search/\" aria-current=\"page\">Search</a>",
        "<meta name=\"robots\" content=\"noindex\">",
        "<form class=\"search-form\" role=\"search\" action=\"/search/\" method=\"get\">",
        "<h1><label for=\"q\">Search</label></h1>",
        "<input id=\"q\" name=\"q\" type=\"search\"",
        "<p class=\"search-status\" role=\"status\"></p>",
        "<ol class=\"search-results\"></ol>",
        "<noscript><p class=\"search-note\">Search runs by script. Without it, <a href=\"/wheel/\">the Wheel</a> and <a href=\"/glossary/\">the glossary</a> lead to every page.</p></noscript>",
        "<meta name=\"description\" content=\"Search the grimoire.\">",
        "<a href=\"/tags/\">Tags</a>",
        "<script type=\"module\" src=\"/assets/search.js\"></script>",
    ] {
        assert!(
            page.contains(&common::versioned(&out, part)),
            "{part:?} in {page}"
        );
    }
    assert!(common::asset(&out, "assets/search.js").is_file());
    assert!(!out.join("search/index.md").exists());
    assert!(!read("sitemap.xml").contains("/search/"));

    // The index: each page by its path and title, with its body's text
    // alone, and each term of the glossary under its own anchor. The tags'
    // pages are not in it: an entry's record carries its tags.
    let index = read("assets/search.json");
    let records: serde_json::Value = serde_json::from_str(&index).unwrap();
    let records = records.as_array().unwrap();
    let paths: Vec<&str> = records
        .iter()
        .map(|r| r["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            "/",
            "/wheel/",
            "/wheel/hub/",
            "/wheel/far/",
            "/method/",
            "/philosophy/",
            "/colophon/",
            "/install/",
            "/approaches/",
            "/entries/0-salt-and-void/",
            "/glossary/#hub",
            "/glossary/#zero-point",
            "/statistics/",
        ]
    );
    assert!(
        out.join("tags/condition/made-up/index.html").is_file() && !index.contains("/tags/"),
        "{index}"
    );
    let entry = &records[9];
    assert_eq!(entry["title"], "№ 0 Clearing · Salt & Void");
    let text = entry["text"].as_str().unwrap();
    // An entry's text is its working's line and its sections' own words:
    // its title, the day it was published and the sections' labels, which
    // every entry shares, are not in it.
    assert_eq!(
        text,
        "A made-up line. The zero point, \"quoted\" & a < b as text. Made up for the tests. A statement"
    );
    // A page's title is in its record's title alone.
    assert_eq!(records[2]["title"], "The Hub · The vessel");
    assert_eq!(
        records[2]["text"],
        "Made up The hub's telling. The apex № 0 Clearing A made-up line. Salt & Void Strength Coming soon"
    );
    assert_eq!(records[4]["title"], "The method");
    assert!(
        !records[4]["text"]
            .as_str()
            .unwrap()
            .starts_with("The method"),
        "{}",
        records[4]["text"]
    );
    assert_eq!(records[5]["title"], "Philosophy");
    assert!(
        records[5]["text"]
            .as_str()
            .unwrap()
            .starts_with("Chora is the receptacle"),
        "{}",
        records[5]["text"]
    );
    // An entry's record carries its tags apart from its text, each as its
    // facet's label, its value as shown and its value as written, in the
    // facets' order, so that a search for a tag ranks the entry first. No
    // other record has any.
    assert_eq!(
        entry["tags"],
        serde_json::json!([
            ["Condition", "made up", "made-up"],
            ["Element", "void", "void"]
        ])
    );
    assert!(
        index.contains(
            ",\"tags\":[[\"Condition\",\"made up\",\"made-up\"],[\"Element\",\"void\",\"void\"]]}"
        ),
        "{index}"
    );
    for (i, r) in records.iter().enumerate() {
        assert!(i == 9 || r.get("tags").is_none(), "{r}");
    }
    for noise in [
        "Active",
        "Ambient",
        "watchface.xml",
        " # ",
        "  ",
        "href",
        "Condition",
        "made up",
        "Salt",
        "№",
        "Published",
        "2026",
        "Function and role",
        "Formulation",
    ] {
        assert!(!text.contains(noise), "{noise:?} in {text}");
    }
    // The home page is searched under its card's words, and the Wheel's
    // page under its name.
    assert_eq!(records[0]["title"], "A horological grimoire");
    assert_eq!(records[1]["title"], "The Wheel");
    assert_eq!(records[11]["title"], "Zero point");
    assert_eq!(
        records[11]["text"],
        "Where the Hub begins, and the Wheel returns."
    );
    assert!(index.ends_with("]\n"), "{index}");
    // Agents are told of it.
    assert!(
        read("llms.txt").contains(&common::versioned(&out, "- [Search index](https://escapewheel.org/assets/search.json): the path, title, and text of the pages and the glossary's terms, and each entry's tags, as JSON\n")),
        "{}",
        read("llms.txt")
    );
}

#[test]
fn the_search_page_names_the_tags_only_where_there_are_tags() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("search/index.html")).unwrap();
    assert!(!page.contains("/tags/"), "{page}");
}

#[test]
fn an_entry_offers_its_face_for_the_wrist_and_its_link_for_sharing() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    // A made-up address, for the test alone.
    common::fact(
        s.path(),
        "1-panthera",
        "library = \"https://example.org/library/made-up?a=1&b=2\"",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();
    let repo = "https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6";

    // Beside the code: the face's page in the public library, only where
    // the entry gives one, and the package as the record, linked where the
    // forge serves its bytes. The label leads to the face's place on the
    // Installation page.
    assert!(repo.ends_with(RID));
    let plain = read("entries/0-salt-and-void/index.html");
    assert!(
        plain.contains(&format!(
            "<dt><a href=\"/install/#salt-and-void\">Installation</a></dt><dd><a href=\"{RAW}/faces/salt-and-void/package.apk\">package.apk</a>, kept as the record</dd>"
        )),
        "{plain}"
    );
    assert!(!plain.contains("Pujie"), "{plain}");
    let listed = read("entries/1-panthera/index.html");
    assert!(
        listed.contains(&format!(
            "<dt><a href=\"/install/#panthera\">Installation</a></dt><dd><a href=\"https://example.org/library/made-up?a=1&amp;b=2\">In the public library</a> · <a href=\"{RAW}/faces/panthera/package.apk\">package.apk</a>, kept as the record</dd>"
        )),
        "{listed}"
    );
    assert!(
        read("entries/0-salt-and-void/index.md").contains(&format!(
            "- [Installation](/install/index.md): [package.apk]({RAW}/faces/salt-and-void/package.apk), kept as the record\n"
        )),
        "{}",
        read("entries/0-salt-and-void/index.md")
    );
    assert!(
        read("entries/1-panthera/index.md").contains(&format!(
            "- [Installation](/install/index.md): [In the public library](https://example.org/library/made-up?a=1&b=2) · [package.apk]({RAW}/faces/panthera/package.apk), kept as the record\n"
        ))
    );

    // One share action, which the script shows where the device can share
    // or copy; its place is kept, so nothing moves when it appears. No
    // other site's share address is on the page.
    for part in [
        "<p class=\"share\"><button type=\"button\" hidden>Share this entry</button><span role=\"status\"></span></p>",
        "<script type=\"module\" src=\"/assets/share.js\"></script>",
    ] {
        assert!(
            plain.contains(&common::versioned(&out, part)),
            "{part:?} in {plain}"
        );
    }
    assert_eq!(
        plain.matches("<button").count(),
        3,
        "two forms and one share"
    );
    for other in [
        "twitter.com",
        "x.com/",
        "facebook",
        "linkedin",
        "t.me",
        "wa.me",
        "mailto:",
    ] {
        assert!(!plain.contains(other), "{other}");
    }
    assert!(common::asset(&out, "assets/share.js").is_file());
    let home = read("index.html");
    assert!(!home.contains("share.js"), "only an entry shares");
}

#[test]
fn with_no_sign_a_cards_sign_takes_the_tradition_its_sets_heading_names() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\nheading = \"Clearing, by solve\"\n[[set.station]]\nname = \"Calcination\"\nseq = 0\nfaces = [\"salt-and-void\"]\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "entries/0-salt-and-void/index.html");
    assert!(
        card.contains("sign: Some(\"Solve · Calcination\")"),
        "{card}"
    );
}

#[test]
fn the_installation_page_states_what_the_packages_and_the_code_hold() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    // A made-up address, for the test alone.
    common::fact(
        s.path(),
        "1-panthera",
        "library = \"https://example.org/library/made-up?a=1&b=2\"",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();
    let hash_of =
        |face: &str| sha256(&fs::read(s.path().join(format!("faces/{face}/package.apk"))).unwrap());

    // What every package declares, read from the two packages, which agree.
    let page = read("install/index.html");
    assert!(
        page.contains(
            "<section aria-labelledby=\"every_package\"><h2 class=\"label\" id=\"every_package\">Every package</h2>\n<dl class=\"data\">\n<dt>Requires</dt><dd>Wear OS 6 or later (API level 36)</dd>\n<dt>Format</dt><dd>Watch Face Format, version 4</dd>\n<dt>Code</dt><dd>None</dd>\n<dt>Permissions</dt><dd>None declared</dd>\n<dt>Signed by</dt><dd>Pujie</dd>\n</dl>\n</section>\n"
        ),
        "{page}"
    );
    // The page names Pujie, in its copy and as the signer, and it is the one
    // page that does: elsewhere the library's address shows where a link
    // leads.
    assert!(
        page[..page.find("id=\"every_package\"").unwrap()].contains("Pujie")
            && page.contains("<dt>Signed by</dt><dd>Pujie</dd>"),
        "{page}"
    );
    // Every other page, twin, feed and list the site writes is without the
    // name. A face's own code, served beside the pages, is not the site's
    // text, and the search index holds the Installation page's.
    let mut written = Vec::new();
    files(&out, &out, &mut written);
    for (name, bytes) in written {
        let text = [".html", ".md", ".txt", ".xml"]
            .iter()
            .any(|kind| name.ends_with(kind));
        if text && !name.starts_with("install/") && !name.starts_with("faces/") {
            let page = String::from_utf8(bytes).unwrap();
            assert!(!page.contains("Pujie"), "{name}: {page}");
        }
    }
    assert!(
        page.contains("<a href=\"https://pujie.io/watch-face-library\">public library</a>"),
        "{page}"
    );
    // Each kept face in the entries' order: what its code reads, its page
    // in the library or the word that it has none yet, and its package with
    // its hash.
    assert!(
        page.contains(&format!(
            "<h2 class=\"label\" id=\"the_faces\">The faces</h2>\n<section class=\"package\" id=\"salt-and-void\"><h3><a href=\"/entries/0-salt-and-void/\"><span class=\"number\">№ 0</span> Clearing · Salt &amp; Void</a></h3>\n<dl class=\"data\">\n<dt>Reads</dt><dd>The clock</dd>\n<dt>Library</dt><dd>Not linked yet</dd>\n<dt>Package</dt><dd><a href=\"{RAW}/faces/salt-and-void/package.apk\">package.apk</a>, the record</dd>\n<dt>SHA-256</dt><dd>{}</dd>\n</dl>\n</section>\n<section class=\"package\" id=\"panthera\"><h3><a href=\"/entries/1-panthera/\"><span class=\"number\">№ 1</span> Strength · Panthera</a></h3>\n<dl class=\"data\">\n<dt>Reads</dt><dd>The clock, heart rate, steps, and battery</dd>\n<dt>Library</dt><dd><a href=\"https://example.org/library/made-up?a=1&amp;b=2\">In the public library</a></dd>\n<dt>Package</dt><dd><a href=\"{RAW}/faces/panthera/package.apk\">package.apk</a>, the record</dd>\n<dt>SHA-256</dt><dd>{}</dd>\n</dl>\n</section>\n</section>\n</article>\n",
            hash_of("salt-and-void"),
            hash_of("panthera"),
        )),
        "{page}"
    );
    // Each hash is the one the face's manifest records.
    for face in ["salt-and-void", "panthera"] {
        let manifest =
            fs::read_to_string(s.path().join(format!("faces/{face}/manifest.toml"))).unwrap();
        assert!(
            manifest.contains(&format!("sha256 = \"{}\"", hash_of(face))),
            "{face}"
        );
    }
    // The page draws no face, and is one of the site's pages: titled,
    // described, and with a twin.
    assert!(!page.contains("class=\"well"), "{page}");
    assert!(
        page.contains("<title>Installation · escapewheel.org</title>"),
        "{page}"
    );
    assert!(
        page.contains("<link rel=\"alternate\" type=\"text/markdown\" href=\"/install/index.md\">"),
        "{page}"
    );

    // The twin says the same, a label and its value to an item.
    let twin = read("install/index.md");
    assert!(
        twin.ends_with(&format!(
            "\n## Every package\n\n- Requires: Wear OS 6 or later (API level 36)\n- Format: Watch Face Format, version 4\n- Code: None\n- Permissions: None declared\n- Signed by: Pujie\n\n## The faces\n\n### [№ 0 Clearing · Salt & Void](/entries/0-salt-and-void/index.md)\n\n- Reads: The clock\n- Library: Not linked yet\n- Package: [package.apk]({RAW}/faces/salt-and-void/package.apk), the record\n- SHA-256: {}\n\n### [№ 1 Strength · Panthera](/entries/1-panthera/index.md)\n\n- Reads: The clock, heart rate, steps, and battery\n- Library: [In the public library](https://example.org/library/made-up?a=1&b=2)\n- Package: [package.apk]({RAW}/faces/panthera/package.apk), the record\n- SHA-256: {}\n",
            hash_of("salt-and-void"),
            hash_of("panthera"),
        )),
        "{twin}"
    );

    // Its record for search is its copy alone: a face's name is its entry's
    // to answer, and a hash is no one's to search for.
    let index: serde_json::Value = serde_json::from_str(&read("assets/search.json")).unwrap();
    let record = index
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/install/")
        .unwrap();
    let text = record["text"].as_str().unwrap();
    assert_eq!(record["title"], "Installation");
    assert!(
        text.starts_with("Each face of the Wheel is a watch face for Wear OS")
            && text.ends_with("says what its code reads."),
        "{text}"
    );

    // The colophon leads to the page, in its list and in its twin.
    assert!(
        read("colophon/index.html").contains(
            "<dt>Installation</dt><dd><a href=\"/install/\">The public library, and each face's package</a></dd>\n<dt>Approaches</dt><dd>"
        ),
        "{}",
        read("colophon/index.html")
    );
    assert!(
        read("colophon/index.md").contains(
            "- Installation: [The public library, and each face's package](/install/index.md)\n- Approaches: "
        ),
        "{}",
        read("colophon/index.md")
    );
}

#[test]
fn the_installation_pages_copy_links_the_glossary_and_is_listed_there() {
    let s = site();
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Watch Face Format\"\nforms = [\"Watch Face Format\"]\ndefinition = \"A format.\"\nown = true\n",
    );
    common::write(
        s.path(),
        "site/copy/install.md",
        "A face is Watch Face Format code.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("install/index.html")).unwrap();
    assert!(
        page.contains(
            "A face is <a class=\"term\" href=\"/glossary/#watch-face-format\">Watch Face Format</a> code."
        ),
        "{page}"
    );
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(
        glossary.contains("<a href=\"/install/\">Installation</a>"),
        "{glossary}"
    );
}

/// The page that gathers the ways to have a face, under its copy: each
/// published face's own address, in the Wheel's order.
#[test]
fn approaches_lists_every_face_by_its_own_address() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("approaches/index.html")).unwrap();
    // The copy first, then the faces' label, then one item to a face.
    let copy = page
        .find("<article class=\"approaches\">\n<h1>Approaches</h1>\n<p>A face of the Wheel is its ")
        .unwrap_or_else(|| panic!("the copy's first sentence in {page}"));
    let label = page
        .find("<h2 class=\"label\">The faces</h2>")
        .unwrap_or_else(|| panic!("the faces' label in {page}"));
    let first = page
        .find("<a href=\"/faces/salt-and-void/\"><span class=\"number\">№ 0</span> Clearing · Salt &amp; Void</a>")
        .unwrap_or_else(|| panic!("Salt & Void's address in {page}"));
    let second = page
        .find("<a href=\"/faces/panthera/\"><span class=\"number\">№ 1</span> Strength · Panthera</a>")
        .unwrap_or_else(|| panic!("Panthera's address in {page}"));
    assert!(copy < label && label < first && first < second, "{page}");
    // The list items of the page's own content, not the footer's groups.
    let main = page.split("</main>").next().unwrap();
    assert_eq!(main.matches("<li>").count(), 2, "{page}");
    // The page is one of the site's: titled, described, and with a twin;
    // it draws no face, and names no maker of the faces' app.
    assert!(
        page.contains("<title>Approaches · escapewheel.org</title>"),
        "{page}"
    );
    assert!(
        page.contains("<meta name=\"description\" content=\"The ways to have a face of the Wheel: on any screen, as a prayer wheel, and on a watch.\">"),
        "{page}"
    );
    assert!(
        page.contains(
            "<link rel=\"alternate\" type=\"text/markdown\" href=\"/approaches/index.md\">"
        ),
        "{page}"
    );
    assert!(!page.contains("class=\"well"), "{page}");
    assert!(!page.contains("Pujie"), "{page}");
}

/// A new entry joins the page with no other change, and a face of a chord
/// is headed as it is on the Installation page.
#[test]
fn approaches_takes_a_new_entry_unasked_and_heads_a_chords_face_as_installation_does() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("approaches/index.html")).unwrap();
    for part in [
        "<a href=\"/faces/panthera/\"><span class=\"number\">№ 0</span> Banishing · Panthera</a>",
        "<a href=\"/faces/cupel/\"><span class=\"number\">№ 3</span> Prāṇa · Cupel</a>",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
    let main = page.split("</main>").next().unwrap();
    assert_eq!(main.matches("<li>").count(), 8, "{page}");
    let twin = fs::read_to_string(out.join("approaches/index.md")).unwrap();
    assert!(
        twin.contains("- [№ 0 Banishing · Panthera](/faces/panthera/)\n"),
        "{twin}"
    );
    assert!(
        twin.contains("- [№ 3 Prāṇa · Cupel](/faces/cupel/)\n"),
        "{twin}"
    );
}

#[test]
fn approaches_offers_the_free_song_and_one_kit_checkout() {
    let out = tempfile::tempdir().unwrap();
    rendered(&common::repo(), out.path(), false);

    let read = |path| fs::read_to_string(out.path().join(path)).unwrap();
    let page = read("approaches/index.html");
    let twin = read("approaches/index.md");
    assert!(page.contains("<a href=\"/entries/2-calx/#song\">White in the Kiln</a>"));
    assert!(twin.contains("[White in the Kiln](/entries/2-calx/index.md#song)"));

    let checkout = twin
        .split_once("[The First Turn](")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(href, _)| href)
        .expect("The First Turn's checkout link in the Markdown twin");
    let (host, path) = checkout
        .strip_prefix("https://")
        .and_then(|url| url.split_once('/'))
        .expect("a public HTTPS checkout link");
    assert!(matches!(host, "buy.polar.sh" | "polar.sh"));
    assert!(!path.is_empty() && !path.starts_with("dashboard/"));
    assert!(!path.contains(['?', '#']));
    let link = format!("<a href=\"{checkout}\">The First Turn</a>");
    assert_eq!(page.matches(&link).count(), 1);
    assert!(page.find("</blockquote>").unwrap() < page.find(&link).unwrap());
    let invitation = page
        .split_once("<strong>As a listener.</strong>")
        .and_then(|(_, rest)| rest.split_once("</p>"))
        .map(|(paragraph, _)| paragraph)
        .expect("the invitation paragraph");
    assert!(invitation.contains(&link));
    for element in ["<script", "<iframe", "<form", "<link", "<object", "<embed"] {
        assert!(!invitation.contains(element));
    }

    let self_host =
        "https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw";
    for approach in [&page, &twin] {
        assert_eq!(approach.matches("polar.sh/").count(), 1);
        assert!(approach.contains("$0.93 USD once"));
        assert!(approach.contains("plus any applicable tax"));
        assert!(approach.contains("Each song is free to hear on its entry."));
        assert!(approach.contains("first seven stations in Wheel order"));
        assert!(approach.contains("printable listener's guide in PDF and plain text"));
        assert!(approach.contains(self_host));
    }
    for home in [read("index.html"), read("index.md")] {
        assert!(!home.contains("The First Turn"));
        assert!(!home.contains("polar.sh/"));
    }
}

#[test]
fn approaches_has_a_twin_and_is_listed() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();

    // The twin: the copy, the faces' heading, and the items.
    // A link to another page with a twin leads to the twin.
    let copy = fs::read_to_string(s.path().join("site/copy/approaches.md"))
        .unwrap()
        .replace("](/install/)", "](/install/index.md)");
    let twin = read("approaches/index.md");
    assert_eq!(
        twin,
        format!(
            "# Approaches\n\n{copy}\n## The faces\n\n- [№ 0 Clearing · Salt & Void](/faces/salt-and-void/)\n- [№ 1 Strength · Panthera](/faces/panthera/)\n"
        )
    );
    assert!(!twin.contains("Pujie"), "{twin}");

    // llms.txt, after Installation's line.
    let llms = read("llms.txt");
    let install = llms.find("- [Installation](https://escapewheel.org/install/index.md): ");
    let approaches = llms.find("- [Approaches](https://escapewheel.org/approaches/index.md): each face's own address, the prayer wheel, and the route to a watch\n");
    assert!(
        install.is_some() && approaches.is_some() && install < approaches,
        "{llms}"
    );

    // The sitemap, after Installation.
    let sitemap = read("sitemap.xml");
    let install = sitemap.find("<loc>https://escapewheel.org/install/</loc>");
    let approaches = sitemap.find("<url><loc>https://escapewheel.org/approaches/</loc></url>");
    assert!(
        install.is_some() && approaches.is_some() && install < approaches,
        "{sitemap}"
    );

    // The search index holds a record of its own.
    let index: serde_json::Value = serde_json::from_str(&read("assets/search.json")).unwrap();
    let record = index
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/approaches/")
        .unwrap_or_else(|| panic!("a record for /approaches/ in {index}"));
    assert_eq!(record["title"], "Approaches");

    // The colophon lists it after Installation, in the page and in its twin.
    let colophon = read("colophon/index.html");
    assert!(
        colophon.contains("<dt>Approaches</dt><dd><a href=\"/approaches/\">Each face on any screen, as a prayer wheel, and on a watch</a></dd>"),
        "{colophon}"
    );
    assert!(
        colophon.find("<dt>Installation</dt>") < colophon.find("<dt>Approaches</dt>"),
        "{colophon}"
    );
    let colophon_twin = read("colophon/index.md");
    assert!(
        colophon_twin.contains("- Approaches: [Each face on any screen, as a prayer wheel, and on a watch](/approaches/index.md)\n"),
        "{colophon_twin}"
    );

    // The top navigation does not lead to it.
    let home = read("index.html");
    let nav = &home[home.find("<nav aria-label=\"Site\">").unwrap()..];
    let nav = &nav[..nav.find("</nav>").unwrap()];
    assert!(!nav.contains("/approaches/"), "{nav}");
}

#[test]
fn statistics_has_its_places_its_twin_and_is_listed() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();

    let page = fs::read_to_string(out.join("statistics/index.html"))
        .expect("render writes statistics/index.html");
    let article = page.split_once("<article class=\"statistics\"").unwrap().1;
    let (article, _) = article.split_once("</article>").unwrap();
    let through_yesterday = "<p>The counts of visitors, sources, countries, languages, and devices cover whole days of Coordinated Universal Time, through yesterday.</p>";
    let normalized = article.replace('\n', " ");
    let (earlier, _) = normalized
        .split_once(through_yesterday)
        .unwrap_or_else(|| panic!("missing fifth paragraph in {article}"));
    assert_eq!(earlier.matches("<p>").count(), 4, "{article}");
    for place in [
        "data-counts=\"/counts\"",
        "data-word-not-known=\"Not known\"",
        "data-word-face=\"face\"",
        "<h1>Statistics</h1>",
        "data-count=\"rotations\"",
        "data-count=\"witnesses\"",
        "data-list=\"kinds\"",
        "data-list=\"forms\"",
        "<h2>By day</h2>",
        "data-list=\"days\"",
        "<h2 id=\"pages\">Pages</h2>",
        "<h2>Visitors</h2>",
        "data-list=\"names\"",
        "<h2>Sources</h2>",
        "data-list=\"sources\"",
        "<h2>Countries</h2>",
        "data-list=\"countries\"",
        "<h2>Languages</h2>",
        "data-list=\"languages\"",
        "<h2>Devices</h2>",
        "data-list=\"devices\"",
        "href=\"https://db-ip.com\">IP geolocation by DB-IP</a>",
        "href=\"/counts/index.md\">The counts as text</a>",
        "No counts yet.",
    ] {
        assert!(article.contains(place), "missing {place} in {article}");
    }
    assert!(!out.join("counts").exists());

    let copy = fs::read_to_string(s.path().join("site/copy/statistics.md")).unwrap();
    let twin = read("statistics/index.md");
    assert!(
        twin.starts_with(&format!("# Statistics\n\n{}", copy.trim_end())),
        "{twin}"
    );
    for link in [
        "[The counts as text](/counts/index.md)",
        "/counts/pages.json",
        "/counts/site.json",
        "[IP geolocation by DB-IP](https://db-ip.com)",
    ] {
        assert!(twin.contains(link), "missing {link} in {twin}");
    }

    let llms = read("llms.txt");
    let optional = llms.split_once("## Optional\n").unwrap().1;
    let mut lines = optional
        .lines()
        .skip_while(|line| !line.starts_with("- [Approaches]"));
    assert!(lines.next().is_some(), "{optional}");
    assert_eq!(
        lines.next(),
        Some(
            "- [Statistics](https://escapewheel.org/statistics/index.md): what the server counts for each page, and where the counts are"
        )
    );
    assert_eq!(
        lines.next(),
        Some(
            "- [The counts as text](https://escapewheel.org/counts/index.md): every count of the site and of each page, as Markdown tables"
        )
    );

    let sitemap = read("sitemap.xml");
    assert!(
        sitemap.contains("<url><loc>https://escapewheel.org/approaches/</loc></url>\n<url><loc>https://escapewheel.org/statistics/</loc></url>"),
        "{sitemap}"
    );

    let index: serde_json::Value = serde_json::from_str(&read("assets/search.json")).unwrap();
    assert!(
        index
            .as_array()
            .unwrap()
            .iter()
            .any(|record| { record["path"] == "/statistics/" && record["title"] == "Statistics" }),
        "{index}"
    );
}

#[test]
fn the_statistics_page_lists_every_page_with_a_foot() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::unkept_entry(s.path(), 2, "meniscus", "Meniscus");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);

    let page = fs::read_to_string(out.join("statistics/index.html")).unwrap();
    let rows: Vec<_> = page
        .split("<tr id=\"page-")
        .skip(1)
        .map(|row| row.split_once("</tr>").unwrap().0)
        .collect();
    for (id, addresses, link) in [
        ("home", "/", "/"),
        (
            "entries-0-salt-and-void",
            "/entries/0-salt-and-void/ /faces/salt-and-void/",
            "/entries/0-salt-and-void/",
        ),
        (
            "entries-2-meniscus",
            "/entries/2-meniscus/",
            "/entries/2-meniscus/",
        ),
        ("statistics", "/statistics/", "/statistics/"),
        ("search", "/search/", "/search/"),
    ] {
        let row = rows
            .iter()
            .find(|row| row.starts_with(&format!("{id}\"")))
            .unwrap_or_else(|| panic!("missing page-{id} in {rows:?}"));
        assert!(
            row.contains(&format!("data-addresses=\"{addresses}\"")),
            "{row}"
        );
        assert!(row.contains(&format!("href=\"{link}\"")), "{row}");
    }
    let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
    let sitemap_paths: Vec<_> = sitemap
        .split("<loc>https://escapewheel.org")
        .skip(1)
        .map(|url| url.split_once("</loc>").unwrap().0)
        .collect();
    let row_paths: Vec<_> = rows
        .iter()
        .map(|row| {
            row.split_once("href=\"")
                .unwrap()
                .1
                .split_once('"')
                .unwrap()
                .0
        })
        .collect();
    assert_eq!(
        row_paths,
        [sitemap_paths.as_slice(), &["/search/"]].concat()
    );
    assert!(out.join("404.html").is_file());
    assert!(out.join("design/index.html").is_file());
    assert!(out.join("faces/salt-and-void/index.html").is_file());
}

#[test]
fn every_page_with_a_foot_links_to_its_own_row() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let settings = s.path().join("site/site.toml");
    let text = fs::read_to_string(&settings).unwrap();
    assert!(text.contains("counts = \"/counts\""));
    fs::write(
        &settings,
        text.replace("counts = \"/counts\"", "counts = \"/hosted/counts\""),
    )
    .unwrap();
    let out = s.path().join("out");
    rendered(s.path(), &out, true);

    let read = |file| fs::read_to_string(out.join(file)).unwrap();
    let statistics = fs::read_to_string(out.join("statistics/index.html")).unwrap();
    for (file, id, addresses) in [
        ("index.html", "page-home", "/"),
        (
            "entries/0-salt-and-void/index.html",
            "page-entries-0-salt-and-void",
            "/entries/0-salt-and-void/ /faces/salt-and-void/",
        ),
        ("search/index.html", "page-search", "/search/"),
        ("statistics/index.html", "page-statistics", "/statistics/"),
    ] {
        assert!(
            statistics.contains(&format!("<tr id=\"{id}\"")),
            "missing row {id}"
        );
        let html = read(file);
        let foot = html.split_once("<div class=\"foot-line\">").unwrap().1;
        let after_feed = foot
            .split_once("</a>")
            .unwrap()
            .1
            .split_once("</div>")
            .unwrap()
            .0;
        let link = format!(
            "<a class=\"count\" href=\"/statistics/#{id}\" data-counts=\"/hosted/counts\" data-addresses=\"{addresses}\">Witnesses</a>"
        );
        assert_eq!(after_feed.trim(), link, "{file}");
    }
    for file in [
        "404.html",
        "faces/salt-and-void/index.html",
        "design/index.html",
    ] {
        assert!(!read(file).contains("<a class=\"count\""), "{file}");
    }
}

#[test]
fn the_statistics_page_is_searched_by_its_copy_alone() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);

    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let record = index
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["path"] == "/statistics/")
        .expect("search index holds a Statistics record");
    let text = record["text"].as_str().unwrap();
    assert!(
        text.contains("Two counts are kept for each page, side by side."),
        "{text}"
    );
    assert!(
        !text.contains("Salt & Void") && !text.contains("Approaches"),
        "{text}"
    );
}

/// The page names no maker of the faces' app: the Installation page is the
/// one that does.
#[test]
fn approaches_names_no_maker() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    for rel in ["approaches/index.html", "approaches/index.md"] {
        let text = fs::read_to_string(common::asset(&out, rel)).unwrap();
        assert!(!text.contains("Pujie"), "{rel}: {text}");
    }
}

/// The entries' addresses as a text lists them, in its order, each once.
fn entry_order(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in text.split("/entries/").skip(1) {
        let slug: String = part.chars().take_while(|c| *c != '/').collect();
        if !out.contains(&slug) {
            out.push(slug);
        }
    }
    out
}

/// The made-up Wheel with chords, in the Wheel's order.
const CHORD_ORDER: [&str; 8] = [
    "0-salt-and-void",
    "0-panthera",
    "1-datum-zero",
    "2-tide-basin",
    "2-meniscus",
    "2-nadir",
    "3-cupel",
    "2-athanor",
];

#[test]
fn the_wheels_order_is_the_stations_number_then_casting_order() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert_eq!(entry_order(&llms), CHORD_ORDER, "{llms}");
    let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
    assert_eq!(entry_order(&sitemap), CHORD_ORDER, "{sitemap}");
    let page = fs::read_to_string(out.join("entries/0-panthera/index.html")).unwrap();
    for part in [
        "<a rel=\"prev\" href=\"/entries/0-salt-and-void/\">",
        "<a rel=\"next\" href=\"/entries/1-datum-zero/\">",
    ] {
        assert!(page.contains(part), "{part:?} in {page}");
    }
}

/// Each `<entry>…</entry>` of a feed, in its order.
fn feed_items(feed: &str) -> Vec<String> {
    feed.split("<entry>")
        .skip(1)
        .map(|item| format!("<entry>{}", &item[..item.find("</entry>").unwrap() + 8]))
        .collect()
}

#[test]
fn the_feed_lists_its_items_by_publication_newest_first() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let items = feed_items(&feed);
    let ids: Vec<Vec<String>> = items.iter().map(|i| entry_order(i)).collect();
    assert_eq!(
        ids.iter().map(|i| i[0].as_str()).collect::<Vec<_>>(),
        [
            "2-nadir",
            "0-panthera",
            "2-meniscus",
            "2-tide-basin",
            "3-cupel",
            "1-datum-zero",
            "0-salt-and-void",
            "2-athanor"
        ],
        "{feed}"
    );
    assert!(items[0].contains("<published>2026-11-30T00:00:02Z</published>"));
    for item in &items[2..4] {
        assert!(item.contains("<published>2026-11-28T00:00:02Z</published>"));
    }
    let head = &feed[..feed.find("<entry>").unwrap()];
    assert!(
        head.contains("<updated>2026-11-30T00:00:02Z</updated>"),
        "{head}"
    );
}

/// The item whose id is the entry `slug`'s address, of a feed's items. An
/// item's chord line links its siblings too, so the id alone names it.
fn item_of<'a>(items: &'a [String], slug: &str) -> &'a str {
    let at = format!("<id>https://escapewheel.org/entries/{slug}/</id>");
    items.iter().find(|i| i.contains(&at)).expect(slug)
}

#[test]
fn a_correction_moves_an_items_updated_and_nothing_else_of_its_dates() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let before = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    common::fact(s.path(), "3-cupel", "corrected = 2026-12-05");
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let after = feed_items(&feed);
    let (was, is) = (item_of(&before, "3-cupel"), item_of(&after, "3-cupel"));
    for item in [was, is] {
        assert!(
            item.contains("<published>2026-11-27T00:00:03Z</published>"),
            "{item}"
        );
        assert!(
            item.contains("<id>https://escapewheel.org/entries/3-cupel/</id>"),
            "{item}"
        );
    }
    assert!(
        was.contains("<updated>2026-11-27T00:00:03Z</updated>"),
        "{was}"
    );
    assert!(
        is.contains("<updated>2026-12-05T00:00:03Z</updated>"),
        "{is}"
    );
    assert_eq!(before.len(), after.len());
    for (b, a) in before.iter().zip(&after) {
        if !b.contains("<id>https://escapewheel.org/entries/3-cupel/</id>") {
            assert_eq!(b, a);
        }
    }
    let head = &feed[..feed.find("<entry>").unwrap()];
    assert!(
        head.contains("<updated>2026-12-05T00:00:03Z</updated>"),
        "{head}"
    );
}

#[test]
fn two_corrected_items_may_bear_one_instant() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let order = |out: &Path| {
        feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap())
            .iter()
            .map(|i| entry_order(i)[0].clone())
            .collect::<Vec<_>>()
    };
    let was = order(&out);
    for entry in ["2-tide-basin", "2-meniscus"] {
        common::fact(s.path(), entry, "corrected = 2026-12-05");
    }
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let items = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    for slug in ["2-tide-basin", "2-meniscus"] {
        let item = item_of(&items, slug);
        assert!(
            item.contains("<updated>2026-12-05T00:00:02Z</updated>"),
            "{item}"
        );
    }
    assert_eq!(order(&out), was);
}

#[test]
fn the_sitemap_dates_a_corrected_entry_by_its_correction() {
    let s = site();
    common::chords(s.path());
    common::fact(s.path(), "3-cupel", "corrected = 2026-12-05");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
    let lastmod = |slug: &str| {
        let at = sitemap
            .find(&format!("/entries/{slug}/</loc>"))
            .expect(slug);
        let rest = &sitemap[at..];
        let from = rest.find("<lastmod>").unwrap() + 9;
        rest[from..from + 10].to_owned()
    };
    assert_eq!(lastmod("3-cupel"), "2026-12-05");
    let tsv = fs::read_to_string(common::repo().join("tools/test/chord/entries.tsv")).unwrap();
    for row in tsv.lines() {
        let row: Vec<&str> = row.split('\t').collect();
        let slug = format!("{}-{}", row[0], row[1]);
        if slug != "3-cupel" {
            assert_eq!(lastmod(&slug), row[3], "{slug}");
        }
    }
}

#[test]
fn the_item_of_a_face_with_no_station_is_named_and_filed_by_itself() {
    let s = site();
    common::chords(s.path());
    common::fact(s.path(), "2-athanor", "tags = [\"element:void\"]");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let items = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    let item = item_of(&items, "2-athanor");
    for part in [
        "<title>Athanor</title>",
        "<summary>A made-up line of its own.</summary>",
        "<category term=\"element:void\" label=\"Element: void\"/>",
    ] {
        assert!(item.contains(part), "{part} in {item}");
    }
    assert!(!item.contains("<category term=\"The Hub\"/>"), "{item}");
    let content = &item[item.find("<content type=\"html\">").unwrap()..];
    assert!(!content.contains("Chord at"), "{item}");
}

/// The entries' slugs of a feed's items, in its order.
fn feed_order(out: &Path) -> Vec<String> {
    feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap())
        .iter()
        .map(|i| entry_order(i)[0].clone())
        .collect()
}

#[test]
fn the_feed_keeps_publications_order_with_a_face_at_no_station() {
    let s = site();
    common::chords(s.path());
    // Athanor on the day of Datum Zero (№ 1) and Cupel (№ 3): by number
    // within the day, though it stands last in the Wheel's order.
    common::published(s.path(), "2-athanor", "2026-11-27");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    assert_eq!(
        feed_order(&out),
        [
            "2-nadir",
            "0-panthera",
            "2-meniscus",
            "2-tide-basin",
            "3-cupel",
            "2-athanor",
            "1-datum-zero",
            "0-salt-and-void",
        ]
    );
    // Athanor on Nadir's day: alike in day and number, it is second in
    // publication's order, so first in a feed that runs newest first.
    common::published(s.path(), "2-athanor", "2026-11-30");
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    assert_eq!(
        feed_order(&out),
        [
            "2-athanor",
            "2-nadir",
            "0-panthera",
            "2-meniscus",
            "2-tide-basin",
            "3-cupel",
            "1-datum-zero",
            "0-salt-and-void",
        ]
    );
}

/// The names of the elements in which two of a feed's items differ. Each
/// element of an item starts a line, and its content's markup is escaped,
/// so an item splits into its elements at every line that opens a tag.
fn differing(was: &str, is: &str) -> BTreeSet<String> {
    let elements = |item: &str| -> Vec<(String, String)> {
        item.split("\n<")
            .map(|e| {
                let name = e.trim_start_matches('<');
                let name = name.split([' ', '>', '/']).next().unwrap();
                (name.to_owned(), e.to_owned())
            })
            .collect()
    };
    let (a, b) = (elements(was), elements(is));
    let of = |all: &[(String, String)], name: &str| -> Vec<String> {
        all.iter()
            .filter(|(n, _)| n == name)
            .map(|(_, e)| e.clone())
            .collect()
    };
    a.iter()
        .chain(&b)
        .map(|(n, _)| n.clone())
        .filter(|n| of(&a, n) != of(&b, n))
        .collect()
}

/// An item with its content's "Chord at" line taken out, where it has one.
fn without_chord_line(item: &str) -> String {
    let Some(from) = item.find("&lt;p&gt;Chord at") else {
        return item.to_owned();
    };
    let end = "&lt;/p&gt;\n";
    let to = from + item[from..].find(end).unwrap() + end.len();
    format!("{}{}", &item[..from], &item[to..])
}

#[test]
fn the_three_cases_of_a_changed_item() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let before = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    // (b) Cupel, corrected, with one sentence changed.
    common::fact(s.path(), "3-cupel", "corrected = 2026-12-05");
    common::write(
        s.path(),
        "entries/3-cupel/formulation.md",
        "Made up again for the tests.\n\n> A statement\n",
    );
    // (c) Tide Basin, corrected, moved from Calcination's list to the
    // faces with no station, and the manifest written again with its line
    // among the last.
    let dir = common::repo().join("tools/test/chord");
    let hub = fs::read_to_string(dir.join("0-hub.toml"))
        .unwrap()
        .replace("faces = [\"tide-basin\", ", "faces = [");
    common::write(s.path(), "site/wheel/0-hub.toml", &hub);
    common::apart(
        s.path(),
        &format!(
            "{}\n[[face]]\nface = \"tide-basin\"\nat = 2\nline = \"Another made-up line.\"\ntext = \"Tide Basin was cast at № 2.\"\nnote = \"Cast at № 2, for Calcination.\"\n",
            fs::read_to_string(dir.join("apart.toml")).unwrap()
        ),
    );
    common::manifest(
        s.path(),
        &[
            ("salt-and-void", "Salt & Void"),
            ("panthera", "Panthera"),
            ("datum-zero", "Datum Zero"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
            ("athanor", "Athanor"),
            ("tide-basin", "Tide Basin"),
        ],
    );
    // Its item opened with no "Chord at" line, since it was its station's
    // first face, so its correction changes a sentence too, as one of a
    // face that leaves its station does.
    common::fact(s.path(), "2-tide-basin", "corrected = 2026-12-05");
    common::write(
        s.path(),
        "entries/2-tide-basin/formulation.md",
        "Made up again for the tests.\n\n> A statement\n",
    );
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let after = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    let pair = |slug: &str| (item_of(&before, slug), item_of(&after, slug));
    // (a) An entry untouched gives the same bytes.
    for slug in ["0-salt-and-void", "0-panthera", "1-datum-zero", "2-athanor"] {
        let (was, is) = pair(slug);
        assert_eq!(was, is, "{slug}");
    }
    let (was, is) = pair("3-cupel");
    assert_eq!(
        differing(was, is),
        BTreeSet::from(["updated".to_owned(), "content".to_owned()]),
        "{was}\n{is}"
    );
    let (was, is) = pair("2-tide-basin");
    assert_eq!(
        differing(was, is),
        ["title", "category", "summary", "updated", "content"]
            .map(str::to_owned)
            .into(),
        "{was}\n{is}"
    );
    // Nadir, published into that chord on a later day, differs in its
    // "Chord at" line alone.
    let (was, is) = pair("2-nadir");
    assert_eq!(
        differing(was, is),
        BTreeSet::from(["content".to_owned()]),
        "{was}\n{is}"
    );
    assert_eq!(without_chord_line(was), without_chord_line(is));
    let line = &is[is.find("&lt;p&gt;Chord at").expect(is)..];
    let line = &line[..line.find("&lt;/p&gt;").unwrap()];
    assert!(
        line.contains("/entries/2-meniscus/") && line.contains("/entries/2-nadir/"),
        "{line}"
    );
    assert!(!line.contains("/entries/2-tide-basin/"), "{line}");
}

#[test]
fn a_feed_item_does_not_change_when_another_face_is_published() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let before = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    entry(s.path(), 0, "panthera", "Panthera");
    common::published(s.path(), "0-panthera", "2026-12-02");
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let after = feed_items(&fs::read_to_string(out.join("feed.xml")).unwrap());
    assert_eq!(after.len(), 2);
    assert!(after[0].contains("/entries/0-panthera/"), "{}", after[0]);
    assert_eq!(after[1], before[0]);
}

/// The entry the door's face leads to.
fn door_leads_to(out: &Path) -> String {
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    let door = &home[home.find("<section class=\"latest\"").unwrap()..];
    let at = door.find("href=\"").unwrap() + 6;
    door[at..at + door[at..].find('"').unwrap()].to_owned()
}

#[test]
fn the_doors_face_is_the_newest_by_day_then_station_then_casting() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    assert_eq!(door_leads_to(&out), "/entries/2-nadir/");
    // With Nadir a day earlier, Panthera's is the latest day.
    common::published(s.path(), "2-nadir", "2026-11-28");
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    assert_eq!(door_leads_to(&out), "/entries/0-panthera/");
    // Four faces share the latest day: of them the highest station, and of
    // that station the later casting.
    common::published(s.path(), "0-panthera", "2026-11-28");
    let out = s.path().join("out-3");
    rendered(s.path(), &out, true);
    assert_eq!(door_leads_to(&out), "/entries/2-nadir/");
}

/// Each element of a page whose opening tag begins with `open`, whole, to
/// its own closing tag: `tag` names it, so that one of the same name
/// within it is passed over.
fn elements<'a>(page: &'a str, open: &str, tag: &str) -> Vec<&'a str> {
    let (opening, closing) = (format!("<{tag}"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = page[from..].find(open) {
        let start = from + at;
        let (mut depth, mut i) = (0, start);
        loop {
            let next_open = page[i..].find(&opening).map(|j| i + j);
            let next_close = page[i..].find(&closing).map(|j| i + j).unwrap();
            match next_open {
                Some(o) if o < next_close => {
                    depth += 1;
                    i = o + opening.len();
                }
                _ => {
                    depth -= 1;
                    i = next_close + closing.len();
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
        out.push(&page[start..i]);
        from = i;
    }
    out
}

/// Athanor, in the made-up Wheel, was cast at № 2 and has no station: no
/// page reads that number as its place.
#[test]
fn a_face_with_no_station_bears_no_number() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let mut found = Vec::new();
    files(&out, &out, &mut found);
    let mut read = 0;
    for (rel, bytes) in &found {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        read += 1;
        for number in [
            "№ 2 Athanor",
            "№ 2 Calcination · Athanor",
            "№ 2</span> Athanor",
            "№ 2</span> Calcination · Athanor",
        ] {
            assert!(!text.contains(number), "{number:?} in {rel}: {text}");
        }
    }
    for rel in ["feed.xml", "llms.txt", "entries/2-athanor/index.md"] {
        assert!(found.iter().any(|(r, _)| r == rel), "{rel} not rendered");
    }
    assert!(read > 0);
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    assert!(page.contains("<h1>Athanor</h1>"), "{page}");
    let head = &page[..page.find("<h1>").unwrap()];
    assert!(!head.contains("class=\"number\""), "{head}");
    assert!(
        page.contains("<title>Athanor · escapewheel.org</title>"),
        "{page}"
    );
    let face = fs::read_to_string(out.join("faces/athanor/index.html")).unwrap();
    assert!(!face.contains('№'), "{face}");
    let approaches = fs::read_to_string(out.join("approaches/index.html")).unwrap();
    assert!(
        approaches.contains("<li><a href=\"/faces/athanor/\">Athanor</a></li>"),
        "{approaches}"
    );
}

#[test]
fn the_station_it_was_cast_at_shows_nothing_of_it() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    let turn = cell_of(&hub, "calcination");
    for name in ["Tide Basin", "Meniscus", "Nadir"] {
        assert!(turn.contains(name), "{name} in {turn}");
    }
    assert!(!turn.contains("Athanor"), "{turn}");
    let ledgers = elements(&hub, "<div class=\"ledger", "div");
    assert!(!ledgers.is_empty(), "{hub}");
    for ledger in ledgers {
        assert!(!ledger.contains("Athanor"), "{ledger}");
    }
    // The Wheel's page names it in the section of the faces with no
    // station alone, and not in its directory.
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let zones = elements(&home, "<section class=\"zones\"", "section");
    assert_eq!(zones.len(), 1, "{home}");
    assert!(!zones[0].contains("Athanor"), "{}", zones[0]);
}

#[test]
fn the_door_names_a_face_with_no_station_by_its_name_alone() {
    let s = site();
    common::chords(s.path());
    common::published(s.path(), "2-athanor", "2026-12-05");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    assert_eq!(door_leads_to(&out), "/entries/2-athanor/");
    let home = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        home.contains("<h2 id=\"latest\"><a href=\"/entries/2-athanor/\">Athanor</a>"),
        "{home}"
    );
}

/// The home page's section of the faces with no station, whole.
fn apart_of(home: &str) -> &str {
    let found = elements(home, "<section class=\"apart\"", "section");
    assert_eq!(found.len(), 1, "{home}");
    found[0]
}

#[test]
fn the_faces_with_no_station_stand_apart_under_the_directory() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let section = apart_of(&home);
    assert!(
        section.starts_with("<section class=\"apart\" aria-labelledby=\"station-not-yet-known\">\n<h2 class=\"label\" id=\"station-not-yet-known\">Station not yet known</h2>\n<p>Athanor was cast at № 2 and proved to work something other than its <a class=\"term\" href=\"/glossary/#station\">station</a>.</p>\n<figure class=\"map-face\">\n<a class=\"face-link\" href=\"/entries/2-athanor/\""),
        "{section}"
    );
    assert!(
        section.contains(
            "<figcaption><a href=\"/entries/2-athanor/\">Athanor</a></figcaption>\n</figure>"
        ),
        "{section}"
    );
    assert!(!section.contains("class=\"number\""), "{section}");
    // Under the directory, outside it, and before the page's foot.
    let zones = elements(&home, "<section class=\"zones\"", "section");
    assert_eq!(zones.len(), 1);
    assert!(!zones[0].contains("class=\"apart\""));
    let after = home.find(zones[0]).unwrap() + zones[0].len();
    let at = home.find(section).unwrap();
    assert!(after <= at, "{home}");
    assert!(at < home.find("<footer").unwrap(), "{home}");
}

#[test]
fn a_wheel_with_every_face_at_a_station_has_no_such_section() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let wheel = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(wheel.contains("wheel-figure"), "{wheel}");
    assert!(!wheel.contains("class=\"apart\""), "{wheel}");
}

#[test]
fn the_apart_sentence_links_as_the_wheels_copy_does() {
    let s = site();
    common::chords(s.path());
    // A term of its own, which no other text of the page uses.
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Retort\"\nforms = [\"retort\"]\ndefinition = \"A made-up vessel.\"\nown = true\n",
    );
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at Calcination and proved to work in another retort.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let section = apart_of(&home);
    assert!(
        section.contains("<p>Athanor was cast at <a class=\"term\" href=\"/wheel/hub/#calcination\">Calcination</a> and proved to work in another <a class=\"term\" href=\"/glossary/#retort\">retort</a>.</p>"),
        "{section}"
    );
    // The term is linked nowhere else on the page, so its locator for the
    // home page is the section's.
    let rest = home.replace(section, "");
    assert!(!rest.contains("/glossary/#retort"), "{rest}");
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    let term = &glossary[glossary.find("<dt id=\"retort\">").unwrap()..];
    let term = &term[..term.find("</dd>").unwrap()];
    let locators = &term[term.find("<p class=\"locators\">").expect(term)..];
    assert!(locators.contains("<a href=\"/wheel/\">"), "{locators}");
}

#[test]
fn a_term_links_once_across_the_apart_sentences() {
    let s = site();
    common::chords(s.path());
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Retort\"\nforms = [\"retort\"]\ndefinition = \"A made-up vessel.\"\nown = true\n\n[[term]]\nname = \"Crucible\"\nforms = [\"crucible\"]\ndefinition = \"Another made-up vessel.\"\nown = true\n",
    );
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at Calcination and proved to work in another retort and a crucible.\"",
        );
    common::apart(
        s.path(),
        &format!(
            "{apart}\n[[face]]\nface = \"thermal\"\nat = 2\nline = \"Another made-up line.\"\ntext = \"Thermal was cast at Calcination and also holds a crucible.\"\nnote = \"Cast at № 2. Its station is not yet known.\"\n"
        ),
    );
    common::keep(s.path(), "thermal");
    entry(s.path(), 2, "thermal", "Thermal");
    common::published(s.path(), "2-thermal", "2026-11-24");
    common::manifest(
        s.path(),
        &[
            ("salt-and-void", "Salt & Void"),
            ("panthera", "Panthera"),
            ("datum-zero", "Datum Zero"),
            ("tide-basin", "Tide Basin"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
            ("athanor", "Athanor"),
            ("thermal", "Thermal"),
        ],
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The door links no term, so the apart sentence links `retort` at its
    // first use on the page, and nothing links it again.
    assert_eq!(home.matches("/glossary/#retort").count(), 1, "{home}");
    let section = apart_of(&home);
    assert!(section.contains("/glossary/#retort"), "{section}");
    // Two apart sentences share `crucible`: the first links it, the second
    // does not.
    assert_eq!(
        section.matches("/glossary/#crucible").count(),
        1,
        "{section}"
    );
    let figures: Vec<&str> = section.split("<figure").collect();
    assert!(figures[0].contains("/glossary/#crucible"), "{section}");
    // The glossary's locators still count both terms for the home page.
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    for id in ["retort", "crucible"] {
        let term = &glossary[glossary.find(&format!("<dt id=\"{id}\">")).unwrap()..];
        let term = &term[..term.find("</dd>").unwrap()];
        assert!(term.contains("<a href=\"/wheel/\">"), "{term}");
    }
}

#[test]
fn two_faces_cast_at_one_station_stand_each_alone() {
    let s = site();
    common::chords(s.path());
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml")).unwrap();
    common::apart(
        s.path(),
        &format!(
            "{apart}\n[[face]]\nface = \"thermal\"\nat = 2\nline = \"Another made-up line.\"\ntext = \"Thermal was cast at № 2 as well.\"\nnote = \"Cast at № 2. Its station is not yet known.\"\n"
        ),
    );
    common::keep(s.path(), "thermal");
    entry(s.path(), 2, "thermal", "Thermal");
    common::published(s.path(), "2-thermal", "2026-11-24");
    common::manifest(
        s.path(),
        &[
            ("salt-and-void", "Salt & Void"),
            ("panthera", "Panthera"),
            ("datum-zero", "Datum Zero"),
            ("tide-basin", "Tide Basin"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
            ("athanor", "Athanor"),
            ("thermal", "Thermal"),
        ],
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let section = apart_of(&home);
    let figures = elements(section, "<figure", "figure");
    assert_eq!(figures.len(), 2, "{section}");
    for (figure, (slug, name)) in figures
        .iter()
        .zip([("2-athanor", "Athanor"), ("2-thermal", "Thermal")])
    {
        assert!(
            figure.starts_with("<figure class=\"map-face\">"),
            "{figure}"
        );
        assert_eq!(figure.matches("class=\"face-link\"").count(), 1, "{figure}");
        assert!(
            figure.contains(&format!(
                "<figcaption><a href=\"/entries/{slug}/\">{name}</a></figcaption>"
            )),
            "{figure}"
        );
    }
    assert!(!section.contains("chord"), "{section}");
    assert!(!section.contains("class=\"number\""), "{section}");
}

#[test]
fn the_path_runs_through_the_stationed_faces_alone() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let cupel = fs::read_to_string(out.join("entries/3-cupel/index.html")).unwrap();
    assert!(!cupel.contains("rel=\"next\""), "{cupel}");
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    assert!(!page.contains("rel=\"prev\""), "{page}");
    assert!(!page.contains("rel=\"next\""), "{page}");
    assert_eq!(page.matches("rel=\"up\"").count(), 1, "{page}");
    assert!(
        page.contains("<a rel=\"up\" href=\"/wheel/#station-not-yet-known\">The Wheel</a>"),
        "{page}"
    );
    let mut found = Vec::new();
    files(&out, &out, &mut found);
    for (rel, bytes) in &found {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for step in ["prev", "next"] {
            let to = format!("rel=\"{step}\" href=\"/entries/2-athanor/\"");
            assert!(!text.contains(&to), "{to} in {rel}");
        }
    }
}

/// The line of the key that says where the Wheel stands.
fn stands_line(home: &str) -> &str {
    let at = home.find("Where the Wheel stands: ").expect(home);
    &home[at..at + home[at..].find('\n').unwrap()]
}

#[test]
fn a_face_with_no_station_moves_no_frontier() {
    let s = site();
    common::chords(s.path());
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml")).unwrap();
    common::apart(
        s.path(),
        &format!(
            "{apart}\n[[face]]\nface = \"thermal\"\nat = 3\nline = \"Another made-up line.\"\ntext = \"Thermal was cast at № 3.\"\nnote = \"Cast at № 3. Its station is not yet known.\"\n"
        ),
    );
    common::keep(s.path(), "thermal");
    entry(s.path(), 3, "thermal", "Thermal");
    common::published(s.path(), "3-thermal", "2026-12-05");
    let mut faces = vec![
        ("salt-and-void", "Salt & Void"),
        ("panthera", "Panthera"),
        ("datum-zero", "Datum Zero"),
        ("tide-basin", "Tide Basin"),
        ("meniscus", "Meniscus"),
        ("nadir", "Nadir"),
        ("cupel", "Cupel"),
        ("athanor", "Athanor"),
        ("thermal", "Thermal"),
    ];
    common::manifest(s.path(), &faces);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        stands_line(&home).starts_with("Where the Wheel stands: <a href=\"/wheel/hub/#prana\">№ 3 Prāṇa</a>, in The Hub · Pass 1 · <a href=\"/entries/3-cupel/\">Cupel</a>"),
        "{}",
        stands_line(&home)
    );
    let hub_page = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert_eq!(hub_page.matches("Coming soon").count(), 1, "{hub_page}");
    assert!(
        cell_of(&hub_page, "dissolution").contains("<span class=\"soon\">Coming soon</span>"),
        "{hub_page}"
    );
    // With Cupel gone, the frontier is Calcination's, though a face cast at
    // № 3 is kept.
    fs::remove_dir_all(s.path().join("entries/3-cupel")).unwrap();
    let prayer = format!("wheel/{}.xml", hash(s.path(), "cupel"));
    fs::remove_file(s.path().join(prayer)).unwrap();
    let hub = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub).unwrap();
    assert!(text.contains("faces = [\"cupel\"]\n"));
    fs::write(&hub, text.replace("faces = [\"cupel\"]\n", "")).unwrap();
    faces.retain(|(face, _)| *face != "cupel");
    common::manifest(s.path(), &faces);
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        stands_line(&home).starts_with(
            "Where the Wheel stands: <a href=\"/wheel/hub/#calcination\">№ 2 Calcination</a>"
        ),
        "{}",
        stands_line(&home)
    );
}

/// The Wheel's page is the head, the dial with its key, the five zones'
/// directory, and `Station not yet known`: it holds no pass, no station and
/// no face, which each domain's page holds.
#[test]
fn the_wheel_page_is_the_five_zones_directory_with_no_ledger() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    for map in [
        "class=\"ledger",
        "class=\"turn",
        "map-faces",
        "class=\"domains\"",
        "class=\"strand-head",
        "Coming soon",
    ] {
        assert!(!home.contains(map), "{map:?} in {home}");
    }
    assert!(
        home.contains("<header class=\"part-head wheel-head\">"),
        "{home}"
    );
    let zones_at = home.find("<section class=\"zones\">").expect(&home);
    let apart_at = home.find("<section class=\"apart\"").expect(&home);
    assert!(
        home.find("<figure class=\"wheel-figure\">").unwrap() < zones_at && zones_at < apart_at,
        "the figure, then the zones, then the faces with no station: {home}"
    );
    let zones = &home[zones_at..apart_at];
    assert!(zones.contains("class=\"zone-hub\""), "{zones}");
    assert!(zones.contains("<div class=\"quarters\">"), "{zones}");
    // Five links to the zones' pages, each by its own address and not by a
    // place on it, in the Wheel's order: the Hub, then East, South, West,
    // North.
    let mut found: Vec<(usize, &str)> = ["hub", "east", "south", "west", "north"]
        .iter()
        .map(|slug| {
            let href = format!("href=\"/wheel/{slug}/\"");
            assert_eq!(zones.matches(&href).count(), 1, "{href} in {zones}");
            (zones.find(&href).unwrap(), *slug)
        })
        .collect();
    found.sort();
    let order: Vec<&str> = found.iter().map(|(_, slug)| *slug).collect();
    assert_eq!(order, ["hub", "east", "south", "west", "north"], "{zones}");
    // The Hub stands apart from the Quarters, above them.
    assert!(
        zones.find("class=\"zone-hub\"").unwrap() < zones.find("class=\"quarters\"").unwrap(),
        "{zones}"
    );
    // A zone's page holds its stations, and the directory names none.
    assert!(!zones.contains("Calcination"), "{zones}");
    assert!(!zones.contains("/entries/"), "{zones}");
}

/// The Wheel's page is searched by the directory's words and the heading of
/// the faces with no station; the names of stations and faces are searched
/// under their own pages.
#[test]
fn the_wheel_pages_search_record_keeps_the_directory_and_leaves_the_names() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let text = |path: &str| -> String {
        index
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == path)
            .unwrap_or_else(|| panic!("no record for {path}"))["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let wheel = text("/wheel/");
    // The directory's words, the frontier's line without its station, and
    // the heading and sentence of the faces with no station.
    for word in [
        "Lucidity, craft, and discernment",
        "Standing at",
        "Pass 1",
        "Station not yet known",
        "was cast at № 2 and proved to work something other than its station",
    ] {
        assert!(wheel.contains(word), "{word:?} not in {wheel}");
    }
    // No station's name and no face's name: not in its caption, and not in
    // its sentence, which keeps its other words.
    for name in ["Prāṇa", "Cupel", "Athanor"] {
        assert!(!wheel.contains(name), "{name:?} in {wheel}");
    }
    // The domain's page holds them in its own record.
    assert!(text("/wheel/hub/").contains("Prāṇa"));
}

/// A station or face an apart face's sentence names, linked on its first use
/// and plain after, stays so in the page and leaves the Wheel's record
/// wherever it stands, even where the sentence's own formatting splits it
/// across tags, which keeps the sentence's other words and its formatting,
/// and the words of an authored link into the same domain, even where its
/// label holds a name beside them; the Hub's record
/// holds the station and the face.
#[test]
fn a_station_the_apart_sentence_names_leaves_the_wheel_pages_search_record() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at Calcination, but Calcination is distinct from the work of Cu**pel**. See [the full account](/wheel/hub/#calcination) for details, or [the full account of Calcination](/wheel/hub/#calcination) for more.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        apart_of(&home)
            .contains("<a class=\"term\" href=\"/wheel/hub/#calcination\">Calcination</a>"),
        "{}",
        apart_of(&home)
    );
    // The page keeps the sentence's formatting.
    assert!(
        apart_of(&home).contains("Cu<strong>pel</strong>."),
        "{}",
        apart_of(&home)
    );
    // An authored link into the domain keeps its label on the page.
    assert!(
        apart_of(&home).contains("<a href=\"/wheel/hub/#calcination\">the full account</a>")
            && apart_of(&home).contains(
                "<a href=\"/wheel/hub/#calcination\">the full account of Calcination</a>"
            ),
        "{}",
        apart_of(&home)
    );
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let text = |path: &str| -> String {
        index
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == path)
            .unwrap_or_else(|| panic!("no record for {path}"))["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let wheel = text("/wheel/");
    assert!(
        wheel.contains("was cast at")
            && wheel.contains("but")
            && wheel.contains("is distinct from the work of")
            && wheel.contains("See the full account for details, or the full account of for more."),
        "{wheel}"
    );
    for name in ["Calcination", "Cupel", "Athanor", "Cu pel"] {
        assert!(!wheel.contains(name), "{name:?} in {wheel}");
    }
    let hub = text("/wheel/hub/");
    assert!(
        hub.contains("Calcination") && hub.contains("Cupel"),
        "{hub}"
    );

    // A name of several words leaves as it does of one, however the source
    // spaces them: the record reads the words with one space between each.
    let hub_toml = s.path().join("site/wheel/0-hub.toml");
    let source = fs::read_to_string(&hub_toml).unwrap();
    fs::write(
        &hub_toml,
        source.replace("name = \"Dissolution\"", "name = \"Ain Soph\""),
    )
    .unwrap();
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at № 2 and its work differs from Ain  Soph and Cu**pel**, as from Ain\\nSoph, from Ain  \\nSoph, and from ain soph.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    // The page keeps the sentence as it was written.
    assert!(
        apart_of(&home).contains("Ain  Soph")
            && apart_of(&home).contains("Ain<br />\nSoph")
            && apart_of(&home).contains("ain soph")
            && apart_of(&home).contains("Cu<strong>pel</strong>"),
        "{}",
        apart_of(&home)
    );
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let text = |path: &str| -> String {
        index
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == path)
            .unwrap_or_else(|| panic!("no record for {path}"))["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let wheel = text("/wheel/");
    assert!(
        wheel.contains("its work differs from")
            && wheel.contains("as from")
            && wheel.contains("and from"),
        "{wheel}"
    );
    // Neither a hard line break in the name nor a lowercase spelling lets it
    // back in: the search folds case, so the record leaves it in any.
    for name in ["Ain", "Soph", "Cupel", "Cu pel"] {
        assert!(!wheel.contains(name), "{name:?} in {wheel}");
    }
    let folded = wheel.to_lowercase();
    for name in [" ain ", "soph"] {
        assert!(!folded.contains(name), "{name:?} in {wheel}");
    }
    assert!(text("/wheel/hub/").contains("Ain Soph"));
}

/// The heading over the faces with no station is the Wheel's page's own
/// words, so a station named in a word of it, here `Station`, leaves the
/// sentences under it and stays in the heading.
#[test]
fn a_station_named_in_the_apart_heading_stays_in_it_and_leaves_the_sentence() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let hub_toml = s.path().join("site/wheel/0-hub.toml");
    let source = fs::read_to_string(&hub_toml).unwrap();
    fs::write(
        &hub_toml,
        source.replace("name = \"Dissolution\"", "name = \"Station\""),
    )
    .unwrap();
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at № 2 and is no Station at all.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        apart_of(&home).contains("Station not yet known"),
        "{}",
        apart_of(&home)
    );
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
            .unwrap();
    let wheel = index
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/wheel/")
        .unwrap()["text"]
        .as_str()
        .unwrap()
        .to_owned();
    // The heading keeps its words, the sentence keeps its others and loses
    // the name.
    assert!(wheel.contains("Station not yet known"), "{wheel}");
    assert!(
        wheel.contains("was cast at № 2 and is no") && wheel.contains("at all."),
        "{wheel}"
    );
    assert!(!wheel.contains("no Station"), "{wheel}");
    assert_eq!(wheel.matches("Station").count(), 1, "{wheel}");
}

/// The name is matched against the words the record reads, not the markup's
/// entities, so a station named `Amp` leaves the sentence without taking the
/// `amp` of an ampersand's entity with it, and a name set with its marks as
/// separate letters leaves as a name set with them joined does.
#[test]
fn a_station_leaves_the_search_record_by_its_words_not_by_entities_or_marks() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let hub_toml = s.path().join("site/wheel/0-hub.toml");
    let source = fs::read_to_string(&hub_toml).unwrap();
    fs::write(
        &hub_toml,
        source.replace("name = \"Dissolution\"", "name = \"Amp\""),
    )
    .unwrap();
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at Amp. Research & development remain, and \\\"quoted\\\" stays.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        apart_of(&home).contains("Research &amp; development remain"),
        "{}",
        apart_of(&home)
    );
    let record = |out: &std::path::Path| -> String {
        let index: serde_json::Value =
            serde_json::from_slice(&fs::read(common::asset(out, "assets/search.json")).unwrap())
                .unwrap();
        index
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == "/wheel/")
            .unwrap()["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let wheel = record(&out);
    assert!(
        wheel.contains("was cast at") && wheel.contains("Research & development remain"),
        "{wheel}"
    );
    assert!(!wheel.contains("Amp"), "{wheel}");
    assert!(wheel.contains("\"quoted\""), "{wheel}");

    // The Hub's station Prāṇa, set whole and set as letters and marks apart,
    // leaves the record with every mark it was set with.
    let apart = fs::read_to_string(common::repo().join("tools/test/chord/apart.toml"))
        .unwrap()
        .replace(
            "text = \"Athanor was cast at № 2 and proved to work something other than its station.\"",
            "text = \"Athanor was cast at № 2, near Pr\u{101}\u{1e47}a and Pra\u{304}n\u{323}a, and PRA\u{304}N\u{323}A too, and Pra\u{304}n\u{323}ana stays.\"",
        );
    common::apart(s.path(), &apart);
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let wheel = record(&out);
    assert!(wheel.contains("was cast at"), "{wheel}");
    assert!(wheel.contains("stays."), "{wheel}");
    // Only the longer word, which holds the name, keeps its marks.
    let rest = wheel.replace("Pra\u{304}n\u{323}ana", "");
    for left in [
        "Pr\u{101}\u{1e47}a",
        "Pra\u{304}n\u{323}a",
        "PRA\u{304}N\u{323}A",
        "\u{304}",
        "\u{323}",
    ] {
        assert!(!rest.contains(left), "{left:?} in {wheel}");
    }
    // A longer word that holds the name stays.
    assert!(wheel.contains("Pra\u{304}n\u{323}ana"), "{wheel}");
}

/// Where the Wheel stands is named by its station, number first, in the key
/// and in the one zone it stands in, with that zone's pass.
#[test]
fn the_frontier_is_named_station_first_in_the_key_and_its_zone() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        stands_line(&home).starts_with("Where the Wheel stands: <a href=\"/wheel/hub/#prana\">№ 3 Prāṇa</a>, in The Hub · Pass 1 · <a href=\"/entries/3-cupel/\">Cupel</a>"),
        "{}",
        stands_line(&home)
    );
    let zones = elements(&home, "<section class=\"zones\"", "section");
    let zones = zones[0];
    assert_eq!(zones.matches("class=\"standing\"").count(), 1, "{zones}");
    let hub = &zones[..zones.find("<div class=\"quarters\">").unwrap()];
    assert!(
        hub.contains("<p class=\"standing\">Standing at <a href=\"/wheel/hub/#prana\">№ 3 Prāṇa</a> · <a href=\"/wheel/hub/#pass-1-the-body\">Pass 1 · The body</a></p>"),
        "{hub}"
    );
    // A chord at the frontier names each of its faces, joined by a dot.
    fs::remove_dir_all(s.path().join("entries/3-cupel")).unwrap();
    let prayer = format!("wheel/{}.xml", hash(s.path(), "cupel"));
    fs::remove_file(s.path().join(prayer)).unwrap();
    let hub_toml = s.path().join("site/wheel/0-hub.toml");
    let text = fs::read_to_string(&hub_toml).unwrap();
    fs::write(&hub_toml, text.replace("faces = [\"cupel\"]\n", "")).unwrap();
    let faces: Vec<(&str, &str)> = vec![
        ("salt-and-void", "Salt & Void"),
        ("panthera", "Panthera"),
        ("datum-zero", "Datum Zero"),
        ("tide-basin", "Tide Basin"),
        ("meniscus", "Meniscus"),
        ("nadir", "Nadir"),
        ("athanor", "Athanor"),
    ];
    common::manifest(s.path(), &faces);
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(
        stands_line(&home).starts_with("Where the Wheel stands: <a href=\"/wheel/hub/#calcination\">№ 2 Calcination</a>, in The Hub · Pass 1 · <a href=\"/entries/2-tide-basin/\">Tide Basin</a> · <a href=\"/entries/2-meniscus/\">Meniscus</a> · <a href=\"/entries/2-nadir/\">Nadir</a>"),
        "{}",
        stands_line(&home)
    );
}

/// A Quarter's cell lists its anchor seeds for as long as its sources do.
#[test]
fn a_quarter_shows_its_seeds_until_its_toml_drops_them() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let east = |out: &Path| {
        let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
        let at = home
            .find("<h2 class=\"zone-head\"><a href=\"/wheel/east/\">")
            .expect(&home);
        let cell = &home[at..];
        cell[..cell.find("</div>").unwrap()].to_owned()
    };
    let cell = east(&out);
    assert!(
        cell.contains("<ul class=\"seeds\"><li><span class=\"seed-mark\" aria-hidden=\"true\"></span><a href=\"/wheel/east/#raphael\">Raphael</a></li>"),
        "{cell}"
    );
    assert!(cell.contains("#sarasvati"), "{cell}");
    let toml = s.path().join("site/wheel/1-east.toml");
    let text = fs::read_to_string(&toml).unwrap();
    let kept: String = text.split("[[seed]]").next().unwrap().to_owned();
    fs::write(&toml, kept).unwrap();
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let cell = east(&out);
    assert!(
        !cell.contains("seeds") && !cell.contains("raphael"),
        "{cell}"
    );
    assert!(cell.contains("class=\"theme\""), "{cell}");
}

/// The Wheel's twin holds what the directory does: where the Wheel stands,
/// the five domains in order with their links, aspects, themes and seeds,
/// and `Station not yet known` last.
#[test]
fn the_wheel_twin_mirrors_the_directory() {
    let s = site();
    common::chords(s.path());
    common::quarters(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    assert!(
        twin.starts_with("# The Wheel\n\n## The five domains\n\nThe Wheel stands at № 3 **Prāṇa**, in The Hub · Pass 1: [Cupel](/entries/3-cupel/index.md).\n\n- [The Hub · The vessel and the engine](/wheel/hub/index.md): Spirit. Clearing and ignition\n- [Quarter I · East](/wheel/east/index.md): Air · Dawn. Lucidity, craft, and discernment\n  - Anchor seeds: Raphael; Sarasvatī\n"),
        "{twin}"
    );
    let at = |slug: &str| twin.find(&format!("(/wheel/{slug}/index.md)")).unwrap();
    assert!(
        at("hub") < at("east")
            && at("east") < at("south")
            && at("south") < at("west")
            && at("west") < at("north"),
        "{twin}"
    );
    // No pass, station or face of a domain; and the section of the faces
    // with no station closes it.
    for part in [
        "Pass 1 · The body",
        "Calcination",
        "coming soon",
        "Dissolution",
    ] {
        assert!(!twin.contains(part), "{part:?} in {twin}");
    }
    assert!(twin.contains("\n## Station not yet known\n"), "{twin}");
    assert!(
        twin.rfind("\n## ")
            .map(|i| &twin[i..])
            .unwrap()
            .starts_with("\n## Station not yet known\n"),
        "{twin}"
    );
}

/// The Wheel's page's figure of the Wheel, whole.
fn wheel_figure(home: &str) -> &str {
    let at = home.find("<figure class=\"wheel-figure\">").expect(home);
    &home[at..at + home[at..].find("</figure>").unwrap()]
}

/// A guard: the dial reads a station's list, so a face with no station
/// draws nothing on it.
#[test]
fn the_dial_draws_nothing_for_a_face_with_no_station() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let with = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    fs::remove_file(s.path().join("site/wheel/apart.toml")).unwrap();
    fs::remove_dir_all(s.path().join("entries/2-athanor")).unwrap();
    let prayer = format!("wheel/{}.xml", hash(s.path(), "athanor"));
    fs::remove_file(s.path().join(prayer)).unwrap();
    common::manifest(
        s.path(),
        &[
            ("salt-and-void", "Salt & Void"),
            ("panthera", "Panthera"),
            ("datum-zero", "Datum Zero"),
            ("tide-basin", "Tide Basin"),
            ("meniscus", "Meniscus"),
            ("nadir", "Nadir"),
            ("cupel", "Cupel"),
        ],
    );
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let without = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert_eq!(wheel_figure(&with), wheel_figure(&without));
}

/// An entry page's head, whole.
fn entry_head(page: &str) -> &str {
    let at = page.find("<header class=\"entry-head\">").expect(page);
    &page[at..at + page[at..].find("</header>").unwrap() + 9]
}

#[test]
fn its_head_links_up_to_the_section_and_its_prose_holds_its_line_and_note() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    let head = entry_head(&page);
    assert_eq!(
        head,
        "<header class=\"entry-head\"><nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/#station-not-yet-known\">Station not yet known</a></nav><h1>Athanor</h1>\n</header>",
    );
    assert_in_order(
        &page,
        &[
            "<div class=\"entry-body\">\n<p class=\"standfirst\">A made-up line of its own.</p>",
            "<div class=\"apart-note\">\n<p>Cast at № 2, for ",
            "<div class=\"entry-end\">",
            "class=\"published\"",
        ],
    );
    common::write(
        s.path(),
        "entries/2-athanor/formulation.md",
        "> A STATEMENT OF ITS OWN\n\nThe derivation.\n",
    );
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    assert_in_order(
        &page,
        &[
            "<div class=\"entry-face\">",
            "<blockquote class=\"statement\">",
            "class=\"standfirst\"",
            "class=\"apart-note\"",
            "id=\"formulation\"",
            "class=\"published\"",
        ],
    );
}

#[test]
fn its_note_links_its_first_uses() {
    let s = site();
    common::chords(s.path());
    common::write(
        s.path(),
        "entries/2-athanor/function.md",
        "Calcination burns it.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    let link = "<a class=\"term\" href=\"/wheel/hub/#calcination\">Calcination</a>";
    let note = &page[page.find("<div class=\"apart-note\">").expect(&page)..];
    let note = &note[..note.find("</div>").unwrap()];
    assert!(note.contains(link), "{note}");
    assert_eq!(
        page.matches("href=\"/wheel/hub/#calcination\"").count(),
        1,
        "{page}"
    );
    assert!(page.contains("<p>Calcination burns it.</p>"), "{page}");
}

#[test]
fn its_description_is_its_own_line() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-athanor/index.html")).unwrap();
    assert!(
        page.contains("<meta name=\"description\" content=\"A made-up line of its own.\">"),
        "{page}"
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let item = feed_items(&feed)
        .into_iter()
        .find(|i| i.contains("/entries/2-athanor/"))
        .unwrap();
    assert!(
        item.contains("<summary>A made-up line of its own.</summary>"),
        "{item}"
    );
}

/// A guard: the card's sign is taken from the face's place.
#[test]
fn its_card_bears_no_sign() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let (_, card) = card_of(&out, "entries/2-athanor/index.html");
    assert!(card.contains("sign: None"), "{card}");
}

#[test]
fn an_entry_head_names_its_station_by_number_above_the_face() {
    let s = site();
    common::keep(s.path(), "marrow");
    entry(s.path(), 1, "marrow", "Marrow");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/1-marrow/index.html")).unwrap();
    assert_eq!(
        entry_head(&page),
        "<header class=\"entry-head\"><nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#the-apex\">The apex</a> / Charging</nav><div class=\"station-id\"><span class=\"number\">№ 1</span> · <a href=\"/wheel/hub/#strength\">Strength</a></div><h1>Marrow</h1>\n</header>"
    );

    common::two_parts(s.path());
    entry(s.path(), 2, "panthera", "Panthera");
    rendered(s.path(), &out, true);
    for (slug, breadcrumb) in [
        (
            "1-marrow",
            "<a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#the-apex\">The apex</a>",
        ),
        ("2-panthera", "<a href=\"/wheel/far/\">Quarter I</a>"),
    ] {
        let page = fs::read_to_string(out.join(format!("entries/{slug}/index.html"))).unwrap();
        assert!(
            entry_head(&page).starts_with(&format!(
                "<header class=\"entry-head\"><nav class=\"place\" aria-label=\"Place\">{breadcrumb}</nav><div class=\"station-id\">"
            )),
            "{}",
            entry_head(&page)
        );
    }
}

#[test]
fn an_entry_twin_opens_on_the_face_with_its_station_in_the_place_line() {
    let s = site();
    common::keep(s.path(), "marrow");
    entry(s.path(), 1, "marrow", "Marrow");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("entries/1-marrow/index.md")).unwrap();
    assert!(twin.starts_with("# Marrow\n"), "{twin}");
    assert!(
        twin.contains(
            "\n- Place: [The Hub](/wheel/hub/index.md) / The apex / Charging: № 1 Strength\n"
        ),
        "{twin}"
    );
}

#[test]
fn a_face_with_no_station_has_no_station_line() {
    let s = site();
    common::apart(
        s.path(),
        "heading = \"Station not yet known\"\n[[face]]\nface = \"unison\"\nat = 9\nline = \"A made-up line of its own.\"\ntext = \"Unison was cast at № 9.\"\nnote = \"Cast at № 9. Its station is not yet known.\"\n",
    );
    common::keep(s.path(), "unison");
    entry(s.path(), 9, "unison", "Unison");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/9-unison/index.html")).unwrap();
    assert_eq!(
        entry_head(&page),
        "<header class=\"entry-head\"><nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/#station-not-yet-known\">Station not yet known</a></nav><h1>Unison</h1>\n</header>"
    );
    let twin = fs::read_to_string(out.join("entries/9-unison/index.md")).unwrap();
    assert!(twin.starts_with("# Unison\n"), "{twin}");
}

#[test]
fn a_station_name_does_not_enter_its_faces_search_text() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 1, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let records: serde_json::Value = serde_json::from_str(&index).unwrap();
    let record = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/entries/1-panthera/")
        .unwrap();
    let text = record["text"].as_str().unwrap();
    assert!(text.contains("Made up for the tests."), "{text}");
    assert!(!text.contains("Strength"), "{text}");
    assert!(!text.contains("№ 1"), "{text}");
}

#[test]
fn a_stationed_entrys_head_keeps_its_place_and_name_and_its_path_is_unchanged() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/3-cupel/index.html")).unwrap();
    assert_eq!(
        entry_head(&page),
        "<header class=\"entry-head\"><nav class=\"place\" aria-label=\"Place\"><a href=\"/wheel/hub/\">The Hub</a> / <a href=\"/wheel/hub/#pass-1-the-body\">Pass 1 · The body</a> / Charging, by the five vāyus</nav><div class=\"station-id\"><span class=\"number\">№ 3</span> · <a href=\"/wheel/hub/#prana\">Prāṇa</a></div><h1>Cupel</h1>\n</header>"
    );
    assert!(!page.contains("class=\"apart-note\""), "{page}");
    assert!(
        page.contains("<a rel=\"prev\" href=\"/entries/2-nadir/\"><span class=\"dir\">←</span> Nadir</a><a rel=\"up\" href=\"/wheel/hub/#prana\">"),
        "{page}"
    );
}

/// The made-up Wheel with chords, Cupel and Athanor tagged `state:vitality`.
fn chords_tagged() -> tempfile::TempDir {
    let s = site();
    common::chords(s.path());
    for entry in ["3-cupel", "2-athanor"] {
        common::fact(s.path(), entry, "tags = [\"state:vitality\"]");
    }
    s
}

#[test]
fn a_tags_page_sets_a_face_with_no_station_last_under_its_name_and_line() {
    let s = chords_tagged();
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("tags/state/vitality/index.html")).unwrap();
    let items = elements(&page, "<li class=\"station", "li");
    assert_eq!(items.len(), 2, "{page}");
    assert!(
        items[0].contains("<div class=\"what\"><span class=\"name\"><span class=\"number\">№ 3</span> Prāṇa</span><a class=\"entry-link\" href=\"/entries/3-cupel/\">Cupel</a></div>"),
        "{}",
        items[0]
    );
    assert!(
        items[1].contains("<div class=\"what\"><a class=\"entry-link name\" href=\"/entries/2-athanor/\">Athanor</a><span class=\"line\">A made-up line of its own.</span></div>"),
        "{}",
        items[1]
    );
    assert!(!items[1].contains("<span class=\"name\">"), "{}", items[1]);
    assert!(!items[1].contains("class=\"number\""), "{}", items[1]);
    let twin = fs::read_to_string(out.join("tags/state/vitality/index.md")).unwrap();
    assert!(
        twin.ends_with("- [Athanor](/entries/2-athanor/index.md): A made-up line of its own.\n"),
        "{twin}"
    );
}

#[test]
fn the_installation_page_heads_it_with_its_name_alone_and_last() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("install/index.html")).unwrap();
    let last = page.rfind("<h3>").unwrap();
    let head = &page[last..last + page[last..].find("</h3>").unwrap() + 5];
    assert_eq!(head, "<h3><a href=\"/entries/2-athanor/\">Athanor</a></h3>");
}

#[test]
fn llms_txt_and_the_sitemap_set_it_last_among_the_entries() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    for rel in ["llms.txt", "sitemap.xml"] {
        let text = fs::read_to_string(common::asset(&out, rel)).unwrap();
        let order = entry_order(&text);
        assert_eq!(
            &order[order.len() - 2..],
            ["3-cupel", "2-athanor"],
            "{rel}: {text}"
        );
    }
}

#[test]
fn the_wheels_twin_gives_the_section_after_the_domains() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    let section = "\n## Station not yet known\n\nAthanor was cast at № 2 and proved to work something other than its station.\n\n- [Athanor](/entries/2-athanor/index.md)\n";
    assert!(twin.ends_with(section), "{twin}");
    // The made-up Wheel's one domain is the Hub.
    let domain = twin.find("- [The Hub · ").expect(&twin);
    assert!(domain < twin.find(section).unwrap(), "{twin}");
}

#[test]
fn the_entrys_twin_says_what_the_page_says() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let twin = fs::read_to_string(out.join("entries/2-athanor/index.md")).unwrap();
    assert!(
        twin.starts_with("# Athanor\n\nA made-up line of its own.\n\nCast at № 2, for Calcination. Its station in the Wheel is not yet known.\n\n- Place: [Station not yet known](/wheel/index.md)\n"),
        "{twin}"
    );
    // No number but the one the note itself gives, of where it was cast.
    let note = "Cast at № 2, for Calcination. Its station in the Wheel is not yet known.";
    assert!(!twin.replace(note, "").contains('№'), "{twin}");
    assert!(!twin.contains("- Chord:"), "{twin}");
    assert!(twin.ends_with("\n[The Wheel](/wheel/index.md)\n"), "{twin}");
    assert!(!twin.contains(" →") && !twin.contains("← "), "{twin}");
}

#[test]
fn a_face_cast_behind_the_frontier_moves_neither_the_hand_nor_coming_soon() {
    let s = site();
    common::chords(s.path());
    for (out, nadir) in [("out", None), ("out-2", Some("2026-12-05"))] {
        if let Some(day) = nadir {
            common::published(s.path(), "2-nadir", day);
        }
        let out = s.path().join(out);
        rendered(s.path(), &out, true);
        let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
        assert!(
            home.contains("Where the Wheel stands: <a href=\"/wheel/hub/#prana\">№ 3 Prāṇa</a>, in The Hub · Pass 1 · <a href=\"/entries/3-cupel/\">Cupel</a>"),
            "{home}"
        );
        // The marker stands on the Hub's page alone, beside Dissolution.
        assert_eq!(home.matches("Coming soon").count(), 0, "{home}");
        let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
        assert_eq!(hub.matches("Coming soon").count(), 1, "{hub}");
        assert!(
            cell_of(&hub, "dissolution").contains(
                "<span class=\"name\">Dissolution</span><span class=\"soon\">Coming soon</span>"
            ),
            "{hub}"
        );
        let twin = fs::read_to_string(out.join("wheel/index.md")).unwrap();
        assert!(
            twin.contains("The Wheel stands at № 3 **Prāṇa**, in The Hub · Pass 1: [Cupel](/entries/3-cupel/index.md).\n"),
            "{twin}"
        );
    }
}

#[test]
fn the_dial_marks_a_chord_and_its_key_says_so_only_then() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    let figure = &home[home.find("<svg class=\"dial-figure\"").unwrap()..];
    let figure = &figure[..figure.find("</svg>").unwrap()];
    // Banishing and Calcination hold chords; Strength and Prāṇa one face.
    assert_eq!(
        figure.matches("class=\"chord-mark\"").count(),
        2,
        "{figure}"
    );
    assert!(
        home.contains("<span>A station holding a chord</span>"),
        "{home}"
    );
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(!home.contains("chord-mark"), "{home}");
    assert!(!home.contains("A station holding a chord"), "{home}");
}

#[test]
fn a_station_that_holds_a_chord_shows_its_faces_as_one_unit() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    let calcination = cell_of(&hub, "calcination");
    let faces: Vec<&str> = calcination
        .split("<a class=\"face-name\" href=\"/entries/")
        .skip(1)
        .map(|rest| rest.split('/').next().unwrap())
        .collect();
    assert_eq!(
        faces,
        ["2-tide-basin", "2-meniscus", "2-nadir"],
        "{calcination}"
    );
    assert_eq!(calcination.matches("class=\"face-link\"").count(), 3);
    // The number stands once, on the station; no face carries it.
    assert_eq!(
        calcination
            .matches("<span class=\"station-num\">№ 2</span>")
            .count(),
        1,
        "{calcination}"
    );
    assert!(!calcination.contains("entry-link"), "{calcination}");
    // A station with one face is the same cell.
    let prana = cell_of(&hub, "prana");
    assert!(
        prana.contains("<span class=\"station-num\">№ 3</span> <span class=\"name\">Prāṇa</span>")
            && prana.contains("<a class=\"face-name\" href=\"/entries/3-cupel/\">Cupel</a>"),
        "{prana}"
    );
    assert!(!prana.contains("class=\"faces\""), "{prana}");
    // The apex holds a chord of two, set in the same cell.
    let banishing = cell_of(&hub, "banishing");
    assert_eq!(
        entry_order(banishing),
        ["0-salt-and-void", "0-panthera"],
        "{banishing}"
    );
    // The Wheel's page sets neither chord: it holds no station.
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert!(!home.contains("class=\"turn"), "{home}");
    assert!(!home.contains("class=\"faces\""), "{home}");
}

#[test]
fn a_chord_is_one_cell_on_its_domains_page_and_the_wheels_page_sets_none() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Clearing\"\nseq = 0\n[[set.station]]\nname = \"Strength\"\nseq = 1\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 0, "panthera", "Panthera");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        hub.contains("<li class=\"station made chord\" id=\"clearing\"><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 0</span> <span class=\"name\">Clearing</span></div>"),
        "{hub}"
    );
    for name in ["Salt &amp; Void", "Panthera"] {
        assert!(
            hub.contains(&format!("\">{name}</a></li>")),
            "{name} in {hub}"
        );
    }
    // The Wheel's page names where the Wheel stands, and sets no face.
    let home = fs::read_to_string(out.join("wheel/index.html")).unwrap();
    assert_eq!(
        home.matches("<figure class=\"map-face").count(),
        0,
        "{home}"
    );
    assert!(
        home.contains("Where the Wheel stands: <a href=\"/wheel/hub/#clearing\">№ 0 Clearing</a>, in The Hub · <a href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a> · <a href=\"/entries/0-panthera/\">Panthera</a>"),
        "{home}"
    );
}

#[test]
fn a_tags_page_lists_faces_each_under_its_station() {
    let s = site();
    common::chords(s.path());
    for entry in ["2-tide-basin", "2-nadir"] {
        common::fact(s.path(), entry, "tags = [\"element:earth\"]");
    }
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("tags/element/earth/index.html")).unwrap();
    assert_eq!(entry_order(&page), ["2-tide-basin", "2-nadir"], "{page}");
    assert_eq!(
        page.matches("<li class=\"station made\">").count(),
        2,
        "{page}"
    );
    assert_eq!(
        page.matches("<span class=\"name\"><span class=\"number\">№ 2</span> Calcination</span>")
            .count(),
        2,
        "{page}"
    );
    for (slug, name) in [("2-tide-basin", "Tide Basin"), ("2-nadir", "Nadir")] {
        assert!(
            page.contains(&format!(
                "<a class=\"entry-link\" href=\"/entries/{slug}/\">{name}</a>"
            )),
            "{page}"
        );
    }
    assert!(!page.contains("class=\"faces\""), "{page}");
}

#[test]
fn a_faces_page_shows_its_chord_at_the_head_of_its_facts() {
    let s = site();
    common::chords(s.path());
    common::fact(s.path(), "2-meniscus", "tags = [\"element:water\"]");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-meniscus/index.html")).unwrap();
    let body = &page[page.find("<div class=\"entry-end\">\n").unwrap()..];
    // The chord has its own heading; the lists after it stand under Metadata.
    assert!(
        body.starts_with("<div class=\"entry-end\">\n<nav class=\"section chord\" aria-labelledby=\"chord\"><h2 class=\"label\" id=\"chord\"><a class=\"term\" href=\"/glossary/#chord\">Chord</a> "),
        "{body}"
    );
    let nav = &body[..body.find("</nav>").unwrap()];
    assert_eq!(
        entry_order(nav),
        ["2-tide-basin", "2-nadir"],
        "the page's own face is no link: {nav}"
    );
    let own = nav.find("<li aria-current=\"page\">").unwrap();
    assert!(
        nav[own..].contains("<span class=\"name\">Meniscus</span>"),
        "{nav}"
    );
    assert!(nav.find("Tide Basin").unwrap() < own && own < nav.find("Nadir").unwrap());
    assert!(
        nav.contains("<a class=\"name\" href=\"/entries/2-tide-basin/\">Tide Basin</a>"),
        "{nav}"
    );
    // The face's data, the tags, and the key follow it, under Metadata.
    assert_in_order(
        body,
        &[
            "</nav>",
            "id=\"metadata\"",
            "<dl class=\"data\">",
            "<dl class=\"tags\"",
            "class=\"share\"",
            "</section>",
        ],
    );
    // A station's only face has no chord.
    let cupel = fs::read_to_string(out.join("entries/3-cupel/index.html")).unwrap();
    assert!(!cupel.contains("class=\"section chord\""), "{cupel}");
    let twin = fs::read_to_string(out.join("entries/2-meniscus/index.md")).unwrap();
    assert!(
        twin.contains("- Chord: [Tide Basin](/entries/2-tide-basin/index.md), Meniscus, [Nadir](/entries/2-nadir/index.md)\n"),
        "{twin}"
    );
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|l| l.contains("\"/entries/2-meniscus/\""))
        .unwrap();
    assert!(!record.contains("Tide Basin"), "{record}");
}

#[test]
fn a_face_published_into_a_chord_says_so_in_the_feed() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let item = |slug: &str| -> String {
        feed_items(&feed)
            .into_iter()
            .find(|i| i.contains(&format!("<id>https://escapewheel.org/entries/{slug}/</id>")))
            .unwrap()
    };
    let content = |slug: &str| -> String {
        let i = item(slug);
        i[i.find("<content type=\"html\">").unwrap() + 21..].to_owned()
    };
    assert!(
        content("0-panthera").starts_with("&lt;p&gt;Chord at &lt;a href=&quot;https://escapewheel.org/wheel/hub/#banishing&quot;&gt;Banishing&lt;/a&gt;: &lt;a href=&quot;https://escapewheel.org/entries/0-salt-and-void/&quot;&gt;Salt &amp;amp; Void&lt;/a&gt; · &lt;a href=&quot;https://escapewheel.org/entries/0-panthera/&quot;&gt;Panthera&lt;/a&gt;&lt;/p&gt;"),
        "{}",
        content("0-panthera")
    );
    let nadir = content("2-nadir");
    assert!(nadir.starts_with("&lt;p&gt;Chord at "), "{nadir}");
    let line = &nadir[..nadir.find("&lt;/p&gt;").unwrap()];
    assert_eq!(
        entry_order(line),
        ["2-tide-basin", "2-meniscus", "2-nadir"],
        "{line}"
    );
    for slug in ["0-salt-and-void", "2-tide-basin", "2-meniscus", "3-cupel"] {
        assert!(!item(slug).contains("Chord at"), "{}", item(slug));
    }
}

#[test]
fn an_entry_is_named_by_its_station_first_wherever_it_is_numbered() {
    let s = site();
    common::chords(s.path());
    let entries = [
        ("3-cupel", "cupel", 3, "Prāṇa", "Cupel"),
        ("1-datum-zero", "datum-zero", 1, "Strength", "Datum Zero"),
        (
            "0-salt-and-void",
            "salt-and-void",
            0,
            "Banishing",
            "Salt & Void",
        ),
        ("0-panthera", "panthera", 0, "Banishing", "Panthera"),
        ("2-tide-basin", "tide-basin", 2, "Calcination", "Tide Basin"),
        ("2-meniscus", "meniscus", 2, "Calcination", "Meniscus"),
        ("2-nadir", "nadir", 2, "Calcination", "Nadir"),
    ];
    for (slug, _, _, _, _) in entries {
        common::fact(s.path(), slug, "tags = [\"state:vitality\"]");
    }
    let out = s.path().join("out");
    for (i, (slug, face, n, station, name)) in entries.into_iter().enumerate() {
        // Make each face newest in turn, so the door exercises both a
        // single-face station and every face in each chord.
        common::published(s.path(), slug, &format!("2026-12-{:02}", i + 1));
        rendered(s.path(), &out, true);
        let plain = format!("№ {n} {station} · {name}");
        let escaped = plain.replace('&', "&amp;");
        let html = format!(
            "<span class=\"number\">№ {n}</span> {station} · {}",
            name.replace('&', "&amp;")
        );
        for rel in [
            format!("entries/{slug}/index.html"),
            format!("faces/{face}/index.html"),
        ] {
            let page = fs::read_to_string(out.join(&rel)).unwrap();
            let title = format!("<title>{escaped} · escapewheel.org</title>");
            assert!(page.contains(&title), "{title:?} missing from {rel}");
        }
        let alone = fs::read_to_string(out.join(format!("faces/{face}/index.html"))).unwrap();
        assert!(
            alone.contains(&format!(
                "<h1 class=\"alone-name\"><a href=\"/entries/{slug}/\">{html}</a></h1>"
            )),
            "{alone}"
        );
        let home = fs::read_to_string(out.join("index.html")).unwrap();
        assert!(
            home.contains(&format!(
                "<h2 id=\"latest\"><a href=\"/entries/{slug}/\">{}</a>",
                site::html::escape(name)
            )),
            "{home}"
        );
        let tags = fs::read_to_string(out.join("tags/state/vitality/index.html")).unwrap();
        let rows = elements(&tags, "<li class=\"station", "li");
        let row = rows
            .into_iter()
            .find(|row| row.contains(&format!("href=\"/entries/{slug}/\"")))
            .unwrap();
        assert!(
            row.contains(&format!(
                "<span class=\"name\"><span class=\"number\">№ {n}</span> {station}</span>"
            )),
            "{row}"
        );
        assert!(
            row.contains(&format!(
                "<a class=\"entry-link\" href=\"/entries/{slug}/\">{}</a>",
                name.replace('&', "&amp;")
            )),
            "{row}"
        );
        for (rel, expected) in [
            (
                "install/index.html",
                format!("<h3><a href=\"/entries/{slug}/\">{html}</a></h3>"),
            ),
            (
                "approaches/index.html",
                format!("<a href=\"/faces/{face}/\">{html}</a>"),
            ),
            (
                "tags/state/vitality/index.md",
                format!("- [{plain}](/entries/{slug}/index.md):"),
            ),
            (
                "install/index.md",
                format!("### [{plain}](/entries/{slug}/index.md)"),
            ),
            (
                "approaches/index.md",
                format!("- [{plain}](/faces/{face}/)"),
            ),
            ("feed.xml", format!("<title>{escaped}</title>")),
            (
                "llms.txt",
                format!("- [{plain}](https://escapewheel.org/entries/{slug}/index.md):"),
            ),
        ] {
            let page = fs::read_to_string(out.join(rel)).unwrap();
            assert!(page.contains(&expected), "{expected:?} missing from {rel}");
        }
    }
}

#[test]
fn a_face_with_no_station_is_named_alone_everywhere() {
    let s = site();
    common::apart(
        s.path(),
        "heading = \"Station not yet known\"\n[[face]]\nface = \"unison\"\nat = 9\nline = \"A made-up line of its own.\"\ntext = \"Unison was cast at № 9.\"\nnote = \"Cast at № 9. Its station is not yet known.\"\n",
    );
    common::keep(s.path(), "unison");
    entry(s.path(), 9, "unison", "Unison");
    common::fact(s.path(), "9-unison", "tags = [\"state:vitality\"]");
    common::manifest(s.path(), &[("unison", "Unison")]);
    common::write(
        s.path(),
        "site/copy/door.md",
        "The Wheel is a sequence of watch faces.\n\n[The Wheel](/wheel/)\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    for (rel, expected) in [
        (
            "entries/9-unison/index.html",
            "<title>Unison · escapewheel.org</title>",
        ),
        (
            "faces/unison/index.html",
            "<title>Unison · escapewheel.org</title>",
        ),
        (
            "faces/unison/index.html",
            "<h1 class=\"alone-name\"><a href=\"/entries/9-unison/\">Unison</a></h1>",
        ),
        (
            "index.html",
            "<h2 id=\"latest\"><a href=\"/entries/9-unison/\">Unison</a>",
        ),
        (
            "tags/state/vitality/index.html",
            "<a class=\"entry-link name\" href=\"/entries/9-unison/\">Unison</a>",
        ),
        (
            "install/index.html",
            "<h3><a href=\"/entries/9-unison/\">Unison</a></h3>",
        ),
        (
            "approaches/index.html",
            "<a href=\"/faces/unison/\">Unison</a>",
        ),
        (
            "tags/state/vitality/index.md",
            "- [Unison](/entries/9-unison/index.md):",
        ),
        (
            "install/index.md",
            "### [Unison](/entries/9-unison/index.md)",
        ),
        ("approaches/index.md", "- [Unison](/faces/unison/)"),
        ("feed.xml", "<title>Unison</title>"),
        (
            "llms.txt",
            "- [Unison](https://escapewheel.org/entries/9-unison/index.md):",
        ),
    ] {
        let page = fs::read_to_string(out.join(rel)).unwrap();
        assert!(page.contains(expected), "{expected:?} missing from {rel}");
    }
    let alone = fs::read_to_string(out.join("faces/unison/index.html")).unwrap();
    assert!(!alone.contains('№'), "{alone}");
    let tags = fs::read_to_string(out.join("tags/state/vitality/index.html")).unwrap();
    let rows = elements(&tags, "<li class=\"station", "li");
    assert_eq!(rows.len(), 1, "{tags}");
    assert!(!rows[0].contains("class=\"number\""), "{}", rows[0]);
}

#[test]
fn a_shared_number_stands_with_its_stations_name() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let install = fs::read_to_string(out.join("install/index.html")).unwrap();
    for part in [
        "<h3><a href=\"/entries/0-panthera/\"><span class=\"number\">№ 0</span> Banishing · Panthera</a></h3>",
        "<h3><a href=\"/entries/3-cupel/\"><span class=\"number\">№ 3</span> Prāṇa · Cupel</a></h3>",
    ] {
        assert!(install.contains(part), "{part:?} in {install}");
    }
    let twin = fs::read_to_string(out.join("install/index.md")).unwrap();
    assert!(
        twin.contains("### [№ 0 Banishing · Panthera](/entries/0-panthera/index.md)"),
        "{twin}"
    );
    let calcination = "**Calcination** (Clearing, by solve): [Tide Basin](/entries/2-tide-basin/index.md), [Meniscus](/entries/2-meniscus/index.md), [Nadir](/entries/2-nadir/index.md)";
    let hub = fs::read_to_string(out.join("wheel/hub/index.md")).unwrap();
    assert!(hub.contains(calcination), "{hub}");
    let home = fs::read_to_string(out.join("wheel/index.md")).unwrap();
    // The Wheel's twin names the station the Wheel stands at, number first,
    // and lists no station of a domain: each domain's twin does.
    assert!(!home.contains("Calcination"), "{home}");
}

/// The entry the entry's-page tests share: the made-up site, its parts, and
/// an entry for `salt-and-void` at number 0, with the sections given, by file,
/// each written under `entries/0-salt-and-void/`.
fn entry_with(glossary: Option<&str>, sections: &[(&str, &str)]) -> tempfile::TempDir {
    let s = site();
    common::two_parts(s.path());
    if let Some(toml) = glossary {
        common::glossary(s.path(), toml);
    }
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    for (file, text) in sections {
        common::write(s.path(), &format!("entries/0-salt-and-void/{file}"), text);
    }
    s
}

/// The entry's page, rendered.
fn entry_page_of(s: &tempfile::TempDir) -> String {
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap()
}

/// The section the page has under `anchor`, whole.
fn section_of<'a>(page: &'a str, anchor: &str) -> &'a str {
    let at = page
        .find(&format!(
            "<section class=\"section\" aria-labelledby=\"{anchor}\">"
        ))
        .unwrap_or_else(|| panic!("no {anchor} in {page}"));
    let end = at + page[at..].find("</section>").unwrap();
    &page[at..end]
}

#[test]
fn the_statement_stands_under_the_art_before_the_stations_line() {
    // A Formulation whose block quote is not its first block has no
    // statement.
    let s = entry_with(None, &[]);
    let page = entry_page_of(&s);
    assert!(!page.contains("class=\"statement\""), "{page}");
    assert!(!page.contains("id=\"statement-of-intent\""), "{page}");

    // One that opens with a quote has it set after the face and before
    // the standfirst in the reading order.
    let s = entry_with(
        None,
        &[(
            "formulation.md",
            "> THIS MY WISH ONE BELL\n\nThe derivation.\n",
        )],
    );
    let page = entry_page_of(&s);
    let section = section_of(&page, "statement-of-intent");
    assert!(section.contains("<h2 class=\"label\" id=\"statement-of-intent\">Statement of intent <a class=\"anchor\" href=\"#statement-of-intent\" aria-label=\"Link to Statement of intent\">#</a></h2>"), "{section}");
    let statement = "<blockquote class=\"statement\">\n<p>THIS MY WISH ONE BELL</p>\n</blockquote>";
    let at = page
        .find(statement)
        .unwrap_or_else(|| panic!("no statement in {page}"));
    let standfirst = page.find("class=\"standfirst\"").unwrap();
    let published = page.find("class=\"published\"").unwrap();
    assert!(
        page.find("<div class=\"entry-face\">").unwrap() < at
            && at < standfirst
            && standfirst < published,
        "the statement follows the art and precedes the station's line: {page}"
    );
    assert_eq!(page.matches("class=\"statement\"").count(), 1, "{page}");
}

#[test]
fn the_formulation_does_not_repeat_the_statement() {
    let s = entry_with(
        None,
        &[(
            "formulation.md",
            "> THIS MY WISH ONE BELL\n\nThe derivation.\n\n> A later quote\n",
        )],
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let doc = roxmltree::Document::parse(&feed).unwrap();
    let content = doc
        .descendants()
        .find(|n| n.has_tag_name(("http://www.w3.org/2005/Atom", "content")))
        .unwrap()
        .text()
        .unwrap();

    for (surface, statement, formulation) in [
        (
            "page",
            section_of(&page, "statement-of-intent"),
            section_of(&page, "formulation"),
        ),
        (
            "twin",
            twin.split("\n## Formulation\n").next().unwrap(),
            twin.split_once("\n## Formulation\n").unwrap().1,
        ),
        (
            "feed",
            content.split("<h2>Formulation</h2>").next().unwrap(),
            content.split_once("<h2>Formulation</h2>").unwrap().1,
        ),
    ] {
        assert!(
            statement.contains("Statement of intent"),
            "{surface}: {statement}"
        );
        assert!(
            statement.contains("THIS MY WISH ONE BELL"),
            "{surface}: {statement}"
        );
        assert!(
            !formulation.contains("THIS MY WISH ONE BELL"),
            "{surface} repeats the statement in Formulation: {formulation}"
        );
        assert!(
            formulation.contains("The derivation."),
            "{surface}: {formulation}"
        );
        assert!(
            formulation.contains("A later quote"),
            "{surface}: {formulation}"
        );
    }
}

#[test]
fn a_formulation_of_a_quote_alone_is_not_set() {
    let s = entry_with(None, &[("formulation.md", "> THIS MY WISH ONE BELL\n\n")]);
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(!page.contains("id=\"formulation\""), "{page}");
    assert!(section_of(&page, "statement-of-intent").contains("THIS MY WISH ONE BELL"));
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(!twin.contains("\n## Formulation\n"), "{twin}");
    assert!(
        twin.contains("\n## Statement of intent\n\n> THIS MY WISH ONE BELL"),
        "{twin}"
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let doc = roxmltree::Document::parse(&feed).unwrap();
    let content = doc
        .descendants()
        .find(|n| n.has_tag_name(("http://www.w3.org/2005/Atom", "content")))
        .unwrap()
        .text()
        .unwrap();
    assert!(!content.contains("<h2>Formulation</h2>"), "{content}");
    assert!(
        content
            .contains("<h2>Statement of intent</h2>\n<blockquote>\n<p>THIS MY WISH ONE BELL</p>"),
        "{content}"
    );
}

#[test]
fn an_entry_search_record_holds_its_statement_once() {
    for commentary in ["", "\nThe derivation.\n"] {
        let formulation = format!("> THIS MY WISH ONE BELL\n\n{commentary}");
        let s = entry_with(None, &[("formulation.md", &formulation)]);
        let out = s.path().join("out");
        rendered(s.path(), &out, false);
        let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
        let records: serde_json::Value = serde_json::from_str(&index).unwrap();
        let record = records
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == "/entries/0-salt-and-void/")
            .unwrap();
        let text = record["text"].as_str().unwrap();
        assert_eq!(text.matches("THIS MY WISH ONE BELL").count(), 1, "{text}");
    }
}

#[test]
fn an_entrys_sections_stand_in_their_files_order_each_open() {
    let s = entry_with(
        None,
        &[
            ("field-notes.md", "The notes.\n"),
            ("function.md", "The function.\n"),
            ("synthesis.md", "The synthesis.\n"),
            ("formulation.md", "The derivation.\n"),
            ("crafting.md", "The morphology.\n"),
            ("reflections.md", "The reflections.\n"),
        ],
    );
    let page = entry_page_of(&s);
    let order = [
        "id=\"function\"",
        "id=\"synthesis\"",
        "id=\"formulation\"",
        "id=\"crafting\"",
        "id=\"reflections\"",
        "id=\"field-notes\"",
    ];
    let mut from = 0;
    for part in order {
        let at = page[from..]
            .find(part)
            .unwrap_or_else(|| panic!("{part:?} after byte {from} in {page}"));
        from += at + part.len();
    }
    assert!(!page.contains("class=\"provenance\""), "{page}");
    assert!(!page.contains("<details"), "{page}");
    // Each section's markup is as it was: the site's glossary defines
    // Morphology, so its label links to the term, as it always has.
    for (anchor, label, body) in [
        ("field-notes", "Field notes", "The notes."),
        ("function", "Function and role", "The function."),
        ("synthesis", "Operational synthesis", "The synthesis."),
        ("formulation", "Formulation", "The derivation."),
        ("crafting", "Morphology", "The morphology."),
        ("reflections", "Reflections", "The reflections."),
    ] {
        let named = if anchor == "crafting" {
            format!("<a class=\"term\" href=\"/glossary/#morphology\">{label}</a>")
        } else {
            label.to_owned()
        };
        let whole = format!(
            "<section class=\"section\" aria-labelledby=\"{anchor}\"><h2 class=\"label\" id=\"{anchor}\">{named} <a class=\"anchor\" href=\"#{anchor}\" aria-label=\"Link to {label}\">#</a></h2>\n<p>{body}</p>\n</section>\n"
        );
        assert!(page.contains(&whole), "{whole:?} in {page}");
    }
}

#[test]
fn an_entry_leaves_no_gap_for_a_section_it_does_not_hold() {
    let s = entry_with(
        None,
        &[
            ("function.md", "The function.\n"),
            ("field-notes.md", "The notes.\n"),
        ],
    );
    let page = entry_page_of(&s);
    assert_in_order(
        &page,
        &[
            "id=\"function\"",
            "id=\"formulation\"",
            "id=\"field-notes\"",
        ],
    );
    // Its three sections and its Metadata, which the kept face's data fills.
    assert_eq!(
        page.matches("<section class=\"section\"").count(),
        4,
        "{page}"
    );
    assert!(!page.contains("class=\"provenance\""), "{page}");
}

#[test]
fn a_term_links_once_on_an_entrys_page() {
    let s = entry_with(
        Some(common::CARRIER_SEAL),
        &[
            ("function.md", "The carrier seal.\n"),
            ("crafting.md", "The carrier seal.\n"),
            ("field-notes.md", "The carrier seal.\n"),
        ],
    );
    let page = entry_page_of(&s);
    let href = "href=\"/glossary/#carrier-seal\"";
    let body = &page[page.find("<div class=\"entry-body\">").unwrap()..];
    assert_eq!(body.matches(href).count(), 1, "{body}");
    assert!(section_of(&page, "function").contains(href), "{page}");
    for anchor in ["crafting", "field-notes"] {
        let section = section_of(&page, anchor);
        assert!(!section.contains(href), "{section}");
        assert!(section.contains("<p>The carrier seal.</p>"), "{section}");
    }
}

#[test]
fn an_entrys_search_text_keeps_every_sections_words_and_the_statement() {
    let s = entry_with(
        None,
        &[
            ("field-notes.md", "Alphanotes.\n"),
            ("function.md", "Betafunction.\n"),
            ("synthesis.md", "Gammasynthesis.\n"),
            (
                "formulation.md",
                "> THIS MY WISH ONE BELL\n\nDeltaderivation.\n",
            ),
            (
                "crafting.md",
                "Epsilonmorphology.\n\n- Horological Transmutation\n  - Palette and material: zetafold.\n  - Kinetic choreography: a turn.\n",
            ),
            ("reflections.md", "Etareflections.\n"),
        ],
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let records: serde_json::Value = serde_json::from_str(&index).unwrap();
    let record = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "/entries/0-salt-and-void/")
        .unwrap();
    let text = record["text"].as_str().unwrap();
    // Every section's words are there, in the page's order.
    let mut from = 0;
    for word in [
        "Betafunction.",
        "Gammasynthesis.",
        "Deltaderivation.",
        "Epsilonmorphology.",
        "zetafold.",
        "Etareflections.",
        "Alphanotes.",
    ] {
        let at = text[from..]
            .find(word)
            .unwrap_or_else(|| panic!("{word:?} after byte {from} in {text:?}"));
        from += at + word.len();
    }
    // The item's lead and the statement under the art each stand once.
    assert_eq!(text.matches("Palette and material").count(), 1, "{text:?}");
    assert!(!text.contains("Provenance"), "{text:?}");
    assert_eq!(text.matches("THIS MY WISH ONE BELL").count(), 1, "{text:?}");
}

/// An entry with all six sections and a statement that opens its Formulation,
/// as the twin and the feed tests share it.
fn whole_entry() -> tempfile::TempDir {
    entry_with(
        None,
        &[
            ("field-notes.md", "The notes.\n"),
            ("function.md", "The function.\n"),
            ("synthesis.md", "The synthesis.\n"),
            (
                "formulation.md",
                "> THIS MY WISH ONE BELL\n\nThe derivation.\n",
            ),
            ("crafting.md", "The morphology.\n"),
            ("reflections.md", "The reflections.\n"),
        ],
    )
}

/// Each of `parts` in `text`, one after another, each found after the last.
fn assert_in_order(text: &str, parts: &[&str]) {
    let mut from = 0;
    for part in parts {
        let at = text[from..]
            .find(part)
            .unwrap_or_else(|| panic!("{part:?} after byte {from} in {text}"));
        from += at + part.len();
    }
}

#[test]
fn the_twin_takes_the_pages_order_whole() {
    let s = whole_entry();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert_in_order(
        &twin,
        &[
            "- Code: ",
            "\n## Statement of intent\n",
            "\n> THIS MY WISH ONE BELL\n",
            "\n## Function and role\n",
            "\n## Operational synthesis\n",
            "\n## Formulation\n",
            "\n## Morphology\n",
            "\n## Reflections\n",
            "\n## Field notes\n",
        ],
    );
    // Nothing is folded, and no line names a fold's sections.
    assert!(!twin.contains("Provenance"), "{twin}");
    assert!(!twin.contains("details"), "{twin}");
}

#[test]
fn the_feed_takes_the_same_order_and_keeps_each_items_id_and_dates() {
    let s = whole_entry();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let doc = roxmltree::Document::parse(&feed).unwrap();
    let atom = |name| {
        doc.descendants()
            .find(|n| {
                n.has_tag_name(("http://www.w3.org/2005/Atom", name))
                    && n.parent().is_some_and(|p| p.has_tag_name("entry"))
            })
            .unwrap()
    };
    let content = atom("content").text().unwrap();
    assert_in_order(
        content,
        &[
            "<h2>Statement of intent</h2>",
            "<blockquote>",
            "<h2>Function and role</h2>",
            "<h2>Operational synthesis</h2>",
            "<h2>Formulation</h2>",
            "<h2>Morphology</h2>",
            "<h2>Reflections</h2>",
            "<h2>Field notes</h2>",
        ],
    );
    assert!(!content.contains("Provenance"), "{content}");
    assert!(
        content.starts_with("<h2>Statement of intent</h2>\n<blockquote>"),
        "{content}"
    );
    // The item is as it went out: its id and its dates are the base's.
    // Its entry was never corrected, so its updated is its published.
    assert_eq!(
        atom("id").text().unwrap(),
        "https://escapewheel.org/entries/0-salt-and-void/"
    );
    assert_eq!(atom("published").text().unwrap(), "2026-11-26T00:00:00Z");
    assert_eq!(atom("updated").text().unwrap(), "2026-11-26T00:00:00Z");
}

/// The silent fixture's address under the audio path, as a song's entry
/// names it by its bytes.
fn song_address() -> (String, usize) {
    let audio = fs::read(common::repo().join("tools/test/song/silence.mp3")).unwrap();
    (format!("/audio/{}.mp3", sha256(&audio)), audio.len())
}

const LYRICS: &str = "One line\nand another\n\nA second stanza\n";

/// The salt-and-void entry with a function section, the fixture as its
/// song and these lyrics, rendered to `out`.
fn songful(lyrics: Option<&str>) -> (tempfile::TempDir, std::path::PathBuf) {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "What it does.\n",
    );
    common::write(
        s.path(),
        "entries/0-salt-and-void/synthesis.md",
        "The synthesis.\n",
    );
    common::song(s.path(), "0-salt-and-void", lyrics);
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    (s, out)
}

/// The page of the songful entry, and its parts: the art's container and
/// the body.
fn song_page(lyrics: Option<&str>) -> (String, String, String) {
    let (_s, out) = songful(lyrics);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let face = page.find("<div class=\"entry-face\">").unwrap();
    let body = page.find("<div class=\"entry-body\">").unwrap();
    assert!(face < body, "{page}");
    let (art, text) = (page[face..body].to_owned(), page[body..].to_owned());
    (page, art, text)
}

#[test]
fn a_song_and_its_lyrics_stand_with_the_face_before_the_prose() {
    let (page, art, body) = song_page(Some(LYRICS));
    let (address, _) = song_address();
    // The song's block stands under the dial, in the art's container.
    assert_in_order(
        &art,
        &[
            "<div class=\"well well-large\">",
            "<section class=\"song\" aria-label=\"Song\">\n<h2 class=\"song-title\" id=\"song\">A made-up song <a class=\"anchor\" href=\"#song\" aria-label=\"Link to the song\">#</a></h2>\n",
            &format!(
                "<audio controls preload=\"none\" src=\"{address}\" aria-label=\"A made-up song\"></audio>\n"
            ),
            "<p class=\"song-credit\">Made up for the tests</p>\n</section>\n",
        ],
    );
    // The lyrics and statement follow the song in the same column.
    assert_in_order(
        &art,
        &[
            "id=\"song\"",
            "<h2 class=\"label lyrics-label\" id=\"lyrics\">Lyrics</h2>",
            "<div class=\"lyrics\">\n<p>One line<br />\nand another</p>\n<p>A second stanza</p>",
        ],
    );
    assert!(!art.contains("Link to Lyrics"), "{art}");
    for other in [
        "<dl class=\"data\"",
        "class=\"share\"",
        "class=\"section chord\"",
    ] {
        assert!(!art.contains(other), "{other} is in the art: {art}");
    }
    assert!(
        body.starts_with("<div class=\"entry-body\">\n<p class=\"standfirst\">"),
        "{body}"
    );
    assert_in_order(
        &body,
        &[
            "class=\"standfirst\"",
            "id=\"function\"",
            "id=\"synthesis\"",
            "<div class=\"entry-end\">",
            "id=\"metadata\"",
            "<dl class=\"data\">",
            "class=\"share\"",
            "class=\"published\"",
            "class=\"path-nav\"",
        ],
    );
    let lyrics = section_of(&page, "lyrics");
    assert!(!lyrics.contains("<audio"), "{lyrics}");
    assert_eq!(page.matches("id=\"song\"").count(), 1, "{page}");
    for marker in ["<details", "<summary"] {
        assert!(!page.contains(marker), "{marker} is on the page: {page}");
    }
}

#[test]
fn the_pages_headings_keep_the_lyrics_named_and_the_facts_after_the_sections() {
    let (page, _, _) = song_page(Some(LYRICS));
    let article =
        &page[page.find("<article class=\"entry\">").unwrap()..page.find("</article>").unwrap()];
    let headings: Vec<&str> = article
        .match_indices("<h")
        .filter(|(at, _)| article[*at..].starts_with("<h1") || article[*at..].starts_with("<h2"))
        .map(|(at, _)| {
            let rest = &article[at..];
            &rest[..=rest.find('>').unwrap()]
        })
        .collect();
    assert_eq!(
        headings,
        [
            "<h1>",
            "<h2 class=\"song-title\" id=\"song\">",
            "<h2 class=\"label lyrics-label\" id=\"lyrics\">",
            "<h2 class=\"label\" id=\"function\">",
            "<h2 class=\"label\" id=\"synthesis\">",
            "<h2 class=\"label\" id=\"formulation\">",
            "<h2 class=\"label\" id=\"crafting\">",
            "<h2 class=\"label\" id=\"metadata\">",
        ],
        "{article}"
    );
}

#[test]
fn an_instrumental_has_its_song_and_no_lyrics() {
    let (page, art, body) = song_page(None);
    assert!(art.contains("id=\"song\""), "{art}");
    assert!(!page.contains("id=\"lyrics\""), "{page}");
    assert_in_order(
        &body,
        &["class=\"standfirst\"", "id=\"function\"", "id=\"metadata\""],
    );
}

#[test]
fn an_entry_without_a_song_keeps_the_face_statement_prose_and_facts() {
    let s = entry_with(
        Some(common::TWO_TERMS),
        &[("function.md", "What it does.\n")],
    );
    let page = entry_page_of(&s);
    assert!(!page.contains("class=\"song\""), "{page}");
    assert!(!page.contains("id=\"lyrics\""), "{page}");
    let face = &page[page.find("<div class=\"entry-face\">").unwrap()
        ..page.find("<div class=\"entry-body\">").unwrap()];
    assert_eq!(
        face.matches("<div class=\"well").count(),
        1,
        "the art's container holds the well: {face}"
    );
    for other in ["<dl", "<section", "class=\"share\""] {
        assert!(!face.contains(other), "{other} is in the art: {face}");
    }
    assert_in_order(
        &page,
        &[
            "<div class=\"entry-face\">",
            "<div class=\"entry-body\">",
            "class=\"standfirst\"",
            "id=\"function\"",
            "<div class=\"entry-end\">\n<section class=\"section\" aria-labelledby=\"metadata\"",
            "<dl class=\"data\">",
            "class=\"share\"",
            "class=\"published\"",
            "class=\"path-nav\"",
        ],
    );
}

#[test]
fn the_search_record_of_a_song_holds_its_title_credit_and_lyrics_and_no_fact() {
    let (_s, out) = songful(Some(LYRICS));
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|l| l.contains("\"/entries/0-salt-and-void/\""))
        .unwrap();
    assert_in_order(
        record,
        &[
            "A made-up song",
            "Made up for the tests",
            "One line",
            "A second stanza",
            "What it does.",
            "The synthesis.",
        ],
    );
    for out_of_it in [
        "Metadata",
        "Statement of intent",
        "Lyrics",
        "watchface.xml",
        "Link to the song",
        " # ",
    ] {
        assert!(
            !record.contains(out_of_it),
            "{out_of_it} is in the record: {record}"
        );
    }
}

#[test]
fn a_term_links_at_its_first_use_in_the_pages_new_order() {
    // "zero point" stands in the lyrics and again in the function: the
    // lyrics link nothing, so the function's use is the page's first.
    let s = entry_with(
        Some(common::TWO_TERMS),
        &[("function.md", "It begins at the zero point.\n")],
    );
    common::song(
        s.path(),
        "0-salt-and-void",
        Some("At the zero point\nand again\n"),
    );
    let page = entry_page_of(&s);
    let href = "href=\"/glossary/#zero-point\"";
    let body = &page[page.find("<div class=\"entry-body\">").unwrap()..];
    assert_eq!(body.matches(href).count(), 1, "{body}");
    assert!(
        !section_of(&page, "lyrics").contains("<a class=\"term\""),
        "{page}"
    );
    assert!(section_of(&page, "function").contains(href), "{page}");
}

#[test]
fn moving_the_facts_preserves_their_glossary_links() {
    // Moving the blocks preserves the chord label's link and the prose
    // that names it without a second link.
    let s = site();
    common::chords(s.path());
    common::write(
        s.path(),
        "entries/2-meniscus/function.md",
        "One face of a chord.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/2-meniscus/index.html")).unwrap();
    let href = "href=\"/glossary/#chord\"";
    assert_eq!(page.matches(href).count(), 1, "{page}");
    assert_in_order(&page, &["id=\"function\"", href, "id=\"metadata\""]);
    assert!(!section_of(&page, "function").contains(href), "{page}");
}

#[test]
fn a_face_not_kept_holds_its_song_under_its_empty_well() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Clearing\"\nseq = 0\nfaces = [\"salt-and-void\"]\n[[set.station]]\nname = \"Melting\"\nseq = 1\nfaces = [\"meniscus\"]\n",
            "Told.\n",
        )],
    );
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::unkept_entry(s.path(), 1, "meniscus", "Meniscus");
    common::song(s.path(), "1-meniscus", None);
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/1-meniscus/index.html")).unwrap();
    assert_in_order(
        &page,
        &[
            "class=\"well well-unkept\"",
            "class=\"dial-note\"",
            "<section class=\"song\" aria-label=\"Song\">",
            "<div class=\"entry-body\">",
        ],
    );
    // It has no chord, no data, and no tags, so only the date has a rule.
    assert!(!page.contains("class=\"facts\""), "{page}");
    assert!(!page.contains("id=\"metadata\""), "{page}");
    assert!(!page.contains("id=\"chord\""), "{page}");
    assert!(!page.contains("id=\"statement-of-intent\""), "{page}");
    assert!(
        page.contains(
            "<div class=\"entry-end\">\n<div class=\"section\"><div class=\"published\">Published "
        ),
        "{page}"
    );

    // Tags alone still have Metadata, even without a kept face or song.
    fs::remove_dir_all(&out).unwrap();
    // Its crafting describes a song, which this entry no longer has.
    fs::remove_file(s.path().join("entries/1-meniscus/crafting.md")).unwrap();
    fs::write(s.path().join("entries/1-meniscus/entry.toml"), "number = 1\nname = \"Meniscus\"\nface = \"meniscus\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\ntags = [\"element:water\"]\n").unwrap();
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join("entries/1-meniscus/index.html")).unwrap();
    let metadata = section_of(&page, "metadata");
    assert!(metadata.contains("<dl class=\"tags\""), "{metadata}");
    for absent in [
        "<dl class=\"data\"",
        "class=\"share\"",
        "id=\"song\"",
        "id=\"chord\"",
        "id=\"statement-of-intent\"",
    ] {
        assert!(!page.contains(absent), "{absent} in {page}");
    }
}

#[test]
fn a_chord_without_kept_faces_or_tags_has_no_empty_metadata_section() {
    let s = site();
    common::parts(
        s.path(),
        &[(
            "0-hub",
            "label = \"The Hub\"\nname = \"N\"\ntheme = \"T\"\n[[set]]\n[[set.station]]\nname = \"Clearing\"\nseq = 0\nfaces = [\"meniscus\", \"nadir\"]\n",
            "Told.\n",
        )],
    );
    common::unkept_entry(s.path(), 0, "meniscus", "Meniscus");
    common::unkept_entry(s.path(), 0, "nadir", "Nadir");
    common::write(
        s.path(),
        "entries/0-meniscus/formulation.md",
        "> A STATEMENT WITHOUT A KEPT FACE\n\nThe derivation.\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    for (name, statement) in [("meniscus", true), ("nadir", false)] {
        let page = fs::read_to_string(out.join(format!("entries/0-{name}/index.html"))).unwrap();
        assert_eq!(
            page.contains("id=\"statement-of-intent\""),
            statement,
            "{page}"
        );
        assert!(
            page.contains("<nav class=\"section chord\" aria-labelledby=\"chord\">"),
            "{page}"
        );
        assert!(
            page.contains(
                "</ol></nav>\n<div class=\"section\"><div class=\"published\">Published "
            ),
            "{page}"
        );
        for absent in [
            "id=\"metadata\"",
            "id=\"song\"",
            "id=\"lyrics\"",
            "<dl class=\"data\"",
            "class=\"share\"",
        ] {
            assert!(!page.contains(absent), "{absent} in {page}");
        }
    }
}

#[test]
fn an_entry_without_a_song_keeps_its_content_and_its_twin_unchanged() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::write(
        s.path(),
        "entries/0-salt-and-void/function.md",
        "What it does.\n",
    );
    common::write(
        s.path(),
        "entries/0-salt-and-void/crafting.md",
        "The name.\n\n- Symbolic Reduction\n  - Clauses: A B.\n- Horological Transmutation\n  - Palette and material: black (#000000).\n",
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(!page.contains("class=\"provenance\""), "{page}");
    assert!(
        page.contains(
            "<li>Horological Transmutation\n<ul>\n<li>Palette and material: black (#000000).</li>"
        ),
        "the transmutation's list stands open: {page}"
    );
    assert!(!page.contains("<details"), "{page}");
    for marker in ["song", "<audio", "Lyrics"] {
        assert!(!page.contains(marker), "{marker} is on the page: {page}");
    }
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    // With no song, its twin keeps the face heading, the station in the
    // place line, the statement where there is one, the sections, and the path.
    assert_eq!(
        twin,
        "# Salt & Void\n\nA made-up line.\n\n- Place: [The Hub](/wheel/hub/index.md) / The apex / № 0 Clearing\n- Published: 2026-11-26\n- Code: [watchface.xml](/faces/salt-and-void/watchface.xml) · [faces/salt-and-void/](https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/tree/faces/salt-and-void) in the repository\n- Full screen: [escapewheel.org/faces/salt-and-void/](/faces/salt-and-void/)\n- Prayer: [a7f400dce1226a354bd9c9804d4b24b5034f1b653fa29dd2b5a241d3cfcfc8d4](https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/tree/wheel/a7f400dce1226a354bd9c9804d4b24b5034f1b653fa29dd2b5a241d3cfcfc8d4.xml) in the Escape Wheel\n- [Installation](/install/index.md): [package.apk](https://seed.weforge.build/raw/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/head/faces/salt-and-void/package.apk), kept as the record\n\n<a id=\"function\"></a>\n\n## Function and role\n\nWhat it does.\n\n## Formulation\n\nMade up for the tests.\n\n> A statement\n\n<a id=\"crafting\"></a>\n\n## Morphology\n\nThe name.\n\n- Symbolic Reduction\n  - Clauses: A B.\n- Horological Transmutation\n  - Palette and material: black (#000000).\n\n[The Hub · The apex](/wheel/hub/index.md)\n"
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    for marker in ["enclosure", "audio", "Song"] {
        assert!(!feed.contains(marker), "{marker} is in the feed: {feed}");
    }
    assert!(!out.join("audio").exists());
}

#[test]
fn an_entry_with_a_song_a_chord_tags_and_every_section_holds_one_order() {
    // Salt & Void, the first face of a chord in the made-up Wheel, with its
    // tags, a song with words, and all six sections; Prayer stands in its
    // Function and again in its data list.
    let s = site();
    common::chords(s.path());
    let e = "0-salt-and-void";
    common::fact(
        s.path(),
        e,
        "tags = [\"condition:made-up\", \"state:diffused-awareness\"]",
    );
    for (file, text) in [
        ("function.md", "Its prayer turns in the wheel.\n"),
        ("synthesis.md", "The synthesis.\n"),
        (
            "formulation.md",
            "> THIS MY WISH ONE BELL\n\nThe formulation.\n",
        ),
        (
            "crafting.md",
            "- Symbolic Reduction\n  - Clauses: made up.\n- Horological Transmutation\n  - Palette: made up.\n",
        ),
        ("reflections.md", "The reflection.\n"),
        ("field-notes.md", "The note.\n"),
    ] {
        common::write(s.path(), &format!("entries/{e}/{file}"), text);
    }
    common::song(s.path(), e, Some(LYRICS));
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let page = fs::read_to_string(out.join(format!("entries/{e}/index.html"))).unwrap();
    assert_in_order(
        &page,
        &[
            "<header class=\"entry-head\">",
            "<div class=\"entry-face\">",
            "<div class=\"well well-large\">",
            "<section class=\"song\" aria-label=\"Song\">",
            "id=\"lyrics\"",
            "id=\"statement-of-intent\"",
            "<blockquote class=\"statement\">",
            "<div class=\"entry-body\">",
            "id=\"function\"",
            "id=\"synthesis\"",
            "id=\"formulation\"",
            "id=\"crafting\"",
            "id=\"reflections\"",
            "id=\"field-notes\"",
            "<div class=\"entry-end\">",
            "<nav class=\"section chord\"",
            "id=\"metadata\"",
            "<dl class=\"data\">",
            "<dl class=\"tags\"",
            "<p class=\"share\">",
            "class=\"published\"",
            "<nav class=\"path-nav\"",
        ],
    );
    for (anchor, label) in [
        ("statement-of-intent", "Statement of intent"),
        ("metadata", "Metadata"),
    ] {
        let section = section_of(&page, anchor);
        assert!(section.contains(&format!("<h2 class=\"label\" id=\"{anchor}\">{label} <a class=\"anchor\" href=\"#{anchor}\" aria-label=\"Link to {label}\">#</a></h2>")), "{section}");
    }
    assert!(page.contains("<nav class=\"section chord\" aria-labelledby=\"chord\"><h2 class=\"label\" id=\"chord\">"), "{page}");
    assert!(
        page.contains("href=\"#chord\" aria-label=\"Link to Chord\""),
        "{page}"
    );
    assert!(
        page.contains(
            "</div></section>\n<div class=\"section\"><div class=\"published\">Published "
        ),
        "{page}"
    );
    // The data list keeps its Prayer link, and the Function stays as it was.
    let prayer = "href=\"/glossary/#prayer\"";
    assert_eq!(page.matches(prayer).count(), 1, "{page}");
    assert!(!section_of(&page, "function").contains(prayer), "{page}");
    // The search record's text holds the song and the sections, and no word
    // of the facts: neither the chord's other face, nor a tag, nor the data.
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|l| l.contains(&format!("\"/entries/{e}/\"")))
        .unwrap();
    let text = &record[record.find("\"text\":").expect("the record's text")..];
    let text = &text[..text.find("\",\"").unwrap_or(text.len())];
    assert_in_order(
        text,
        &[
            "A made-up song",
            "Made up for the tests",
            "One line",
            "Its prayer turns",
            "The synthesis.",
            "The formulation.",
            "The reflection.",
            "The note.",
        ],
    );
    for fact in [
        "Panthera",
        "diffused awareness",
        "made up,",
        "watchface.xml",
        "package.apk",
        "Share this entry",
        "Metadata",
        "Statement of intent",
    ] {
        assert!(
            !text.contains(fact),
            "{fact} is in the record's text: {text}"
        );
    }
}

#[test]
fn a_songs_making_stands_open_beside_the_faces() {
    let (s, out) = songful(Some(LYRICS));
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let crafting = section_of(&page, "crafting");
    for marker in ["<details", "<summary"] {
        assert!(
            !crafting.contains(marker),
            "{marker} is in the Morphology: {crafting}"
        );
    }
    let reduction = crafting
        .find("<li>Symbolic Reduction\n<ul>\n<li>Clauses: made up.</li>")
        .unwrap_or_else(|| panic!("the reduction does not stand open: {crafting}"));
    let horological = crafting
        .find("<li>Horological Transmutation\n<ul>\n<li>Palette: made up.</li>")
        .unwrap_or_else(|| panic!("the Horological group does not stand open: {crafting}"));
    let sonic = crafting
        .find("<li>Sonic Transmutation\n<ul>\n<li>Made up: for the tests.</li>")
        .unwrap_or_else(|| panic!("the Sonic group does not stand open: {crafting}"));
    assert!(reduction < horological && horological < sonic, "{crafting}");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    assert!(
        index.contains("for the tests"),
        "the search text keeps the Sonic group's words: {index}"
    );
    // A term used in all three groups links in the first and in neither of
    // the others: the page is one region.
    common::write(
        s.path(),
        "entries/0-salt-and-void/crafting.md",
        "- Symbolic Reduction\n  - Clauses: the Hub.\n- Horological Transmutation\n  - Palette: the Hub.\n- Sonic Transmutation\n  - Made up: the Hub.\n",
    );
    let again = s.path().join("again");
    rendered(s.path(), &again, false);
    let page = fs::read_to_string(again.join("entries/0-salt-and-void/index.html")).unwrap();
    let crafting = section_of(&page, "crafting");
    let hub = "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>";
    assert!(
        crafting.contains(&format!("<li>Clauses: the {hub}.</li>")),
        "the first group links the term: {crafting}"
    );
    for at in ["<li>Palette: the Hub.</li>", "<li>Made up: the Hub.</li>"] {
        assert!(
            crafting.contains(at),
            "a later group leaves the term bare: {crafting}"
        );
    }
    assert_eq!(crafting.matches(hub).count(), 1, "{crafting}");
}

#[test]
fn no_page_of_the_site_renders_a_details_element() {
    let s = site();
    common::two_parts(s.path());
    common::glossary(s.path(), common::TWO_TERMS);
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    for (file, text) in [
        ("function.md", "What it does.\n"),
        ("synthesis.md", "The synthesis.\n"),
        ("formulation.md", "The derivation.\n\n> A statement\n"),
        (
            "crafting.md",
            "The name.\n\n- Symbolic Reduction\n  - Clauses: A B.\n- Horological Transmutation\n  - Palette and material: black (#000000).\n",
        ),
        ("reflections.md", "The reflections.\n"),
        ("field-notes.md", "The notes.\n"),
    ] {
        common::write(s.path(), &format!("entries/0-salt-and-void/{file}"), text);
    }
    // The song adds the Sonic group to the crafting, so the page holds the
    // three groups.
    common::song(s.path(), "0-salt-and-void", Some(LYRICS));
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let mut found = Vec::new();
    files(&out, &out, &mut found);
    let pages: Vec<_> = found
        .iter()
        .filter(|(name, _)| name.ends_with(".html"))
        .collect();
    assert!(
        pages
            .iter()
            .any(|(name, _)| name == "entries/0-salt-and-void/index.html"),
        "the entry's page is among them"
    );
    for (name, bytes) in pages {
        let text = String::from_utf8_lossy(bytes);
        for marker in ["<details", "<summary"] {
            assert!(!text.contains(marker), "{marker} is in {name}");
        }
    }
}

#[test]
fn a_songs_making_is_whole_in_the_twin_and_the_feed() {
    let (_s, out) = songful(Some(LYRICS));
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(
        twin.contains("- Sonic Transmutation\n  - Made up: for the tests.\n"),
        "{twin}"
    );
    assert!(!twin.contains("details"), "{twin}");
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let item = feed_items(&feed)
        .into_iter()
        .find(|i| i.contains("<id>https://escapewheel.org/entries/0-salt-and-void/</id>"))
        .unwrap();
    assert!(
        item.contains("Sonic Transmutation\n&lt;ul&gt;\n&lt;li&gt;Made up: for the tests."),
        "the feed's item holds the group's list, open: {item}"
    );
    assert!(!item.contains("details"), "{item}");
}

/// Which of `markers` stand in `text`, by their names, in the order they
/// stand.
fn order_on(text: &str, markers: &[(&'static str, &str)]) -> Vec<&'static str> {
    let mut found: Vec<(usize, &'static str)> = markers
        .iter()
        .filter_map(|(name, marker)| text.find(marker).map(|at| (at, *name)))
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn the_page_the_twin_and_the_feed_set_one_order() {
    // With a song and its lyric, with a song without a lyric file, and
    // without a song: the song, its lyrics, and the sections stand in one order on
    // all three. Where the facts stand is each surface's own.
    for (lyrics, song, expected) in [
        (
            Some(LYRICS),
            true,
            vec!["song", "lyrics", "function", "synthesis", "crafting"],
        ),
        (
            None,
            true,
            vec!["song", "function", "synthesis", "crafting"],
        ),
        (None, false, vec!["function", "synthesis"]),
    ] {
        let (_s, out) = if song {
            songful(lyrics)
        } else {
            let s = entry_with(
                Some(common::TWO_TERMS),
                &[
                    ("function.md", "What it does.\n"),
                    ("synthesis.md", "The synthesis.\n"),
                ],
            );
            let out = s.path().join("out");
            rendered(s.path(), &out, false);
            (s, out)
        };
        let read = |rel: &str| fs::read_to_string(common::asset(&out, rel)).unwrap();
        let page = read("entries/0-salt-and-void/index.html");
        let twin = read("entries/0-salt-and-void/index.md");
        let feed = read("feed.xml");
        let item = feed_items(&feed)
            .into_iter()
            .find(|i| i.contains("<id>https://escapewheel.org/entries/0-salt-and-void/</id>"))
            .unwrap();
        assert_eq!(
            order_on(
                &page,
                &[
                    ("song", "id=\"song\""),
                    ("lyrics", "id=\"lyrics\""),
                    ("function", "id=\"function\""),
                    ("synthesis", "id=\"synthesis\""),
                    ("crafting", "id=\"crafting\""),
                ]
            ),
            expected,
            "the page: {page}"
        );
        assert_eq!(
            order_on(
                &twin,
                &[
                    ("song", "\n## Song\n"),
                    ("lyrics", "\n## Lyrics\n"),
                    ("function", "\n## Function and role\n"),
                    ("synthesis", "\n## Operational synthesis\n"),
                    ("crafting", "\n## Morphology\n"),
                ]
            ),
            expected,
            "the twin: {twin}"
        );
        assert_eq!(
            order_on(
                &item,
                &[
                    ("song", "&lt;h2&gt;Song&lt;/h2&gt;"),
                    ("lyrics", "&lt;h2&gt;Lyrics&lt;/h2&gt;"),
                    ("function", "&lt;h2&gt;Function and role&lt;/h2&gt;"),
                    ("synthesis", "&lt;h2&gt;Operational synthesis&lt;/h2&gt;"),
                    ("crafting", "&lt;h2&gt;Morphology&lt;/h2&gt;"),
                ]
            ),
            expected,
            "the feed: {item}"
        );
    }
}

#[test]
fn the_statement_stands_before_the_song_in_the_twin_and_the_feed() {
    // The twin and feed retain their existing placement of the statement
    // before the song.
    let s = entry_with(
        Some(common::TWO_TERMS),
        &[(
            "formulation.md",
            "> THIS MY WISH A TEST\n\nIts derivation.\n",
        )],
    );
    common::song(s.path(), "0-salt-and-void", Some(LYRICS));
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert_in_order(
        &twin,
        &[
            "\n## Statement of intent\n",
            "\n> THIS MY WISH A TEST\n",
            "\n## Song\n",
            "\n## Lyrics\n",
            "\n## Formulation\n",
        ],
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let item = feed_items(&feed)
        .into_iter()
        .find(|i| i.contains("<id>https://escapewheel.org/entries/0-salt-and-void/</id>"))
        .unwrap();
    assert_in_order(
        &item,
        &[
            "&lt;h2&gt;Statement of intent&lt;/h2&gt;",
            "THIS MY WISH A TEST",
            "&lt;h2&gt;Song&lt;/h2&gt;",
            "&lt;h2&gt;Lyrics&lt;/h2&gt;",
            "&lt;h2&gt;Formulation&lt;/h2&gt;",
        ],
    );
}

#[test]
fn a_songs_twin_and_feed_item_carry_it() {
    let (_s, out) = songful(Some(LYRICS));
    let (address, bytes) = song_address();
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    // The Song and its Lyrics stand before the sections, each under its
    // own heading.
    let song = twin
        .find("\n## Song\n")
        .unwrap_or_else(|| panic!("the twin has no Song: {twin}"))
        + 1;
    let function = twin.find("## Function and role").unwrap();
    assert!(song < function, "{twin}");
    let held = &twin[song..function];
    assert!(held.starts_with("## Song\n"), "{held}");
    assert_in_order(
        held,
        &[
            "A made-up song",
            "Made up for the tests",
            "[The audio, as MP3](",
            "\n## Lyrics\n\nOne line\nand another\n\nA second stanza\n",
        ],
    );
    assert!(held.contains("A made-up song"), "{held}");
    assert!(
        held.contains(&format!("[The audio, as MP3]({address})")),
        "{held}"
    );
    assert!(held.contains("Made up for the tests"), "{held}");
    assert!(
        held.contains("One line\nand another\n\nA second stanza\n"),
        "the lyrics as written: {held}"
    );
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    let item = feed_items(&feed)
        .into_iter()
        .find(|i| i.contains("<id>https://escapewheel.org/entries/0-salt-and-void/</id>"))
        .unwrap();
    let enclosure = format!(
        "<link rel=\"enclosure\" type=\"audio/mpeg\" length=\"{bytes}\" href=\"https://escapewheel.org{address}\"/>"
    );
    assert!(item.contains(&enclosure), "{item}");
    let alternate = item.rfind("<link rel=\"alternate\"").unwrap();
    assert!(
        item.find(&enclosure).unwrap() > alternate,
        "the enclosure follows the alternate links: {item}"
    );
    assert!(item.contains("&lt;audio controls"), "{item}");
    assert_in_order(
        &item,
        &[
            "&lt;h2&gt;Song&lt;/h2&gt;",
            "&lt;audio controls",
            "&lt;h2&gt;Lyrics&lt;/h2&gt;",
            "One line",
            "&lt;h2&gt;Function and role&lt;/h2&gt;",
            "&lt;h2&gt;Operational synthesis&lt;/h2&gt;",
        ],
    );
    assert!(
        item.contains(&format!("https://escapewheel.org{address}")),
        "{item}"
    );
    assert!(
        item.contains("&lt;audio controls") && !item.contains("src=&quot;/audio"),
        "the feed's audio has its whole address: {item}"
    );
}

#[test]
fn the_render_writes_nothing_under_the_audio_path() {
    let (_s, out) = songful(Some(LYRICS));
    assert!(
        !out.join("audio").exists(),
        "the host serves the audio; the render writes none"
    );
}

#[test]
fn the_render_writes_nothing_under_the_counts_path() {
    let s = site();
    let path = s.path().join("site/site.toml");
    let settings = fs::read_to_string(&path).unwrap();
    let kept: String = settings
        .lines()
        .filter(|line| !line.starts_with("counts = "))
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(&path, format!("{kept}counts = \"/hosted/counts\"\n")).unwrap();

    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    assert!(!out.join("hosted/counts").exists());
}

#[test]
fn the_audio_path_may_begin_with_no_name_the_render_writes_at_the_top() {
    let (_s, out) = songful(Some(LYRICS));
    for item in fs::read_dir(&out).unwrap() {
        let name = item.unwrap().file_name().into_string().unwrap();
        assert!(
            site::check::written_at_top(&name),
            "{name}: the render writes it at the top, so check::written_at_top must hold it"
        );
    }
}

/// A made-up rendering of files of the given sizes, named by their words.
fn weighing(files: &[(&str, usize)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, bytes) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![b'x'; *bytes]).unwrap();
    }
    dir
}

#[test]
fn a_site_above_its_ceiling_is_refused_naming_its_heaviest_files() {
    let out = weighing(&[("c", 200), ("a", 400), ("b", 300)]);
    assert_eq!(
        weigh(out.path(), 800),
        Err("the site comes to 900 bytes, above its ceiling of 800; its heaviest files: a (400), b (300), c (200)".to_owned())
    );
    assert_eq!(weigh(out.path(), 900), Ok(()));
}

#[test]
fn the_weight_names_five_files_by_their_path_under_the_rendering() {
    let out = weighing(&[
        ("f1/big", 70),
        ("a", 10),
        ("b", 20),
        ("c", 30),
        ("d", 40),
        ("e", 50),
        ("f", 60),
    ]);
    assert_eq!(
        weigh(out.path(), 100),
        Err("the site comes to 280 bytes, above its ceiling of 100; its heaviest files: f1/big (70), f (60), e (50), d (40), c (30)".to_owned())
    );
}

#[test]
fn the_ceiling_is_what_the_host_would_refuse_less_a_margin() {
    // WeForge Pages refuses a site above 128 MiB.
    assert_eq!(site::render::CEILING, 112 * 1024 * 1024);
}

#[test]
fn the_colophon_opens_with_its_dedication() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    entry(s.path(), 1, "panthera", "Panthera");
    common::glossary(
        s.path(),
        "[[term]]\nname = \"Work\"\nforms = [\"work\"]\ndefinition = \"A made-up term.\"\nown = true\n",
    );
    let dedication = "For E.J. Gold, who planted the seeds that grew into this work.";
    common::write(
        s.path(),
        "site/copy/dedication.md",
        &format!("{dedication}\n"),
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);

    let page = fs::read_to_string(out.join("colophon/index.html")).unwrap();
    assert!(
        page.contains(&format!(
            "<h1>Colophon</h1>\n<p class=\"dedication\">{dedication}</p>\n<p>Each face is kept"
        )),
        "{page}"
    );
    let paragraph = page
        .split("<p class=\"dedication\">")
        .nth(1)
        .unwrap()
        .split("</p>")
        .next()
        .unwrap();
    assert!(!paragraph.contains("<a"), "{paragraph}");
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(glossary.contains("id=\"work\""), "{glossary}");
    let twin = fs::read_to_string(out.join("colophon/index.md")).unwrap();
    assert!(
        twin.starts_with(&format!("# Colophon\n\n{dedication}\n\nEach face is kept")),
        "{twin}"
    );

    let mut pages = Vec::new();
    files(&out, &out, &mut pages);
    let occurrences: Vec<_> = pages
        .iter()
        .filter(|(path, _)| path.ends_with(".html"))
        .filter_map(|(path, bytes)| {
            let count = String::from_utf8_lossy(bytes)
                .matches("who planted the seeds")
                .count();
            (count > 0).then_some((path.as_str(), count))
        })
        .collect();
    assert_eq!(occurrences, [("colophon/index.html", 1)]);

    fs::remove_file(s.path().join("site/copy/dedication.md")).unwrap();
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("colophon/index.html")).unwrap();
    assert!(
        page.contains("<h1>Colophon</h1>\n<p>Each face is kept"),
        "{page}"
    );
    let twin = fs::read_to_string(out.join("colophon/index.md")).unwrap();
    assert!(
        twin.starts_with("# Colophon\n\nEach face is kept"),
        "{twin}"
    );
    assert!(!page.contains("who planted the seeds"), "{page}");
    assert!(!twin.contains("who planted the seeds"), "{twin}");
}

#[test]
fn every_page_and_asset_names_the_bytes_it_was_built_with() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    site::assets::check(&out).unwrap();
    let addresses: site::assets::Addresses =
        serde_json::from_slice(&fs::read(out.join(site::assets::MANIFEST)).unwrap()).unwrap();
    for (source, address) in &addresses {
        let bytes = fs::read(out.join(address)).unwrap();
        assert_eq!(
            site::assets::hash_in_name(address),
            Some(&sha256(&bytes)[..12])
        );
        assert!(source == "assets/mark-small.svg" || !out.join(source).exists());
    }
    let css = fs::read_to_string(out.join(&addresses["assets/site.css"])).unwrap();
    let mut fonts = 0;
    for url in css.split("url(").skip(1) {
        let path = url.split(')').next().unwrap().trim_matches(['\'', '"']);
        assert!(path.starts_with("/assets/fonts/"), "{path}");
        assert!(site::assets::hash_in_name(path).is_some(), "{path}");
        assert!(out.join(path.trim_start_matches('/')).is_file());
        fonts += 1;
    }
    assert_eq!(fonts, 7);
    for page in [
        "index.html",
        "404.html",
        "entries/0-salt-and-void/index.html",
        "faces/salt-and-void/index.html",
        "search/index.html",
    ] {
        let html = fs::read_to_string(out.join(page)).unwrap();
        assert!(
            html.contains(&format!("/{}", addresses["assets/site.css"])),
            "{page}"
        );
        assert!(
            html.contains(&format!("/{}", addresses["assets/face.js"])),
            "{page}"
        );
    }
    let face = fs::read_to_string(out.join(&addresses["assets/face.js"])).unwrap();
    assert!(face.contains(&format!("from \"/{}\"", addresses["assets/wff_web.js"])));
    let search = fs::read_to_string(out.join(&addresses["assets/search.js"])).unwrap();
    assert!(search.contains(&format!("fetch(\"/{}\")", addresses["assets/search.json"])));
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert!(llms.contains(&format!("/{}", addresses["assets/search.json"])));
    // The preview takes exactly the same addressing pass, including its specimen.
    let preview = s.path().join("preview");
    rendered(s.path(), &preview, true);
    site::assets::check(&preview).unwrap();
    assert!(
        !fs::read_to_string(preview.join("design/index.html"))
            .unwrap()
            .contains("/assets/site.css")
    );
}

#[test]
fn the_method_has_two_anchored_methods_and_sourced_lineage() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("method/index.html")).unwrap();
    for heading in [
        "<h2 id=\"spare-direct\">Spare Direct</h2>",
        "<h2 id=\"the-letter-wheel\">The letter wheel</h2>",
        "Sigils_from_the_Rose",
        "Ritual_Adeptus_Minor.html",
        "agripp2b.htm#chap22",
        "two sequences of positions",
    ] {
        assert!(page.contains(heading), "missing {heading}: {page}");
    }
    let twin = fs::read_to_string(out.join("method/index.md")).unwrap();
    assert!(twin.contains("## Spare Direct\n"));
    assert!(twin.contains("## The letter wheel\n"));
    assert!(page.contains("How the Wheel makes a sigil in two operations, renders it in a face and a song, and gives each working its cognitive instructions."));
    for surface in [&page, &twin] {
        assert!(surface.contains("The cognitive instructions are a third part of the working."));
        assert!(surface.contains("the pause before a word"));
    }
    let llms = fs::read_to_string(out.join("llms.txt")).unwrap();
    assert!(llms.contains("the rule, the two operations, Spare Direct, and the letter wheel, with cognitive instructions beside the two renderings"));
}

#[test]
fn an_earlier_engine_links_to_its_method_and_keeps_its_words() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let crafting =
        fs::read_to_string(common::repo().join("entries/0-salt-and-void/crafting.md")).unwrap();
    common::write(s.path(), "entries/0-salt-and-void/crafting.md", &crafting);
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(
        page.contains("<a href=\"/method/#spare-direct\">Spare Direct</a> on a <a class=\"term\" href=\"/glossary/#verbless\">verbless</a> <a class=\"term\" href=\"/glossary/#archetype\">archetype</a>"),
        "{page}"
    );
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    let linked = crafting.replacen(
        "Spare Direct",
        "[Spare Direct](/method/index.md#spare-direct)",
        1,
    );
    assert!(twin.contains(&linked), "{twin}");
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(feed.contains("href=&quot;https://escapewheel.org/method/#spare-direct&quot;&gt;Spare Direct&lt;/a&gt;"), "{feed}");
    // Every published source differs only by its method's generated link,
    // whichever method its Engine names.
    for dir in fs::read_dir(common::repo().join("entries")).unwrap() {
        let crafting = fs::read_to_string(dir.unwrap().path().join("crafting.md")).unwrap();
        let expected = if crafting.contains("Engine: Spare Direct, letter wheel") {
            crafting.replacen(
                "Spare Direct, letter wheel",
                "[Spare Direct, letter wheel](/method/#the-letter-wheel)",
                1,
            )
        } else {
            crafting.replacen("Spare Direct", "[Spare Direct](/method/#spare-direct)", 1)
        };
        assert_eq!(site::method::linked(&crafting), expected);
    }
}

#[test]
fn a_letter_wheel_entry_links_its_engine_and_the_glossary_independently() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    // A made-up entry: its mark is real arithmetic, its rendering no claim
    // about the kept face the test borrows for its page.
    common::write(
        s.path(),
        "entries/0-salt-and-void/formulation.md",
        "> THIS MY WISH THE STRENGTH OF A TIGER\n",
    );
    common::write(
        s.path(),
        "entries/0-salt-and-void/crafting.md",
        concat!(
            "A made-up specification.\n\n",
            "- Engine: Spare Direct, letter wheel, single-sigil and archetypal, with a Passive Kinetic Somatic Loop.\n",
            "- Symbolic Reduction\n  - SOI: THIS MY WISH THE STRENGTH OF A TIGER.\n",
            "  - The mark:\n    - THIS MY WISH → T 19 · H 7 · I 8 · S 18 · M 12 · Y 24 · W 22.\n",
            "    - THE STRENGTH OF A TIGER → T 19 · H 7 · E 4 · S 18 · R 17 · N 13 · G 6 · O 14 · F 5 · A 0 · I 8.\n",
            "- Horological Transmutation\n  - Parametric encoding: the wish gives one station per position, in order, at position × 360/26 degrees clockwise from twelve; seven inner stations carry the formula by its count.\n",
            "\nThe letter wheel carries the mark; the letter wheel is named again. Spare Direct, letter wheel names the same method.\n",
            "\nThe mark stands beside a mark on the dial.\n",
        ),
    );
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    let crafting = page
        .split("id=\"crafting\"")
        .nth(1)
        .unwrap()
        .split("</section>")
        .next()
        .unwrap();
    assert!(crafting.contains("<a href=\"/method/#the-letter-wheel\">Spare Direct, letter wheel</a>, single-<a class=\"term\" href=\"/glossary/#sigil\">sigil</a> and <a class=\"term\" href=\"/glossary/#archetype\">archetypal</a>"), "{crafting}");
    assert_eq!(
        crafting.matches("href=\"/glossary/#letter-wheel\"").count(),
        1,
        "{crafting}"
    );
    assert!(
        !crafting.contains("href=\"/glossary/#spare-direct\""),
        "{crafting}"
    );
    assert!(crafting.contains("The mark stands beside a mark on the dial."));
    assert!(!crafting.contains("<a href=\"/method/#the-letter-wheel\"><a"));
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(twin.contains("Engine: [Spare Direct, letter wheel](/method/index.md#the-letter-wheel), single-sigil and archetypal"), "{twin}");
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(feed.contains("href=&quot;https://escapewheel.org/method/#the-letter-wheel&quot;&gt;Spare Direct, letter wheel&lt;/a&gt;"), "{feed}");
    let glossary = fs::read_to_string(out.join("glossary/index.html")).unwrap();
    assert!(glossary.contains("href=\"/method/#the-letter-wheel\""));
}

#[test]
fn a_wordless_vocalise_stands_under_lyrics_on_every_surface() {
    let vocalise = "Ah oh\nEe ah\n\nOo ah ee\n";
    let (_s, out) = songful(Some(vocalise));
    let page = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
    assert!(page.contains("id=\"lyrics\">Lyrics</h2>\n<div class=\"lyrics\">\n<p>Ah oh<br />\nEe ah</p>\n<p>Oo ah ee</p>"), "{page}");
    let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
    assert!(twin.contains(&format!("## Lyrics\n\n{vocalise}")), "{twin}");
    let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
    assert!(feed.contains("&lt;h2&gt;Lyrics&lt;/h2&gt;\n&lt;p&gt;Ah oh&lt;br /&gt;\nEe ah&lt;/p&gt;\n&lt;p&gt;Oo ah ee&lt;/p&gt;"), "{feed}");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|line| line.contains("\"/entries/0-salt-and-void/\""))
        .unwrap();
    assert_in_order(record, &["Ah oh", "Ee ah", "Oo ah ee"]);
}

#[test]
fn both_letter_wheel_forms_link_whole_and_mark_stays_bare() {
    let terms = site::source::glossary(&common::repo()).unwrap();
    let forms: Vec<_> = terms
        .iter()
        .flat_map(|term| term.forms.iter().map(|form| (form.clone(), term.anchor())))
        .collect();
    for form in ["Spare Direct, letter wheel", "letter wheel", "Letter wheel"] {
        let links = site::markdown::Links::new(&forms);
        assert_eq!(
            site::markdown::link_plain(form, &links),
            format!("<a class=\"term\" href=\"/glossary/#letter-wheel\">{form}</a>")
        );
    }
    let links = site::markdown::Links::new(&forms);
    assert_eq!(
        site::markdown::link_plain("The mark, a mark.", &links),
        "The mark, a mark."
    );
}

#[test]
fn instructions_stand_before_the_statement_only_on_the_page() {
    let s = site();
    let root = s.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    let dir = "entries/0-salt-and-void";
    common::write(
        root,
        &format!("{dir}/formulation.md"),
        "> ONE BELL\n\nIts source.\n",
    );
    common::write(
        root,
        &format!("{dir}/instructions.md"),
        "A reed\n\nAn oar &amp; a sail\n\nA ripple\n",
    );
    common::fact(root, "0-salt-and-void", "instructions_added = 2026-11-28");
    common::fact(root, "0-salt-and-void", "instructions_written = 2026-11-25");
    common::fact(root, "0-salt-and-void", "corrected = 2026-11-27");
    let out = root.join("out");
    rendered(root, &out, false);
    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    let page = read(&format!("{dir}/index.html"));
    assert_in_order(
        &page,
        &[
            "id=\"cognitive-instructions\"",
            "Salt &amp; Void and are",
            "Written",
            "2026-11-25",
            "<blockquote class=\"instructions\">",
            "A reed",
            "An oar &amp;amp; a sail",
            "A ripple",
            "id=\"statement-of-intent\"",
            "ONE BELL",
            "Its source.",
        ],
    );
    let twin = read(&format!("{dir}/index.md"));
    assert_in_order(
        &twin,
        &[
            "ONE BELL",
            "## Cognitive instructions",
            "Written 2026-11-25",
            "> A reed\n>\n> An oar &amp;amp; a sail\n>\n> A ripple",
            "Its source.",
        ],
    );
    let feed = read("feed.xml");
    let xml = roxmltree::Document::parse(&feed).unwrap();
    let item = xml.descendants().find(|n| n.has_tag_name("entry")).unwrap();
    let field = |key: &str| {
        item.children()
            .find(|n| n.has_tag_name(key))
            .unwrap()
            .text()
            .unwrap()
    };
    assert_eq!(field("updated"), "2026-11-28T00:00:00Z");
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    let record = index
        .lines()
        .find(|line| line.contains("/entries/0-salt-and-void/"))
        .unwrap();
    assert!(record.contains("A reed An oar &amp; a sail A ripple"));
    assert!(!record.contains("2026-11-25"));
    for surface in [page.as_str(), field("content"), twin.as_str()] {
        assert!(surface.contains("These words belong to Salt &amp; Void and are for anyone who chooses to take up the working."));
    }
    assert_in_order(
        field("content"),
        &[
            "ONE BELL",
            "Cognitive instructions",
            "Written",
            "2026-11-25",
            "A reed",
            "An oar &amp;amp; a sail",
            "A ripple",
            "Its source.",
        ],
    );
}

#[test]
fn instructions_keep_their_words_apart_from_the_account_and_the_song() {
    let dir = "entries/0-salt-and-void";
    let lines = [
        "A turn at /assets/reeds",
        "A zero point & an oar's edge",
        "An écho of &amp;",
    ];
    for (song, quote) in [
        (None, false),
        (Some(None), true),
        (Some(Some(LYRICS)), true),
        (Some(Some("Ah\nO\n")), false),
    ] {
        let formulation = if quote {
            "> ONE BELL\n\nIts source.\n"
        } else {
            "Its source.\n"
        };
        let s = entry_with(
            Some(common::TWO_TERMS),
            &[
                ("formulation.md", formulation),
                ("function.md", "At the zero point.\n"),
            ],
        );
        let root = s.path();
        if let Some(lyrics) = song {
            common::song(root, "0-salt-and-void", lyrics);
        }
        let before = root.join("before");
        rendered(root, &before, false);
        let old_page = fs::read_to_string(before.join(dir).join("index.html")).unwrap();
        assert!(!old_page.contains("cognitive-instructions"));
        for file in ["entries/0-salt-and-void/index.md", "feed.xml"] {
            assert!(
                !fs::read_to_string(before.join(file))
                    .unwrap()
                    .contains("Cognitive instructions")
            );
        }
        common::write(
            root,
            &format!("{dir}/instructions.md"),
            &(lines.join("\n\n") + "\n"),
        );
        let out = root.join("out");
        rendered(root, &out, false);
        let page = fs::read_to_string(out.join(dir).join("index.html")).unwrap();
        let twin = fs::read_to_string(out.join(dir).join("index.md")).unwrap();
        let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
        let xml = roxmltree::Document::parse(&feed).unwrap();
        let html = xml
            .descendants()
            .find(|n| n.has_tag_name("content"))
            .unwrap()
            .text()
            .unwrap();
        let mut md = String::new();
        pulldown_cmark::html::push_html(
            &mut md,
            pulldown_cmark::Parser::new(twin.split_once("## Cognitive instructions").unwrap().1),
        );
        for (text, start) in [
            (&page[..], "<blockquote class=\"instructions\">"),
            (html, "<blockquote class=\"instructions\">"),
            (&md, "<blockquote>"),
        ] {
            let body = text
                .split_once(start)
                .unwrap()
                .1
                .split_once("</blockquote>")
                .unwrap()
                .0;
            let wrap = format!("<root>{body}</root>");
            let parsed = roxmltree::Document::parse(&wrap).unwrap();
            let paragraphs: Vec<_> = parsed
                .root_element()
                .children()
                .filter(|n| n.has_tag_name("p"))
                .map(|n| n.text().unwrap())
                .collect();
            assert_eq!(paragraphs, lines);
            assert!(!text.contains("Written "));
            assert_eq!(text.matches("An écho").count(), 1);
        }
        assert_eq!(
            section_of(&page, "formulation"),
            section_of(&old_page, "formulation")
        );
        assert!(section_of(&page, "function").contains("href=\"/glossary/#zero-point\""));
        if quote {
            assert_eq!(
                section_of(&page, "statement-of-intent"),
                section_of(&old_page, "statement-of-intent")
            );
        }
        for text in [&page[..], &twin, html] {
            assert_eq!(text.matches("ONE BELL").count(), usize::from(quote));
            if song.is_some() {
                assert_in_order(
                    text,
                    &["A made-up song", "Cognitive instructions", "Its source."],
                );
            }
            if song.flatten().is_some() {
                assert_in_order(text, &["Lyrics", "Cognitive instructions"]);
            }
            if quote && text != page {
                assert_in_order(text, &["ONE BELL", "A made-up song"]);
            }
        }
        let index: serde_json::Value =
            serde_json::from_slice(&fs::read(common::asset(&out, "assets/search.json")).unwrap())
                .unwrap();
        let record = index
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["path"] == "/entries/0-salt-and-void/")
            .unwrap();
        let text = record["text"].as_str().unwrap();
        assert_eq!(text.matches(&lines.join(" ")).count(), 1, "{text}");
        for omit in [
            "These words belong",
            "Cognitive instructions",
            "Written",
            "2026-11-26",
        ] {
            assert!(!text.contains(omit), "{text}");
        }
    }
}

#[test]
fn instructions_and_corrections_move_only_the_later_change_day() {
    let slug = "0-salt-and-void";
    for (added, corrected, expected) in [(26, 26, 26), (27, 28, 28), (28, 27, 28), (28, 28, 28)] {
        let s = site();
        let root = s.path();
        common::two_parts(root);
        entry(root, 0, "salt-and-void", "Salt & Void");
        entry(root, 0, "panthera", "Panthera");
        let before = root.join("before");
        common::write(
            root,
            "entries/0-salt-and-void/instructions.md",
            "One\n\nTwo\n\nThree\n",
        );
        common::fact(root, slug, &format!("instructions_added = 2026-11-{added}"));
        rendered(root, &before, true);
        common::fact(root, slug, &format!("corrected = 2026-11-{corrected}"));
        let after = root.join("after");
        rendered(root, &after, true);
        assert_eq!(feed_order(&before), feed_order(&after));
        let unchanged = fs::read_to_string(before.join("feed.xml")).unwrap();
        let earlier = feed_items(&unchanged);
        for (out, latest) in [(&before, added), (&after, expected)] {
            let feed = fs::read_to_string(out.join("feed.xml")).unwrap();
            let items = feed_items(&feed);
            assert_eq!(
                item_of(&items, "0-panthera"),
                item_of(&earlier, "0-panthera")
            );
            let item = item_of(&items, slug);
            assert!(item.contains("<id>https://escapewheel.org/entries/0-salt-and-void/</id>"));
            assert!(item.contains("<published>2026-11-26T00:00:00Z</published>"));
            let updated = format!("<updated>2026-11-{latest}T00:00:00Z</updated>");
            assert!(item.contains(&updated));
            assert!(feed.split_once("<entry>").unwrap().0.contains(&updated));
            let sitemap = fs::read_to_string(out.join("sitemap.xml")).unwrap();
            for (name, day) in [(slug, latest), ("0-panthera", 26)] {
                let url = sitemap
                    .split_once(&format!("/entries/{name}/</loc>"))
                    .unwrap()
                    .1
                    .split_once("</url>")
                    .unwrap()
                    .0;
                assert!(url.contains(&format!("<lastmod>2026-11-{day}</lastmod>")));
            }
            let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
            assert!(twin.contains(&format!("Written 2026-11-{added}")));
        }
    }
}

/// The station of a domain's page under the anchor `id`: its `<li>`, from
/// its opening tag to the opening of the next station or the end of its
/// list.
fn cell_of<'a>(page: &'a str, id: &str) -> &'a str {
    let at = page
        .find(&format!("id=\"{id}\""))
        .unwrap_or_else(|| panic!("no station {id:?} in {page}"));
    let from = page[..at].rfind("<li class=\"").unwrap();
    let rest = &page[from + 1..];
    let to = ["<li class=\"turn ", "<li class=\"station", "</ol>"]
        .iter()
        .filter_map(|m| rest.find(m))
        .min()
        .unwrap_or(rest.len());
    &page[from..from + 1 + to]
}

/// The pages of the Wheel's domains, as `(name, html)`, by name.
fn domain_pages(out: &Path) -> Vec<(String, String)> {
    let mut pages: Vec<(String, String)> = fs::read_dir(out.join("wheel"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                fs::read_to_string(e.path().join("index.html")).unwrap(),
            )
        })
        .collect();
    pages.sort();
    pages
}

#[test]
fn a_station_is_one_cell_whether_it_holds_no_face_one_or_a_chord() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();

    // Each station is a list item under its anchor, and the number stands
    // on the station, once, before its name.
    /// A station: its anchor, class, number, name, strand, and faces by slug and
    /// name.
    type Expected<'a> = (
        &'a str,
        &'a str,
        Option<u32>,
        &'a str,
        &'a str,
        &'a [(&'a str, &'a str)],
    );
    let cells: [Expected; 4] = [
        (
            "banishing",
            "turn a made chord",
            Some(0),
            "Banishing",
            "Clearing",
            &[
                ("salt-and-void", "Salt &amp; Void"),
                ("panthera", "Panthera"),
            ],
        ),
        (
            "strength",
            "turn b made",
            Some(1),
            "Strength",
            "Charging",
            &[("datum-zero", "Datum Zero")],
        ),
        (
            "calcination",
            "turn a made chord",
            Some(2),
            "Calcination",
            "Clearing, by solve",
            &[
                ("tide-basin", "Tide Basin"),
                ("meniscus", "Meniscus"),
                ("nadir", "Nadir"),
            ],
        ),
        (
            "dissolution",
            "turn a",
            None,
            "Dissolution",
            "Clearing, by solve",
            &[],
        ),
    ];
    for (id, class, number, name, strand, faces) in cells {
        let cell = cell_of(&hub, id);
        assert!(
            cell.starts_with(&format!("<li class=\"{class}\" id=\"{id}\">")),
            "{cell}"
        );
        let side = if class.starts_with("turn a") {
            "a"
        } else {
            "b"
        };
        assert!(
            cell.contains(&format!(
                "<span class=\"breath {side}\" aria-hidden=\"true\"></span><div class=\"what\"><div class=\"station-head\">"
            )),
            "the breath stands in the first column and the head opens the second: {cell}"
        );
        let head = match number {
            Some(n) => format!(
                "<span class=\"station-num\">№ {n}</span> <span class=\"name\">{name}</span>"
            ),
            None => format!("<span class=\"name\">{name}</span>"),
        };
        assert!(cell.contains(&head), "{head} in {cell}");
        // The strand is said once, by `.strand-of`, with no colon.
        assert!(
            cell.contains(&format!("<span class=\"strand-of\">{strand}</span>")),
            "{cell}"
        );
        assert_eq!(cell.matches(strand).count(), 1, "{cell}");
        // The faces: each its linked dial, then its own name with no number.
        assert_eq!(
            cell.matches("<ul class=\"station-faces\">").count(),
            usize::from(!faces.is_empty()),
            "{cell}"
        );
        assert_eq!(cell.matches("<a class=\"face-name\"").count(), faces.len());
        assert_eq!(cell.matches("<a class=\"face-link\"").count(), faces.len());
        for (slug, label) in faces {
            let name_at = cell
                .find(&format!(
                    "href=\"/entries/{}\">{label}</a>",
                    entry_slug(cell, slug)
                ))
                .unwrap_or_else(|| panic!("{slug} named {label} in {cell}"));
            let link_at = cell
                .find(&format!("<a class=\"face-link\" href=\"/entries/{}\" tabindex=\"-1\" aria-hidden=\"true\">", entry_slug(cell, slug)))
                .unwrap_or_else(|| panic!("{slug}'s dial in {cell}"));
            assert!(link_at < name_at, "the dial stands over its name: {cell}");
        }
        // The old forms are gone.
        for old in ["entry-link", "class=\"faces\"", "class=\"number\""] {
            assert!(!cell.contains(old), "{old} in {cell}");
        }
    }
    assert!(!hub.contains("class=\"ledger faced\""), "{hub}");
}

/// The entry address, `<n>-<slug>/`, of the face `slug` as a cell links it.
fn entry_slug(cell: &str, slug: &str) -> String {
    let at = cell
        .find(&format!("-{slug}/"))
        .unwrap_or_else(|| panic!("no entry of {slug} in {cell}"));
    let from = cell[..at].rfind('/').unwrap() + 1;
    cell[from..at + slug.len() + 2].to_owned()
}

#[test]
fn a_plain_lists_station_is_the_same_cell_without_a_breath_or_a_strand() {
    let s = site();
    common::two_parts(s.path());
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    let cell = cell_of(&hub, "clearing");
    assert!(
        cell.starts_with("<li class=\"station made\" id=\"clearing\"><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ 0</span> <span class=\"name\">Clearing</span></div><span class=\"line\">A made-up line.</span><ul class=\"station-faces\">"),
        "{cell}"
    );
    assert!(
        !cell.contains("breath") && !cell.contains("strand-of"),
        "{cell}"
    );
    assert!(
        cell.contains(
            "<a class=\"face-name\" href=\"/entries/0-salt-and-void/\">Salt &amp; Void</a>"
        ),
        "{cell}"
    );
}

#[test]
fn an_unmade_station_has_no_number() {
    let s = site();
    common::two_parts(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    let cell = cell_of(&hub, "strength");
    assert!(
        cell.starts_with("<li class=\"station\" id=\"strength\"><div class=\"what\"><div class=\"station-head\"><span class=\"name\">Strength</span></div></div></li>"),
        "{cell}"
    );
    for (_, page) in domain_pages(&out) {
        assert!(!page.contains("station-num"), "{page}");
        assert!(!page.contains("station-faces"), "{page}");
    }
}

#[test]
fn coming_soon_stands_beside_the_station_after_the_frontier_by_sequence() {
    let s = site();
    common::chords(s.path());
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    // The frontier is № 3, in the Hub; the station of sequence 4 is
    // Dissolution, there, and the marker stands in its head after its name.
    let hub = fs::read_to_string(out.join("wheel/hub/index.html")).unwrap();
    assert!(
        cell_of(&hub, "dissolution").contains(
            "<span class=\"name\">Dissolution</span><span class=\"soon\">Coming soon</span>"
        ),
        "{hub}"
    );
    assert_eq!(hub.matches("Coming soon").count(), 1, "{hub}");

    // The station after the frontier by sequence may stand on another
    // domain's page, which is the one that carries the marker.
    // Dissolution leaves the Hub for the east, as Hush: the Hub's pass keeps
    // its numbers whole, and the next station after the frontier stands on
    // another domain's page.
    let hub_at = s.path().join("site/wheel/0-hub.toml");
    let hub = fs::read_to_string(&hub_at).unwrap();
    let moved = hub.replace("[[set.station]]\nname = \"Dissolution\"\nseq = 4\n\n", "");
    assert_ne!(hub, moved);
    fs::write(hub_at, moved).unwrap();
    fs::write(
        s.path().join("site/wheel/1-east.toml"),
        "label = \"Quarter I\"\nname = \"Far currents\"\nelement = \"Air\"\ntheme = \"Made up\"\n\n[[set]]\n\n[[set.station]]\nname = \"Hush\"\nseq = 4\n\n[[set.station]]\nname = \"Draw\"\nseq = 5\n",
    )
    .unwrap();
    fs::write(
        s.path().join("site/wheel/1-east.md"),
        "The east's telling.\n",
    )
    .unwrap();
    let out = s.path().join("out-2");
    rendered(s.path(), &out, true);
    let pages = domain_pages(&out);
    let marked: Vec<&str> = pages
        .iter()
        .filter(|(_, p)| p.contains("Coming soon"))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(marked, ["east"], "the marker stands on one page alone");
    let east = &pages.iter().find(|(n, _)| n == "east").unwrap().1;
    assert_eq!(east.matches("Coming soon").count(), 1, "{east}");
    assert!(
        cell_of(east, "hush")
            .contains("<span class=\"name\">Hush</span><span class=\"soon\">Coming soon</span>"),
        "{east}"
    );
    assert!(!cell_of(east, "draw").contains("Coming soon"));
}

#[test]
fn no_station_is_marked_when_none_carries_the_next_sequence() {
    let s = site();
    common::two_parts(s.path());
    // The frontier is the last station, Water's (2), and Strength, an
    // unmade station behind it, is not the one after it: none is marked.
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    common::unkept_entry(s.path(), 2, "meniscus", "Meniscus");
    let out = s.path().join("out");
    rendered(s.path(), &out, true);
    let pages = domain_pages(&out);
    assert!(!pages.is_empty());
    for (name, page) in pages {
        assert!(!page.contains("Coming soon"), "{name}: {page}");
    }
}
#[test]
fn destination_metadata_preserves_the_feed_and_glossary_prose_links() {
    let site = site();
    let root = site.path();
    common::two_parts(root);
    entry(root, 0, "salt-and-void", "Salt & Void");
    entry(root, 1, "panthera", "Panthera");
    common::song(root, "0-salt-and-void", Some("The keeper sings.\n"));
    common::glossary(
        root,
        r#"
[[term]]
name = "Dial carrier"
forms = ["dial carrier"]
definition = "A carrier on the dial."
own = true

[[term]]
name = "Second voice"
forms = ["second voice"]
definition = "A voice heard in turn."
own = true
"#,
    );
    common::write(
        root,
        "entries/0-salt-and-void/function.md",
        "The dial carrier holds a pulse. A dial carrier can turn.",
    );
    common::write(root, "site/copy/method.md", "The second voice enters.");
    let before = root.join("before");
    let after = root.join("after");
    rendered(root, &before, false);
    let path = "entries/0-salt-and-void/entry.toml";
    let entry = fs::read_to_string(root.join(path)).unwrap();
    let (facts, song) = entry.split_once("[song]\n").unwrap();
    common::write(
        root,
        path,
        &format!(
            "{facts}summary = \"A pulse carried on the dial.\"\nconcepts = [\"Dial carrier\", \"Second voice\"]\nimages = [\"Copper hands\"]\n[song]\n{song}style = \"Two voice round\"\n"
        ),
    );
    rendered(root, &after, false);
    for path in ["feed.xml", "glossary/index.html", "glossary/index.md"] {
        assert_eq!(
            fs::read(before.join(path)).unwrap(),
            fs::read(after.join(path)).unwrap(),
            "{path}"
        );
    }
    let working = |out: &Path| {
        let html = fs::read_to_string(out.join("entries/0-salt-and-void/index.html")).unwrap();
        let start = html.find("<main").unwrap();
        let end = html.find("</main>").unwrap();
        html[start..end].to_owned()
    };
    let prose = working(&after);
    assert_eq!(working(&before), prose);
    assert_eq!(prose.matches("href=\"/glossary/#dial-carrier\"").count(), 1);
    assert!(!prose.contains("/glossary/#second-voice"));
    assert!(
        fs::read_to_string(after.join("llms.txt"))
            .unwrap()
            .contains("/entries/0-salt-and-void/index.md): A pulse carried on the dial.")
    );
}

#[test]
fn course_counts_rows_link_to_the_course_without_advertising_lessons() {
    let s = site();
    let settings = s.path().join("site/site.toml");
    let copy = fs::read_to_string(&settings).unwrap();
    fs::write(
        settings,
        format!("{copy}\n[course]\norigin = \"https://course.example.org/\"\nrows = 2\n"),
    )
    .unwrap();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |file| fs::read_to_string(out.join(file)).unwrap();
    let page = read("statistics/index.html");
    let twin = read("statistics/index.md");
    assert!(page.contains("data-course-origin=\"https://course.example.org\""));
    for (id, path, title) in [
        ("page-course", "/course/", "Guided Practice"),
        ("page-course-lessons-1", "/course/lessons/1/", "Lesson 1"),
        ("page-course-lessons-2", "/course/lessons/2/", "Lesson 2"),
    ] {
        let address = format!("https://course.example.org{path}");
        assert!(page.contains(&format!(
            "id=\"{id}\" data-addresses=\"{path}\"><th scope=\"row\"><a href=\"{address}\">{title}</a>"
        )));
        assert!(twin.contains(&format!("[{title}]({address})")));
    }
    assert!(!page.contains("page-course-lessons-3"));
    assert!(!out.join("course").exists());
    assert!(!out.join("practice").exists());
    for file in ["sitemap.xml", "llms.txt"] {
        assert!(!read(file).contains("course.example.org"), "{file}");
    }
    let index = fs::read_to_string(common::asset(&out, "assets/search.json")).unwrap();
    assert!(!index.contains("course.example.org"));
}

#[test]
fn practice_can_be_absent_paused_or_open_without_changing_the_open_wheel() {
    let s = site();
    let out = s.path().join("out");
    rendered(s.path(), &out, false);
    let read = |file| {
        let source = if file == "assets/search.json" {
            common::asset(&out, file)
        } else {
            out.join(file)
        };
        fs::read_to_string(source).unwrap()
    };
    let unchanged = ["index.html", "index.md", "feed.xml"].map(read);
    assert!(!out.join("practice").exists());
    for file in [
        "llms.txt",
        "sitemap.xml",
        "colophon/index.html",
        "colophon/index.md",
        "assets/search.json",
        "statistics/index.html",
    ] {
        assert!(!read(file).contains("/practice/"), "{file}");
    }

    for open in [false, true] {
        common::practice(s.path(), if open { common::PRACTICE_SALE } else { "" });
        rendered(s.path(), &out, false);
        assert_eq!(["index.html", "index.md", "feed.xml"].map(read), unchanged);
        let page = read("practice/index.html");
        let twin = read("practice/index.md");
        assert!(
            page.contains("href=\"https://course.example.org/course/sign-in/\" rel=\"noreferrer\"")
        );
        assert!(page.contains("href=\"https://help.example.org/support\" rel=\"noreferrer\""));
        assert!(page.contains("href=\"/statistics/#page-practice\""));
        assert!(page.contains("The invented practice follows the open Wheel."));
        assert!(twin.contains("The invented practice follows the open Wheel."));
        assert!(twin.contains("https://course.example.org/course/sign-in/"));
        assert!(read("approaches/index.html").contains("href=\"/practice/\""));
        assert!(read("approaches/index.md").contains("](/practice/index.md)"));
        for file in [
            "llms.txt",
            "sitemap.xml",
            "colophon/index.html",
            "colophon/index.md",
            "assets/search.json",
            "statistics/index.html",
        ] {
            let output = read(file);
            assert!(output.contains("/practice/"), "{file}");
            assert!(!output.contains("checkout.example.org"), "{file}");
        }
        for destination in [
            "https://checkout.example.org/monthly",
            "https://checkout.example.org/annual",
        ] {
            assert_eq!(page.contains(destination), open);
            assert_eq!(twin.contains(destination), open);
        }
        assert!(!page.contains("<iframe"));
        assert!(!page.contains("<script src=\"https://"));
    }
}
