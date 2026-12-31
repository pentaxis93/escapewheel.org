//! The Wheel's own studies (ADR 0050): one file to a study in
//! `site/studies/`, with its page and the list of them.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};
use serde::Deserialize;
use toml::value::Datetime;

use crate::check;
use crate::destination::part_path;
use crate::markdown;
use crate::source::{Part, Pass, one_line};

/// The list's address and name.
pub const LIST: (&str, &str) = ("/research/", "Research");

/// The line over the list, which is also the list page's description.
pub const DESCRIPTION: &str = "The Wheel's own research: what each study found, what it rests \
     on, and what it could not verify. The Library holds the source texts of others.";

/// What stands before a study's title at a pass it is about.
pub const AT_PASS: &str = "Study";

/// `site/studies/<name>.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub title: String,
    /// The address of each pass it is about, on its domain's page.
    pub passes: Vec<String>,
    pub published: Datetime,
    #[serde(default)]
    pub corrections: Vec<Correction>,
    pub text: String,
    #[serde(skip)]
    pub evidence: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    pub day: Datetime,
    pub changed: String,
}

impl Record {
    #[must_use]
    pub fn last_change(&self) -> &Datetime {
        self.corrections
            .last()
            .map_or(&self.published, |correction| &correction.day)
    }
}

#[derive(Debug)]
pub struct Study {
    pub name: String,
    pub record: Record,
    /// Each pass it is about, as its address and its name.
    pub passes: Vec<(String, String)>,
    /// Its first paragraph, which stands for it in the list and in search.
    pub opening: String,
    pub html: String,
    /// Checked inline HTML for each correction, in record order.
    pub corrections_html: Vec<String>,
}

impl Study {
    #[must_use]
    pub fn path(&self) -> String {
        format!("{}{}/", LIST.0, self.name)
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
        .filter(move |study| study.passes.iter().any(|(path, _)| *path == address))
}

fn address(part: &Part, pass: &Pass) -> String {
    format!("{}#{}", part_path(part), pass.anchor())
}

/// Every study's file under `root`, by name, and the problem of each that
/// cannot be read as one.
#[must_use]
pub fn load(root: &Path) -> (Vec<(String, Record)>, Vec<String>) {
    let mut records = Vec::new();
    let mut problems = Vec::new();
    let dir = root.join("site/studies");
    let mut files = BTreeSet::new();
    if let Err(e) = crate::library::inventory(&dir, &mut files, true)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        problems.push(format!("site/studies: {e}"));
    }
    if fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        files.remove(&dir);
    }
    let candidates: Vec<_> = files
        .iter()
        .filter(|path| path.parent() == Some(dir.as_path()))
        .cloned()
        .collect();
    for path in candidates {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        if fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir()) {
            if check::face_name(&file)
                && fs::symlink_metadata(dir.join(format!("{file}.toml"))).is_ok_and(|m| m.is_file())
            {
                files.remove(&path);
            }
            continue;
        }
        let at = format!("site/studies/{file}");
        let Some(name) = file
            .strip_suffix(".toml")
            .filter(|name| check::face_name(name))
        else {
            problems.push(format!(
                "{at}: only a study's file belongs here, <name>.toml, its name in lowercase letters, digits, and hyphens"
            ));
            continue;
        };
        if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            continue;
        }
        files.remove(&path);
        let record = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| toml::from_str::<Record>(&text).map_err(|e| one_line(&e.to_string())));
        match record {
            Ok(mut record) => {
                let prefix = format!("/assets/research/{name}/");
                let mut offered = BTreeSet::new();
                if let Ok(events) = markdown::research(&record.text) {
                    let mut images: Vec<(String, bool)> = Vec::new();
                    for event in events {
                        match event {
                            Event::Start(Tag::Image { dest_url, .. }) => {
                                images.push((dest_url.to_string(), false))
                            }
                            Event::Text(text) | Event::Code(text) if !images.is_empty() => {
                                if !text.trim().is_empty() {
                                    for image in &mut images {
                                        image.1 = true;
                                    }
                                }
                            }
                            Event::End(TagEnd::Image) => {
                                if let Some((url, described)) = images.pop() {
                                    if !described {
                                        problems
                                            .push(format!("{at}: image {url} has no description"));
                                    }
                                    evidence_name(
                                        &url,
                                        &prefix,
                                        true,
                                        &at,
                                        &mut offered,
                                        &mut problems,
                                    );
                                }
                            }
                            Event::Start(Tag::Link { dest_url, .. })
                                if dest_url.starts_with("/assets/research/") =>
                            {
                                evidence_name(
                                    &dest_url,
                                    &prefix,
                                    false,
                                    &at,
                                    &mut offered,
                                    &mut problems,
                                );
                            }
                            _ => {}
                        }
                    }
                }
                for correction in &record.corrections {
                    if let Ok(events) = markdown::inline(&correction.changed) {
                        for event in events {
                            if let Event::Start(Tag::Link { dest_url, .. }) = event
                                && dest_url.starts_with("/assets/research/")
                            {
                                let mut used = BTreeSet::new();
                                evidence_name(
                                    &dest_url,
                                    &prefix,
                                    false,
                                    &at,
                                    &mut used,
                                    &mut problems,
                                );
                                if !used.is_subset(&offered) {
                                    problems.push(format!(
                                        "{at}: correction names unoffered evidence {dest_url}"
                                    ));
                                }
                            }
                        }
                    }
                }
                for file in offered {
                    let path = dir.join(name).join(&file);
                    if !fs::symlink_metadata(dir.join(name)).is_ok_and(|m| m.is_dir())
                        || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file())
                    {
                        problems.push(format!(
                            "{}: evidence is missing or is not a regular file",
                            path.strip_prefix(root).unwrap_or(&path).display()
                        ));
                        continue;
                    }
                    files.remove(&path);
                    match fs::read(&path) {
                        Ok(bytes) => {
                            let valid = if file.ends_with(".png") {
                                crate::library::whole_png(&bytes)
                            } else {
                                std::str::from_utf8(&bytes)
                                    .map(|_| ())
                                    .map_err(|e| e.to_string())
                            };
                            if let Err(e) = valid {
                                problems.push(format!("{at}: {file}: {e}"));
                            } else {
                                record.evidence.push((file, bytes));
                            }
                        }
                        Err(e) => problems.push(format!("{at}: {file}: {e}")),
                    }
                }
                records.push((name.to_owned(), record));
            }
            Err(e) => problems.push(format!("{at}: {e}")),
        }
    }
    problems.extend(files.iter().map(|path| {
        let at = path.strip_prefix(root).unwrap_or(path).display();
        format!("{at}: only a study's file or its accounted evidence belongs here")
    }));
    (records, problems)
}

fn evidence_name(
    url: &str,
    prefix: &str,
    image: bool,
    at: &str,
    offered: &mut BTreeSet<String>,
    problems: &mut Vec<String>,
) {
    let valid = url.strip_prefix(prefix).and_then(|file| {
        let (stem, ext) = file.rsplit_once('.')?;
        (check::face_name(stem)
            && if image {
                ext == "png"
            } else {
                matches!(ext, "csv" | "json" | "txt")
            })
        .then_some(file)
    });
    if let Some(file) = valid {
        offered.insert(file.to_owned());
    } else {
        problems.push(format!(
            "{at}: {url} is no {} evidence file here",
            if image { "picture" } else { "text" }
        ));
    }
}

/// The studies `load` read, the newest first, and every problem in them. The
/// problems `load` found come first.
#[must_use]
pub fn check(
    loaded: (Vec<(String, Record)>, Vec<String>),
    parts: &[Part],
) -> (Vec<Study>, Vec<String>) {
    let (records, mut problems) = loaded;
    let passes: BTreeMap<String, &str> = parts
        .iter()
        .flat_map(|part| {
            part.facts
                .passes
                .iter()
                .map(move |pass| (address(part, pass), pass.name.as_str()))
        })
        .collect();
    let mut studies = Vec::new();
    for (name, record) in records {
        let at = format!("site/studies/{name}.toml");
        if record.title.trim().is_empty() {
            problems.push(format!("{at}: title is blank"));
        }
        check::days(&at, &record.published, None, &mut problems);
        let mut previous = check::date(&record.published);
        let mut corrections_html = Vec::new();
        for (i, correction) in record.corrections.iter().enumerate() {
            let day = check::date(&correction.day);
            match (&day, &previous) {
                (None, _) => problems.push(format!(
                    "{at}: correction {}: day must be a date alone",
                    i + 1
                )),
                (Some(day), Some(previous)) if day < previous => problems.push(format!(
                    "{at}: correction {}: day is before the preceding day",
                    i + 1
                )),
                _ => {}
            }
            if day.is_some() {
                previous = day;
            }
            match markdown::inline(&correction.changed) {
                Ok(events) => corrections_html.push(markdown::event_html(events)),
                Err(e) => {
                    problems.push(format!("{at}: correction {}: changed: {e}", i + 1));
                    corrections_html.push(String::new());
                }
            }
        }
        let mut about = Vec::new();
        for address in &record.passes {
            match passes.get(address) {
                Some(name) => about.push((address.clone(), (*name).to_owned())),
                None => problems.push(format!("{at}: {address} is no pass of the Wheel")),
            }
        }
        let events = match markdown::research(&record.text) {
            Ok(events) => events,
            Err(e) => {
                problems.push(format!("{at}: text: {e}"));
                continue;
            }
        };
        if !matches!(events.first(), Some(Event::Start(Tag::Paragraph))) {
            problems.push(format!("{at}: text must open with a paragraph"));
        }
        if events.iter().any(|event| {
            matches!(
                event,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H1,
                    ..
                })
            )
        }) {
            problems.push(format!("{at}: text: its headings begin at level 2"));
        }
        studies.push(Study {
            name,
            opening: markdown::opening(&events),
            html: markdown::event_html(events.into_iter().flat_map(|event| {
                match event {
                    Event::Start(Tag::Table(_)) => vec![Event::Html("<div class=\"table-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Scrollable table\">".into()), event],
                    Event::End(TagEnd::Table) => vec![event, Event::Html("</div>".into())],
                    _ => vec![event],
                }
            }).collect()),
            passes: about,
            corrections_html,
            record,
        });
    }
    // The records come by name, which a stable sort keeps within a day.
    studies.sort_by_key(|study| Reverse(study.record.published));
    (studies, problems)
}
