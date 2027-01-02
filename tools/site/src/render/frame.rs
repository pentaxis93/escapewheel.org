//! The frame every page is set in: its head, the navigation, and the map of
//! the site at its foot.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::tags::TAGS;
use super::{
    APPROACHES, COLOPHON, FIRST_SEQUENCE, GLOSSARY, INSTALL, LIBRARY, METHOD, PHILOSOPHY, Page,
    SEARCH, STATIONS, STATISTICS, Site, THREAD, WHEEL, write,
};
use crate::copy::FIRST_TURN;
use crate::html::{escape, fill};
use crate::markdown;
use crate::study;

/// The pages the foot maps, in groups by what a reader is after: the Wheel
/// itself, the reading that explains it, having a face, the instruments for
/// finding a page, and the site's own record. One the site has not got is
/// left out.
const MAP: [(&str, &str, &[&str]); 5] = [
    (
        "wheel",
        "Wheel",
        &[WHEEL.0, STATIONS.0, THREAD.0, FIRST_SEQUENCE.0],
    ),
    (
        "learn",
        "Learn",
        &[PHILOSOPHY.0, METHOD.0, GLOSSARY.0, LIBRARY.0, study::LIST.0],
    ),
    ("use", "Use", &[APPROACHES.0, INSTALL.0]),
    ("explore", "Explore", &[SEARCH.0, TAGS]),
    ("site", "Site", &[COLOPHON.0, STATISTICS.0, FIRST_TURN]),
];

/// Leads a former address on with its bookmark, before the refresh, which
/// drops it, can. It runs where it stands, so that it runs first.
const REDIRECT: &str = "<script src=\"/assets/redirect.js\"></script>\n";

pub(super) struct Frame<'a> {
    site: &'a Site<'a>,
    /// The templates of a page and of a face alone.
    page: String,
    face: String,
    /// The card's address of each page that has one of its own.
    cards: &'a BTreeMap<String, String>,
    /// What the home card shows, for a reader who cannot see it.
    card_alt: String,
    /// The name of every page, by its path.
    names: BTreeMap<&'a str, &'a str>,
    /// The paths of the pages that have a twin.
    twins: BTreeSet<&'a str>,
}

impl<'a> Frame<'a> {
    pub(super) fn new(
        site: &'a Site<'a>,
        cards: &'a BTreeMap<String, String>,
        pages: &'a [Page],
        apart: &'a [Page],
    ) -> Result<Self, String> {
        Ok(Self {
            site,
            page: site.read("site/templates/page.html")?,
            face: site.read("site/templates/face.html")?,
            cards,
            card_alt: format!(
                "The mark of escapewheel.org, an escape wheel, in a watch dial on a dark ground, over the words “{}” and the site's name",
                site.hook
            ),
            names: pages
                .iter()
                .map(|page| (page.path.as_str(), page.name()))
                .chain([SEARCH])
                .collect(),
            twins: pages
                .iter()
                .chain(apart)
                .filter(|page| page.has_twin())
                .map(|page| page.path.as_str())
                .collect(),
        })
    }

    /// Writes a page and, when it has one, its twin.
    pub(super) fn write(&self, out: &Path, page: &Page) -> Result<(), String> {
        let (nav, foot) = (self.nav(page), self.foot(page));
        let feed = if page.path.starts_with(study::LIST.0) {
            "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"Research · escapewheel.org\" href=\"/research/feed.xml\">\n"
        } else {
            ""
        };
        let html = self.fill(
            &self.page,
            page,
            &[
                ("research_feed", feed),
                ("mark", &self.site.mark),
                ("nav", &nav),
                ("foot", &foot),
            ],
        )?;
        let at = page.path.trim_start_matches('/');
        let file = if at.ends_with(".html") {
            at.to_owned()
        } else {
            format!("{at}index.html")
        };
        write(out, &file, html.as_bytes())?;
        if page.has_twin() {
            let twin = markdown::to_twins(&page.body.md, &self.twins);
            write(out, &format!("{at}index.md"), twin.as_bytes())?;
        }
        Ok(())
    }

    /// Writes the page of a face alone, at `address`.
    pub(super) fn write_face(&self, out: &Path, address: &str, page: &Page) -> Result<(), String> {
        let html = self.fill(&self.face, page, &[])?;
        let file = format!("{}index.html", address.trim_start_matches('/'));
        write(out, &file, html.as_bytes())
    }

    /// `template` filled with what a page's head says, its content, and `more`.
    fn fill(&self, template: &str, page: &Page, more: &[(&str, &str)]) -> Result<String, String> {
        let origin = &self.site.settings.origin;
        let title = page.full_title();
        let leads = page.redirect.as_deref().unwrap_or(&page.path);
        let canonical = leads.split('#').next().unwrap_or(leads);
        let card = self.cards.get(&page.path);
        let card = card.or_else(|| self.cards.get("/"));
        let twin = if self.twins.contains(page.path.as_str()) {
            format!(
                "<link rel=\"alternate\" type=\"text/markdown\" href=\"{}index.md\">\n",
                escape(&page.path)
            )
        } else {
            String::new()
        };
        let mut og = String::new();
        if let Some(to) = &page.redirect {
            og += &format!(
                "<meta http-equiv=\"refresh\" content=\"0; url={}\">\n{REDIRECT}",
                escape(to)
            );
        }
        if page.hidden || page.redirect.is_some() {
            og += "<meta name=\"robots\" content=\"noindex\">\n";
        }
        og += &match &page.published {
            Some(day) => format!(
                "<meta property=\"og:type\" content=\"article\">\n<meta property=\"article:published_time\" content=\"{day}\">\n"
            ),
            None => "<meta property=\"og:type\" content=\"website\">\n".to_owned(),
        };
        let values = [
            ("title", escape(&title)),
            ("shared", escape(page.shared.as_ref().unwrap_or(&title))),
            ("description", escape(&page.description)),
            ("canonical", escape(&format!("{origin}{canonical}"))),
            (
                "card",
                escape(&format!("{origin}{}", card.map_or("", String::as_str))),
            ),
            (
                "card_alt",
                escape(page.card_alt.as_ref().unwrap_or(&self.card_alt)),
            ),
            ("twin", twin),
            ("og", og),
        ];
        let mut all: Vec<(&str, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
        all.push(("content", &page.body.html));
        all.extend(more);
        fill(template, &all)
    }

    /// A link of the frame, marked where it leads to `page` itself or, as
    /// `within` says, to what holds it.
    fn item(&self, page: &Page, to: &str, within: bool) -> String {
        let current = if page.path == to {
            " aria-current=\"page\""
        } else if within {
            " aria-current=\"true\""
        } else {
            ""
        };
        let name = self.names.get(to).copied().unwrap_or_default();
        format!("<a href=\"{to}\"{current}>{}</a>", escape(name))
    }

    /// The main navigation.
    fn nav(&self, page: &Page) -> String {
        let of_the_wheel =
            page.part.is_some() || [STATIONS.0, THREAD.0].contains(&page.path.as_str());
        let (class, archive) = if self.names.contains_key(FIRST_SEQUENCE.0) {
            (
                " class=\"archive-menu\"",
                self.item(page, FIRST_SEQUENCE.0, false),
            )
        } else {
            ("", String::new())
        };
        let others: String = [GLOSSARY.0, STATISTICS.0, SEARCH.0]
            .iter()
            .map(|to| self.item(page, to, false))
            .collect();
        format!(
            "<nav{class} aria-label=\"Site\">{}{archive}{others}</nav>",
            self.item(page, WHEEL.0, of_the_wheel)
        )
    }

    /// The map of the site. The template adds the license and the feed.
    fn foot(&self, page: &Page) -> String {
        let mut foot = String::from("<nav class=\"foot-path\" aria-label=\"Site map\">");
        for (id, name, held) in MAP {
            let mut items: Vec<String> = held
                .iter()
                .filter(|to| self.names.contains_key(**to))
                // The home page stays the operator's, with no link to an offer.
                .filter(|to| (page.path.as_str(), **to) != ("/", FIRST_TURN))
                .map(|to| self.item(page, to, **to == *WHEEL.0 && page.part.is_some()))
                .collect();
            if id == "wheel" {
                items.extend(self.site.parts.iter().map(|part| {
                    let to = part.path();
                    let within = page.part.as_ref() == Some(&to);
                    self.item(page, &to, within)
                }));
            }
            // The site's source, where a visitor takes the faces and the
            // craft the license line offers.
            if id == "site" {
                let source = escape(&self.site.settings.repository);
                items.push(format!("<a href=\"{source}\">Source</a>"));
            }
            let items: String = items.iter().map(|a| format!("<li>{a}</li>")).collect();
            foot += &format!(
                "<section aria-labelledby=\"foot-{id}\"><h2 id=\"foot-{id}\">{name}</h2><ul>{items}</ul></section>"
            );
        }
        foot + "</nav>\n"
    }
}
