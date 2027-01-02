//! The lists a program reads: the sitemap, `llms.txt`, and the two notices.

use super::tags::TAGS;
use super::{Page, Site};
use crate::destination::Destination;
use crate::html::escape;
use crate::piece::link;
use crate::study;

/// `/sitemap.xml`: every page's address, with the day it last changed where
/// its record says. Nothing in it comes from the time of the build.
pub(super) fn sitemap(site: &Site, pages: &[Page]) -> String {
    let origin = escape(&site.settings.origin);
    let urls: String = pages
        .iter()
        .map(|page| {
            let changed = page.changed.as_ref();
            let changed = changed.map(|day| format!("<lastmod>{day}</lastmod>"));
            format!(
                "<url><loc>{origin}{}</loc>{}</url>\n",
                escape(&page.path),
                changed.unwrap_or_default()
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}

/// `/robots.txt`: every crawler is admitted to the whole site and shown the
/// sitemap. A page that is not to be listed says so itself.
pub(super) fn robots(site: &Site) -> String {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        site.settings.origin
    )
}

/// `/.well-known/security.txt`, by RFC 9116: whom to tell of a problem with
/// the site, until when the file holds, and its own address. Its date comes
/// from the settings, never from the time of the build.
pub(super) fn security(site: &Site) -> Option<String> {
    let security = site.settings.security.as_ref()?;
    Some(format!(
        "Contact: {}\nExpires: {}\nPreferred-Languages: en\nCanonical: {}/.well-known/security.txt\n",
        security.contact, security.expires, site.settings.origin
    ))
}

/// Where `llms.txt` lists a page: by how its path begins, the longest first,
/// and any other under the last.
const GROUPS: [(&str, &[&str]); 6] = [
    ("The Wheel", &["/wheel/", "/method/", "/philosophy/"]),
    ("Stations", &["/wheel/stations/"]),
    ("Entries", &["/entries/"]),
    ("Library", &["/library/"]),
    (study::LIST.1, &[study::LIST.0]),
    ("Optional", &[]),
];

/// `/llms.txt`: the site's own line, and then every page's twin with what the
/// page is.
pub(super) fn llms(site: &Site, pages: &[Page]) -> String {
    let (origin, counts) = (&site.settings.origin, &site.settings.counts);
    let mut lists = GROUPS.map(|_| String::new());
    for page in pages {
        // A tag's page is found from the tags' own.
        if page.path.starts_with(TAGS) && page.path != TAGS {
            continue;
        }
        let begins = |(_, paths): &(_, &[&str])| {
            let begin = paths.iter().filter(|start| page.path.starts_with(**start));
            begin.map(|start| start.len()).max()
        };
        let group = match page.path.as_str() {
            "/" => 0,
            _ => (0..GROUPS.len())
                .filter(|i| begins(&GROUPS[*i]).is_some())
                .max_by_key(|i| begins(&GROUPS[*i]))
                .unwrap_or(GROUPS.len() - 1),
        };
        let named = site.destinations.get(&page.path);
        let what = named.map_or_else(|| page.description.clone(), Destination::description);
        let twin = link(&page.title, &format!("{origin}{}index.md", page.path));
        lists[group] += &format!("- {}: {what}\n", twin.md);
    }
    if !site.studies.is_empty() {
        lists[4] += &format!(
            "- [Research feed]({origin}/research/feed.xml): new research, as an Atom feed\n"
        );
    }
    lists[5] += &format!(
        "- [The counts as text]({origin}{counts}/index.md): every count of the site and of each page, as Markdown tables
- [Feed]({origin}/feed.xml): the entries, as an Atom feed
- [Search index]({origin}/assets/search.json): the path, title, and text of the pages and the glossary's terms, and each entry's tags, as JSON
"
    );
    let lists = GROUPS
        .iter()
        .zip(&lists)
        .filter(|(_, list)| !list.is_empty());
    let lists: String = lists
        .map(|((name, _), list)| format!("\n## {name}\n\n{list}"))
        .collect();
    format!(
        "# escapewheel.org\n\n> {}. Each link below is a page's Markdown twin.\n{lists}",
        site.settings.description
    )
}
