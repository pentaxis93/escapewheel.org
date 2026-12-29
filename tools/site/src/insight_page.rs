//! The Insights section of a page, made once for the page and for its
//! Markdown twin, so that the two cannot come to say different things.

use std::fmt::Write as _;

use pulldown_cmark::{Event, Parser, Tag};

use crate::destination::entry_path;
use crate::html::escape;
use crate::insight::{BEYOND, Casting, Home, How, Insight, LEAD, Record, Standing, as_read};
use crate::markdown::{self, Links};
use crate::render::{md_text, section_anchor};
use crate::source::{Entry, Face};

type Entries = [(Entry, Option<Face>)];

/// A home's section in both forms, each empty where the home has nothing to
/// show.
#[derive(Debug, Default)]
pub(crate) struct Section {
    pub html: String,
    pub md: String,
}

impl Section {
    /// Sets the Markdown after `twin`, a blank line between them.
    pub(crate) fn after(&self, twin: &mut String) {
        if !self.md.is_empty() {
            twin.truncate(twin.trim_end().len());
            twin.push_str("\n\n");
            twin.push_str(&self.md);
        }
    }
}

/// How a form writes a name, and a link.
struct Form {
    plain: fn(&str) -> String,
    link: fn(&str, &str) -> String,
}

const HTML: Form = Form {
    plain: escape,
    link: |name, to| format!("<a href=\"{to}\">{}</a>", escape(name)),
};

const MARKDOWN: Form = Form {
    plain: |text| unled(&md_text(text)),
    link: |name, to| format!("[{}]({to})", (MARKDOWN.plain)(name)),
};

/// Markdown that closes no link, written so that the twin's writer, which
/// reads every `](` as the start of an address, leaves it be. It reads the
/// same.
fn unled(text: &str) -> String {
    text.replace("](", "]\\(")
}

/// A record's words as the twin carries them: each bracket that nothing yet
/// escapes is escaped, so that no definition elsewhere on the page makes a
/// link of them, and every `](` is unled. They read the same.
fn literal(text: &str) -> String {
    let mut out = String::new();
    let mut slashes = 0;
    for c in text.chars() {
        if matches!(c, '[' | ']') && slashes % 2 == 0 {
            out.push('\\');
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    unled(&out)
}

/// A record's text as the twin carries it: as written, but for the brackets
/// and marks that are not a link's own. In an address the `]` of a `](` is
/// written `%5D`, as the page's link writes it.
fn twin_text(text: &str) -> String {
    let mut out = String::new();
    let mut from = 0;
    for (event, range) in Parser::new(text).into_offset_iter() {
        if let Event::Start(Tag::Link { dest_url, .. }) = event {
            // The check holds a link's source to `[words](address)`.
            let address = range.end - dest_url.len() - ")".len();
            out.push_str(&literal(&text[from..range.start]));
            out.push('[');
            out.push_str(&literal(&text[range.start + 1..address - "](".len()]));
            out.push_str("](");
            out.push_str(&text[address..range.end].replace("](", "%5D("));
            from = range.end;
        }
    }
    out.push_str(&literal(&text[from..]));
    out
}

/// The section of `home`: the insights that stand there, the pointers from a
/// station to those about it that stand elsewhere, and those that did not
/// hold. The records' texts are linked by the page's `links`, so call this
/// where the section stands on the page.
pub(crate) fn section(
    home: &Home,
    insights: &[Insight],
    entries: &Entries,
    links: &Links,
) -> Result<Section, String> {
    let (stand, lost): (Vec<&Insight>, Vec<&Insight>) = insights
        .iter()
        .filter(|i| i.home == *home)
        .partition(|i| i.record.not_held.is_none());
    let beyond: Vec<&Insight> = match home {
        Home::Station(key) => insights
            .iter()
            .filter(|i| {
                i.home != *home && i.record.not_held.is_none() && i.record.about.contains(key)
            })
            .collect(),
        _ => Vec::new(),
    };
    let asserts = !stand.is_empty() || !beyond.is_empty();
    if !asserts && lost.is_empty() {
        return Ok(Section::default());
    }
    // Inside a pass the headings are one level lower.
    let level = if matches!(home, Home::Pass { .. }) {
        3
    } else {
        2
    };
    let (marks, under) = ("#".repeat(level), level + 1);
    let mut out = Section {
        html: format!("<section class=\"insights\">\n<h{level}>Insights</h{level}>\n"),
        md: format!("{marks} Insights\n"),
    };
    if asserts {
        let _ = writeln!(out.html, "<p>{}</p>", escape(LEAD));
        let _ = write!(out.md, "\n{LEAD}\n");
    }
    for insight in stand {
        in_full(&mut out, under, insight, entries, links)
            .map_err(|e| format!("site/insights/{}.toml: {e}", insight.id))?;
    }
    if !beyond.is_empty() {
        let _ = writeln!(out.html, "<p>{}</p>\n<ul>", escape(BEYOND));
        let _ = write!(out.md, "\n{BEYOND}\n\n");
        for insight in beyond {
            let to = format!("{}#{}", insight.page, insight.id);
            let statement = insight.record.statement.as_deref().unwrap_or_default();
            let word = word(&insight.record);
            let _ = writeln!(out.html, "<li>{} {word}</li>", (HTML.link)(statement, &to));
            let _ = writeln!(out.md, "- {} {word}", (MARKDOWN.link)(statement, &to));
        }
        out.html.push_str("</ul>\n");
    }
    if !lost.is_empty() {
        let _ = writeln!(out.html, "<h{under}>Raised and not held</h{under}>\n<ul>");
        let _ = write!(out.md, "\n{marks}# Raised and not held\n\n");
        for insight in lost {
            did_not_hold(&mut out, insight, entries, links)
                .map_err(|e| format!("site/insights/{}.toml: {e}", insight.id))?;
        }
        out.html.push_str("</ul>\n");
    }
    out.html.push_str("</section>\n");
    Ok(out)
}

/// An insight that stands, in full, at its home.
fn in_full(
    out: &mut Section,
    level: usize,
    insight: &Insight,
    entries: &Entries,
    links: &Links,
) -> Result<(), String> {
    let Insight { id, record, .. } = insight;
    let statement = record.statement.as_deref().unwrap_or_default();
    let text = as_read(record.text.as_deref().unwrap_or_default());
    let test = as_read(record.test.as_deref().unwrap_or_default());
    let rests = |form: &Form| -> Result<String, String> {
        let castings = record.rests.iter().flatten();
        let names: Result<Vec<String>, String> = castings
            .map(|face| linked(entries, face, How::Making, form))
            .collect();
        Ok(format!("Rests on: {}.", list(&names?)))
    };
    // The line names each casting, and makes no grade of their count. Untested
    // speaks of what is recorded: the site cannot know that nothing made since
    // bears on the insight.
    let standing = |form: &Form| -> Result<String, String> {
        let mut line = raised(entries, record, form)?;
        if record.standing() == Standing::Held {
            line.push_str(&borne_out(entries, &record.borne_out, form)?);
        } else {
            line.push_str(" No later casting is recorded as testing it.");
        }
        Ok(line)
    };
    let word = word(record);

    let _ = write!(
        out.html,
        "<h{level} id=\"{id}\">{}</h{level}>\n{}<p>{}</p>\n<p><strong>{word}</strong> {}</p>\n",
        escape(statement),
        markdown::render_linked(&text, links)?,
        rests(&HTML)?,
        standing(&HTML)?,
    );
    // A test is one paragraph, which the label opens.
    let tested = markdown::render_linked(&test, links)?;
    let tested = tested.strip_prefix("<p>").unwrap_or(&tested);
    let _ = write!(out.html, "<p>What would test it: {tested}");
    // A # that ends a heading would close it.
    let heading = (MARKDOWN.plain)(statement).replace('#', "\\#");
    let _ = write!(
        out.md,
        "\n<a id=\"{id}\"></a>\n{} {heading}\n\n{text}\n\n{}\n\n**{word}** {}\n\nWhat would test it: {test}\n",
        "#".repeat(level),
        rests(&MARKDOWN)?,
        standing(&MARKDOWN)?,
        text = twin_text(&text),
        test = twin_text(&test),
    );
    Ok(())
}

/// The one reporting item of an insight that did not hold.
fn did_not_hold(
    out: &mut Section,
    insight: &Insight,
    entries: &Entries,
    links: &Links,
) -> Result<(), String> {
    let Insight { id, record, .. } = insight;
    let Some(not_held) = &record.not_held else {
        return Ok(());
    };
    let course = |form: &Form| -> Result<String, String> {
        let mut line = raised(entries, record, form)?;
        // A making that went against it is told in the record's own words.
        if let Some(Casting { by, how: How::Wear }) = &not_held.against {
            let name = linked(entries, by, How::Wear, form)?;
            let _ = write!(line, " Gone against in the wear of {name}.");
        }
        Ok(line)
    };
    let text = as_read(&not_held.text);
    let _ = write!(
        out.html,
        "<li id=\"{id}\">{}<p>{}</p>\n</li>\n",
        markdown::render_linked(&text, links)?,
        course(&HTML)?,
    );
    let _ = write!(
        out.md,
        "- <a id=\"{id}\"></a>{}\n\n  {}\n",
        twin_text(&text).replace('\n', "\n  "),
        course(&MARKDOWN)?,
    );
    Ok(())
}

/// A standing that asserts, in one word.
fn word(record: &Record) -> &'static str {
    if record.standing() == Standing::Held {
        "Held."
    } else {
        "Untested."
    }
}

/// Where the present words date from.
fn raised(entries: &Entries, record: &Record, form: &Form) -> Result<String, String> {
    let name = |face| entry(entries, face).map(|e| (form.plain)(&e.facts.name));
    let mut line = format!("Raised at the making of {}", name(&record.raised)?);
    if let Some(after) = &record.reworded_after {
        let _ = write!(line, " and reworded after {}", name(after)?);
    }
    line.push('.');
    Ok(line)
}

/// The sentence that names each casting that has borne the words out, those
/// that did so in their making before those that did in their wear.
fn borne_out(entries: &Entries, castings: &[Casting], form: &Form) -> Result<String, String> {
    let of = |how: How| -> Result<Vec<String>, String> {
        castings
            .iter()
            .filter(|c| c.how == how)
            .map(|c| linked(entries, &c.by, how, form))
            .collect()
    };
    let kinds = [("by", of(How::Making)?), ("in the wear of", of(How::Wear)?)];
    // A comma parts the two kinds where either names several.
    let comma = if kinds.iter().any(|(_, names)| names.len() > 1) {
        ","
    } else {
        ""
    };
    let told: Vec<String> = kinds
        .iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(how, names)| format!("{how} {}", list(names)))
        .collect();
    Ok(format!(
        " Borne out {}.",
        told.join(&format!("{comma} and "))
    ))
}

/// A casting by its name, as a link to its entry, or, for its wear, to the
/// entry's Field notes.
fn linked(entries: &Entries, face: &str, how: How, form: &Form) -> Result<String, String> {
    let entry = entry(entries, face)?;
    let mut to = entry_path(entry);
    if how == How::Wear {
        let _ = write!(to, "#{}", section_anchor("Field notes"));
    }
    Ok((form.link)(&entry.facts.name, &to))
}

fn entry<'a>(entries: &'a Entries, face: &str) -> Result<&'a Entry, String> {
    entries
        .iter()
        .map(|(entry, _)| entry)
        .find(|entry| entry.face() == Some(face))
        .ok_or_else(|| format!("no published entry's face is {face}"))
}

/// Names as a sentence lists them.
fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [one, other] => format!("{one} and {other}"),
        [first @ .., last] => format!("{}, and {last}", first.join(", ")),
    }
}
