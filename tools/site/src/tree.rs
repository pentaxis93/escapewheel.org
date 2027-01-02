//! The repository as the program reads it: each file by its path from the
//! root, with every problem found on the way, so that one check names them
//! all.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::de::DeserializeOwned;
use toml::value::Datetime;
use unicode_normalization::is_nfc;

use crate::text::one_line;

use crate::markdown;
use crate::text::{date, plain};

pub struct Tree<'a> {
    pub root: &'a Path,
    /// What is refused, one line to a problem.
    pub problems: Vec<String>,
    /// What is said, and refuses nothing.
    pub notices: Vec<String>,
}

impl<'a> Tree<'a> {
    #[must_use]
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            problems: Vec::new(),
            notices: Vec::new(),
        }
    }

    pub fn refuse(&mut self, at: impl Display, why: impl Display) {
        self.problems.push(format!("{at}: {why}"));
    }

    pub fn notice(&mut self, at: impl Display, what: impl Display) {
        self.notices.push(format!("{at}: {what}"));
    }

    /// What `result` holds. An error is a problem at `at`.
    pub fn take<T, E: Display>(&mut self, at: impl Display, result: Result<T, E>) -> Option<T> {
        result.map_err(|e| self.refuse(at, e)).ok()
    }

    /// What was read, or every problem found.
    ///
    /// # Errors
    ///
    /// The problems, where there are any.
    pub fn sound<T>(self, read: Option<T>) -> Result<T, Vec<String>> {
        match read {
            Some(read) if self.problems.is_empty() => Ok(read),
            _ => Err(self.problems),
        }
    }

    /// The text of the file `rel`, where there is one.
    pub fn text(&mut self, rel: &str) -> Option<String> {
        match fs::read_to_string(self.root.join(rel)) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            read => self.take(rel, read),
        }
    }

    /// The text of the file `rel`, which must be there.
    pub fn needed(&mut self, rel: &str) -> Option<String> {
        let read = fs::read_to_string(self.root.join(rel));
        self.take(rel, read)
    }

    /// The TOML file `rel`, where there is one.
    pub fn toml<T: DeserializeOwned>(&mut self, rel: &str) -> Option<T> {
        let text = self.text(rel)?;
        self.parsed(rel, &text)
    }

    /// The TOML file `rel`, which must be there.
    pub fn needed_toml<T: DeserializeOwned>(&mut self, rel: &str) -> Option<T> {
        let text = self.needed(rel)?;
        self.parsed(rel, &text)
    }

    pub fn parsed<T: DeserializeOwned>(&mut self, rel: &str, text: &str) -> Option<T> {
        let why = |e: toml::de::Error| one_line(&e.to_string());
        self.take(rel, toml::from_str(text).map_err(why))
    }

    /// The names in the directory `rel`, in order. One that is not there has
    /// none.
    pub fn names(&mut self, rel: &str) -> Vec<String> {
        let read = match fs::read_dir(self.root.join(rel)) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Vec::new(),
            read => read.and_then(Iterator::collect::<Result<Vec<_>, _>>),
        };
        let mut names = Vec::new();
        for item in self.take(rel, read).unwrap_or_default() {
            match item.file_name().into_string() {
                Ok(name) => names.push(name),
                Err(name) => self.refuse(rel, format!("the name {name:?} is not UTF-8")),
            }
        }
        names.sort();
        names
    }

    /// Everything at or below `rel` that is no directory. No link is followed.
    pub fn files(&mut self, rel: &str) -> BTreeSet<String> {
        let kind = match fs::symlink_metadata(self.root.join(rel)) {
            Err(e) if e.kind() == ErrorKind::NotFound => return BTreeSet::new(),
            kind => self.take(rel, kind),
        };
        if !kind.is_some_and(|kind| kind.is_dir()) {
            return BTreeSet::from([rel.to_owned()]);
        }
        let names = self.names(rel);
        names
            .iter()
            .flat_map(|name| self.files(&format!("{rel}/{name}")))
            .collect()
    }

    /// Takes the file `rel` out of `files`, with its bytes. A link is no file.
    ///
    /// # Errors
    ///
    /// Why it is not there to take.
    pub fn claim(&self, files: &mut BTreeSet<String>, rel: &str) -> Result<Vec<u8>, String> {
        let path = self.root.join(rel);
        if !files.contains(rel) || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return Err("no file is here".to_owned());
        }
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        files.remove(rel);
        Ok(bytes)
    }

    /// Holds `text` to one plain line: not empty, with no space at its ends
    /// and no control character.
    pub fn plain(&mut self, what: impl Display, text: &str) {
        if !plain(text) {
            self.problems.push(format!("{what} is not one plain line"));
        }
    }

    /// Holds each of `texts` that is there, by its name at `at`, to one plain
    /// line.
    pub fn each_plain<'t>(
        &mut self,
        at: impl Display,
        texts: impl IntoIterator<Item = (&'t str, Option<&'t String>)>,
    ) {
        for (name, text) in texts {
            if let Some(text) = text {
                self.plain(format_args!("{at}: {name}"), text);
            }
        }
    }

    /// Holds `days` to dates alone, each no earlier than the one before it.
    pub fn days<'d>(&mut self, at: impl Display, days: impl IntoIterator<Item = &'d Datetime>) {
        let days: Vec<_> = days.into_iter().map(date).collect();
        if days.contains(&None) || !days.is_sorted() {
            let why = "its days are dates with no time, each no earlier than the one before";
            self.refuse(at, why);
        }
    }

    /// Holds `text` to one plain line of at most `limit` characters that
    /// Markdown would set as it stands.
    pub fn line(&mut self, what: impl Display, text: &str, limit: impl Into<Option<usize>>) {
        if !plain(text) || !unmarked(text) {
            self.problems
                .push(format!("{what} must be plain text on one line"));
        } else if !is_nfc(text) {
            self.problems.push(format!("{what} must be in NFC"));
        } else if let Some(limit) = limit.into()
            && text.chars().count() > limit
        {
            self.problems
                .push(format!("{what} must have at most {limit} characters"));
        }
    }

    /// Holds `names` to names that are `known`, each given once.
    pub fn each_once<T: AsRef<str>>(
        &mut self,
        at: impl Display,
        names: &[T],
        known: impl Fn(&str) -> bool,
    ) {
        let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
        for (i, name) in names.iter().enumerate() {
            if names[..i].contains(name) {
                self.refuse(&at, format!("it names {name} twice"));
            } else if !known(name) {
                self.refuse(&at, format!("there is no {name}"));
            }
        }
    }

    /// Holds `text` to the Markdown a page may set.
    pub fn markdown(&mut self, at: impl Display, text: &str) {
        self.take(at, markdown::render(text));
    }

    /// Holds `text` to that, and each quotation in it to a source beside it.
    pub fn prose(&mut self, at: impl Display, text: &str) {
        self.markdown(&at, text);
        self.sourced(at, text);
    }

    /// Holds each quotation in `text` to a source beside it.
    pub fn sourced(&mut self, at: impl Display, text: &str) {
        for quotation in markdown::unsourced(text) {
            self.refuse(
                &at,
                format!("no source stands beside its quotation \"{quotation}\""),
            );
        }
    }
}

/// Whether Markdown reads `text` as one paragraph of these words alone.
fn unmarked(text: &str) -> bool {
    let mut words = String::new();
    let mut events = Parser::new_ext(text, Options::empty());
    let one = matches!(events.next(), Some(Event::Start(Tag::Paragraph)));
    one && events.all(|event| match event {
        Event::Text(part) => {
            words += &part;
            true
        }
        event => event == Event::End(TagEnd::Paragraph),
    }) && words == text
}
