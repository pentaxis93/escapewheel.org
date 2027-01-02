//! The tags' pages: their index, a page for each facet in use, and one for
//! each of its tags.

use super::places::{named, titled};
use super::{Page, Site, alphabetical, describe, small_linked};
use crate::entry::Entry;
use crate::html::escape;
use crate::piece::{Piece, link, text};
use crate::tags::{ELEMENTS, FACETS, Facet};

/// The tags' index.
pub(super) const TAGS: &str = "/tags/";

/// A facet's page, as `/tags/condition/`.
fn facet_path(facet: &Facet) -> String {
    format!("{TAGS}{}/", facet.key)
}

/// A tag's page, under its facet's, as `/tags/condition/rumination/`.
pub(super) fn tag_path(facet: &Facet, value: &str) -> String {
    format!("{TAGS}{}/{value}/", facet.key)
}

/// A facet in use, with its values, each with its entries in the Wheel's
/// order.
type Faceted<'a> = (&'static Facet, Vec<(&'a str, Vec<&'a Entry>)>);

/// The tags in use, by facet in the facets' order: the elements in their own
/// order, and any other value in alphabetical order.
fn tags(entries: &[Entry]) -> Vec<Faceted<'_>> {
    let values = |facet: &Facet| {
        let mut values: Vec<(&str, Vec<&Entry>)> = Vec::new();
        for entry in entries {
            let facets = entry.facets().into_iter();
            for value in facets.filter(|(f, _)| *f == facet).flat_map(|(_, v)| v) {
                match values.iter_mut().find(|(v, _)| *v == value) {
                    Some((_, of)) => of.push(entry),
                    None => values.push((value, vec![entry])),
                }
            }
        }
        values.sort_by_key(|(v, _)| {
            let place = ELEMENTS.iter().position(|element| element == v);
            (place, alphabetical(v), (*v).to_owned())
        });
        values
    };
    FACETS
        .iter()
        .map(|facet| (facet, values(facet)))
        .filter(|(_, values)| !values.is_empty())
        .collect()
}

/// The tags' index, and a page for each facet in use and each of its tags; with
/// no tag, none of them.
pub(super) fn pages(site: &Site) -> Vec<Page> {
    let tags = tags(&site.entries);
    let mut pages = Vec::new();
    if !tags.is_empty() {
        let what = "The tags of the Wheel's entries, by facet.";
        pages.push(site.page((TAGS, "Tags"), what, index(site, &tags)));
    }
    for faceted in &tags {
        let (key, label) = (faceted.0.key, faceted.0.label);
        let (path, title) = (
            facet_path(faceted.0),
            format!("{} · Tags", faceted.0.heading),
        );
        pages.push(site.page((&path, &title), faceted.0.note, facet(site, faceted)));
        for (value, of) in &faceted.1 {
            let shown = site.words.shown(value);
            let (path, title) = (tag_path(faceted.0, value), format!("{shown} · {label}"));
            let what = format!("The Wheel's entries tagged {key}: {shown}.");
            pages.push(site.page((&path, &title), &what, tag(site, faceted.0, value, of)));
        }
    }
    pages
}

/// A tag's page: its facet over its value, and its entries, each as a station
/// stands on its part's page, with its face, its station's name and line, and
/// its own name. A face with no station stands under its own name and line.
fn tag(site: &Site, facet: &Facet, value: &str, of: &[&Entry]) -> Piece {
    let shown = site.words.shown(value);
    let line = |line: &str| format!("<span class=\"line\">{}</span>", escape(line));
    let (mut html, mut md) = (String::new(), String::new());
    for entry in of {
        let (to, name) = (entry.path(), titled(entry).html);
        let dial = small_linked(entry);
        let what = match (entry.apart_line(), site.place(entry)) {
            (Some(own), _) => format!(
                "<a class=\"entry-link name\" href=\"{to}\">{name}</a>{}",
                line(own)
            ),
            (None, place) => format!(
                "{}<a class=\"entry-link\" href=\"{to}\">{name}</a>",
                place.map_or_else(String::new, |p| format!(
                    "<span class=\"name\">{}</span>{}",
                    p.numbered().html,
                    p.station.line.as_deref().map_or_else(String::new, line)
                ))
            ),
        };
        html += &format!(
            "<li class=\"station made\">\n{dial}<div class=\"what\">{what}</div>\n</li>\n"
        );
        let what = describe(site, entry);
        md += &format!("- {}: {what}\n", named(entry, &site.parts).to(&to).md);
    }
    let up = facet_path(facet);
    Piece {
        html: format!(
            "<article class=\"tag-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{up}\">{}</a><h1>{}</h1></header>\n<ol class=\"stations\">\n{html}</ol>\n</article>\n",
            facet.label,
            escape(&shown)
        ),
        md: format!("# {shown}\n\n[{}]({up})\n\n{md}", facet.label),
    }
}

/// What a facet is, and its values in use, as one flowing list.
fn values(site: &Site, (facet, values): &Faceted) -> Piece {
    let tags: Vec<Piece> = values
        .iter()
        .map(|(value, _)| link(&site.words.shown(value), &tag_path(facet, value)))
        .collect();
    let items: String = tags
        .iter()
        .map(|t| format!("<li>{}</li>", t.html))
        .collect();
    let lines: String = tags.iter().map(|t| format!("- {}\n", t.md)).collect();
    let note = text(facet.note);
    Piece {
        html: format!(
            "<p class=\"facet-note\">{}</p>\n<ul class=\"tag-index\">{items}</ul>\n",
            note.html
        ),
        md: format!("{}\n\n{lines}", note.md),
    }
}

/// A facet's page: what it is, and its values.
fn facet(site: &Site, faceted: &Faceted) -> Piece {
    let (heading, values) = (faceted.0.heading, values(site, faceted));
    Piece {
        html: format!(
            "<article class=\"tag-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{TAGS}\">Tags</a><h1>{heading}</h1></header>\n{}</article>\n",
            values.html
        ),
        md: format!("# {heading}\n\n[Tags]({TAGS})\n\n{}", values.md),
    }
}

/// The tags' index: each facet in use under its name, which leads to its
/// page, with what it is and its values.
fn index(site: &Site, tags: &[Faceted]) -> Piece {
    let (mut html, mut md) = (String::new(), String::new());
    for faceted in tags {
        let (facet, values) = (faceted.0, values(site, faceted));
        html += &format!(
            "<section class=\"facet\" aria-labelledby=\"{key}\"><h2 class=\"label\" id=\"{key}\">{}</h2>\n{}</section>\n",
            link(facet.heading, &facet_path(facet)).html,
            values.html,
            key = facet.key,
        );
        md += &format!("\n## {}\n\n{}", facet.heading, values.md);
    }
    Piece {
        html: format!("<article class=\"tag-page\">\n<h1>Tags</h1>\n{html}</article>\n"),
        md: format!("# Tags\n{md}"),
    }
}
