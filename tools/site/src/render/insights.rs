//! The insights of a page, in a section of its own.

use super::Site;
use crate::entry::{Entry, NOTES};
use crate::insight::{BEYOND, Casting, How, Insight, LEAD};
use crate::markdown::render_linked;
use crate::piece::{Piece, join, link, text};
use crate::text::listed;

/// The insights that stand at `home`, the pointers from a station to those
/// about it that stand elsewhere, and those that did not hold. Once the first
/// sequence has its page, those raised in it all stand there, which `first`
/// asks for, and nowhere else.
pub(super) fn insights(site: &Site, first: bool, home: &str) -> Result<Piece, String> {
    let of_first = |insight: &&Insight| {
        let raised = casting(site, &insight.raised);
        (site.active && raised.is_ok_and(Entry::in_first_sequence)) == first
    };
    let (here, elsewhere): (Vec<&Insight>, Vec<&Insight>) = site
        .insights
        .iter()
        .filter(of_first)
        .partition(|insight| first || insight.home == home);
    let (stand, lost): (Vec<&Insight>, Vec<&Insight>) = here
        .into_iter()
        .partition(|insight| insight.not_held.is_none());
    let station = home
        .strip_prefix("/wheel/stations/")
        .and_then(|home| home.strip_suffix('/'));
    let beyond: Vec<&Insight> = elsewhere
        .into_iter()
        .filter(|insight| insight.not_held.is_none())
        .filter(|insight| {
            insight
                .about
                .iter()
                .any(|about| Some(about.as_str()) == station)
        })
        .collect();
    let asserts = !stand.is_empty() || !beyond.is_empty();
    if !asserts && lost.is_empty() {
        return Ok(Piece::default());
    }
    // Inside a pass the headings are one level lower.
    let level = if home.contains('#') { 3 } else { 2 };
    let mut out = heading(level, "", &text("Insights"));
    if asserts {
        out = out + paragraph(&text(LEAD));
    }
    for insight in stand {
        out = out + in_full(site, level + 1, insight)?;
    }
    if !beyond.is_empty() {
        let pointer = |insight: &Insight| {
            let page = insight.home.split('#').next().unwrap_or_default();
            let to = format!("{page}#{}", insight.id);
            let item = link(&insight.statement, &to) + " " + standing(insight);
            Piece {
                html: format!("<li>{}</li>\n", item.html),
                md: format!("- {}\n", item.md),
            }
        };
        out = out + paragraph(&text(BEYOND)) + list(beyond.into_iter().map(pointer));
    }
    if !lost.is_empty() {
        let lost: Result<Vec<Piece>, String> = lost
            .into_iter()
            .map(|insight| did_not_hold(site, insight))
            .collect();
        out = out + heading(level + 1, "", &text("Raised and not held")) + list(lost?);
    }
    out.html = format!("<section class=\"insights\">\n{}</section>\n", out.html);
    Ok(out)
}

fn heading(level: usize, id: &str, words: &Piece) -> Piece {
    let (mut html, mut md) = (String::new(), String::new());
    if !id.is_empty() {
        (html, md) = (format!(" id=\"{id}\""), format!("\n<a id=\"{id}\"></a>"));
    }
    Piece {
        html: format!("<h{level}{html}>{}</h{level}>\n", words.html),
        md: format!("{md}\n{} {}\n", "#".repeat(level), words.md),
    }
}

fn paragraph(words: &Piece) -> Piece {
    Piece {
        html: format!("<p>{}</p>\n", words.html),
        md: format!("\n{}\n", words.md),
    }
}

fn list(items: impl IntoIterator<Item = Piece>) -> Piece {
    let items = items
        .into_iter()
        .reduce(|all, item| all + item)
        .unwrap_or_default();
    Piece {
        html: format!("<ul>\n{}</ul>\n", items.html),
        md: format!("\n{}", items.md),
    }
}

/// An insight that stands, in full.
fn in_full(site: &Site, level: usize, insight: &Insight) -> Result<Piece, String> {
    let rests = insight
        .rests
        .iter()
        .map(|face| linked(site, face, How::Making));
    let rests = text("Rests on: ") + names(rests.collect::<Result<_, _>>()?) + ".";
    // The line names each casting, and makes no grade of their count. Untested
    // speaks of what is recorded: the site cannot know that nothing made since
    // bears on the insight.
    let word = text(standing(insight));
    let bold = Piece {
        html: format!("<strong>{}</strong> ", word.html),
        md: format!("**{}** ", word.md),
    };
    let borne = if insight.borne_out.is_empty() {
        text(" No later casting is recorded as testing it.")
    } else {
        borne_out(site, &insight.borne_out)?
    };
    let said = written(site, &insight.text)?;
    let test = written(site, &insight.test)?;
    // A test is one paragraph, which its label opens.
    let label = "What would test it: ";
    let test = Piece {
        html: test.html.replacen("<p>", &format!("<p>{label}"), 1),
        md: format!("\n{label}{}\n", test.md),
    };
    let said = Piece {
        md: format!("\n{}\n", said.md),
        ..said
    };
    Ok(heading(level, &insight.id, &text(&insight.statement))
        + said
        + paragraph(&rests)
        + paragraph(&(bold + raised(site, insight)? + borne))
        + test)
}

/// The one reporting item of an insight that did not hold.
fn did_not_hold(site: &Site, insight: &Insight) -> Result<Piece, String> {
    let Some(not_held) = &insight.not_held else {
        return Ok(Piece::default());
    };
    let mut course = raised(site, insight)?;
    // A making that went against it is told in the record's own words.
    if let Some(Casting { by, how: How::Wear }) = &not_held.against {
        course = course + " Gone against in the wear of " + linked(site, by, How::Wear)? + ".";
    }
    let (id, told) = (&insight.id, written(site, &not_held.text)?);
    Ok(Piece {
        html: format!(
            "<li id=\"{id}\">{}<p>{}</p>\n</li>\n",
            told.html, course.html
        ),
        md: format!(
            "- <a id=\"{id}\"></a>{}\n\n  {}\n",
            told.md.replace('\n', "\n  "),
            course.md
        ),
    })
}

/// A record's own text, with the glossary's terms linked.
fn written(site: &Site, words: &str) -> Result<Piece, String> {
    Ok(Piece {
        html: render_linked(words, &site.links)?,
        md: words.trim().to_owned(),
    })
}

/// How an insight that is not lost stands, in one word.
fn standing(insight: &Insight) -> &'static str {
    if insight.borne_out.is_empty() {
        "Untested."
    } else {
        "Held."
    }
}

/// Where the present words date from.
fn raised(site: &Site, insight: &Insight) -> Result<Piece, String> {
    let line = text("Raised at the making of ") + text(&casting(site, &insight.raised)?.name);
    Ok(match &insight.reworded_after {
        Some(after) => line + " and reworded after " + text(&casting(site, after)?.name),
        None => line,
    } + ".")
}

/// The sentence that names each casting that has borne the words out, those
/// that did so in their making before those that did in their wear.
fn borne_out(site: &Site, castings: &[Casting]) -> Result<Piece, String> {
    let mut told = Vec::new();
    let mut several = false;
    for (how, lead) in [(How::Making, "by "), (How::Wear, "in the wear of ")] {
        let of = castings.iter().filter(|casting| casting.how == how);
        let of: Vec<Piece> = of
            .map(|c| linked(site, &c.by, how))
            .collect::<Result<_, _>>()?;
        several |= of.len() > 1;
        if !of.is_empty() {
            told.push(text(lead) + names(of));
        }
    }
    // A comma parts the two kinds where either names several.
    let between = if several { ", and " } else { " and " };
    Ok(text(" Borne out ") + join(told, between) + ".")
}

/// A casting by its name, which leads to its entry, or, for its wear, to the
/// entry's Field notes.
fn linked(site: &Site, face: &str, how: How) -> Result<Piece, String> {
    let entry = casting(site, face)?;
    let notes = match how {
        How::Making => String::new(),
        How::Wear => format!("#{NOTES}"),
    };
    Ok(link(&entry.name, &(entry.path() + &notes)))
}

fn casting<'a>(site: &'a Site, face: &str) -> Result<&'a Entry, String> {
    let entry = site.entries.iter().find(|entry| entry.face() == Some(face));
    entry.ok_or_else(|| format!("no published entry's face is {face}"))
}

/// Names as a sentence lists them.
fn names(names: Vec<Piece>) -> Piece {
    let (html, md): (Vec<String>, Vec<String>) =
        names.into_iter().map(|name| (name.html, name.md)).unzip();
    Piece {
        html: listed(&html, "and"),
        md: listed(&md, "and"),
    }
}
