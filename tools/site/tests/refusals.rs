//! What `site check` refuses: each row is one edit to the made-up site of
//! `tools/test/chord/`, which passes as it stands, and the problem it draws.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;

use common::{edit, made};
use site::check::check;

/// A file, what the edit takes from it, what it puts there, and the problem.
/// With nothing taken, the file holds what is put alone, and with nothing put
/// either, it goes.
type Row = (&'static str, &'static str, &'static str, &'static str);

const HUB: &str = "site/wheel/0-hub.toml";
const EAST: &str = "site/wheel/1-east.toml";
const APART: &str = "site/wheel/apart.toml";
const TERMS: &str = "site/glossary.toml";
const LENSES: &str = "site/lenses.toml";
const SETTINGS: &str = "site/site.toml";
const DOOR: &str = "site/copy/door.md";
const TURN: &str = "site/copy/first-turn.md";
const APPROACHES: &str = "site/copy/approaches.md";
const ESSAYS: &str = "site/copy/philosophy.md";
const FACTS: &str = "site/copy/philosophy.toml";
const OLD: &str = "site/redirects.toml";
const GAPS: &str = "site/concept-gaps.toml";
const SALT: &str = "entries/salt-and-void/entry.toml";
const ANSWER: &str = "entries/an-answer/entry.toml";
const INSIGHT: &str = "site/insights/two-stations-share-a-breath.toml";
const LOST: &str = "site/insights/the-ground-moves.toml";
const STUDY: &str = "site/studies/lamp-list.toml";
const BOOK: &str = "library/texts/made-book/text.toml";
const VERSES: &str = "library/texts/made-verses/text.toml";

#[rustfmt::skip]
const ROWS: &[Row] = &[
    // The settings.
    (SETTINGS, "", "", "site/site.toml"),
    (SETTINGS, "origin =", "orign =", "orign"),
    (SETTINGS, "\"/audio\"", "\"audio\"", "audio is a path that the host serves"),
    (SETTINGS, "\"/counts\"", "\"/audio\"", "are two paths"),
    (SETTINGS, "mailto:contact", "contact", "security.contact"),
    (SETTINGS, "T00:00:00Z", "", "security.expires"),
    // The pages' copy.
    ("site/copy/method.md", "", "", "site/copy/method.md"),
    ("site/copy/method.md", "", " \n", "it is empty"),
    ("site/copy/method.md", "## The rule", "# The rule", "the page sets its own title"),
    ("site/copy/method.md", "## The rule", "## The method", "the page sets its own title"),
    ("site/copy/install.md", "zero point", "<b>zero point</b>", "site/copy/install.md"),
    ("site/copy/install.md", "zero point", "[zero point](javascript:one)", "site/copy/install.md"),
    ("site/copy/dedication.md", "For", "# For", "one paragraph"),
    ("site/copy/dedication.md", "*tests*", "[tests](/method/)", "one paragraph"),
    // A quotation with no source beside it.
    (APPROACHES, "(https://www.lamayeshe.com/advice/benefits-prayer-wheels)", "", "no source stands beside its quotation \"A prayer wheel"),
    ("site/copy/method.md", "## The rule", "## The rule\n\nOne says, \"One two three four five six seven eight.\"\n\n## More", "no source stands beside its quotation \"One two"),
    ("site/copy/library.md", "", "> Unsourced.\n", "no source stands beside its quotation \"Unsourced.\""),
    ("site/copy/dedication.md", "For", "“One two three four five six seven eight.” For", "no source stands beside its quotation \"One two"),
    (DOOR, "## More workings", "## Said\n\n> Unsourced.\n\n## More workings", "no source stands beside its quotation \"Unsourced.\""),
    (ESSAYS, " (*Made Book* 1.2)", "", "no source stands beside its quotation \"Stay,"),
    (HUB, "[its telling](/method/) is made up.", "its telling says: “One two three four five six seven eight.”", "no source stands beside its quotation \"One two"),
    ("site/studies/lamp-oil.toml", "The oil was corrected.", "It said 'one'. “One two three four five six seven eight.”", "changed: no source stands beside its quotation"),
    (STUDY, "## What could", "## Said\n\n> Unsourced.\n\n## What could", "no source stands beside its quotation \"Unsourced.\""),
    ("entries/salt-and-void/formulation.md", "Its derivation", "> Unsourced.\n\nIts derivation", "no source stands beside its quotation \"Unsourced.\""),
    // The welcome.
    (DOOR, "## More workings", "# More workings", "only the heading that opens the door"),
    (DOOR, "[The Wheel](/wheel/)", "The Wheel", "it links to /wheel/"),
    (DOOR, "station prana banishing", "station prana prana", "twice"),
    (DOOR, "station prana banishing", "station conjunction", "there is no /wheel/stations/conjunction/"),
    (DOOR, "{{cards: quarter east}}", "{{cards: quarter hub}}", "{{cards: quarter hub}}"),
    (DOOR, "{{cards: quarter east}}", "{{cards: seat east}}", "{{cards: seat east}}"),
    (DOOR, "{{cards: quarter east}}", "{{cards: quarter}}", "{{cards: quarter}}"),
    (DOOR, "Each keeps a wish.", "{{cards: quarter east}}", "after the second rule"),
    // The offer.
    (TURN, "", "", "come together"),
    (SETTINGS, "https://checkout", "http://checkout", "first_turn.checkout is an https address"),
    (SETTINGS, "org/first-turn\"", "org/first-turn?one\"", "first_turn.checkout is an https address"),
    (TURN, "/first-turn/checkout", "https://checkout.example.org/first-turn", "leads off the site"),
    (TURN, "/first-turn/checkout", "/install/", "an open checkout needs a link"),
    (APPROACHES, "[The Invented Turn](/first-turn/)", "The Invented Turn", "/first-turn/, once"),
    (APPROACHES, "is a made-up kit", "is [made up](https://checkout.example.org/other)", "belongs on The First Turn's page"),
    // The lenses and the glossary.
    (LENSES, "id = \"cord\"", "id = \"A cord\"", "lowercase words"),
    (LENSES, "id = \"cord\"", "id = \"tension\"", "another lens has this id"),
    (LENSES, "\"A cord.\"\nown = true", "\"A cord.\"\nown = false", "own is true"),
    (LENSES, "A cord.", "A *cord*.", "plain text on one line"),
    (TERMS, "lenses = [\"tension\", \"cord\"]", "lenses = [\"tension\"]", "no claim of a sourced term"),
    (TERMS, "lenses = [\"tension\", \"cord\"]", "lenses = [\"rope\"]", "there is no rope"),
    (TERMS, "Claim text.", "Another text.", "changed after its reading"),
    (TERMS, "name = \"Hub\"", "name = \"Tonos\"", "another term stands at #tonos"),
    (TERMS, "forms = [\"Hub\"]", "forms = []", "it has no form"),
    (TERMS, "forms = [\"Hub\"]", "forms = [\"tonos\"]", "belongs to two terms"),
    (TERMS, "forms = [\"Hub\"]", "forms = [\" Hub\"]", "one plain line"),
    (TERMS, "Three strands", "<i>Three</i> strands", "The Braid"),
    (TERMS, "forms = [", "forms = [\"ka\u{304}l\", ", "NFC"),
    (TERMS, "Three strands", "Three stra\u{308}nds", "NFC"),
    (TERMS, "hold.\"\nown = true", "hold.\"", "neither own = true nor a lineage"),
    (TERMS, "hold.\"\nown = true", "hold.\"\nown = true\nlineage = \"stoicism\"", "has no lineage, source, seal, or lens"),
    (TERMS, "lineage = \"stoicism\"", "lineage = \"humbug\"", "humbug is not among"),
    (TERMS, "rung = 2", "rung = 3", "its rung is 3"),
    (TERMS, "sealed = \"14c7fd22cc18\"\n", "", "it is not sealed"),
    (TERMS, "Three strands", "[Three](https://example.org/) strands", "no other address outside the site"),
    (TERMS, "url = \"https://iep", "url = \"https://other.iep", "its definition links each of its sources"),
    ("site/glossary-readings.md", "", "", "no reading stands under its seal"),
    ("site/glossary-readings.md", "Read.", "## Hub (000000000000)", "answers no sealed term"),
    ("site/glossary.ignore", "", "stoicism\n", "excludes it"),
    ("site/glossary.ignore", "", "made-up\n", "made-up is not among the lineages"),
    // The claims.
    (FACTS, "terms = [\"Tonos\"]", "terms = [\"Rope\"]", "there is no Rope"),
    (FACTS, "terms = [\"Tonos\"]", "terms = [\"Hub\"]", "no term of the site's own"),
    (FACTS, "lenses = [\"cord\"]", "lenses = [\"rope\"]", "there is no rope"),
    (FACTS, "terms = [\"Tonos\"]\nlenses = [\"cord\"]", "", "names a term or gives a source"),
    (FACTS, "terms = [\"Tonos\"]", "own = true\nterms = [\"Tonos\"]", "takes no own"),
    (FACTS, "\"figures\"\nown = true", "\"figures\"", "exactly one of"),
    (FACTS, "\"figures\"\nown = true", "\"figures\"\nform = true", "only a working's"),
    (FACTS, "\"figures\"\nown = true", "\"figures\"\nown = true\nterms = [\"Hub\"]", "names no term"),
    (FACTS, "\"figures\"\nown = true", "\"extends\"", "an extends claim is marked"),
    (FACTS, "\"figures\"\nown = true", "\"sets-aside\"", "a sets-aside claim"),
    (FACTS, "A rope held", "A *rope* held", "plain text on one line"),
    // The essays.
    (ESSAYS, "# A second essay", "# A [second] essay", "a plain title"),
    (ESSAYS, "{#an-essay/a-chapter}", "{#another/a-chapter}", "under its essay's"),
    (ESSAYS, "## Its one section", "#### Its one section", "level 2 or 3"),
    (ESSAYS, "## Its one section", "## An essay", "#an-essay is another bookmark's"),
    (ESSAYS, "# A second essay", "# A third essay", "it has no table for a-third-essay"),
    (FACTS, "line = \"Another thought.\"", "line = \"\"", "line"),
    // The Wheel.
    (EAST, "", "", "1-east.md"),
    ("site/wheel/6-gap.toml", "", "label = \"Gap\"\nname = \"Gap\"\ntheme = \"None\"\n", "numbered from 0"),
    (EAST, "label = \"Quarter I\"", "label = \"\"", "label is not one plain line"),
    (EAST, "https://books", "http://books", "a source has an https url"),
    (HUB, "name = \"Conjunction\"", "name = \"Dissolution\"", "a slug of its own"),
    (HUB, "Operation of {}", "{} of {}", "names a station once"),
    (HUB, "operations = [\"Clearing\"]", "operations = [\"Nothing\"]", "there is no Nothing"),
    (HUB, "apex = true\n", "apex = true\noperations = [\"Clearing\"]\n", "the Apex names none"),
    (HUB, "[\"datum-zero\"]", "[\"datum-zero\", \"cupel\"]", "it names cupel twice"),
    (HUB, "[\"datum-zero\"]", "[\"datum-zero\", \"nobody\"]", "there is no nobody"),
    (HUB, "[\"datum-zero\"]", "[]", "names its face"),
    (HUB, "\"tide-basin\", \"meniscus\"", "\"meniscus\", \"tide-basin\"", "in the order they were cast"),
    (APART, "cast_at = \"calcination\"", "cast_at = \"nowhere\"", "which is no station"),
    (APART, "heading = \"Station not yet known\"", "heading = \"\"", "heading is not one plain line"),
    (APART, "note = \"", "note = \"\" # ", "each say something"),
    ("site/wheel/layers.toml", "title = \"The layers\"", "title = \"\"", "title is not one plain line"),
    // A station's account.
    (HUB, "caption = \"A caption for Prāṇa.\"\n", "", "an account, and a caption or a line"),
    (HUB, "*№ 3 · ", "*№ 4 · ", "one line that opens with *№ 3 · "),
    (HUB, "It is what *Salt", "# Another\n\nIt is what *Salt", "is its one title"),
    (HUB, "{#a-kept-place}\n\n", "{#a-kept-place}\n", "a kept address is"),
    (HUB, "{#what-it-is}", "{#What}", "opens with a letter"),
    (HUB, "THE OPEN DOOR\n\n", "THE OPEN DOOR\n> AND MORE\n\n", "is one line, and a blank line follows"),
    // The entries.
    (SALT, "", "", "entries/salt-and-void/entry.toml"),
    (SALT, "line = ", "lines = ", "lines"),
    (SALT, "face = \"salt-and-void\"", "face = \"salt\"", "it takes the name of its face"),
    (SALT, "face = ", "answers = \"cupel\"\nface = ", "one of face and answers"),
    (SALT, "thread = 2", "thread = 3", "#3 is another working's"),
    (SALT, "2026-12-01", "2026-12-01T00:00:00Z", "dates with no time"),
    (SALT, "published = 2026-12-01", "published = 2026-12-01\ncorrected = 2026-11-01", "no earlier than"),
    (SALT, "element:void", "element:aether", "the tag element:aether"),
    (SALT, "element:void", "weight:heavy", "the tag weight:heavy"),
    (SALT, "element:void", "condition:made-up", "is listed twice"),
    (SALT, "bytes = 8332", "bytes = 20971521", "20 MiB"),
    (SALT, "sha256 = \"3a", "sha256 = \"3A", "in lowercase hex"),
    (SALT, "style = \"A made-up style\"", "style = \"\"", "style is not one plain line"),
    ("entries/salt-and-void/function.md", "A line", "<p>A line", "function.md"),
    ("entries/salt-and-void/song.mp3", "", "sound", "it is no file of an entry"),
    ("entries/salt-and-void/song.md", "", "\u{2026}\n", "a wordless vocalise"),
    ("entries/salt-and-void/song.md", "", "[none]: https://example.org/\n", "a wordless vocalise"),
    ("entries/cupel/song.md", "", "Words\n", "beside its [song]"),
    ("site/tags.toml", "made = ", "unmade = ", "no tag in use holds it"),
    (ANSWER, "answers = \"cupel\"", "answers = \"nobody\"", "which no entry has"),
    (ANSWER, "answers = \"cupel\"", "answers = \"panthera\"", "which has a song"),
    (ANSWER, "title = \"An answer\"", "title = \"Another\"", "goes by its title"),
    (ANSWER, "2026-12-02", "2026-11-26", "no earlier than the working it answers"),
    ("entries/an-answer/formulation.md", "", "Words.\n", "alone"),
    // The kept faces and the Escape Wheel.
    ("faces/cupel/evidence/face.apk", "", "package", "keeps no face's package"),
    ("faces/cupel/face/extra.txt", "", "more", "faces/cupel"),
    ("faces/cupel/manifest.toml", "[person.sample_data]", "[person.sample_data]\nnotes = [\"kept\"]", "its sample data"),
    ("faces/cupel/manifest.toml", "[person.sample_data]", "[person.sample_data]\nheart = nan", "its sample data"),
    ("faces/cupel/manifest.toml", "name = \"Cupel\"", "name = \"Cup\"", "Cup"),
    ("wheel/extra.xml", "", "<WatchFace/>", "the manifest does not list it"),
    ("wheel/manifest", "Cupel", "Cup", "each entry's prayer in the Wheel's order"),
    // The addresses that moved.
    (OLD, "entry = \"salt-and-void\"", "entry = \"salt\"", "alone is a page"),
    (OLD, "legacy_seq = 7", "legacy_seq = 86400", "86400"),
    (OLD, "card-45f0a08ee9b5", "card-45", "card-<hash>.png"),
    (OLD, "to = \"pass-1-the-body\"", "to = \"pass-2\"", "which is no pass there"),
    (OLD, "It was made up.", "", "its reason"),
    (GAPS, "/entries/panthera/", "/entries/nobody/", "there is no page"),
    (GAPS, "A made-up concept", "A *made-up* concept", "candidate"),
    // The insights.
    (INSIGHT, "statement = ", "statment = ", "statment"),
    (INSIGHT, "[\"prana\", \"calcination\"]", "[\"prana\", \"nowhere\"]", "which is no station"),
    (INSIGHT, "[\"prana\", \"calcination\"]", "[\"strength\"]", "has no page for it to stand on"),
    (INSIGHT, "[\"prana\", \"calcination\"]", "[]", "about names no station"),
    (INSIGHT, "raised = \"cupel\"", "raised = \"nobody\"", "no published entry's face is nobody"),
    (INSIGHT, "share one breath.", "share *one* breath.", "plain text on one line"),
    (INSIGHT, "Cupel set it, and", "- Cupel set it, and", "words, emphasis, and links"),
    (INSIGHT, "test = \"A", "test = \"One.\\n\\nA", "one paragraph"),
    (INSIGHT, "\"nadir\", how", "\"cupel\", how", "bears the words out once"),
    (INSIGHT, "\"salt-and-void\", how = \"wear\"", "\"datum-zero\", how = \"wear\"", "has no Field notes"),
    (INSIGHT, "rests = [\"cupel\", \"tide-basin\"]\n", "", "and what it rests on"),
    (LOST, "raised = \"nadir\"", "raised = \"nadir\"\ntest = \"One.\"", "has not_held alone"),
    ("site/insights/Two.toml", "", "about = []\n", "an insight is <id>.toml"),
    // The studies.
    (STUDY, "title = ", "titel = ", "titel"),
    (STUDY, "#pass-1-the-body", "#pass-9", "there is no /wheel/hub/#pass-9"),
    (STUDY, "## The two lists {#lists}", "# The two lists {#lists}", "begin at level 2"),
    (STUDY, "![A made-up lamp]", "![]", "has no description"),
    (STUDY, "lamp-list/lamps.csv", "lamp-list/lamps.html", "is no csv, json, txt"),
    (STUDY, "lamp-list/notes.txt", "lamp-list/other.txt", "no file is here"),
    ("site/studies/lamp-list/more.csv", "", "a,b\n", "the evidence it offers"),
    ("site/studies/notes.md", "", "Words.\n", "the evidence it offers"),
    ("site/studies/Lamps.toml", "", "title = \"Lamps\"\n", "the evidence it offers"),
    ("site/studies/lamp-oil.toml", "2027-02-01", "2026-02-01", "no earlier than"),
    ("site/studies/lamp-oil.toml", "The oil was", "[The list](/assets/research/lamp-list/lamps.csv) was", "is no csv, json, txt of /assets/research/lamp-oil/"),
    ("site/studies/lamp-oil.toml", "The oil was", "[The oil](/assets/research/lamp-oil/oil.csv) was", "the inquiry's text does not"),
    ("site/studies/lamp-oil.toml", "The oil was", "# The oil was", "changed"),
    // The library.
    (BOOK, "title = ", "titel = ", "titel"),
    (BOOK, "license = \"public-domain\"", "license = \"all-rights\"", "all-rights"),
    (BOOK, "held = \"The", "held = \"\" # ", "a field is blank"),
    (BOOK, "https://books", "http://books", "an HTTPS address"),
    (VERSES, "credit = \"Verses by B. Maker.\"\n", "", "give a credit"),
    ("library/texts/made-book/extra.txt", "", "more", "and nothing else"),
    ("library/texts/unlisted/text.md", "", "Words.\n", "and nothing else"),
    ("library/texts/made-book/text.md", "/made-book/lamp.png", "/made-book/other.png", "no file is here"),
    ("library/texts/made-book/lamp.png", "", "no picture", "lamp.png"),
];

/// What the check says of the site at `root` once the edit is made, which is
/// then undone.
fn drawn(root: &Path, (file, from, to, _): &Row) -> Vec<String> {
    let path = root.join(file);
    let was = fs::read(&path).ok();
    if from.is_empty() && to.is_empty() {
        fs::remove_file(&path).unwrap();
    } else {
        edit(root, file, from, to);
    }
    let problems = check(root).err().unwrap_or_default();
    match was {
        Some(was) => fs::write(&path, was).unwrap(),
        None => fs::remove_file(&path).unwrap(),
    }
    problems
}

#[test]
fn each_edit_is_refused_by_name() {
    let threads = std::thread::available_parallelism()
        .map_or(4, usize::from)
        .min(8);
    let missed: Vec<String> = std::thread::scope(|scope| {
        let parts = ROWS.chunks(ROWS.len().div_ceil(threads));
        let parts = parts.map(|rows| {
            scope.spawn(move || {
                let dir = made();
                assert_eq!(check(dir.path()).err(), None);
                let missed = rows.iter().filter_map(|row| {
                    let problems = drawn(dir.path(), row);
                    let named = problems.iter().any(|problem| problem.contains(row.3));
                    (!named).then(|| format!("{row:?} drew {problems:#?}"))
                });
                missed.collect::<Vec<_>>()
            })
        });
        let parts: Vec<_> = parts.collect();
        parts
            .into_iter()
            .flat_map(|part| part.join().unwrap())
            .collect()
    });
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}
