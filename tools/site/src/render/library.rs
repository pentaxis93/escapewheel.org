//! The Library: its page, its texts, and the glossary, whose terms its texts
//! bear out.

use super::{GLOSSARY, LIBRARY, Page, Site, alphabetical, article, copy};
use crate::glossary::Term;
use crate::html::escape;
use crate::markdown;
use crate::piece::{Piece, Step, join, link, path};

/// The Library's page, where each shelf answers the old bookmarks of its pass,
/// as that pass's place on the Hub does.
pub(super) fn page(site: &Site) -> Option<Page> {
    let library = &site.library;
    if library.copy.is_empty() {
        return None;
    }
    let (mut html, mut md) = (library.html.clone(), copy::twin(LIBRARY.1, &library.copy));
    for shelf in &library.shelves {
        let heading = format!("<h2 id=\"{}\">", shelf.id);
        let written = format!("{{#{}}}", shelf.id);
        for old in site.redirects.bookmarks("hub", &shelf.id) {
            html = html.replacen(&heading, &format!("<span id=\"{old}\"></span>{heading}"), 1);
            let mut lines = md.lines();
            let line = lines.find(|line| line.starts_with('#') && line.ends_with(&written));
            if let Some(at) = line.and_then(|line| md.find(line)) {
                md.insert_str(at, &format!("<a id=\"{old}\"></a>\n\n"));
            }
        }
    }
    let html = article("method library", LIBRARY.1, &html);
    Some(site.page(
        LIBRARY,
        "Source texts the Wheel rests on, each in a named edition.",
        Piece { html, md },
    ))
}

/// A page for each text, between its neighbors on the shelves, with its notes
/// over and under its words.
pub(super) fn texts(site: &Site) -> Result<Vec<Page>, String> {
    let texts = &site.library.texts;
    let step = |i: usize| {
        let text = texts.get(i)?;
        Some(Step::new(&text.title, &text.path()))
    };
    let page = |(i, text): (usize, &crate::library::Text)| {
        let title = &text.title;
        let up = Step::new(&text.shelf.name, &text.shelf.path());
        let way = path(i.checked_sub(1).and_then(step), Some(up), step(i + 1));
        let [over, under] = text.notes();
        let html = format!(
            "{}<div class=\"reading\">\n{}</div>\n{}",
            markdown::render(&over)?,
            text.html,
            markdown::render(&under)?
        );
        let words = text.words.trim_end();
        let md = format!("{over}\n\n---\n\n{words}\n\n---\n\n{under}{}", way.md);
        Ok(site.page(
            (&text.path(), title),
            &text.edition,
            Piece {
                html: article("method library", title, &html) + &way.html,
                md: copy::twin(title, &md),
            },
        ))
    };
    texts.iter().enumerate().map(page).collect()
}

/// The glossary: each term under its own anchor, with its definition, the
/// pages that use it, and the texts of the Library that bear it out. It comes
/// after every page whose terms it locates.
pub(super) fn glossary(site: &Site, pages: &[Page]) -> Result<Page, String> {
    let mut terms: Vec<&Term> = site.terms.iter().collect();
    terms.sort_by_key(|term| (alphabetical(&term.name), &term.name));
    let (mut letters, mut list, mut md) = (String::new(), String::new(), String::new());
    let (mut letter, mut searched) = (None, Vec::new());
    for term in terms {
        let (anchor, name) = (term.anchor(), escape(&term.name));
        let initial = alphabetical(&term.name).chars().next();
        if initial != letter {
            letter = initial;
            let initial: String = initial.iter().flat_map(|c| c.to_uppercase()).collect();
            letters += &format!("<a href=\"#{anchor}\">{initial}</a>");
        }
        let used = pages.iter().filter(|page| page.terms.contains(&anchor));
        let used = join(used.map(|page| link(page.name(), &page.path)), ", ");
        let held = site.library.holding(term);
        let definition =
            markdown::render_linked(&term.definition, &site.links.page().except(&anchor))?;
        list +=
            &format!("<dt id=\"{anchor}\"><a href=\"#{anchor}\">{name}</a></dt><dd>{definition}");
        md += &format!("\n## {}\n\n{}\n", term.name, term.definition.trim_end());
        if !used.md.is_empty() {
            list += &format!("<p class=\"locators\">{}</p>", used.html);
            md += &format!("\n{}\n", used.md);
        }
        list += &format!("{}</dd>\n", markdown::render(&held)?);
        if !held.is_empty() {
            md += &format!("\n{held}");
        }
        searched.push((format!("#{anchor}"), term.name.clone(), definition));
    }
    let html = format!(
        "<nav class=\"letters\" aria-label=\"Letters\">{letters}</nav>\n<dl class=\"terms\">\n{list}</dl>\n"
    );
    Ok(Page {
        searched,
        ..site.page(
            GLOSSARY,
            "The Wheel's technical vocabulary, with its sources in the traditions.",
            Piece {
                html: article("glossary", GLOSSARY.1, &html),
                md: format!("# {}\n{md}", GLOSSARY.1),
            },
        )
    })
}
