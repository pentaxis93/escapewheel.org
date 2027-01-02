//! A station's page.

use super::insights::insights;
use super::places::{Place, answer, answer_to, entries_of, linked, places};
use super::{FIRST_SEQUENCE, Page, STATIONS, Site, copy};
use crate::entry::Entry;
use crate::html::escape;
use crate::markdown::{self, Links};
use crate::piece::{Piece, Step, join, link, path, text};
use crate::redirects::MovedStation;

/// The page of a station that has a text. A primer brings its own title, its
/// line of place, which leads to that place, its links, and its list of
/// workings; any other text stands under the site's own head and links the
/// glossary.
pub(super) fn page(site: &Site, place: &Place) -> Result<Option<Page>, String> {
    let (Some(account), Some(at)) = (place.station.account(), place.station.page()) else {
        return Ok(None);
    };
    let told = &site.destinations[&at];
    let wrong = |e: String| format!("{}: {}: {e}", place.part.file(), told.title);
    let (up, name) = (place.bookmark(), escape(&told.title));
    let (head, lead) = if let Some(own) = account.place {
        let lead = format!("[{own}]({up})");
        let set = markdown::render(&lead).map_err(wrong)?;
        let set = set.replacen("<a ", "<a class=\"up\" ", 1);
        (format!("<h1>{name}</h1>\n{set}"), lead)
    } else {
        let (at, line) = (text(&place.name()), &told.compact);
        let head = format!(
            "<a class=\"up\" href=\"{up}\">{}</a><h1>{name}</h1>\n<p class=\"theme\">{}</p>",
            at.html,
            escape(line)
        );
        (head, format!("{}\n\n{line}", at.to(&up).md))
    };
    let none = Links::default();
    let links = if account.place.is_some() {
        &none
    } else {
        &site.links
    };
    let body = markdown::set(&account.text, links, &account.bookmarks);
    let mut body = Piece {
        html: body.map_err(wrong)?.concat(),
        md: account.text.clone(),
    };
    // The twin gives each address whole, so that a copy of it says where a
    // harmonic stands.
    for (start, id) in account.bookmarks.iter().rev() {
        let url = format!("{}{at}#{id}", site.settings.origin);
        let anchor = format!("<a id=\"{id}\" href=\"{url}\"></a>\n\n");
        body.md.insert_str(*start, &anchor);
    }
    let mut out = Piece {
        html: format!(
            "<article class=\"part-page\">\n<header class=\"part-head\">{head}</header>\n<div class=\"telling\">\n{}</div>\n",
            body.html
        ),
        md: copy::twin(&told.title, &format!("{lead}\n\n{}", body.md)),
    };
    // Once the first sequence has a page of its own, which leads here, the
    // workings have a bookmark: the text's own, or else their first place.
    let mut ids = account.bookmarks.iter().map(|(_, id)| id);
    let mut needed = site.active && !ids.any(|id| id == "workings");
    let mut bookmark = || match std::mem::take(&mut needed) {
        true => (" id=\"workings\"", "\n<a id=\"workings\"></a>\n"),
        false => ("", ""),
    };
    let links = markdown::links(&account.text);
    let listed = |entry: &Entry| links.contains(&entry.path());
    let workings = workings(site, place, listed);
    if !workings.md.is_empty() {
        let (id, anchor) = bookmark();
        out.html += &format!(
            "<section class=\"telling\"><h2{id}>Workings</h2>\n<ul>\n{}</ul></section>\n",
            workings.html
        );
        out.md += &format!("{anchor}\n## Workings\n\n{}", workings.md);
    }
    out = out + insights(site, false, &at)?;
    let former = entries_of(place.station, &site.entries).into_iter();
    let former = former.filter(|entry| entry.in_first_sequence() && !listed(entry));
    let former = former.map(|entry| link(&entry.name, &entry.path()));
    let former = join(former, ", ");
    if site.active && !former.md.is_empty() {
        let (id, anchor) = bookmark();
        let first = link("the first sequence", FIRST_SEQUENCE.0);
        out.html += &format!(
            "<p class=\"telling\"{id}>From {}: {}.</p>\n",
            first.html, former.html
        );
        out.md += &format!("{anchor}\nFrom {}: {}.\n", first.md, former.md);
    }
    out = out + way(site, place);
    out.html += "</article>\n";
    let moved = site.redirects.station(&place.station.slug());
    Ok(Some(Page {
        part: Some(place.part.path()),
        former: moved.map(MovedStation::path),
        ..site.page((&at, &place.title()), &told.description(), out)
    }))
}

/// The station's workings that its text does not list itself, each with the
/// song that answers it.
fn workings(site: &Site, place: &Place, listed: impl Fn(&Entry) -> bool) -> Piece {
    let mut out = Piece::default();
    for entry in entries_of(place.station, &site.current) {
        let song = answer_to(&site.current, entry.pictured());
        if listed(entry) && song.is_none_or(&listed) {
            continue;
        }
        let (working, song) = (linked(entry), song.map(answer));
        let under = song.as_ref().map_or_else(String::new, |song| {
            format!("<ul>\n<li>{}</li>\n</ul>", song.html)
        });
        out.html += &format!("<li>{}{under}</li>\n", working.html);
        out.md += &format!("- {}\n", working.md);
        if let Some(song) = song {
            out.md += &format!("  - {}\n", song.md);
        }
    }
    out
}

/// The path between the stations that have pages.
fn way(site: &Site, place: &Place) -> Piece {
    let number = |place: &Place| place.station.number;
    let stations = places(&site.parts).filter(|other| other.station.page().is_some());
    let (before, after): (Vec<_>, Vec<_>) = stations
        .filter(|other| number(other) != number(place))
        .partition(|other| number(other) < number(place));
    let step = |place: &Place| Step::new(&place.title(), &place.page());
    let up = Step::new(STATIONS.1, STATIONS.0);
    path(before.last().map(step), Some(up), after.first().map(step))
}
