//! The site's texts, held to what the voice reference lets a machine hold.

use std::path::Path;

use crate::check::Checked;
use crate::claim::Claim;
use crate::copy;
use crate::destination::GAPS;
use crate::door::Block;
use crate::entry::NOTES;
use crate::glossary;
use crate::insight;
use crate::lens;
use crate::philosophy;
use crate::settings;
use crate::tags::FACETS;
use crate::tree::Tree;
use crate::voice::{self, Place, Voice};

/// The voice reference, within the repository: the craft keeps it there.
pub const REFERENCE: &str = "craft/voice/voice.md";

/// The reference's companion, within the repository.
pub const COMPANION: &str = "craft/voice/voice-passages.md";

/// How a text is written.
#[derive(Clone, Copy)]
enum Form {
    Line,
    Markdown,
    Research,
}

/// Every text a page shows: where it is written, its words, its form, and the
/// place its rules are for.
fn texts(tree: &mut Tree, site: &Checked) -> Vec<(String, String, Form, Place)> {
    use Form::{Line, Markdown, Research};
    use Place::{Door, Elsewhere, Title, Witness};
    let mut texts: Vec<(String, String, Form, Place)> = Vec::new();
    for name in tree
        .names("site/copy")
        .iter()
        .filter_map(|name| name.strip_suffix(".md"))
    {
        let text = tree.text(&copy::path(name)).filter(|_| name != "door");
        texts.extend(text.map(|text| (copy::path(name), text, Markdown, Elsewhere)));
    }
    if let Some(welcome) = &site.welcome {
        let prose = welcome
            .directory
            .iter()
            .flatten()
            .filter_map(|block| match block {
                Block::Prose(prose) => Some(prose),
                Block::Cards(_) => None,
            });
        let prose = [&welcome.greeting]
            .into_iter()
            .chain(&welcome.introduction)
            .chain(prose);
        let prose = prose.cloned().collect::<Vec<_>>().join("\n");
        texts.push((copy::path("door"), prose, Markdown, Door));
    }
    let mut add = |at: &str, words: Option<&String>, form| {
        texts.extend(words.map(|words| (at.to_owned(), words.clone(), form, Elsewhere)));
    };
    let claims = |add: &mut dyn FnMut(&str, Option<&String>, Form), at: &str, claims: &[Claim]| {
        for claim in claims {
            add(at, Some(&claim.text), Line);
        }
    };
    for essay in &site.philosophy.essays {
        let at = format!("{}: {}", philosophy::FACTS, essay.id);
        add(&at, Some(&essay.line), Line);
        claims(&mut add, &at, &essay.claims);
    }
    for gap in &site.gaps {
        add(GAPS, Some(&gap.candidate), Line);
    }
    for part in &site.parts {
        let at = part.file();
        add(&at, Some(&part.telling), Markdown);
        for line in [Some(&part.label), Some(&part.theme), part.line.as_ref()] {
            add(&at, line, Line);
        }
        claims(&mut add, &at, &part.claims);
        for seed in &part.seeds {
            add(&format!("{at}: {}", seed.name), seed.line.as_ref(), Line);
        }
        for pass in &part.passes {
            let at = format!("{at}: {}", pass.name);
            add(&at, pass.text.as_ref(), Markdown);
            for line in [&pass.name]
                .into_iter()
                .chain(&pass.tradition)
                .chain(&pass.operations)
            {
                add(&at, Some(line), Line);
            }
            for station in &pass.stations {
                let at = format!("{at}: {}", station.name);
                claims(&mut add, &at, &station.claims);
                let account = station
                    .text
                    .as_ref()
                    .map(|text| crate::markdown::kept(text).0);
                add(&at, account.as_ref(), Markdown);
                add(&at, station.line.as_ref(), Line);
                add(&at, station.caption.as_ref(), Line);
            }
        }
    }
    if let Some(layers) = &site.layers {
        let at = "site/wheel/layers.toml";
        add(at, layers.text.as_ref(), Markdown);
        let lines = layers.layers.iter().map(|layer| &layer.line);
        for line in [&layers.title]
            .into_iter()
            .chain(&layers.pending)
            .chain(lines)
        {
            add(at, Some(line), Line);
        }
    }
    let at = "site/wheel/apart.toml";
    add(at, Some(&site.apart.heading), Line);
    for face in &site.apart.faces {
        add(at, Some(&face.line), Line);
        add(at, Some(&face.text), Markdown);
        add(at, Some(&face.note), Markdown);
    }
    add(settings::FILE, Some(&site.settings.description), Line);
    add(settings::FILE, Some(&site.settings.summary), Line);
    if let Some(offer) = &site.offer {
        add(settings::FILE, Some(&offer.title), Line);
        add(settings::FILE, Some(&offer.description), Line);
    }
    for facet in FACETS {
        add("tools/site/src/tags.rs", Some(&facet.note.to_owned()), Line);
    }
    for (id, lens) in &site.lenses {
        add(&format!("{}: {id}", lens::FILE), Some(&lens.line), Line);
    }
    for term in &site.terms {
        let at = format!("{}: {}", glossary::FILE, term.name);
        add(&at, Some(&term.definition), Markdown);
        for claim in &term.claims {
            add(&at, Some(&claim.text), Line);
        }
    }
    for insight in &site.insights {
        let at = format!("site/insights/{}.toml", insight.id);
        add(&at, Some(&insight.statement), Line);
        let not_held = insight.not_held.as_ref().map(|not_held| &not_held.text);
        for text in [Some(&insight.text), Some(&insight.test), not_held] {
            add(&at, text, Markdown);
        }
    }
    for words in [insight::LEAD, insight::BEYOND] {
        add("tools/site/src/insight.rs", Some(&words.to_owned()), Line);
    }
    for study in &site.studies {
        let at = format!("site/studies/{}.toml", study.name);
        add(&at, Some(&study.title), Line);
        add(&at, Some(&study.text), Research);
        for correction in &study.corrections {
            add(&at, Some(&correction.changed), Research);
        }
    }
    for entry in &site.entries {
        let at = entry.file();
        claims(&mut add, &at, &entry.claims);
        add(&at, Some(&entry.line), Line);
        if let Some(song) = &entry.song {
            add(&at, song.style.as_ref(), Line);
            add(&at, song.credit.as_ref(), Line);
        }
    }
    for entry in &site.entries {
        for (id, ..) in entry.told() {
            let place = if [NOTES, "reflections"].contains(&id) {
                Witness
            } else {
                Elsewhere
            };
            let (at, text) = (format!("entries/{}/{id}.md", entry.slug), entry.section(id));
            texts.extend(text.map(|text| (at, text.to_owned(), Markdown, place)));
        }
        let title = entry
            .song
            .iter()
            .map(|song| (entry.file(), song.title.clone(), Line, Title));
        texts.extend(title);
    }
    texts
}

/// What the voice refuses: in each text, in the reference's own cases, and in
/// its companion. The rules are the tree's own, so a commit is checked by the
/// rules it holds.
///
/// # Errors
///
/// Every problem found, one line each.
pub fn check(root: &Path, site: &Checked) -> Result<(), Vec<String>> {
    let mut tree = Tree::new(root);
    held(&mut tree, site);
    tree.sound(Some(()))
}

fn held(tree: &mut Tree, site: &Checked) {
    let Some(reference) = tree.needed(REFERENCE) else {
        return;
    };
    let Some(rules) = tree.take(REFERENCE, Voice::read(&reference)) else {
        return;
    };
    for (at, words, form, place) in texts(tree, site) {
        let blocks = match form {
            Form::Line => vec![words],
            Form::Markdown => voice::prose(&words),
            Form::Research => voice::research_prose(&words),
        };
        for refusal in blocks
            .iter()
            .flat_map(|block| voice::refusals(block, place, &rules))
        {
            let (word, clause) = (refusal.word, refusal.clause);
            tree.refuse(
                &at,
                format!("\"{word}\" breaks clause {clause} of the voice reference"),
            );
        }
    }
    for case in tree
        .take(REFERENCE, voice::misjudged(&reference))
        .into_iter()
        .flatten()
    {
        tree.refuse(REFERENCE, format!("its case {case}"));
    }
    let companion = tree.needed(COMPANION).unwrap_or_default();
    for line in voice::unkept(&companion, &rules) {
        tree.refuse(COMPANION, line);
    }
}
