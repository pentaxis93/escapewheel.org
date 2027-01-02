//! The Wheel's own studies (ADR 0050), `site/studies/<name>.toml`, each with
//! the evidence it offers in the directory of its name.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};
use serde::Deserialize;
use toml::value::Datetime;

use crate::library::whole_png;
use crate::markdown;
use crate::text::is_slug;
use crate::tree::Tree;
use crate::wheel::{Part, Pass};

const DIR: &str = "site/studies";

/// The list's address and name.
pub const LIST: (&str, &str) = ("/research/", "Research");

/// The line over the list, which is also the list page's description.
pub const DESCRIPTION: &str = "The Wheel's own inquiries: what was found, what each rests on, and what is still open. \
     The Library holds the source texts of others.";

/// What stands before a study's title at a pass it is about.
pub const AT_PASS: &str = "Inquiry";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    #[serde(skip)]
    pub name: String,
    pub title: String,
    /// The address of each pass it is about, on its domain's page.
    passes: Vec<String>,
    pub published: Datetime,
    #[serde(default)]
    pub corrections: Vec<Correction>,
    pub text: String,
    /// Those passes, each by its address and its name.
    #[serde(skip)]
    pub about: Vec<(String, String)>,
    /// Its first paragraph, which stands for it in the list and in search.
    #[serde(skip)]
    pub opening: String,
    #[serde(skip)]
    pub html: String,
    /// The pictures and the data its text offers, each by its file's name.
    #[serde(skip)]
    pub evidence: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    pub day: Datetime,
    /// What changed, as one paragraph of Markdown.
    pub changed: String,
    #[serde(skip)]
    pub html: String,
}

impl Study {
    #[must_use]
    pub fn path(&self) -> String {
        format!("{}{}/", LIST.0, self.name)
    }

    /// Where its evidence is served.
    #[must_use]
    pub fn assets(&self) -> String {
        format!("/assets/research/{}/", self.name)
    }

    #[must_use]
    pub fn last_change(&self) -> &Datetime {
        let last = self.corrections.last();
        last.map_or(&self.published, |correction| &correction.day)
    }
}

/// The studies about `pass` of `part`, in the list's order.
pub fn about<'a>(
    studies: &'a [Study],
    part: &Part,
    pass: &Pass,
) -> impl Iterator<Item = &'a Study> {
    let address = address(part, pass);
    studies
        .iter()
        .filter(move |study| study.passes.contains(&address))
}

fn address(part: &Part, pass: &Pass) -> String {
    format!("{}#{}", part.path(), pass.anchor())
}

/// The studies, the newest first. What is committed is public for good, so a
/// file that no study accounts for is refused.
pub fn load(tree: &mut Tree, parts: &[Part]) -> Vec<Study> {
    let passes = parts.iter().flat_map(|part| {
        let passes = part.passes.iter();
        passes.map(move |pass| (address(part, pass), pass.name.clone()))
    });
    let passes: Vec<(String, String)> = passes.collect();
    let mut files = tree.files(DIR);
    let mut studies: Vec<Study> = Vec::new();
    for file in tree.names(DIR) {
        let at = format!("{DIR}/{file}");
        // What is not named as a study, or is no file, is left to be refused.
        let name = file.strip_suffix(".toml").filter(|name| is_slug(name));
        let Some(name) = name else { continue };
        let Ok(record) = tree.claim(&mut files, &at) else {
            continue;
        };
        let record = tree.take(&at, String::from_utf8(record));
        let Some(mut study) = record.and_then(|record| tree.parsed::<Study>(&at, &record)) else {
            continue;
        };
        study.name = name.to_owned();
        tree.plain(format_args!("{at}: title"), &study.title);
        let corrected = study.corrections.iter().map(|correction| &correction.day);
        tree.days(&at, [&study.published].into_iter().chain(corrected));
        tree.each_once(&at, &study.passes, |pass| {
            passes.iter().any(|(at, _)| at == pass)
        });
        let about = passes.iter().filter(|(at, _)| study.passes.contains(at));
        study.about = about.cloned().collect();
        let assets = study.assets();
        let text = std::mem::take(&mut study.text);
        tree.sourced(&at, &text);
        if let Some(events) = tree.take(&at, markdown::research(&text)) {
            let title = |event: &Event| {
                matches!(
                    event,
                    Event::Start(Tag::Heading {
                        level: HeadingLevel::H1,
                        ..
                    })
                )
            };
            let opens = matches!(events.first(), Some(Event::Start(Tag::Paragraph)));
            if !opens || events.iter().any(title) {
                tree.refuse(
                    &at,
                    "its text opens with a paragraph, and its headings begin at level 2",
                );
            }
            let offered = evidence(tree, &at, &assets, &events);
            for correction in &mut study.corrections {
                let at = format!("{at}: changed");
                tree.sourced(&at, &correction.changed);
                let changed = tree.take(&at, markdown::inline(&correction.changed));
                let changed = changed.unwrap_or_default();
                if !evidence(tree, &at, &assets, &changed).is_subset(&offered) {
                    tree.refuse(&at, "it links evidence that the inquiry's text does not");
                }
                correction.html = markdown::event_html(changed);
            }
            for name in offered {
                let file = format!("{DIR}/{}/{name}", study.name);
                let bytes = tree.claim(&mut files, &file).and_then(|bytes| {
                    match name.ends_with(".png") {
                        true => whole_png(&bytes)?,
                        false => _ = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?,
                    }
                    Ok(bytes)
                });
                study
                    .evidence
                    .extend(tree.take(&file, bytes).map(|bytes| (name, bytes)));
            }
            study.opening = markdown::opening(&events);
            study.html = markdown::event_html(scrolled(events));
        }
        studies.push(Study { text, ..study });
    }
    for file in files {
        tree.refuse(
            file,
            "only a study, <name>.toml, and the evidence it offers stand here",
        );
    }
    studies.sort_by_key(|study| Reverse(study.published));
    studies
}

/// The files that a study's text offers from `assets`: its pictures, each with
/// a description, and the data it links.
fn evidence(tree: &mut Tree, at: &str, assets: &str, events: &[Event]) -> BTreeSet<String> {
    let mut offered = BTreeSet::new();
    for (i, event) in events.iter().enumerate() {
        let (url, kinds): (_, &[&str]) = match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let within = events[i + 1..].iter();
                let mut within = within.take_while(|event| **event != Event::End(TagEnd::Image));
                if !within
                    .any(|event| matches!(event, Event::Text(words) if !words.trim().is_empty()))
                {
                    tree.refuse(at, format!("the picture {dest_url} has no description"));
                }
                (dest_url, &["png"])
            }
            Event::Start(Tag::Link { dest_url, .. }) if dest_url.starts_with("/assets/") => {
                (dest_url, &["csv", "json", "txt"])
            }
            _ => continue,
        };
        let file = url.strip_prefix(assets).filter(|file| {
            let named = file.rsplit_once('.');
            named.is_some_and(|(stem, kind)| is_slug(stem) && kinds.contains(&kind))
        });
        match file {
            Some(file) => _ = offered.insert(file.to_owned()),
            None => tree.refuse(at, format!("{url} is no {} of {assets}", kinds.join(", "))),
        }
    }
    offered
}

/// `events`, each table in a region that scrolls.
fn scrolled(events: Vec<Event>) -> Vec<Event> {
    let open = "<div class=\"table-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Scrollable table\">";
    let scrolled = events.into_iter().flat_map(|event| match event {
        Event::Start(Tag::Table(_)) => vec![Event::Html(open.into()), event],
        Event::End(TagEnd::Table) => vec![event, Event::Html("</div>".into())],
        _ => vec![event],
    });
    scrolled.collect()
}
