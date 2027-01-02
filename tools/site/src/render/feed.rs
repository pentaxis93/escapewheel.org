//! The two feeds: the Wheel's entries, and the Research.

use super::places::{entries_of, name};
use super::{Site, day, describe, entry, publication_order};
use crate::entry::Entry;
use crate::html::escape;
use crate::piece::{Piece, join, link};
use crate::study::{self, Study};

/// An item, its addresses whole.
struct Item {
    title: String,
    id: String,
    url: String,
    /// The link to what the item encloses, as Atom.
    enclosure: String,
    published: String,
    updated: String,
    /// Its categories, as Atom.
    categories: String,
    summary: String,
    content: String,
}

/// An Atom feed at `at`, a page's path, of the items that stand there, or of
/// none since `founded`.
fn atom(site: &Site, at: &str, title: &str, subtitle: &str, items: &[Item]) -> String {
    let base = escape(&format!("{}{at}", site.settings.origin));
    let latest = items.iter().map(|item| item.updated.clone()).max();
    let latest = latest.unwrap_or_else(|| instant(&day(&site.settings.founded), 0));
    let mut out = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
<title>{title}</title>
<subtitle>{}</subtitle>
<id>{base}</id>
<link rel="alternate" href="{base}"/>
<link rel="self" href="{base}feed.xml"/>
<updated>{latest}</updated>
<author><name>escapewheel.org</name></author>
"#,
        escape(subtitle)
    );
    for item in items {
        let url = escape(&item.url);
        let content = if item.content.is_empty() {
            String::new()
        } else {
            format!(
                "<content type=\"html\">{}</content>\n",
                escape(&item.content)
            )
        };
        out += &format!(
            r#"<entry>
<title>{}</title>
<id>{}</id>
<link rel="alternate" href="{url}"/>
<link rel="alternate" type="text/markdown" href="{url}index.md"/>
{}<published>{}</published>
<updated>{}</updated>
{}<summary>{}</summary>
{content}</entry>
"#,
            escape(&item.title),
            escape(&item.id),
            item.enclosure,
            item.published,
            item.updated,
            item.categories,
            escape(&item.summary)
        );
    }
    out + "</feed>\n"
}

/// An instant of `day`: `n` seconds from midnight, so that it is a valid date
/// for every number the Wheel can reach and never comes from the time of the
/// build.
fn instant(day: &str, n: u32) -> String {
    let (hours, minutes) = (n / 3600 % 24, n / 60 % 60);
    format!("{day}T{hours:02}:{minutes:02}:{:02}Z", n % 60)
}

/// The Research's feed. An item's instant counts its corrections.
pub(super) fn research(site: &Site) -> String {
    let item = |study: &Study| {
        let url = format!("{}{}", site.settings.origin, study.path());
        let corrections = u32::try_from(study.corrections.len()).unwrap_or(u32::MAX);
        Item {
            title: study.title.clone(),
            id: url.clone(),
            url,
            enclosure: String::new(),
            published: instant(&day(&study.published), 0),
            updated: instant(&day(study.last_change()), corrections),
            categories: String::new(),
            summary: study.opening.clone(),
            content: String::new(),
        }
    };
    let items: Vec<Item> = site.studies.iter().map(item).collect();
    let title = format!("{} · escapewheel.org", study::LIST.1);
    atom(site, study::LIST.0, &title, study::DESCRIPTION, &items)
}

/// `/feed.xml`: the entries, the newest first, each with what it is in a line
/// and its sections in full.
pub(super) fn entries(site: &Site) -> Result<String, String> {
    let items: Result<Vec<Item>, String> = publication_order(&site.entries)
        .map(|entry| item(site, entry).map_err(|e| format!("{}: {e}", entry.file())))
        .collect();
    let (title, line) = ("escapewheel.org", &site.settings.description);
    Ok(atom(site, "/", title, line, &items?))
}

/// An entry's item. It keeps the ID it was first published under, and the
/// second of its day, which is its number in the Thread or, for one first
/// published under its station's number, that number, so that an item already
/// read stays read (ADR 0014).
fn item(site: &Site, entry: &Entry) -> Result<Item, String> {
    let settings = &site.settings;
    let whole = |path: &str| format!("{}{path}", settings.origin);
    let moved = site.redirects.entry(&entry.slug);
    let second = u32::from(moved.map_or(entry.thread, |moved| moved.legacy_seq));
    let url = whole(&entry.path());
    let enclosure = entry.song.as_ref().map(|song| {
        format!(
            "<link rel=\"enclosure\" type=\"audio/mpeg\" length=\"{}\" href=\"{}\"/>\n",
            song.bytes,
            escape(&whole(&entry::song_path(settings, song)))
        )
    });
    let mut categories = String::new();
    if let Some(place) = site.place(entry) {
        let domain = escape(&place.part.label);
        categories += &format!("<category term=\"{domain}\"/>\n");
    }
    // A tag's category is the tag as written, under a label to read, which
    // gives the value as the site shows it.
    for (facet, values) in entry.facets() {
        for value in values {
            categories += &format!(
                "<category term=\"{}:{}\" label=\"{}: {}\"/>\n",
                facet.key,
                escape(value),
                facet.label,
                escape(&site.words.shown(value))
            );
        }
    }
    let sections = entry::feed(entry, settings, &site.links_of(entry))?;
    Ok(Item {
        title: name(entry, &site.parts),
        id: moved.map_or_else(|| url.clone(), |moved| whole(&moved.path())),
        url,
        enclosure: enclosure.unwrap_or_default(),
        published: instant(&day(&entry.published), second),
        updated: instant(&entry::changed(entry), second),
        categories,
        summary: describe(site, entry),
        content: opening(site, entry) + &sections,
    })
}

/// The line that opens the item of a face published at a station that already
/// held a face: the station, linked to its place, and the faces published
/// there on earlier days with the item's own, in casting order. A face
/// published later is never added, so an item, once it has gone out, does not
/// change. A working that answers opens with the face it answers, and any
/// other with no line.
fn opening(site: &Site, entry: &Entry) -> String {
    let origin = &site.settings.origin;
    if let Some(answered) = &entry.answered {
        let face = link(&answered.name, &format!("{origin}{}", answered.path()));
        return format!("<p>Answers {}</p>\n", face.html);
    }
    let Some(place) = site.place(entry) else {
        return String::new();
    };
    let published = day(&entry.published);
    let chord: Vec<Piece> = entries_of(place.station, &site.entries)
        .into_iter()
        .filter(|e| site.beside(e, entry))
        .filter(|e| e.slug == entry.slug || day(&e.published) < published)
        .map(|e| link(&e.name, &format!("{origin}{}", e.path())))
        .collect();
    if chord.len() < 2 {
        return String::new();
    }
    let station = link(
        &place.station.name,
        &format!("{origin}{}", place.bookmark()),
    );
    format!(
        "<p>Chord at {}: {}</p>\n",
        station.html,
        join(chord, " · ").html
    )
}
