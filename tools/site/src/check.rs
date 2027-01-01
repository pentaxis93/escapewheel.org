//! `site check`: the source tree, before anything renders.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

use crate::destination::{self, Destinations};
use crate::door::Welcome;
use crate::glossary::{self, Lenses};
use crate::insight::{self, Home, Insights};
use crate::library;
use crate::markdown;
use crate::redirects::{self, Live, Redirects};
use crate::render;
use crate::song::CEILING;
use crate::source::{
    self, Answered, Apart, Claim, Entry, Face, Kind, Layers, Part, Pass, Prayer, Station, Term,
    Words,
};
use crate::study;
use crate::voice;

/// One text a page shows, as the voice's check reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    /// Where it is written, as a problem names it.
    pub at: String,
    pub words: String,
    /// Whether its words are Markdown, or one plain line.
    pub markdown: bool,
    /// Whether Markdown uses Research tables and footnotes.
    pub research: bool,
    pub place: voice::Place,
}

/// Every text a page shows, where it is written. A source that cannot be
/// read is another rule's to report, and is passed over here.
#[must_use]
pub fn texts(root: &Path) -> Vec<Text> {
    use voice::Place::{Door, Elsewhere, Title, Witness};

    let mut out = Vec::new();
    let mut add = |at: String, words: &str, markdown, place| {
        out.push(Text {
            at,
            words: words.to_owned(),
            markdown,
            research: false,
            place,
        });
    };
    if let Ok(files) = source::listing(&root.join("site/copy")) {
        for (name, path) in files {
            if name.ends_with(".md")
                && let Ok(mut words) = fs::read_to_string(path)
            {
                let place = if name == "door.md" {
                    words = Welcome::parse(words).0.prose();
                    Door
                } else {
                    Elsewhere
                };
                add(format!("site/copy/{name}"), &words, true, place);
            }
        }
    }
    if let Ok(essays) = source::philosophy_facts(root) {
        for (id, facts) in essays {
            let at = format!("site/copy/philosophy.toml: {id}");
            add(format!("{at}: line"), &facts.line, false, Elsewhere);
            for (at, words) in claim_texts(&at, &facts.claim) {
                add(at, words, false, Elsewhere);
            }
        }
    }
    if let Ok(gaps) = destination::gaps(root) {
        for (i, gap) in gaps.iter().enumerate() {
            add(
                format!("{}: gap {}: candidate", destination::GAPS, i + 1),
                &gap.candidate,
                false,
                Elsewhere,
            );
        }
    }
    for part in source::parts(root).0 {
        let at = format!("site/wheel/{}", part.stem);
        add(format!("{at}.md"), &part.telling, true, Elsewhere);
        let at = format!("{at}.toml");
        add(
            format!("{at}: its label"),
            &part.facts.label,
            false,
            Elsewhere,
        );
        add(
            format!("{at}: its theme"),
            &part.facts.theme,
            false,
            Elsewhere,
        );
        if let Some(line) = &part.facts.line {
            add(format!("{at}: its line"), line, false, Elsewhere);
        }
        for (at, words) in claim_texts(&at, &part.facts.claim) {
            add(at, words, false, Elsewhere);
        }
        for (i, pass) in part.facts.passes.iter().enumerate() {
            let at = format!("{at}: pass {}", i + 1);
            add(format!("{at}: its name"), &pass.name, false, Elsewhere);
            if let Some(words) = &pass.tradition {
                add(format!("{at}: its tradition"), words, false, Elsewhere);
            }
            if let Some(words) = &pass.text {
                add(format!("{at}: its text"), words, true, Elsewhere);
            }
            for operation in &pass.operations {
                add(format!("{at}: operations"), operation, false, Elsewhere);
            }
        }
        for station in part.stations() {
            let claimed = format!("{at}: station {}", station.name);
            for (at, words) in claim_texts(&claimed, &station.claim) {
                add(at, words, false, Elsewhere);
            }
            if let Some(text) = &station.text {
                add(
                    format!("{at}: the account of {}", station.name),
                    &markdown::addressed(text).text,
                    true,
                    Elsewhere,
                );
            }
            for (field, words) in [("line", &station.line), ("caption", &station.caption)] {
                let Some(words) = words else { continue };
                add(
                    format!("{at}: the {field} of {}", station.name),
                    words,
                    false,
                    Elsewhere,
                );
            }
        }
        for seed in &part.facts.seeds {
            if let Some(words) = &seed.line {
                add(
                    format!("{at}: the line of {}", seed.name),
                    words,
                    false,
                    Elsewhere,
                );
            }
        }
    }
    if let Ok(Some(layers)) = source::layers(root) {
        let at = "site/wheel/layers.toml";
        add(format!("{at}: its title"), &layers.title, false, Elsewhere);
        if let Some(words) = &layers.pending {
            add(format!("{at}: its pending"), words, false, Elsewhere);
        }
        if let Some(words) = &layers.text {
            add(format!("{at}: its text"), words, true, Elsewhere);
        }
        for layer in &layers.layers {
            add(
                format!("{at}: the line of {}", layer.name),
                &layer.line,
                false,
                Elsewhere,
            );
        }
    }
    if let Ok(Some(apart)) = source::apart(root) {
        let at = "site/wheel/apart.toml";
        if let Some(words) = &apart.heading {
            add(format!("{at}: its heading"), words, false, Elsewhere);
        }
        for face in &apart.faces {
            let at = format!("{at}: face {}", face.face);
            add(format!("{at}: its line"), &face.line, false, Elsewhere);
            add(format!("{at}: its text"), &face.text, true, Elsewhere);
            add(format!("{at}: its note"), &face.note, true, Elsewhere);
        }
    }
    if let Ok(settings) = source::settings(root) {
        add(
            "site/site.toml: its description".to_owned(),
            &settings.description,
            false,
            Elsewhere,
        );
        if let Some(offer) = &settings.first_turn {
            for (key, words) in [("title", &offer.title), ("description", &offer.description)] {
                add(
                    format!("site/site.toml: first_turn.{key}"),
                    words,
                    false,
                    Elsewhere,
                );
            }
        }
        add(
            "site/site.toml: its summary".to_owned(),
            &settings.summary,
            false,
            Elsewhere,
        );
    }
    for facet in source::FACETS {
        add(
            format!("tools/site/src/source.rs: the note of {}", facet.key),
            facet.note,
            false,
            Elsewhere,
        );
    }
    if let Ok(lenses) = source::lenses(root) {
        for lens in lenses {
            add(
                format!("{}: {}: line", source::LENSES, lens.id),
                &lens.line,
                false,
                Elsewhere,
            );
        }
    }
    if let Ok(terms) = source::glossary(root) {
        for term in terms {
            add(
                format!("site/glossary.toml: {}", term.name),
                &term.definition,
                true,
                Elsewhere,
            );
            for (i, claim) in term.claim.iter().enumerate() {
                add(
                    format!("site/glossary.toml: {}'s claim {}: text", term.name, i + 1),
                    &claim.text,
                    false,
                    Elsewhere,
                );
            }
        }
    }
    for (id, record) in insight::load(root).0 {
        let at = format!("site/insights/{id}.toml");
        if let Some(words) = &record.statement {
            add(format!("{at}: statement"), words, false, Elsewhere);
        }
        let not_held = record.not_held.as_ref().map(|n| &n.text);
        for (key, words) in [
            ("text", record.text.as_ref()),
            ("test", record.test.as_ref()),
            ("not_held.text", not_held),
        ] {
            if let Some(words) = words {
                add(format!("{at}: {key}"), words, true, Elsewhere);
            }
        }
    }
    for (name, words) in [("LEAD", insight::LEAD), ("BEYOND", insight::BEYOND)] {
        let at = format!("tools/site/src/insight.rs: {name}");
        add(at, words, false, Elsewhere);
    }
    for entry in source::entries(root).0 {
        let claimed = format!("entries/{}/entry.toml", entry.slug);
        for (at, words) in claim_texts(&claimed, &entry.facts.claim) {
            add(at, words, false, Elsewhere);
        }
        add(
            format!("entries/{}/entry.toml: line", entry.slug),
            &entry.facts.line,
            false,
            Elsewhere,
        );
        for (file, label) in source::SECTIONS {
            if let Some((_, words)) = entry.shown().find(|(name, _)| *name == label) {
                let place = if matches!(file, "field-notes.md" | "reflections.md") {
                    Witness
                } else {
                    Elsewhere
                };
                add(format!("entries/{}/{file}", entry.slug), words, true, place);
            }
        }
        // A song's lyrics are verse, and are not read. Its title is the
        // song's own words, read at its own place; the credit and the style
        // are the site's words about the song.
        if let Some(song) = &entry.facts.song {
            let at = format!("entries/{}/entry.toml", entry.slug);
            add(format!("{at}: its song's title"), &song.title, false, Title);
            if let Some(style) = &song.style {
                add(format!("{at}: song.style"), style, false, Elsewhere);
            }
            if let Some(credit) = &song.credit {
                add(format!("{at}: its song's credit"), credit, false, Elsewhere);
            }
        }
    }
    for (name, record) in study::load(root).0 {
        let at = format!("site/studies/{name}.toml");
        out.push(Text {
            at: format!("{at}: title"),
            words: record.title,
            markdown: false,
            research: false,
            place: Elsewhere,
        });
        out.push(Text {
            at: format!("{at}: text"),
            words: record.text,
            markdown: true,
            research: true,
            place: Elsewhere,
        });
        for (i, correction) in record.corrections.into_iter().enumerate() {
            out.push(Text {
                at: format!("{at}: correction {}: changed", i + 1),
                words: correction.changed,
                markdown: true,
                research: true,
                place: Elsewhere,
            });
        }
    }
    out
}

/// The text of each claim written at `at`, as the voice reads it: its
/// citation's coordinates are not read.
fn claim_texts<'a>(at: &str, claims: &'a [Claim]) -> impl Iterator<Item = (String, &'a str)> {
    claims
        .iter()
        .enumerate()
        .map(move |(i, claim)| (format!("{at}: claim {}: text", i + 1), claim.text.as_str()))
}

/// What `voice` refuses in `text`, one problem's line to each word.
#[must_use]
pub fn voiced(text: &Text, voice: &voice::Voice) -> Vec<String> {
    let blocks = if text.research {
        voice::research_prose(&text.words)
    } else if text.markdown {
        voice::prose(&text.words)
    } else {
        vec![text.words.clone()]
    };
    blocks
        .iter()
        .flat_map(|block| voice::refusals(block, text.place, voice))
        .map(|refusal| {
            format!(
                "{}: \"{}\" breaks clause {} of the voice reference",
                text.at, refusal.word, refusal.clause
            )
        })
        .collect()
}

/// The voice reference, within the repository: the craft keeps it there.
pub const REFERENCE: &str = "craft/voice/voice.md";

/// The reference's companion, within the repository.
pub const COMPANION: &str = "craft/voice/voice-passages.md";

/// The site's voice, where a machine can hold it, by the reference the
/// tree at `root` keeps: what `voiced` finds in each of `texts`, each of
/// the reference's own cases that its rules judge otherwise than it is
/// marked, and what the reference's companion holds that `voice::unkept`
/// refuses. The rules are read from `root` and from nowhere else, so a
/// commit is checked by the rules it holds.
#[must_use]
pub fn voice(root: &Path) -> Vec<String> {
    let reference = match fs::read_to_string(root.join(REFERENCE)) {
        Ok(reference) => reference,
        Err(error) => {
            return vec![format!(
                "the voice reference ({REFERENCE}) cannot be read: {error}"
            )];
        }
    };
    let rules = match voice::Voice::read(&reference) {
        Ok(rules) => rules,
        Err(error) => return vec![format!("the voice reference: {error}")],
    };
    let mut problems: Vec<_> = texts(root)
        .iter()
        .flat_map(|text| voiced(text, &rules))
        .collect();
    match voice::misjudged(&reference) {
        Ok(cases) => problems.extend(
            cases
                .into_iter()
                .map(|line| format!("the voice reference: its case {line}")),
        ),
        Err(error) => problems.push(format!("the voice reference: {error}")),
    }
    match fs::read_to_string(root.join(COMPANION)) {
        Ok(companion) => problems.extend(
            voice::unkept(&companion, &rules)
                .into_iter()
                .map(|line| format!("the voice reference's companion: {line}")),
        ),
        Err(error) => problems.push(format!(
            "the voice reference's companion ({COMPANION}) cannot be read: {error}"
        )),
    }
    problems
}

/// The last Thread number in the first sequence.
pub const FIRST_SEQUENCE_END: u32 = 30;

/// Whether a Thread number belongs to the current sequence.
pub fn current_thread(thread: u32, end: Option<u32>) -> bool {
    end.is_none_or(|end| thread > end)
}

/// What a check found: the entries and their faces, ready to render, or every
/// problem.
pub struct Checked {
    /// The checked introduction, present when the first sequence is active.
    pub first_sequence: Option<String>,
    /// Each entry, with its face once the face's code is kept.
    pub entries: Vec<(Entry, Option<Face>)>,
    /// The parts of the Wheel's architecture, in order.
    pub parts: Vec<Part>,
    /// The layers the parts round the center are worked out in, where the
    /// sources keep them.
    pub layers: Option<Layers>,
    /// The technical glossary's terms, as written.
    pub terms: Vec<Term>,
    /// The lens vocabulary, by `id`.
    pub lenses: Lenses,
    /// The words of the tags' values shown otherwise than written.
    pub words: Words,
    /// The Wheel's faces that have no station, as written.
    pub apart: Option<Apart>,
    pub philosophy: source::Philosophy,
    pub destinations: Destinations,
    /// The addresses the site served before, each with where it leads.
    pub redirects: Redirects,
    pub library: library::Library,
    /// The insights that have a home, by `on` and then by id.
    pub insights: Insights,
    /// The studies, the newest first.
    pub studies: Vec<study::Study>,
    pub(crate) welcome: Option<Welcome>,
    pub(crate) first_turn: Option<FirstTurnOffer>,
    pub notices: Vec<String>,
}

/// Every rule on the sources.
///
/// # Errors
///
/// Every problem found, one line each.
pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
    let mut problems = Vec::new();
    let first_sequence = match source::first_sequence(root) {
        Ok(copy) => copy,
        Err(error) => {
            problems.push(error);
            None
        }
    };
    if let Some(text) = &first_sequence {
        const COPY: &str = "site/copy/first-sequence.md";
        if let Err(error) = markdown::render(text) {
            problems.push(format!("{COPY}: {error}"));
        }
        for (level, heading) in markdown::headings(text) {
            if heading.trim() == "The first sequence" {
                problems.push(format!("{COPY}: its heading The first sequence is the page's own title, which the page sets"));
            } else if level == 1 {
                problems.push(format!("{COPY}: a level-1 heading, {}; the page sets its own title, and its copy's headings begin at level 2", heading.trim()));
            }
        }
    }
    match source::dedication(root) {
        Ok(Some(text)) => {
            let events: Vec<_> = Parser::new(&text).collect();
            let paragraphs = events
                .iter()
                .filter(|event| matches!(event, Event::Start(Tag::Paragraph)))
                .count();
            let text_alone = events.iter().all(|event| {
                matches!(
                    event,
                    Event::Start(Tag::Paragraph | Tag::Emphasis | Tag::Strong)
                        | Event::End(TagEnd::Paragraph | TagEnd::Emphasis | TagEnd::Strong)
                        | Event::Text(_)
                        | Event::Code(_)
                        | Event::SoftBreak
                        | Event::HardBreak
                )
            });
            if paragraphs != 1 || !text_alone {
                problems.push(
                    "site/copy/dedication.md: a dedication is one paragraph, with no heading and no link"
                        .to_owned(),
                );
            }
        }
        Ok(None) => {}
        Err(e) => problems.push(e),
    }
    let (first_turn, origin) = match source::settings(root) {
        Ok(settings) => {
            if let Some(security) = &settings.security {
                if !security_contact(&security.contact) {
                    problems.push(
                        "site/site.toml: security.contact must be a mailto: or https URI"
                            .to_owned(),
                    );
                }
                let e = &security.expires;
                if e.date.is_none()
                    || e.time.is_none_or(|t| t.second.is_none())
                    || e.offset.is_none()
                {
                    problems.push(
                        "site/site.toml: security.expires must be a date, a time with its seconds, and an offset"
                            .to_owned(),
                    );
                }
            }
            let audio_valid = hosted_path(&settings.audio);
            if !audio_valid {
                problems.push(
                    "site/site.toml: audio is a path under the site's origin, as /audio, which the site writes nothing under"
                        .to_owned(),
                );
            }
            let audio = Path::new(&settings.audio);
            let counts = Path::new(&settings.counts);
            if !hosted_path(&settings.counts)
                || (audio_valid && (counts.starts_with(audio) || audio.starts_with(counts)))
            {
                problems.push(
                    "site/site.toml: counts is a path under the site's origin, as /counts, which the site writes nothing under and which is not the audio path"
                        .to_owned(),
                );
            }
            (
                first_turn_offer(root, &settings, &mut problems),
                settings.origin,
            )
        }
        Err(e) => {
            problems.push(e);
            (None, String::new())
        }
    };
    // Each page sets its own title, so its copy holds neither a level-1
    // heading nor its title again.
    let offered = first_turn
        .as_ref()
        .map(|offer| ("first-turn", offer.title.as_str()));
    for (page, title) in [
        ("method", "The method"),
        ("philosophy", "Philosophy"),
        ("colophon", "Colophon"),
        ("install", "Installation"),
        ("approaches", "Approaches"),
        ("statistics", "Statistics"),
    ]
    .into_iter()
    .chain(offered)
    {
        let rel = format!("site/copy/{page}.md");
        match fs::read_to_string(root.join(&rel)) {
            Ok(text) => {
                if let Err(e) = markdown::render(&text) {
                    problems.push(format!("{rel}: {e}"));
                }
                for (level, heading) in markdown::headings(&text) {
                    if heading.trim() == title {
                        problems.push(format!(
                            "{rel}: its heading {title} is the page's own title, which the page sets"
                        ));
                    } else if level == 1 && page != "philosophy" {
                        problems.push(format!(
                            "{rel}: a level-1 heading, {}; the page sets its own title, and its copy's headings begin at level 2",
                            heading.trim()
                        ));
                    }
                }
            }
            Err(e) => problems.push(format!("{rel}: cannot be read: {e}")),
        }
    }
    /// The sentence the Approaches page quotes, as it was checked against
    /// its source on 2026-12-02, and that source.
    const QUOTATION: &str = "A prayer wheel blesses all the insects on the ground and in the area, besides all the people who turn it.";
    const QUOTED: &str = "https://www.lamayeshe.com/advice/benefits-prayer-wheels";
    // A copy that cannot be read is already refused above.
    if let Ok(copy) = fs::read_to_string(root.join("site/copy/approaches.md"))
        && markdown::quotes(&copy) != [QUOTATION]
    {
        problems.push(format!(
            "site/copy/approaches.md: its quotation is not the sentence checked against its source on 2026-12-02; read {QUOTED} again, and change the check with the copy"
        ));
    }
    // The door is the home page: it opens on its one level-1 heading, the
    // page's title, and its other headings begin at level 2.
    let door = source::door(root).unwrap_or_else(|e| {
        problems.push(e);
        None
    });
    if let Some(text) = &door {
        if let Err(e) = markdown::render(text) {
            problems.push(format!("site/copy/door.md: {e}"));
        }
        let opens = text.trim_start().starts_with("# ");
        for (i, (level, heading)) in markdown::headings(text).into_iter().enumerate() {
            if level == 1 && !(i == 0 && opens) {
                problems.push(format!(
                    "site/copy/door.md: a level-1 heading, {}; only the heading that opens the door is the page's title, and its others begin at level 2",
                    heading.trim()
                ));
            }
        }
    }
    let (entries, mut found) = source::entries(root);
    problems.append(&mut found);
    problems.extend(audio_kept(root));
    // Each tag's page, with the tag that first took it.
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    let mut ready = Vec::new();
    for entry in entries {
        let at = format!("entries/{}", entry.slug);
        let f = &entry.facts;
        let (named, by) = match &f.kind {
            Kind::Face(face) => (face.clone(), "face"),
            Kind::Answers(_) => (source::directory_name(&f.name), "name"),
        };
        if entry.slug != named {
            problems.push(format!(
                "{at}: the directory must be named {named}, by its {by}"
            ));
        }
        if entry.face().is_none() && !(face_name(&named) && face_name(&entry.slug)) {
            problems.push(format!(
                "{at}: an address holds the letters a to z, digits, and hyphens alone"
            ));
        }
        if f.name.is_empty() || f.name != f.name.trim() || f.name.chars().any(char::is_control) {
            problems.push(format!(
                "{at}: a name is not empty, does not begin or end with a space, and holds no control character"
            ));
        }
        if !plain(&f.line) {
            problems.push(format!(
                "{at}/entry.toml: line must describe the working in one plain line"
            ));
        }
        days(&at, &f.published, f.corrected.as_ref(), &mut problems);
        for (label, text) in entry.shown() {
            if let Err(e) = markdown::render(text) {
                problems.push(format!("{at}: {label}: {e}"));
            }
        }
        problems.extend(song(&at, &entry));
        problems.extend(tags(&at, &f.tags, &mut pages));
        if !face_name(entry.pictured()) {
            problems.push(format!(
                "{at}: {} is not a face's plain name",
                entry.pictured()
            ));
            continue;
        }
        // A working that answers owns no face: nothing is kept or drawn
        // for it, and it is pictured by the face it answers.
        let Some(face) = entry.face().map(str::to_owned) else {
            ready.push((entry, None));
            continue;
        };
        let face_dir = root.join("faces").join(&face);
        // A face whose code is not kept yet has no face to draw and no
        // prayer; its entry can be previewed but not published.
        if !face_dir.is_dir() {
            ready.push((entry, None));
            continue;
        }
        match face_unpack::check(&face_dir) {
            Ok(diffs) if diffs.is_empty() => {}
            Ok(diffs) => problems.push(format!(
                "faces/{face}: its tree is not the one its manifest records ({})",
                diffs.join(", ")
            )),
            Err(e) => problems.push(format!("faces/{face}: {e}")),
        }
        match source::face(root, &face) {
            Ok((face, name)) => {
                if name != f.name {
                    problems.push(format!(
                        "{at}: its name {:?} is not its face's, {name:?}",
                        f.name
                    ));
                }
                ready.push((entry, Some(face)));
            }
            // One line to a problem: a face's package and its code may each
            // give several.
            Err(e) => problems.extend(e.lines().map(str::to_owned)),
        }
    }
    problems.extend(packages_kept(&root.join("faces")));
    // The entries go on in the Wheel's order: the station's number, then the
    // order in which its faces were cast, as its list gives it; and after
    // every stationed face, the faces with no station, in the order
    // `apart.toml` lists them. A face neither names goes last, by its place
    // in the Thread; the check below refuses it.
    let (parts, mut found) = source::parts(root);
    problems.append(&mut found);
    let apart = source::apart(root).unwrap_or_else(|e| {
        problems.push(e);
        None
    });
    // A working that answers stands after the face it answers, on neither
    // the path nor the walk of songs.
    let order = source::wheel_order(&parts, apart.as_ref());
    ready.sort_by_key(|(e, _)| {
        let place = order.get(e.pictured()).copied();
        (
            place.unwrap_or((u32::MAX, usize::MAX)),
            e.face().is_none(),
            e.facts.thread,
        )
    });
    let mut answered = answering(root, &ready, &mut problems);
    for (entry, _) in &mut ready {
        entry.apart = apart
            .iter()
            .flat_map(|a| &a.faces)
            .find(|f| f.face == entry.pictured())
            .cloned();
        if let Kind::Answers(face) = &entry.facts.kind {
            entry.answered = answered.remove(face);
        }
    }
    // The door's copy leads a reader to the Wheel's page, where the faces
    // are browsed, while the face beside it, which the render chooses, is
    // the newest and is a link of its own (the operator's decisions of
    // 2026-12-01 and 2026-12-06, which supersedes the first's link to the
    // first entry).
    if let Some(text) = &door
        && !markdown::links(text).iter().any(|l| l == "/wheel/")
    {
        problems.push(
            "site/copy/door.md: it holds no link to /wheel/, the Wheel's page, where the faces are browsed"
                .to_owned(),
        );
    }
    let (philosophy, philosophy_problems) = source::load_philosophy(root);
    let philosophy_loaded = philosophy_problems.is_empty();
    problems.extend(philosophy_problems);
    problems.extend(wheel(root, &ready));
    problems.extend(places(&parts, apart.as_ref(), &ready));
    let gap = thread(&ready, first_sequence.is_some(), &mut problems);
    let redirects = redirects::load(root).unwrap_or_else(|e| {
        problems.push(e);
        Redirects::default()
    });
    problems.extend(redirects.problems(&live(&parts, &ready)));
    let (insights, found) = insight::check(insight::load(root), &parts, &ready, &origin);
    problems.extend(found);
    kept_addresses(&parts, &insights, &mut problems);
    let (studies, found) = study::check(study::load(root), &parts);
    problems.extend(found);
    let layers = match source::layers(root) {
        Ok(layers) => {
            problems.extend(layers.iter().flat_map(layered));
            layers
        }
        Err(e) => {
            problems.push(e);
            None
        }
    };
    let readings = match source::readings(root) {
        Ok(readings) => readings,
        Err(e) => {
            problems.push(e);
            Vec::new()
        }
    };
    let ignored_lineages = match source::glossary_ignore(root) {
        Ok(lineages) => lineages,
        Err(e) => {
            problems.push(e);
            BTreeSet::new()
        }
    };
    problems.extend(
        ignored_lineages
            .iter()
            .filter(|lineage| !glossary::LINEAGES.contains(&lineage.as_str()))
            .map(|lineage| format!("site/glossary.ignore: {lineage} is not among the lineages")),
    );
    let (lenses, mut found) = vocabulary(root);
    problems.append(&mut found);
    let terms = match source::glossary(root) {
        Ok(terms) => {
            problems.extend(glossary(
                &terms,
                &readings,
                &ignored_lineages,
                lenses.as_ref(),
            ));
            problems.extend(glossary::readings_answered(&terms, &readings));
            Some(terms)
        }
        Err(e) => {
            problems.push(e);
            None
        }
    };
    if let (Some(lenses), Some(terms)) = (&lenses, &terms) {
        problems.extend(uncarried(lenses, terms));
    }
    let (library, mut found) = library::load(root);
    problems.append(&mut found);
    let mut resolved = destination::resolve(
        &parts,
        &ready,
        &philosophy,
        terms.as_deref(),
        lenses.as_ref(),
        first_sequence.as_ref().map(|_| FIRST_SEQUENCE_END),
    );
    destination::check_gaps(root, &mut resolved, philosophy_loaded);
    resolved.notices.extend(gap);
    if let Some(lenses) = &lenses {
        let usage = destination::usage_notices(lenses, &resolved.destinations);
        resolved.notices.extend(usage);
    }
    problems.append(&mut resolved.problems);
    let welcome = door.map(|copy| {
        let (welcome, mut syntax) = Welcome::parse(copy);
        problems.append(&mut syntax);
        welcome.check(&resolved.destinations, philosophy_loaded, &mut problems);
        welcome
    });
    let words = match source::words(root) {
        Ok(words) => {
            problems.extend(shown(&words, &ready));
            words
        }
        Err(e) => {
            problems.push(e);
            Words::default()
        }
    };
    if problems.is_empty() {
        Ok(Checked {
            first_sequence,
            entries: ready,
            parts,
            layers,
            terms: terms.unwrap_or_default(),
            lenses: lenses.unwrap_or_default(),
            words,
            apart,
            philosophy,
            destinations: resolved.destinations,
            redirects,
            library,
            insights,
            studies,
            welcome,
            first_turn,
            notices: resolved.notices,
        })
    } else {
        Err(problems)
    }
}

/// A face's name is its directory's and the entry's URL's, so it is
/// lowercase letters, digits and hyphens alone; a study's name is its file's
/// and its URL's, and the same.
pub(crate) fn face_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The first segments of a path under the origin that the render writes,
/// directories and top-level files alike, which a hosted path may not begin
/// with. The cards, named `card-<hash>.png`, are held by their prefix. A test
/// holds it to every top-level name of a rendering.
const WRITTEN_FIRST: &[&str] = &[
    "entries",
    "faces",
    "wheel",
    "assets",
    "glossary",
    "library",
    "colophon",
    "install",
    "approaches",
    "philosophy",
    "method",
    "tags",
    "search",
    "statistics",
    "first-turn",
    "design",
    "404.html",
    "apple-touch-icon.png",
    "favicon.ico",
    "feed.xml",
    "index.html",
    "index.md",
    "llms.txt",
    "robots.txt",
    ".well-known",
    "sitemap.xml",
];

/// Whether the render writes `segment` at the top of its output: a directory
/// or file of `WRITTEN_FIRST`, the research section, a card, the render's own
/// mark, or its asset manifest.
#[must_use]
pub fn written_at_top(segment: &str) -> bool {
    WRITTEN_FIRST.contains(&segment)
        || segment == study::LIST.0.trim_matches('/')
        || segment.starts_with("card-")
        || segment == crate::render::MARK
        || segment == crate::assets::MANIFEST
}

fn public_link(value: &str) -> Option<url::Url> {
    let authority = value.strip_prefix("https://")?.split('/').next()?;
    if authority.is_empty()
        || authority.contains('@')
        || value.contains(['?', '#', '\\'])
        || value.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    (url.host().is_some() && url.username().is_empty() && url.password().is_none()).then_some(url)
}

/// The offer page of The First Turn, once its sources agree.
pub(crate) struct FirstTurnOffer {
    pub title: String,
    pub description: String,
    pub copy: String,
    /// The merchant's checkout; none while buying is paused.
    pub checkout: Option<url::Url>,
}

/// The offer page's copy.
pub(crate) const FIRST_TURN_COPY: &str = "site/copy/first-turn.md";

/// What the offer's copy writes where its checkout link leads. The render
/// puts `first_turn.checkout` in its place, so the address is set once.
pub(crate) const CHECKOUT_LINK: &str = "/first-turn/checkout";

/// Whether `link` and `checkout` lead to the same place at a merchant, by
/// host and path, so that another scheme or a query is still the checkout.
pub(crate) fn same_destination(link: &str, checkout: &url::Url) -> bool {
    url::Url::parse(link).is_ok_and(|url| place(&url) == place(checkout))
}

/// An address's host and path, without a dot that ends the one or a slash
/// that ends the other, which leave them the same place.
fn place(url: &url::Url) -> (Option<&str>, &str) {
    (
        url.host_str().map(|host| host.trim_end_matches('.')),
        url.path().trim_end_matches('/'),
    )
}

/// How many of the Approaches copy's `links` lead to the page at `page`.
fn links_to_page(links: &[String], origin: &str, page: &str) -> usize {
    let bare = page.trim_end_matches('/');
    links
        .iter()
        .filter(|address| {
            let path = address.strip_prefix(origin).unwrap_or(address);
            path.split(['?', '#']).next().is_some_and(|path| {
                path.strip_prefix(bare)
                    .is_some_and(|rest| matches!(rest, "" | "/" | "/index.md"))
            })
        })
        .count()
}

fn first_turn_offer(
    root: &Path,
    settings: &source::Settings,
    problems: &mut Vec<String>,
) -> Option<FirstTurnOffer> {
    const COPY: &str = FIRST_TURN_COPY;
    const APPROACHES: &str = "site/copy/approaches.md";
    let (offer, copy) = match (
        &settings.first_turn,
        fs::read_to_string(root.join(COPY)).ok(),
    ) {
        (Some(offer), Some(copy)) => (offer, copy),
        (None, None) => return None,
        _ => {
            problems.push(format!(
                "site/site.toml: [first_turn] and {COPY} come together"
            ));
            return None;
        }
    };
    let approaches = fs::read_to_string(root.join(APPROACHES))
        .map_or_else(|_| Vec::new(), |text| markdown::links(&text));
    if links_to_page(&approaches, &settings.origin, render::FIRST_TURN) != 1 {
        problems.push(format!("{APPROACHES}: link to The First Turn once"));
    }
    let checkout = offer.checkout.as_deref().and_then(|value| {
        let checkout = public_link(value);
        if checkout.is_none() {
            problems.push("site/site.toml: first_turn.checkout must be a public HTTPS address without credentials, a query, or a fragment".to_owned());
        }
        checkout
    });
    let mut placed = false;
    for link in markdown::links(&copy) {
        if link == CHECKOUT_LINK {
            placed = true;
        } else if !(link.starts_with('/') && !link.starts_with("//")
            || link.starts_with('#')
            || link.starts_with("mailto:"))
        {
            problems.push(format!(
                "{COPY}: link within the site by path, not {link}; the checkout is set in site/site.toml and written {CHECKOUT_LINK}"
            ));
        }
    }
    if offer.checkout.is_some() && !placed {
        problems.push(format!(
            "{COPY}: an open checkout needs a link to {CHECKOUT_LINK}"
        ));
    }
    // Approaches keeps no link of its own to the merchant, at this checkout's
    // address or at one it has replaced.
    if let Some(checkout) = &checkout
        && approaches
            .iter()
            .any(|link| url::Url::parse(link).is_ok_and(|url| url.host() == checkout.host()))
    {
        problems.push(format!(
            "{APPROACHES}: a link to the merchant belongs on The First Turn's page"
        ));
    }
    Some(FirstTurnOffer {
        title: offer.title.clone(),
        description: offer.description.clone(),
        copy,
        checkout,
    })
}

/// Whether `path` is under the origin, beginning with one `/`, ending in
/// none, holding no `..`, `?`, `#`, or `:`, and beginning with no directory
/// or file the render writes at the top.
fn hosted_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    !rest.is_empty()
        && !rest.starts_with('/')
        && !path.ends_with('/')
        && !path.contains("..")
        && !path.contains(['?', '#', ':', '%', '\\'])
        && rest
            .split('/')
            .all(|segment| !segment.is_empty() && segment != ".")
        && !written_at_top(rest.split('/').next().unwrap_or(""))
}

/// Whether `uri` serves as a `security.txt` contact (RFC 9116): a
/// `mailto:` URI with one address, or an https URL, either free of white
/// space and control characters, which would break the file's lines.
fn security_contact(uri: &str) -> bool {
    if uri.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    match uri.strip_prefix("mailto:") {
        Some(address) => address.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains(['@', '?', '#', '/', ','])
        }),
        None => https(uri),
    }
}

/// Whether rendered HTML shows any verse: any character outside its tags
/// that is not white space.
fn shows_verse(html: &str) -> bool {
    let mut inside = false;
    html.chars().any(|c| match c {
        '<' => {
            inside = true;
            false
        }
        '>' => {
            inside = false;
            false
        }
        _ => !inside && !c.is_whitespace(),
    })
}

/// What an entry's song and its lyrics must hold: the table's fields, and
/// the lyrics beside a `[song]` alone and never empty.
fn song(at: &str, entry: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(lyrics) = &entry.lyrics {
        if entry.facts.song.is_none() {
            out.push(format!(
                "{at}/{}: lyrics stand beside a [song] in entry.toml, and this entry has none",
                source::LYRICS
            ));
        }
        // Words and a wordless vocalise both give verse. A blank file, or
        // one holding only what Markdown does not show, would set an empty
        // Lyrics section.
        match markdown::render(lyrics) {
            Ok(html) => {
                if !shows_verse(&html) {
                    out.push(format!(
                        "{at}/{}: holds no verse; lyrics give words or a wordless vocalise",
                        source::LYRICS
                    ));
                }
            }
            Err(e) => out.push(format!("{at}/{}: {e}", source::LYRICS)),
        }
    }
    if let Some(song) = &entry.facts.song {
        if song.title.trim().is_empty() {
            out.push(format!("{at}: a song's title is not empty"));
        }
        if song.title.contains(['\n', '\r']) {
            out.push(format!("{at}: a song's title is one line"));
        }
        if song
            .credit
            .as_ref()
            .is_some_and(|c| c.contains(['\n', '\r']))
        {
            out.push(format!("{at}: a song's credit is one line"));
        }
        let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
        if song.sha256.len() != 64 || !song.sha256.chars().all(hex) {
            out.push(format!(
                "{at}: a song's sha256 is 64 lowercase hex digits, the SHA-256 of its file"
            ));
        }
        if song.bytes == 0 || song.bytes > CEILING {
            out.push(format!(
                "{at}: a song's bytes are its file's size, above nothing and at most 20 MiB"
            ));
        }
    }
    out
}

/// Every audio file under `entries/`, by its extension or by its start,
/// that the repository must not keep.
fn audio_kept(root: &Path) -> Vec<String> {
    const EXTENSIONS: [&str; 10] = [
        "mp3", "m4a", "aac", "ogg", "oga", "opus", "flac", "wav", "aif", "aiff",
    ];
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) {
        let Ok(items) = fs::read_dir(dir) else {
            return;
        };
        let mut items: Vec<_> = items.flatten().collect();
        items.sort_by_key(fs::DirEntry::file_name);
        for item in items {
            let name = item.file_name().to_string_lossy().into_owned();
            let rel = format!("{rel}/{name}");
            let Ok(kind) = item.file_type() else {
                continue;
            };
            if kind.is_dir() {
                walk(&item.path(), &rel, out);
            } else if kind.is_file() && is_audio(&item.path(), &name) {
                out.push(format!(
                    "{rel}: audio is never kept in the repository; a song's file is placed on WeForge's own server and named in entry.toml by its hash"
                ));
            }
        }
    }
    fn is_audio(path: &Path, name: &str) -> bool {
        let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        if extension.is_some_and(|e| EXTENSIONS.contains(&e.as_str())) {
            return true;
        }
        let mut start = [0u8; 3];
        let read = fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut start));
        // An ID3 tag, or an MPEG audio frame's eleven set sync bits.
        read.is_ok_and(|n| {
            (n == 3 && &start == b"ID3") || (n >= 2 && start[0] == 0xff && start[1] & 0xe0 == 0xe0)
        })
    }
    let mut out = Vec::new();
    walk(&root.join("entries"), "entries", &mut out);
    out
}

/// Whether `url` is an `https` address a page can link to: the scheme, a
/// host, and no space, control character, quote or angle bracket.
pub(crate) fn https(url: &str) -> bool {
    url.strip_prefix("https://").is_some_and(|rest| {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
            && !rest.chars().any(|c| {
                c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\')
            })
    })
}

/// The longest a tag's value may be, in characters: a few words.
const VALUE_LENGTH: usize = 40;

/// Whether `value` is lowercase words joined by hyphens: lowercase letters
/// and digits, with single hyphens between the words alone.
fn value_plain(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .chars()
            .all(|c| c == '-' || c.is_numeric() || c.is_lowercase())
        && !source::anchor(value).is_empty()
}

/// `words` as a phrase: `a, b or c`, under `last` as its final joining word.
fn listed(words: &[&str], last: &str) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., end] => format!("{} {last} {end}", rest.join(", ")),
    }
}

/// An entry's tags are each a facet and a value, as `condition:rumination`:
/// the facet one of the five, the value lowercase words joined by hyphens,
/// an element's from its closed set, and none listed twice. No tag says
/// what force a working works by. Each tag has a page of its own,
/// `/tags/<facet>/<value>/`: two tags that share one are one tag written two
/// ways.
fn tags(at: &str, tags: &[String], pages: &mut BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for tag in tags {
        let Some((key, value)) = source::halves(tag) else {
            problems.push(format!(
                "{at}: the tag {tag:?} is not a facet and a value, as condition:rumination"
            ));
            continue;
        };
        if FORCE_KEYS.contains(&key) {
            problems.push(format!(
                "{at}: the tag {tag:?}: the force a working works by is not tagged"
            ));
            continue;
        }
        let Some((facet, _)) = source::faceted(tag) else {
            let keys: Vec<&str> = source::FACETS.iter().map(|f| f.key).collect();
            problems.push(format!(
                "{at}: the tag {tag:?}: {key} is not a facet; the facets are {}",
                listed(&keys, "and")
            ));
            continue;
        };
        if !value_plain(value) {
            problems.push(format!(
                "{at}: the tag {tag:?}: its value is not lowercase words joined by hyphens"
            ));
            continue;
        }
        if value.chars().count() > VALUE_LENGTH {
            problems.push(format!(
                "{at}: the tag {tag:?}: its value is longer than {VALUE_LENGTH} characters"
            ));
        }
        if let Some(values) = facet.closed
            && !values.contains(&value)
        {
            let article = if facet.key.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            };
            problems.push(format!(
                "{at}: the tag {tag:?}: {article} {} is {}",
                facet.key,
                listed(values, "or")
            ));
            continue;
        }
        if !seen.insert(tag.as_str()) {
            problems.push(format!("{at}: the tag {tag:?} is listed twice"));
            continue;
        }
        let page = format!("/tags/{}/{}/", facet.key, source::anchor(value));
        match pages.get(&page) {
            Some(first) if first != tag => problems.push(format!(
                "{at}: the tag {tag:?} has the page {page}, which is the tag {first:?}'s"
            )),
            Some(_) => {}
            None => {
                pages.insert(page, tag.clone());
            }
        }
    }
    problems
}

/// The facets that would say what force a working works by, which the Wheel
/// states of no working (ADR 0035, amended 2026-12-26). A tag under any is
/// refused.
const FORCE_KEYS: [&str; 3] = ["direction", "strand", "track"];

/// The table of the words shown otherwise than written holds only what the
/// tags use: each key one word of a tag's value in use, as written, or a
/// whole value in use, and each form shown a line of text that is not the
/// key as a page would show it without the line.
fn shown(words: &Words, entries: &[(Entry, Option<Face>)]) -> Vec<String> {
    let values: BTreeSet<&str> = entries
        .iter()
        .flat_map(|(e, _)| &e.facts.tags)
        .filter_map(|t| source::faceted(t))
        .map(|(_, value)| value)
        .collect();
    let used: BTreeSet<&str> = values.iter().flat_map(|v| v.split('-')).collect();
    let mut problems = Vec::new();
    for (word, form) in &words.0 {
        let at = format!("site/tags.toml: shown.{word}");
        if !value_plain(word) {
            problems.push(format!(
                "{at}: a key is one word of a tag's value, in lowercase letters and digits"
            ));
        } else if word.contains('-') && !values.contains(word.as_str()) {
            problems.push(format!("{at}: no tag in use holds the value {word}"));
        } else if !word.contains('-') && !used.contains(word.as_str()) {
            problems.push(format!("{at}: no tag in use holds the word {word}"));
        }
        if form.is_empty() || form != form.trim() || form.chars().any(char::is_control) {
            problems.push(format!(
                "{at}: the form shown is not empty, does not begin or end with a space, and holds no control character"
            ));
        } else if form == word && !word.contains('-') {
            problems.push(format!(
                "{at}: the form shown is the word as written, which needs no line"
            ));
        }
    }
    problems
}

/// `YYYY-MM-DD` of a TOML date with no time.
#[must_use]
pub fn date(value: &toml::value::Datetime) -> Option<String> {
    match (value.date, value.time, value.offset) {
        (Some(d), None, None) => Some(format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)),
        _ => None,
    }
}

/// Refuses, at `at`, a day of publication or of correction that is no date
/// alone, and a correction before the publication.
pub(crate) fn days(
    at: &str,
    published: &toml::value::Datetime,
    corrected: Option<&toml::value::Datetime>,
    problems: &mut Vec<String>,
) {
    let published = date(published);
    if published.is_none() {
        problems.push(format!("{at}: published must be a date alone"));
    }
    if let Some(corrected) = corrected {
        match (date(corrected), published) {
            (None, _) => problems.push(format!("{at}: corrected must be a date alone")),
            (Some(c), Some(p)) if c < p => {
                problems.push(format!("{at}: corrected is before published"));
            }
            _ => {}
        }
    }
}

/// The Escape Wheel holds the prayer of each entry whose face's code is kept,
/// in entry order, and nothing else.
fn wheel(root: &Path, entries: &[(Entry, Option<Face>)]) -> Vec<String> {
    let entries: Vec<(&Entry, &Face)> = entries
        .iter()
        .filter_map(|(e, f)| f.as_ref().map(|f| (e, f)))
        .collect();
    let mut problems = Vec::new();
    let prayers = match source::wheel(root) {
        Ok(p) => p,
        Err(mut p) => {
            problems.append(&mut p);
            return problems;
        }
    };
    let expected: Vec<Prayer> = entries
        .iter()
        .map(|(e, f)| Prayer {
            hash: f.hash.clone(),
            name: e.facts.name.clone(),
        })
        .collect();
    if prayers != expected {
        let want: Vec<String> = expected
            .iter()
            .map(|p| format!("{}  {}", p.hash, p.name))
            .collect();
        problems.push(format!(
            "wheel/manifest: it must list each entry's prayer in the Wheel's order, under the entry's name: {}",
            if want.is_empty() { "none".to_owned() } else { want.join(" | ") }
        ));
    }
    let listed: BTreeSet<String> = prayers.iter().map(|p| format!("{}.xml", p.hash)).collect();
    let dir = root.join("wheel");
    match source::listing(&dir) {
        Ok(files) => {
            for (name, path) in files {
                if name.starts_with('.') || path.is_dir() || name == "manifest" {
                    continue;
                }
                if !listed.contains(&name) {
                    problems.push(format!("wheel/{name}: the manifest does not list it"));
                }
            }
        }
        Err(e) => problems.push(e),
    }
    for (_, face) in &entries {
        let name = format!("{}.xml", face.hash);
        match fs::read(dir.join(&name)) {
            Ok(bytes) if bytes == face.xml => {}
            Ok(_) => problems.push(format!(
                "wheel/{name}: not byte for byte faces/{}/face/{}",
                face.name, face.watchface
            )),
            Err(_) => problems.push(format!(
                "wheel/{name}: missing; it is the prayer of faces/{}",
                face.name
            )),
        }
    }
    problems
}

/// Whether `text` is a name or a line a page can hold: not empty, not
/// beginning or ending with a space, and with no control character.
pub(crate) fn plain(text: &str) -> bool {
    !text.is_empty() && text == text.trim() && !text.chars().any(char::is_control)
}

/// The parts' fields and text, and the Wheel's places: a station lists each
/// face by its plain name, no face is listed twice in the Wheel, and the
/// lists and the entries agree one to one: every listed face has an entry,
/// and every entry's face is listed by exactly one station. A station's slug
/// is its address, so it is one station's in the whole Wheel.
fn places(parts: &[Part], apart: Option<&Apart>, entries: &[(Entry, Option<Face>)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut slugs = BTreeSet::new();
    let mut faces = BTreeSet::new();
    let mut stations = BTreeSet::new();
    let seqs = source::station_seqs(parts);
    for part in parts {
        let at = format!("site/wheel/{}.toml", part.stem);
        for (slug, page) in [
            ("stations", "the station index"),
            ("thread", "the Thread"),
            ("first-sequence", "the first sequence"),
        ] {
            if part.slug == slug {
                problems.push(format!("{at}: /wheel/{slug}/ is {page}"));
            }
        }
        if !slugs.insert(part.slug.as_str()) {
            problems.push(format!("{at}: another part is named {}", part.slug));
        }
        let f = &part.facts;
        for (field, value) in [
            ("label", Some(&f.label)),
            ("name", Some(&f.name)),
            ("theme", Some(&f.theme)),
            ("line", f.line.as_ref()),
            ("element", f.element.as_ref()),
            ("hour", f.hour.as_ref()),
        ] {
            if value.is_some_and(|v| !plain(v)) {
                problems.push(format!(
                    "{at}: its {field} is empty, begins or ends with a space, or holds a control character"
                ));
            }
        }
        if let Err(e) = markdown::render(&part.telling) {
            problems.push(format!("site/wheel/{}.md: {e}", part.stem));
        }
        // A part's page anchors each pass by its name and each station by
        // its slug, so that an entry and the map can link to the exact place.
        let mut anchors = BTreeSet::from(["main".to_owned()]);
        let mut anchored = |name: &str, anchor: String, problems: &mut Vec<String>| {
            if anchor.is_empty() || !anchors.insert(anchor.clone()) {
                problems.push(format!(
                    "{at}: {name}'s anchor, {anchor}, is another's on its page"
                ));
            }
        };
        for pass in &f.passes {
            anchored(&pass.name, pass.anchor(), &mut problems);
            for station in &pass.stations {
                let slug = station.slug();
                if slug.is_empty() || source::anchor(&slug) != slug {
                    problems.push(format!(
                        "{at}: {}'s slug, {slug:?}, is not a slug's plain form, as {:?}",
                        station.name,
                        source::anchor(&slug)
                    ));
                } else if ["main", "index"].contains(&slug.as_str()) {
                    problems.push(format!(
                        "{at}: {}'s slug, {slug}, is kept for the page itself",
                        station.name
                    ));
                } else if !stations.insert(slug.clone()) {
                    problems.push(format!(
                        "{at}: {}'s slug, {slug}, is another station's; a station whose name another bears takes a slug of its own",
                        station.name
                    ));
                } else {
                    anchored(&station.name, slug, &mut problems);
                }
            }
        }
        // A seed stands on its part's page under its name's anchor.
        for seed in &f.seeds {
            if !plain(&seed.name) {
                problems.push(format!("{at}: a seed's name {:?} is not plain", seed.name));
            }
            if seed.line.as_deref().is_some_and(|l| !plain(l)) {
                problems.push(format!("{at}: {}'s line is not plain", seed.name));
            }
            if let Some(source) = &seed.source
                && (seed.line.is_none()
                    || !plain(&source.cite)
                    || source.cite.contains(['[', ']', '\\'])
                    || !https(&source.url))
            {
                problems.push(format!(
                    "{at}: {}'s source needs a plain citation, an HTTPS link, and a seed line",
                    seed.name
                ));
            }
            anchored(&seed.name, source::anchor(&seed.name), &mut problems);
        }
        for pass in &f.passes {
            passed(&at, pass, &mut problems);
            for station in &pass.stations {
                told(&at, station, seqs[&station.slug()], &mut problems);
                for face in &station.faces {
                    if !faces.insert(face.as_str()) {
                        problems.push(format!(
                            "{at}: {} lists {face}, which is listed already; a face is cast at one station, once",
                            station.name
                        ));
                    }
                    if !face_name(face) {
                        problems.push(format!(
                            "{at}: {} lists {face}, which is not a face's plain name",
                            station.name
                        ));
                    } else if !entries.iter().any(|(e, _)| e.face() == Some(face.as_str())) {
                        problems.push(format!(
                            "{at}: {} lists {face}, which has no entry in entries/; a station lists a face in the change that publishes its entry",
                            station.name
                        ));
                    }
                }
                // A station's faces stand in the order they were cast.
                let cast: Vec<u32> = station
                    .faces
                    .iter()
                    .filter_map(|face| {
                        entries
                            .iter()
                            .find(|(e, _)| e.face() == Some(face.as_str()))
                    })
                    .map(|(e, _)| e.facts.thread)
                    .collect();
                if !cast.is_sorted() {
                    problems.push(format!(
                        "{at}: {} lists its faces out of the order they were cast, which their threads give: {}",
                        station.name,
                        cast.iter()
                            .map(|k| format!("#{k}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
        }
    }
    problems.extend(
        apart
            .iter()
            .flat_map(|a| apart_named(a, entries, &stations, &mut faces)),
    );
    for (entry, _) in entries {
        if let Some(face) = entry.face()
            && !faces.contains(face)
        {
            problems.push(format!(
                "entries/{}: neither a station nor apart.toml in site/wheel/ names its face, {face}",
                entry.slug
            ));
        }
    }
    problems
}

/// The sections a working that answers holds: its song's making and its
/// Field notes. Its function, synthesis and formulation are said on the
/// page of the face it answers.
const ANSWERING_SECTIONS: [&str; 2] = ["crafting.md", "field-notes.md"];

/// What each working that answers must hold: a face that another entry
/// published without a song, that no other working answers; its song, under
/// whose title it goes by its own directory; and a place in the Thread, and
/// a day, no earlier than its face's. That no station and no record of
/// `apart.toml` names it follows from their naming faces alone. Gives, by the
/// face answered, what that face's entry gives the working.
fn answering(
    root: &Path,
    entries: &[(Entry, Option<Face>)],
    problems: &mut Vec<String>,
) -> BTreeMap<String, Answered> {
    let mut answered = BTreeMap::new();
    for (entry, _) in entries {
        let Kind::Answers(face) = &entry.facts.kind else {
            continue;
        };
        let at = format!("entries/{}", entry.slug);
        let f = &entry.facts;
        for (file, label) in source::SECTIONS {
            if !ANSWERING_SECTIONS.contains(&file)
                && entry.sections.iter().any(|(l, _)| *l == label)
            {
                problems.push(format!(
                    "{at}/{file}: a working that answers holds no such section"
                ));
            }
        }
        match &f.song {
            None => problems.push(format!("{at}: it answers a face, so it holds its [song]")),
            Some(song) if song.title != f.name => problems.push(format!(
                "{at}: its name {:?} is not its song's title, {:?}",
                f.name, song.title
            )),
            Some(_) => {}
        }
        let name = source::directory_name(&f.name);
        if root.join("faces").join(&name).is_dir() {
            problems.push(format!(
                "{at}: {name} is a face's directory, and a working that answers has a name of its own"
            ));
        }
        let Some((closed, drawn)) = entries
            .iter()
            .find(|(e, _)| e.face() == Some(face.as_str()))
        else {
            problems.push(format!("{at}: answers {face}, which no entry has"));
            continue;
        };
        if closed.facts.song.is_some() {
            problems.push(format!(
                "{at}: answers {face}, whose entry has its own song"
            ));
        }
        if f.thread < closed.facts.thread {
            problems.push(format!(
                "{at}: its thread is {}, before #{}, the working it answers",
                f.thread, closed.facts.thread
            ));
        }
        if let (Some(day), Some(first)) = (date(&f.published), date(&closed.facts.published))
            && day < first
        {
            problems.push(format!(
                "{at}: published before the entry it answers, {}",
                closed.slug
            ));
        }
        let given = Answered {
            slug: closed.slug.clone(),
            name: closed.facts.name.clone(),
            statement: closed.statement().map(str::to_owned),
            face: drawn.clone(),
        };
        if answered.insert(face.clone(), given).is_some() {
            problems.push(format!(
                "{at}: {face} is answered already; a face is answered by one song"
            ));
        }
    }
    answered
}

/// Whether `text` holds a word: at least one letter or digit.
fn worded(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

/// The faces of `apart.toml`: each named once in the whole Wheel, by a
/// plain name that has an entry, with its line plain and its heading, line,
/// text, and note each holding a word, the text and the note Markdown a page
/// can hold.
fn apart_named<'a>(
    apart: &'a Apart,
    entries: &[(Entry, Option<Face>)],
    stations: &BTreeSet<String>,
    faces: &mut BTreeSet<&'a str>,
) -> Vec<String> {
    let at = format!("site/wheel/{}", source::APART);
    let mut problems = Vec::new();
    if apart.faces.is_empty() {
        return problems;
    }
    match apart.heading.as_deref() {
        None => problems.push(format!("{at}: it holds a heading whenever it lists a face")),
        Some(h) if !plain(h) || !worded(h) => {
            problems.push(format!("{at}: its heading is not plain, or holds no word"))
        }
        Some(_) => {}
    }
    for face in &apart.faces {
        let name = &face.face;
        if !faces.insert(name.as_str()) {
            problems.push(format!(
                "{at}: {name}, which is listed already, is named again; a face is named once in the whole Wheel"
            ));
        }
        if !face_name(name) {
            problems.push(format!("{at}: {name} is not a face's plain name"));
        } else if !entries.iter().any(|(e, _)| e.face() == Some(name.as_str())) {
            problems.push(format!(
                "{at}: {name} has no entry in entries/; the file names a face in the change that publishes its entry"
            ));
        }
        if !stations.contains(&face.cast_at) {
            problems.push(format!(
                "{at}: {name} was cast at {:?}, and no station has that slug",
                face.cast_at
            ));
        }
        if !plain(&face.line) || !worded(&face.line) {
            problems.push(format!(
                "{at}: {name}'s line is not plain, or holds no word"
            ));
        }
        for (field, text) in [("text", &face.text), ("note", &face.note)] {
            if !worded(text) {
                problems.push(format!("{at}: {name}'s {field} holds no word"));
            } else if let Err(e) = markdown::render(text) {
                problems.push(format!("{at}: {name}'s {field}: {e}"));
            }
        }
    }
    problems
}

/// The layers' heading, lines and text: each plain, and the text Markdown a
/// page can hold.
fn layered(layers: &Layers) -> Vec<String> {
    let at = format!("site/wheel/{}", source::LAYERS);
    let mut problems = Vec::new();
    if !plain(&layers.title) {
        problems.push(format!("{at}: its title is not plain"));
    }
    if layers.pending.as_deref().is_some_and(|p| !plain(p)) {
        problems.push(format!("{at}: its pending line is not plain"));
    }
    if let Some(text) = &layers.text
        && let Err(e) = markdown::render(text)
    {
        problems.push(format!("{at}: its text: {e}"));
    }
    for layer in &layers.layers {
        if !plain(&layer.name) || !plain(&layer.line) {
            problems.push(format!(
                "{at}: a layer's name and line are plain: {:?}",
                layer.name
            ));
        }
    }
    problems
}

/// A pass's name, lines and sign.
fn passed(at: &str, pass: &Pass, problems: &mut Vec<String>) {
    let at = format!("{at}: pass {:?}", pass.name);
    for (field, value) in [
        ("name", Some(&pass.name)),
        ("tradition", pass.tradition.as_ref()),
    ] {
        if value.is_some_and(|value| !plain(value)) {
            problems.push(format!("{at}: its {field} is not plain"));
        }
    }
    if let Some(text) = &pass.text
        && let Err(e) = markdown::render(text)
    {
        problems.push(format!("{at}: its text: {e}"));
    }
    signed(&at, pass.sign.as_deref(), problems);
}

/// A sign is plain, and names its station once at most.
fn signed(at: &str, sign: Option<&str>, problems: &mut Vec<String>) {
    if let Some(sign) = sign
        && (!plain(sign) || sign.matches("{}").count() > 1)
    {
        problems.push(format!(
            "{at}: a sign {sign:?} is not plain, or names the station more than once"
        ));
    }
}

/// A station's name, lines, sign and account. `seq` is its number.
fn told(at: &str, station: &Station, seq: u32, problems: &mut Vec<String>) {
    if !plain(&station.name) {
        problems.push(format!(
            "{at}: a station's name {:?} is not plain",
            station.name
        ));
    }
    signed(
        &format!("{at}: {}", station.name),
        station.sign.as_deref(),
        problems,
    );
    for (field, words) in [("line", &station.line), ("caption", &station.caption)] {
        if words.as_deref().is_some_and(|words| !plain(words)) {
            problems.push(format!("{at}: {}'s {field} is not plain", station.name));
        }
    }
    let Some(text) = &station.text else {
        return;
    };
    if text.trim().is_empty() || (station.caption.is_none() && station.line.is_none()) {
        problems.push(format!(
            "{at}: {} needs a caption or line, and a nonempty account for its page",
            station.name
        ));
    }
    if let Err(e) = markdown::render(text) {
        problems.push(format!("{at}: {}'s account: {e}", station.name));
    }
    let body = match station.primer() {
        Some((place, rest)) => {
            let own = format!("*№ {seq} · ");
            if !place.starts_with(&own) || place.contains('\n') {
                problems.push(format!(
                    "{at}: {}'s text gives its place as {place}; under its title it is one line that opens with {own}, with a blank line after it",
                    station.name
                ));
            }
            // An address cannot be taken back once it is published.
            for (_, heading) in markdown::headings(rest) {
                let address = source::harmonic_anchor(&heading);
                if !is_address(&address) {
                    problems.push(format!(
                        "{at}: {}'s section {heading} would stand at #{address}; an address opens with a letter and holds only a to z, digits, and hyphens, and a harmonic's heading is written 1 · Name",
                        station.name
                    ));
                }
            }
            let read = markdown::addressed(rest);
            for (place, address) in source::wishes(&read).into_iter().flatten() {
                // A wish that ran on would lose its later words from its
                // address.
                let below = read.text[place..].lines().nth(1).unwrap_or_default();
                if !below.trim_matches(['>', ' ', '\t']).is_empty() {
                    problems.push(format!(
                        "{at}: {}'s wish at #{address} is one line, and what follows it, {below}, comes after a blank line",
                        station.name
                    ));
                }
                if !is_address(&address) {
                    problems.push(format!(
                        "{at}: a wish of {}'s would stand at #{address}; an address opens with a letter and holds only a to z, digits, and hyphens",
                        station.name
                    ));
                }
            }
            rest
        }
        None => text,
    };
    if markdown::headings(body)
        .iter()
        .any(|(level, _)| *level == 1)
    {
        problems.push(format!(
            "{at}: a level-1 heading in {}'s text; only its name, on the first line with a blank line after it, is the page's title",
            station.name
        ));
    }
}

/// Whether `address` may be published: it opens with a letter and holds
/// plain letters, digits, and hyphens alone.
fn is_address(address: &str) -> bool {
    address.starts_with(|c: char| c.is_ascii_lowercase())
        && address
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Each address a station's text keeps: a line of its own in a primer, over
/// a heading or a paragraph, and no other id on the station's page.
fn kept_addresses(parts: &[Part], insights: &Insights, problems: &mut Vec<String>) {
    for part in parts {
        for station in part.stations() {
            let Some(text) = &station.text else {
                continue;
            };
            let at = format!("site/wheel/{}.toml: {}", part.stem, station.name);
            let read = markdown::addressed(text);
            if text.matches("{#").count() != read.kept.len()
                || (!read.kept.is_empty() && station.primer().is_none())
            {
                problems.push(format!(
                    "{at}: a kept address is a line of its own, {{#the-address}}, in a primer, and the line it stands over is not indented"
                ));
            }
            // The ids the page holds without them: the site's own, each
            // wish's, each other section's, and each insight's that stands
            // here. The site's list of workings leaves its id to a text that
            // takes it.
            let wishes = source::wishes(&read);
            let mut taken = BTreeSet::from(["main".to_owned()]);
            taken.extend(wishes.iter().flatten().map(|(_, id)| id.clone()));
            taken.extend(
                read.headings
                    .iter()
                    .zip(source::sections(&read, &wishes))
                    .filter(|(heading, _)| heading.kept.is_none())
                    .map(|(_, address)| address),
            );
            let home = Home::Station(station.slug());
            taken.extend(
                insights
                    .iter()
                    .filter(|insight| insight.home == home)
                    .map(|insight| insight.id.clone()),
            );
            for kept in read.kept {
                let address = kept.address;
                if !is_address(&address) || !kept.leads {
                    problems.push(format!(
                        "{at}: the kept address #{address} opens with a letter, holds only a to z, digits, and hyphens, and stands over a heading or a paragraph"
                    ));
                } else if !taken.insert(address.clone()) {
                    problems.push(format!(
                        "{at}: the kept address #{address} is another id on its page"
                    ));
                }
            }
        }
    }
}

/// The Thread: each entry's number in it is from 1 and its own. A number
/// between them that no entry has is a working still unpublished, or one that
/// never will be, and is said and not refused.
fn thread(
    entries: &[(Entry, Option<Face>)],
    first_sequence: bool,
    problems: &mut Vec<String>,
) -> Option<String> {
    let mut taken: BTreeMap<u32, &str> = BTreeMap::new();
    for (entry, _) in entries {
        let k = entry.facts.thread;
        if k == 0 {
            problems.push(format!(
                "entries/{}: its thread is 0, and the Thread counts from 1",
                entry.slug
            ));
        } else if let Some(first) = taken.insert(k, &entry.slug) {
            problems.push(format!(
                "entries/{}: its thread, {k}, is {first}'s; no two workings share a number",
                entry.slug
            ));
        }
    }
    if first_sequence {
        let missing: Vec<_> = (1..=FIRST_SEQUENCE_END)
            .filter(|number| !taken.contains_key(number))
            .map(|number| format!("#{number}"))
            .collect();
        if !missing.is_empty() {
            problems.push(format!(
                "entries: the first sequence is missing {} of the Thread",
                missing.join(", ")
            ));
        }
    }
    let last = taken.keys().next_back().copied()?;
    let missing: Vec<String> = (1..last)
        .filter(|k| !taken.contains_key(k))
        .map(|k| format!("#{k}"))
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "entries: no published working is {} of the Thread",
            missing.join(", ")
        )
    })
}

/// What an old address may lead to.
fn live<'a>(parts: &'a [Part], entries: &'a [(Entry, Option<Face>)]) -> Live<'a> {
    Live {
        entries: entries.iter().map(|(e, _)| e.slug.as_str()).collect(),
        stations: parts
            .iter()
            .flat_map(Part::stations)
            .filter(|station| station.text.is_some())
            .map(Station::slug)
            .collect(),
        ids: parts
            .iter()
            .map(|part| {
                let passes = part.facts.passes.iter().map(Pass::anchor);
                let seeds = part.facts.seeds.iter().map(|s| source::anchor(&s.name));
                let ids = passes
                    .chain(part.stations().map(Station::slug))
                    .chain(seeds)
                    .chain(["main".to_owned()])
                    .collect();
                (part.slug.as_str(), ids)
            })
            .collect(),
        passes: parts
            .iter()
            .map(|part| {
                let passes = part.facts.passes.iter().map(Pass::anchor).collect();
                (part.slug.as_str(), passes)
            })
            .collect(),
    }
}

/// The glossary's terms, anchors and forms are each unique, every term has a
/// form, and every definition is text alone.
fn glossary(
    terms: &[Term],
    readings: &[String],
    ignored_lineages: &BTreeSet<String>,
    lenses: Option<&Lenses>,
) -> Vec<String> {
    let at = "site/glossary.toml";
    let mut problems = Vec::new();
    let (mut names, mut anchors, mut forms) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for term in terms {
        if let Some(lineage) = term.lineage.as_deref()
            && ignored_lineages.contains(lineage)
        {
            problems.push(format!(
                "{at}: {} has lineage {lineage}, which site/glossary.ignore excludes",
                term.name
            ));
        }
        if !plain(&term.name) {
            problems.push(format!("{at}: a term's name {:?} is not plain", term.name));
        }
        if !names.insert(term.name.as_str()) {
            problems.push(format!("{at}: the term {} appears twice", term.name));
        } else if !anchors.insert(term.anchor()) {
            problems.push(format!(
                "{at}: {}'s anchor {} is another term's",
                term.name,
                term.anchor()
            ));
        }
        if term.forms.is_empty() {
            problems.push(format!("{at}: {} has no form", term.name));
        }
        for form in &term.forms {
            if !plain(form) {
                problems.push(format!("{at}: {}'s form {form:?} is not plain", term.name));
            } else if !forms.insert(form.as_str()) {
                problems.push(format!("{at}: the form {form} belongs to two terms"));
            }
        }
        if let Err(e) = markdown::render(&term.definition) {
            problems.push(format!("{at}: {}: {e}", term.name));
        }
        problems.extend(
            glossary::normal(term)
                .into_iter()
                .map(|p| format!("{at}: {p}")),
        );
        problems.extend(
            glossary::rules(term, readings, lenses)
                .into_iter()
                .map(|p| format!("{at}: {p}")),
        );
    }
    problems
}

/// The lens vocabulary of the tree at `root` and the problems with it, as
/// `site check` and `site seal` both read it. `None` where the file cannot be
/// read.
#[must_use]
pub fn vocabulary(root: &Path) -> (Option<Lenses>, Vec<String>) {
    let written = match source::lenses(root) {
        Ok(written) => written,
        Err(e) => return (None, vec![e]),
    };
    let at = source::LENSES;
    let mut problems = Vec::new();
    let mut lenses = Lenses::new();
    for lens in written {
        let id = &lens.id;
        if !value_plain(id) {
            problems.push(format!(
                "{at}: the id {id:?} is not lowercase words joined by hyphens"
            ));
        } else if id.chars().count() > VALUE_LENGTH {
            problems.push(format!(
                "{at}: the id {id:?} is longer than {VALUE_LENGTH} characters"
            ));
        }
        if !lens.own {
            problems.push(format!("{at}: {id}: own is true"));
        }
        destination::validate(
            &format!("{at}: {id}: line"),
            &lens.line,
            None,
            &mut problems,
        );
        if lenses.contains_key(id) {
            problems.push(format!("{at}: the lens {id} appears twice"));
        } else {
            lenses.insert(id.clone(), lens);
        }
    }
    (Some(lenses), problems)
}

/// A problem for each lens that no sealed term grounds (ADR 0033).
fn uncarried(lenses: &Lenses, terms: &[Term]) -> Vec<String> {
    lenses
        .keys()
        .filter(|id| {
            !terms.iter().any(|term| {
                term.own != Some(true)
                    && !term.sources.is_empty()
                    && term.claim.iter().any(|claim| claim.lenses.contains(id))
            })
        })
        .map(|id| {
            format!(
                "{}: {id} is carried by no claim of a sourced term",
                source::LENSES
            )
        })
        .collect()
}

/// A problem for each package anywhere under `faces/`, whether or not an
/// entry names its face: the repository keeps none (ADR 0043).
fn packages_kept(faces: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![faces.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(read) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            let path = entry.path();
            // A link is not followed: only what the checkout holds counts.
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(path);
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("apk"))
            {
                let rel = path.strip_prefix(faces).unwrap_or(&path);
                found.push(format!(
                    "faces/{}: the repository keeps no face's package (ADR 0043)",
                    rel.to_string_lossy().replace('\\', "/")
                ));
            }
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod first_sequence_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn entry(number: u32) -> (Entry, Option<Face>) {
        (Entry {
            slug: format!("face-{number}"),
            facts: toml::from_str(&format!("thread = {number}\nname = \"Face {number}\"\nface = \"face-{number}\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n")).unwrap(),
            sections: Vec::new(), lyrics: None, apart: None, answered: None,
        }, None)
    }

    #[test]
    fn first_sequence_requires_every_number_and_keeps_later_gap_notices() {
        let mut entries: Vec<_> = (1..=30).filter(|n| *n != 15).map(entry).collect();
        entries.push(entry(32));
        let mut problems = Vec::new();
        let notice = thread(&entries, true, &mut problems).unwrap();
        assert!(problems.iter().any(|p| p.contains("#15")), "{problems:?}");
        assert!(notice.contains("#31"), "{notice}");
        entries.push(entry(15));
        entries.push(entry(15));
        entries.push(entry(0));
        problems.clear();
        let notice = thread(&entries, true, &mut problems).unwrap();
        assert!(
            problems.iter().any(|p| p.contains("no two workings")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("thread is 0")),
            "{problems:?}"
        );
        assert!(
            !problems
                .iter()
                .any(|p| p.contains("first sequence is missing")),
            "{problems:?}"
        );
        assert!(notice.contains("#31"), "{notice}");
    }
}
