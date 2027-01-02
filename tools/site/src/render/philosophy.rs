//! The Philosophy: its opening page, and a page for each essay and each
//! chapter of one.

use super::wheel::figure;
use super::{PHILOSOPHY, Page, Site, article, copy, sections, strand_mark};
use crate::html::escape;
use crate::markdown::{self, lines};
use crate::philosophy::{self, Essay};
use crate::piece::{Piece, Step, link, path, text};

const MAGIC: &str = "magic-as-technique";

/// The addresses of the six-essay edition, each with the section of Magic as
/// technique that took its argument in, or with none for the essay itself.
const FORMER: [(&str, &str); 3] = [
    ("clarke-read-backwards", ""),
    ("engineering", "an-idea-met-again"),
    ("one-mind", "one-mind"),
];

const BOOKMARKS: &str =
    "<script type=\"module\" src=\"/assets/philosophy-bookmarks.js\"></script>\n";

/// The opening page: its title, then the essay that opens its copy, set in the
/// lead's type, then the rest of the copy, from its first heading, as a page
/// of copy is set, and the list of the essays.
pub(super) fn index(site: &Site) -> Result<Page, String> {
    let (written, essays) = (&site.philosophy.intro, &site.philosophy.essays);
    let mut blocks = markdown::set(written, &site.links, &sections(written))?;
    let level = |c: char| c.is_ascii_digit();
    let heading = |block: &String| {
        block
            .strip_prefix("<h")
            .is_some_and(|tag| tag.starts_with(level))
    };
    let at = blocks.iter().position(heading).unwrap_or(blocks.len());
    let rest = blocks.split_off(at).concat();
    let mut html = String::new();
    if !blocks.is_empty() {
        html += &lead(site, blocks, &markdown::named(written)[..at])?;
    }
    html += &rest;
    let mut md = copy::twin(PHILOSOPHY.1, written);
    if !essays.is_empty() {
        let list = contents(essays);
        html += &list.html;
        md += &format!("\n{}", list.md);
    }
    Ok(site.page(
        PHILOSOPHY,
        "The ideas the Wheel rests on: Chora, Zoe, and the Braid, the five domains, and magic as technique.",
        Piece {
            html: article("philosophy", PHILOSOPHY.1, &html),
            md,
        },
    ))
}

/// The essays by name, each with its sections and its chapters, under the
/// fragments the opening page gave them when it held them all.
fn contents(essays: &[Essay]) -> Piece {
    let (mut html, mut md) = (String::new(), String::new());
    for essay in essays.iter().filter(|e| e.parent().is_none()) {
        let (at, id, former) = (essay.path(), essay.fragment(), former(essay, essays));
        html += &format!(
            "<li><a id=\"{id}\" href=\"{at}\"><span>{former}{}</span><span class=\"zone-arrow\" aria-hidden=\"true\">→</span></a>\n",
            escape(&essay.title)
        );
        let kept = if essay.explicit_id {
            format!("<a id=\"{id}\"></a>")
        } else {
            String::new()
        };
        md += &format!("1. {kept}{former}{}\n", link(&essay.title, &at).md);
        for (id, name) in &essay.sections {
            let to = format!("{at}#{id}");
            html += &format!(
                "<a class=\"essay-section\" id=\"{id}\" href=\"{to}\">{}</a>\n",
                escape(name)
            );
            md += &format!("   - <a id=\"{id}\"></a>{}\n", link(name, &to).md);
        }
        let chapters = chapters(essay, essays);
        html += &format!("{}</li>\n", chapters.html);
        for line in chapters.md.lines() {
            md += &format!("   {line}\n");
        }
    }
    html = format!("<ol class=\"essays\">\n{html}</ol>\n");
    if essays.iter().any(|e| e.parent().is_some()) {
        html += BOOKMARKS;
    }
    Piece { html, md }
}

/// An essay's chapters by name.
fn chapters(essay: &Essay, essays: &[Essay]) -> Piece {
    let mut out = Piece::default();
    for chapter in essays.iter().filter(|e| e.parent() == Some(&essay.id)) {
        let (id, former) = (chapter.fragment(), former(chapter, essays));
        out.html += &format!(
            "<a class=\"essay-section\" id=\"{id}\" href=\"{}\" data-moved-fragment><span>{former}{}</span></a>\n",
            chapter.path(),
            escape(&chapter.title)
        );
        let name = link(&chapter.title, &chapter.path());
        out.md += &format!("- <a id=\"{id}\"></a>{former}{}\n", name.md);
    }
    out
}

/// The former fragments whose argument `essay` now holds, where no essay has
/// them for its own.
fn former(essay: &Essay, essays: &[Essay]) -> String {
    let own = |id: &str| {
        let sections = essays.iter().flat_map(|e| &e.sections);
        essays.iter().any(|e| e.fragment() == id) || sections.map(|(s, _)| s).any(|s| s == id)
    };
    let holds = |section: &str| match section {
        "" => essay.id == MAGIC,
        _ => essay.parent() == Some(MAGIC) && essay.fragment() == section,
    };
    FORMER
        .iter()
        .filter(|(old, section)| holds(section) && !own(old))
        .map(|(old, _)| format!("<span id=\"{old}\" data-moved-fragment></span>"))
        .collect()
}

/// The former addresses, each with the address and title that now answer it.
pub(super) fn moved(site: &Site) -> Vec<(String, String, String)> {
    let essays = &site.philosophy.essays;
    let Some(magic) = essays.iter().find(|e| e.id == MAGIC) else {
        return Vec::new();
    };
    FORMER
        .iter()
        .map(|(old, section)| (format!("{}{old}/", PHILOSOPHY.0), *section))
        .filter(|(old, _)| !essays.iter().any(|e| e.path() == *old))
        .map(|(old, section)| {
            let mut chapters = essays.iter().filter(|e| e.parent() == Some(MAGIC));
            let essay = chapters.find(|e| e.fragment() == section).unwrap_or(magic);
            let mut to = essay.path();
            if essay.sections.iter().any(|(id, _)| id == section) {
                to += &format!("#{section}");
            }
            (old, to, essay.title.clone())
        })
        .collect()
}

/// A page for each essay and chapter, between its neighbors.
pub(super) fn essays(site: &Site) -> Result<Vec<Page>, String> {
    let essays = &site.philosophy.essays;
    let step = |i: usize| essays.get(i).map(|e| Step::new(&e.title, &e.path()));
    let page = |(i, essay): (usize, &Essay)| {
        let up = Step::new(PHILOSOPHY.1, PHILOSOPHY.0);
        let way = path(i.checked_sub(1).and_then(step), Some(up), step(i + 1));
        let dial = if essay.path() == "/philosophy/the-five-domains/" {
            figure(site)
        } else {
            String::new()
        };
        let blocks = markdown::set(&essay.body, &site.links, &sections(&essay.body))?;
        let body = if essay.body.starts_with("**") || !dial.is_empty() {
            lead(site, blocks, &markdown::named(&essay.body))?
        } else {
            blocks.concat()
        };
        let told = &site.destinations[&essay.path()];
        let (compact, mut chapters) = (text(&told.compact), chapters(essay, essays));
        if !chapters.md.is_empty() {
            chapters.html = format!(
                "<nav class=\"essays\" aria-label=\"In this argument\">\n{}</nav>\n{BOOKMARKS}",
                chapters.html
            );
            chapters.md.insert(0, '\n');
        }
        let html = format!(
            "<article class=\"philosophy\">\n<a class=\"up\" href=\"{}\">{}</a>\n<h1 id=\"{}\">{}</h1>\n<p class=\"theme\">{}</p>\n{dial}{}{}{}</article>\n",
            PHILOSOPHY.0,
            PHILOSOPHY.1,
            essay.fragment(),
            escape(&essay.title),
            compact.html,
            body,
            chapters.html,
            way.html,
        );
        let written = format!("{}\n\n{}", compact.md, essay.body);
        let md = copy::twin(&essay.title, &written) + &chapters.md + &way.md;
        let at = (&*essay.path(), &*essay.title);
        Ok(site.page(at, &told.description(), Piece { html, md }))
    };
    essays.iter().enumerate().map(page).collect()
}

/// An opening essay in the lead's type. Where it opens with its ideas, they
/// and the paragraph on what comes of them stand as one figure, drawn beside
/// them: one rule down the gutter; the first idea's mark, open, on one side of
/// it, and the second's, closed, on the other; beside the third, their
/// alternation, the two marks taking turns down the rule, each on its side;
/// and at the rule's end, beside what comes of them, the site's mark, which
/// takes the figure's ink. Nothing in it crosses.
/// `named` says of each block whether it opens with a name in bold.
fn lead(site: &Site, mut blocks: Vec<String>, named: &[bool]) -> Result<String, String> {
    let mut figure = String::new();
    if philosophy::opening(named)? {
        let (open, rest) = site.mark.split_once("<style>").unwrap_or((&site.mark, ""));
        let mark = format!(
            "{open} {}",
            rest.split_once("</style>").map_or("", |(_, r)| r)
        );
        let [clearing, charging, third] = ["clearing", "charging", "third-force"].map(strand_mark);
        figure = format!(
            "<div class=\"genesis\">\n<div class=\"pole clearing\">\n{clearing}{}</div>\n<div class=\"pole charging\">\n{charging}{}</div>\n<div class=\"alternation\">\n<span class=\"braid\">{clearing}{charging}{third}</span>\n{}</div>\n<div class=\"issue\">\n<span class=\"issue-mark\" aria-hidden=\"true\">{}</span>\n{}</div>\n</div>\n",
            blocks[0],
            blocks[1],
            blocks[2],
            mark.trim(),
            blocks[3],
        );
        blocks.drain(..4);
    }
    let rest: String = blocks.iter().map(|block| lines(block)).collect();
    Ok(format!(
        "<section class=\"lead\">\n{figure}{rest}</section>\n"
    ))
}
