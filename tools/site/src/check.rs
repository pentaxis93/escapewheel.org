//! `site check`: the source tree, before anything renders.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

use crate::destination::{self, Destinations};
use crate::door::Welcome;
use crate::glossary::{self, Lenses};
use crate::library;
use crate::markdown;
use crate::render;
use crate::song::CEILING;
use crate::source::{
    self, Answered, Apart, Claim, Entry, Face, Kind, Layers, Part, Prayer, Term, Words,
};
use crate::voice;

/// One text a page shows, as the voice's check reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    /// Where it is written, as a problem names it.
    pub at: String,
    pub words: String,
    /// Whether its words are Markdown, or one plain line.
    pub markdown: bool,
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
        for (i, set) in part.facts.sets.iter().enumerate() {
            if let Some(operation) = &set.operation {
                add(
                    format!("{at}: set {}: operation", i + 1),
                    operation,
                    false,
                    Elsewhere,
                );
            }
            if let Some(words) = &set.group {
                add(
                    format!("{at}: set {}'s group", i + 1),
                    words,
                    false,
                    Elsewhere,
                );
            }
            if let Some(words) = &set.heading {
                add(
                    format!("{at}: set {}'s heading", i + 1),
                    words,
                    false,
                    Elsewhere,
                );
            }
            if let Some(words) = &set.text {
                add(
                    format!("{at}: set {}'s text", i + 1),
                    words,
                    true,
                    Elsewhere,
                );
            }
            for station in &set.stations {
                let claimed = format!("{at}: station {}", station.name);
                for (at, words) in claim_texts(&claimed, &station.claim) {
                    add(at, words, false, Elsewhere);
                }
                if let Some(text) = &station.text {
                    add(
                        format!("{at}: the account of {}", station.name),
                        text,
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
    let blocks = if text.markdown {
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

/// What a check found: the entries and their faces, ready to render, or every
/// problem.
pub struct Checked {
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
    pub library: library::Library,
    pub(crate) welcome: Option<Welcome>,
    pub(crate) practice: Option<PracticeOffer>,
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
    let (practice, first_turn) = match source::settings(root) {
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
            if let Some(course) = &settings.course {
                if !course_origin(&course.origin, &settings.origin) {
                    problems.push(
                        "site/site.toml: course.origin must be an HTTPS origin on a host distinct from the site and its aliases"
                            .to_owned(),
                    );
                }
                if course.rows == 0 {
                    problems.push("site/site.toml: course.rows must be positive".to_owned());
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
                practice_offer(root, &settings, &mut problems),
                first_turn_offer(root, &settings, &mut problems),
            )
        }
        Err(e) => {
            problems.push(e);
            (None, None)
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
        if entry.slug != format!("{}-{named}", f.number) {
            problems.push(format!(
                "{at}: the directory must be named {}-{named}, by its number and {by}",
                f.number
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
        if date(&f.published).is_none() {
            problems.push(format!("{at}: published must be a date alone"));
        }
        if let Some(corrected) = &f.corrected {
            match (date(corrected), date(&f.published)) {
                (None, _) => problems.push(format!("{at}: corrected must be a date alone")),
                (Some(c), Some(p)) if c < p => {
                    problems.push(format!("{at}: corrected is before published"));
                }
                _ => {}
            }
        }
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
    // `apart.toml` lists them. A face neither names keeps its number, after
    // the faces listed there; the check below refuses it.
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
        let place = order
            .get(e.pictured())
            .copied()
            .unwrap_or((e.facts.number, usize::MAX));
        (place, e.face().is_none())
    });
    problems.extend(answering(root, &parts, apart.as_ref(), &ready));
    let answered = answered(&ready);
    for (entry, _) in &mut ready {
        entry.apart = apart
            .iter()
            .flat_map(|a| &a.faces)
            .find(|f| f.face == entry.pictured())
            .cloned();
        entry.answered = match &entry.facts.kind {
            Kind::Answers(face) => answered.get(face).cloned(),
            Kind::Face(_) => None,
        };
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
    problems.extend(sequence(&parts, apart.as_ref(), &ready));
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
    );
    destination::check_gaps(root, &mut resolved, philosophy_loaded);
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
            entries: ready,
            parts,
            layers,
            terms: terms.unwrap_or_default(),
            lenses: lenses.unwrap_or_default(),
            words,
            apart,
            philosophy,
            destinations: resolved.destinations,
            library,
            welcome,
            practice,
            first_turn,
            notices: resolved.notices,
        })
    } else {
        Err(problems)
    }
}

/// A face's name is its directory's and the entry's URL's, so it is
/// lowercase letters, digits and hyphens alone.
fn face_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The first segments of a path under the origin that the render writes,
/// directories and top-level files alike, which a hosted path may not begin
/// with. The cards, named `card-<hash>.png`, are held by their prefix. A test
/// holds it to every top-level name of a rendering.
const WRITTEN_FIRST: [&str; 28] = [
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
    "course",
    "practice",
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
/// or file of `WRITTEN_FIRST`, a card, the render's own mark, or its asset
/// manifest.
#[must_use]
pub fn written_at_top(segment: &str) -> bool {
    WRITTEN_FIRST.contains(&segment)
        || segment.starts_with("card-")
        || segment == crate::render::MARK
        || segment == crate::assets::MANIFEST
}

pub(crate) struct PracticeOffer {
    pub copy: String,
    pub sign_in: String,
    pub help: String,
    pub sale: Option<PracticeSale>,
}

pub(crate) struct PracticeSale {
    pub monthly: url::Url,
    pub annual: url::Url,
    pub terms: url::Url,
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

fn practice_sale(practice: &source::Practice, problems: &mut Vec<String>) -> Option<PracticeSale> {
    let (monthly, annual, terms) = match (&practice.monthly, &practice.annual, &practice.terms) {
        (None, None, None) => return None,
        (Some(monthly), Some(annual), Some(terms)) => (monthly, annual, terms),
        _ => {
            problems.push("site/site.toml: practice.monthly, practice.annual, and practice.terms are supplied together".to_owned());
            return None;
        }
    };
    match (
        public_link(monthly),
        public_link(annual),
        public_link(terms),
    ) {
        (Some(monthly), Some(annual), Some(terms))
            if monthly != annual && monthly != terms && annual != terms =>
        {
            Some(PracticeSale {
                monthly,
                annual,
                terms,
            })
        }
        _ => {
            problems.push("site/site.toml: practice checkout links and terms need distinct HTTPS destinations without credentials, queries, or fragments".to_owned());
            None
        }
    }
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

fn practice_offer(
    root: &Path,
    settings: &source::Settings,
    problems: &mut Vec<String>,
) -> Option<PracticeOffer> {
    const COPY: &str = "site/copy/practice.md";
    const APPROACHES: &str = "site/copy/approaches.md";
    let copy = match fs::read_to_string(root.join(COPY)) {
        Ok(copy) => Some(copy),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            problems.push(format!("{COPY}: {error}"));
            None
        }
    };
    let from_approaches = fs::read_to_string(root.join(APPROACHES)).map_or(0, |text| {
        links_to_page(
            &markdown::links(&text),
            &settings.origin,
            render::PRACTICE.0,
        )
    });
    if copy.is_none() {
        if from_approaches != 0 {
            problems.push(format!(
                "{APPROACHES}: a practice link needs the public offer"
            ));
        }
        if settings.practice.is_some() {
            problems.push(format!("site/site.toml: practice settings need {COPY}"));
        }
    }
    let copy = copy?;
    if from_approaches != 1 {
        problems.push(format!("{APPROACHES}: link to the public offer once"));
    }
    if copy.trim().is_empty()
        || markdown::headings(&copy)
            .iter()
            .any(|(level, _)| *level == 1)
    {
        problems.push(format!(
            "{COPY}: supply copy and start its headings at level 2"
        ));
    }
    if let Err(error) = markdown::render(&copy) {
        problems.push(format!("{COPY}: {error}"));
    }
    let (Some(course), Some(practice)) = (&settings.course, &settings.practice) else {
        problems.push(format!(
            "{COPY}: a practice offer needs both course and practice settings"
        ));
        return None;
    };
    let sale = practice_sale(practice, problems);
    if practice.sign_in != "/course/sign-in/" {
        problems.push("site/site.toml: practice.sign_in must be /course/sign-in/".to_owned());
    }
    let Some(help) = public_link(&practice.help) else {
        problems.push("site/site.toml: practice.help must be a public HTTPS link without credentials, a query, or a fragment".to_owned());
        return None;
    };
    let is_protected = |url: &url::Url| {
        url::Url::parse(course.origin()).is_ok_and(|base| url.host() == base.host())
            && (url.path() == "/course" || url.path().starts_with("/course/"))
    };
    if is_protected(&help)
        || sale.as_ref().is_some_and(|sale| {
            [&sale.monthly, &sale.annual, &sale.terms]
                .into_iter()
                .any(is_protected)
                || help == sale.monthly
                || help == sale.annual
        })
    {
        problems.push("site/site.toml: use public help, terms, and checkout destinations outside the course's reading routes".to_owned());
    }
    let site = url::Url::parse(&settings.origin).ok();
    for link in markdown::links(&copy) {
        let local = (link.starts_with('/') && !link.starts_with("//")) || link.starts_with('#');
        let canonical = url::Url::parse(&link).ok().is_some_and(|url| {
            site.as_ref()
                .is_some_and(|site| url.origin() == site.origin())
                && !url.path().starts_with("/course/")
                && url.path() != "/course"
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
        });
        if !(local || canonical)
            || link == "/course"
            || link.starts_with("/course/")
            || link.contains('?')
        {
            problems.push(format!("{COPY}: link to the public site in copy and set the offer's outbound links in site/site.toml"));
            break;
        }
    }
    Some(PracticeOffer {
        copy,
        sign_in: format!("{}{}", course.origin(), practice.sign_in),
        help: help.into(),
        sale,
    })
}

fn course_origin(value: &str, site_origin: &str) -> bool {
    const SITE_HOSTS: [&str; 4] = [
        "escapewheel.org",
        "www.escapewheel.org",
        "escapewheel.weforge.page",
        "z3qzbqqjpzaqnq1nrfuxxut7exnb6.weforge.page",
    ];
    let Some(authority) = value.strip_prefix("https://") else {
        return false;
    };
    let authority = authority.strip_suffix('/').unwrap_or(authority);
    if authority.contains(['/', '\\', '?', '#', '@'])
        || authority
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let Ok(url) = url::Url::parse(value) else {
        return false;
    };
    let site = url::Url::parse(site_origin).ok();
    url.host_str().is_some_and(|host| {
        let host = host.trim_end_matches('.');
        !SITE_HOSTS.contains(&host)
            && site
                .as_ref()
                .and_then(url::Url::host_str)
                .map(|name| name.trim_end_matches('.'))
                != Some(host)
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
/// whether a working clears or charges: the strand its station stands in
/// says it, in `site/wheel/`. Each tag has a page of its own,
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
        if STRANDS_OWN.contains(&key) {
            problems.push(format!(
                "{at}: the tag {tag:?}: whether a working clears or charges is not tagged; the strand its station stands in says it, in site/wheel/"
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

/// The facets that once said, beside the Wheel, whether a working clears or
/// charges: `strand`, and then `direction`. A tag under either is refused
/// with the reason, since the strand alone says it (ADR 0017).
const STRANDS_OWN: [&str; 2] = ["direction", "strand"];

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
/// and every entry's face is listed by exactly one station.
fn places(parts: &[Part], apart: Option<&Apart>, entries: &[(Entry, Option<Face>)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut slugs = BTreeSet::new();
    let mut faces = BTreeSet::new();
    for part in parts {
        let at = format!("site/wheel/{}.toml", part.stem);
        if part.slug == "stations" {
            problems.push(format!("{at}: /wheel/stations/ is the station index"));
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
        // A part's page anchors each group by its name and each station by
        // its own anchor or else its name, so that an entry and the map can
        // link to the exact place.
        let mut anchors = BTreeSet::from(["main".to_owned()]);
        let mut group: Option<&str> = None;
        let mut anchored = |name: &str, anchor: String, problems: &mut Vec<String>| {
            if anchor.is_empty() || !anchors.insert(anchor.clone()) {
                problems.push(format!(
                    "{at}: {name}'s anchor, {anchor}, is another's on its page"
                ));
            }
        };
        for set in &f.sets {
            if let Some(g) = set.group.as_deref()
                && group != Some(g)
            {
                group = Some(g);
                anchored(g, source::anchor(g), &mut problems);
            }
            for station in &set.stations {
                match &station.anchor {
                    Some(own) if source::anchor(own) != *own => problems.push(format!(
                        "{at}: {}'s anchor, {own}, is not an anchor's plain form, as {}",
                        station.name,
                        source::anchor(own)
                    )),
                    _ => anchored(&station.name, station.anchor(), &mut problems),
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
        for set in &f.sets {
            for value in [&set.group, &set.heading].into_iter().flatten() {
                if !plain(value) {
                    problems.push(format!("{at}: a heading {value:?} is not plain"));
                }
            }
            if let Some(text) = &set.text
                && let Err(e) = markdown::render(text)
            {
                problems.push(format!("{at}: a set's text: {e}"));
            }
            if let Some(sign) = &set.sign
                && (!plain(sign) || sign.matches("{}").count() > 1)
            {
                problems.push(format!(
                    "{at}: a sign {sign:?} is not plain, or names the station more than once"
                ));
            }
            for station in &set.stations {
                if !plain(&station.name) {
                    problems.push(format!(
                        "{at}: a station's name {:?} is not plain",
                        station.name
                    ));
                }
                for (field, words) in [("line", &station.line), ("caption", &station.caption)] {
                    if words.as_deref().is_some_and(|words| !plain(words)) {
                        problems.push(format!("{at}: {}'s {field} is not plain", station.name));
                    }
                }
                if let Some(text) = &station.text {
                    if text.trim().is_empty()
                        || (station.caption.is_none() && station.line.is_none())
                    {
                        problems.push(format!(
                            "{at}: {} needs a caption or line, and a nonempty account for its page",
                            station.name
                        ));
                    }
                    if let Err(e) = markdown::render(text) {
                        problems.push(format!("{at}: {}'s account: {e}", station.name));
                    }
                    if markdown::headings(text)
                        .iter()
                        .any(|(level, _)| *level == 1)
                    {
                        problems.push(format!("{at}: {}'s page sets its own title", station.name));
                    }
                }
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
            }
        }
    }
    problems.extend(
        apart
            .iter()
            .flat_map(|a| apart_named(a, entries, &mut faces)),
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
/// whose title it goes by its own directory; its face's number and no
/// earlier a day; and no station and no record of `apart.toml`.
fn answering(
    root: &Path,
    parts: &[Part],
    apart: Option<&Apart>,
    entries: &[(Entry, Option<Face>)],
) -> Vec<String> {
    let mut problems = Vec::new();
    let listed: BTreeSet<&str> = parts
        .iter()
        .flat_map(|p| &p.facts.sets)
        .flat_map(|s| &s.stations)
        .flat_map(|s| &s.faces)
        .map(String::as_str)
        .chain(apart.iter().flat_map(|a| &a.faces).map(|f| f.face.as_str()))
        .collect();
    let mut answers: BTreeSet<&str> = BTreeSet::new();
    // Each entry's directory without its number: its name's, once the
    // number leaves the address.
    let names: Vec<(&str, &str)> = entries
        .iter()
        .map(|(e, _)| {
            let name = e.slug.split_once('-').map_or("", |(_, name)| name);
            (e.slug.as_str(), name)
        })
        .collect();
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
        if root.join("faces").join(&name).is_dir()
            || entries.iter().any(|(e, _)| e.face() == Some(name.as_str()))
        {
            problems.push(format!(
                "{at}: {name} is a face's directory, and a working that answers has a name of its own"
            ));
        }
        if names
            .iter()
            .any(|(slug, other)| *slug != entry.slug && *other == name)
        {
            problems.push(format!(
                "{at}: {name} is another entry's name, and each entry has a name of its own"
            ));
        }
        if listed.contains(name.as_str()) {
            problems.push(format!(
                "{at}: {name} is a working that answers a face, which no station and no record of apart.toml names"
            ));
        }
        if !answers.insert(face.as_str()) {
            problems.push(format!(
                "{at}: {face} is answered already; a face is answered by one song"
            ));
        }
        let Some((closed, _)) = entries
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
        if f.number != closed.facts.number {
            problems.push(format!(
                "{at}: its number is {}, the number of the entry it answers",
                closed.facts.number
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
    }
    problems
}

/// What each face's entry gives a working that answers it.
fn answered(entries: &[(Entry, Option<Face>)]) -> BTreeMap<String, Answered> {
    entries
        .iter()
        .filter_map(|(e, f)| {
            Some((
                e.face()?.to_owned(),
                Answered {
                    slug: e.slug.clone(),
                    name: e.facts.name.clone(),
                    statement: e.statement().map(str::to_owned),
                    face: f.clone(),
                },
            ))
        })
        .collect()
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

/// The Wheel's canonical sequence, which each station carries as its `seq`:
/// every station has a number; no two share one; the numbers run from 0 to
/// the last with no gap, the parts in their order and each part's groups in
/// theirs; a group's stations are numbered in the order listed, save in a
/// braided pass, whose two strands share its numbers between them; and an
/// entry's number is its station's. The sequence is settled in the
/// sources, at the operator's word, and nothing derives it.
fn sequence(
    parts: &[Part],
    apart: Option<&Apart>,
    entries: &[(Entry, Option<Face>)],
) -> Vec<String> {
    let mut problems = Vec::new();
    // Each number, with the station that first took it.
    let mut taken: BTreeMap<u32, &str> = BTreeMap::new();
    for part in parts {
        let at = format!("site/wheel/{}.toml", part.stem);
        for station in part.facts.sets.iter().flat_map(|s| &s.stations) {
            let Some(seq) = station.seq else {
                problems.push(format!(
                    "{at}: {} has no seq; every station carries its number in the Wheel's sequence",
                    station.name
                ));
                continue;
            };
            if let Some(first) = taken.get(&seq) {
                problems.push(format!(
                    "{at}: {}'s seq, {seq}, is {first}'s; no two stations share a number",
                    station.name
                ));
            } else {
                taken.insert(seq, &station.name);
            }
        }
    }
    // The order is judged only once every station has a number of its own.
    if problems.is_empty() {
        problems.extend(order(parts, &taken));
    }
    // A face with no station was cast at a station of the Wheel, and its
    // entry's number, which its address carries, is that station's.
    for face in apart.iter().flat_map(|a| &a.faces) {
        let at = format!("site/wheel/{}", source::APART);
        if !taken.contains_key(&face.at) {
            problems.push(format!(
                "{at}: {} was cast at {}, and no station has seq {}",
                face.face, face.at, face.at
            ));
        }
        if let Some((entry, _)) = entries
            .iter()
            .find(|(e, _)| e.face() == Some(face.face.as_str()))
            && entry.facts.number != face.at
        {
            problems.push(format!(
                "entries/{}: its number is {}, and apart.toml gives the station it was cast at as {}",
                entry.slug, entry.facts.number, face.at
            ));
        }
    }
    for (entry, _) in entries {
        // A working that answers takes its number from the entry it
        // answers, which `answering` holds it to.
        let Some(face) = entry.face() else {
            continue;
        };
        let found = parts.iter().find_map(|part| {
            part.facts
                .sets
                .iter()
                .flat_map(|s| &s.stations)
                .find(|s| s.faces.iter().any(|f| f == face))
                .map(|s| (part, s))
        });
        if let Some((part, station)) = found
            && let Some(seq) = station.seq
            && seq != entry.facts.number
        {
            problems.push(format!(
                "entries/{}: its number is {}, and its station, {}, is seq {seq} in site/wheel/{}.toml; an entry takes its station's number",
                entry.slug, entry.facts.number, station.name, part.stem
            ));
        }
    }
    problems
}

/// The numbers' order, given that every station has one of its own: from 0
/// with no gap, the parts in their order and each part's groups in theirs,
/// a list in the order it lists, and a braided pass holding the numbers of
/// its place between its strands.
fn order(parts: &[Part], taken: &BTreeMap<u32, &str>) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(missing) = (0u32..).zip(taken.keys()).find(|(n, seq)| n != *seq) {
        problems.push(format!(
            "site/wheel: no station has seq {}; the numbers run from 0 to the last with no gap",
            missing.0
        ));
        return problems;
    }
    let mut next = 0u32;
    for part in parts {
        let at = format!("site/wheel/{}.toml", part.stem);
        for (group, sets) in part.groups() {
            let stations: Vec<&source::Station> = sets.iter().flat_map(|s| &s.stations).collect();
            let Ok(count) = u32::try_from(stations.len()) else {
                continue;
            };
            if count == 0 {
                continue;
            }
            let (first, last) = (next, next + count - 1);
            if source::braids(&sets) {
                // A braid's order is the numbers' own, whatever its strands
                // list: the pass holds its numbers, and no other's.
                if stations
                    .iter()
                    .any(|w| !w.seq.is_some_and(|s| (first..=last).contains(&s)))
                {
                    problems.push(format!(
                        "{at}: {}'s stations must hold seq {first} to {last} between its strands, as the Wheel's order has them",
                        group.unwrap_or("a pass")
                    ));
                }
            } else {
                for (want, station) in (first..).zip(&stations) {
                    if station.seq != Some(want) {
                        problems.push(format!(
                            "{at}: {}'s seq is {}, and its place in the Wheel's order is {want}; outside a braided pass the stations are numbered in the order listed",
                            station.name,
                            station.seq.unwrap_or_default()
                        ));
                    }
                }
            }
            next += count;
        }
    }
    problems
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
