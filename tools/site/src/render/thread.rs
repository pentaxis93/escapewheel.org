//! The Wheel's indexes: its stations in order, the Thread of its workings, and
//! the first sequence.

use super::insights::insights;
use super::places::linked;
use super::places::places;
use super::{
    FIRST_SEQUENCE, Page, STATIONS, Site, THREAD, WHEEL, audio, copy, date, search, small_linked,
};
use crate::html::escape;
use crate::markdown;
use crate::piece::{Piece, link};
use crate::text::anchor;

/// An index under the Wheel: what it is, and its items in one list.
fn index(site: &Site, at: (&str, &str), what: &str, items: impl Iterator<Item = Piece>) -> Page {
    let (mut html, mut md) = (String::new(), String::new());
    for item in items {
        html += &format!("<li class=\"station\">{}</li>\n", item.html);
        md += &format!("- {}\n", item.md);
    }
    let ((_, title), up) = (at, link(WHEEL.1, WHEEL.0));
    let html = format!(
        "<article class=\"part-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{}\">{}</a><h1>{title}</h1><p class=\"theme\">{what}</p></header>\n<nav aria-label=\"{title}\"><ol class=\"stations telling\" role=\"list\">\n{html}</ol></nav>\n</article>\n",
        WHEEL.0, WHEEL.1
    );
    let md = format!("# {title}\n\n{}\n\n{what}\n\n{md}", up.md);
    site.page(at, what, Piece { html, md })
}

/// The stations that have pages, in the Map's order.
pub(super) fn stations(site: &Site) -> Option<Page> {
    let items = places(&site.parts);
    let items = items.filter_map(|place| Some(link(&place.title(), &place.station.page()?)));
    let mut items = items.peekable();
    items.peek()?;
    let what = "The Wheel's stations in sequence.";
    Some(index(site, STATIONS, what, items))
}

/// The Thread: every working in the order it was cast, each with its station
/// and the day it was published.
pub(super) fn thread(site: &Site) -> Option<Page> {
    let mut cast: Vec<_> = site.entries.iter().collect();
    cast.sort_by_key(|entry| entry.thread);
    let items = cast.iter().map(|entry| {
        let place = match site.place(entry) {
            Some(place) => link(&place.title(), &place.page()),
            None => apart(site),
        };
        let item = linked(entry) + " · " + place + " · " + date(&entry.published);
        Piece {
            html: format!("<span>{}</span>", item.html),
            md: item.md,
        }
    });
    let what = "Every published working of the Wheel in casting order.";
    (!cast.is_empty()).then(|| index(site, THREAD, what, items))
}

/// The heading of the faces with no station, leading to them on the Wheel.
fn apart(site: &Site) -> Piece {
    let heading = &site.apart.heading;
    link(heading, &format!("{}#{}", WHEEL.0, anchor(heading)))
}

/// The first sequence, once it has its page: its introduction, each of its
/// workings with its song, and its insights.
pub(super) fn first(site: &Site) -> Result<Option<Page>, String> {
    let Some(written) = &site.first_sequence else {
        return Ok(None);
    };
    let introduction = markdown::render_linked(written, &site.links)?;
    let (up, name) = (link(WHEEL.1, WHEEL.0), FIRST_SEQUENCE.1);
    let mut out = Piece {
        html: format!(
            "<article class=\"part-page\">\n<header class=\"part-head\"><a class=\"up\" href=\"{}\">{}</a><h1>{name}</h1></header>\n<div class=\"telling\">{introduction}</div>\n<nav aria-label=\"{name}\"><ol class=\"archive-list\">\n",
            WHEEL.0, WHEEL.1
        ),
        md: copy::twin(name, &format!("{}\n\n{written}", up.md)) + "\n",
    };
    let first = site.entries.iter().filter(|e| e.in_first_sequence());
    let mut first: Vec<_> = first.collect();
    first.sort_by_key(|e| e.thread);
    for entry in &first {
        let mut line = linked(entry);
        if let Some(face) = entry.dial() {
            line.md += &format!(" · [Full screen](/faces/{}/)", face.name);
        }
        if entry.apart.is_some() {
            line = line + " · " + apart(site);
        }
        let mut song = String::new();
        if let Some(cast) = &entry.song {
            song = format!(
                "<div class=\"archive-song\"><span>{}</span>{}</div>",
                escape(&cast.title),
                audio(site, cast, &cast.title)
            );
            let leads = link(&cast.title, &super::entry::song_path(&site.settings, cast));
            line.md += &format!(" · {}", leads.md);
        }
        out.html += &format!(
            "<li class=\"archive-row\">{}<div>{}</div>{song}</li>\n",
            small_linked(entry),
            line.html
        );
        out.md += &format!("- {}\n", line.md);
    }
    out.html += "</ol></nav>\n";
    out = out + insights(site, true, WHEEL.0)?;
    let on = link(THREAD.1, THREAD.0);
    out.html += &format!("<nav><p>{}</p></nav></article>\n", on.html);
    out.md += &format!("\n{}\n", on.md);
    if first.iter().any(|entry| entry.song.is_some()) {
        out.html += super::SONGS;
    }
    let description = search::words(&introduction);
    Ok(Some(site.page(FIRST_SEQUENCE, &description, out)))
}
