//! The Statistics page: a row for every page the server counts, which the
//! page's script fills from the counts.

use std::collections::BTreeMap;

use super::{Page, STATISTICS, Site, copy};
use crate::html::escape;
use crate::markdown;
use crate::piece::{Piece, link};

const ROTATIONS: &str = "Rotations";
const WITNESSES: &str = "Witnesses";

/// A table the script fills, with a column for each row's label and `rows`
/// that stand already.
fn table(list: &str, columns: &[&str], rows: &str) -> String {
    let columns: String = columns
        .iter()
        .map(|name| format!("<th scope=\"col\">{name}</th>"))
        .collect();
    format!(
        "<table data-list=\"{list}\">\n<thead><tr><td></td>{columns}</tr></thead>\n<tbody>{rows}</tbody>\n</table>\n"
    )
}

/// The fragment of a page's row.
fn row_id(path: &str) -> String {
    match path.trim_matches('/') {
        "" => "page-home".to_owned(),
        path => format!("page-{}", path.replace('/', "-")),
    }
}

/// A row for each page, with the addresses counted as its own: a kept face's
/// page with its entry's, and the one the page had before.
fn rows<'a>(pages: impl Iterator<Item = &'a Page>) -> Result<String, String> {
    let mut ids = BTreeMap::new();
    let mut out = String::from("\n");
    for page in pages {
        let id = row_id(&page.path);
        let (mut former, mut old) = (String::new(), String::new());
        if let Some(path) = &page.former {
            former = format!(" data-former=\"{}\"", escape(path));
            // A bookmark to the row under the former address finds it.
            old = row_id(path);
        }
        for id in [&id, &old].into_iter().filter(|id| !id.is_empty()) {
            if let Some(first) = ids.insert(id.clone(), &page.path) {
                return Err(format!(
                    "Statistics: {first} and {} have the same row id {id}",
                    page.path
                ));
            }
        }
        if !old.is_empty() {
            old = format!("<span id=\"{}\"></span>", escape(&old));
        }
        let face = page.face.iter().map(|face| format!(" {face}"));
        out += &format!(
            "<tr id=\"{}\" data-addresses=\"{}\"{former}><th scope=\"row\">{old}{}</th><td data-count=\"rotations\"></td><td data-count=\"witnesses\"></td></tr>\n",
            escape(&id),
            escape(&(page.path.clone() + &face.collect::<String>())),
            link(&page.title, &page.path).html,
        );
    }
    Ok(out)
}

/// The page, over the counts of `pages`, of `search`, and its own.
pub(super) fn page(site: &Site, pages: &[Page], search: &Page) -> Result<Page, String> {
    let written = &site.copy["statistics"];
    let words = markdown::render(written)?;
    let own = site.page(
        STATISTICS,
        "What the server counts for each page of the site: its rotations and its witnesses.",
        Piece::default(),
    );
    let pages = rows(pages.iter().chain([&own, search]))?;
    let counts = escape(&site.settings.counts);
    let both = [ROTATIONS, WITNESSES];
    let mut html = format!(
        "<article class=\"statistics\" data-counts=\"{counts}\" data-word-not-known=\"Not known\" data-word-face=\"face\">\n<h1>{}</h1>\n{words}<div class=\"statistics-totals\">\n",
        STATISTICS.1
    );
    for (count, label) in [("rotations", ROTATIONS), ("witnesses", WITNESSES)] {
        html += &format!(
            "<div class=\"statistics-total\">{label} <span data-count=\"{count}\"></span></div>\n"
        );
    }
    html += "</div>\n";
    html += &table("kinds", &[ROTATIONS], "");
    html += &table("forms", &both, "");
    html += &format!("<h2>By day</h2>\n{}", table("days", &both, ""));
    html += &format!(
        "<h2 id=\"pages\">Pages</h2>\n{}",
        table("pages", &both, &pages)
    );
    let credit = link("IP geolocation by DB-IP", "https://db-ip.com");
    for (list, heading, columns) in [
        ("names", "Visitors", &both[..1]),
        ("sources", "Sources", &both),
        ("countries", "Countries", &both),
        ("languages", "Languages", &both),
        ("devices", "Devices", &both[1..]),
    ] {
        let credit = if list == "countries" {
            format!("<p>{}</p>\n", credit.html)
        } else {
            String::new()
        };
        html += &format!(
            "<section>\n<h2>{heading}</h2>\n{}{credit}</section>\n",
            table(list, columns, "")
        );
    }
    let text = link(
        "The counts as text",
        &format!("{}/index.md", site.settings.counts),
    );
    html += &format!(
        "<p>{}</p>\n<p data-no-counts hidden>No counts yet.</p>\n</article>\n<script type=\"module\" src=\"/assets/statistics.js\"></script>\n",
        text.html
    );
    let files: String = ["pages.json", "site.json"]
        .iter()
        .map(|file| format!("{}/{file}", site.settings.counts))
        .map(|file| format!("- [{file}]({file})\n"))
        .collect();
    let md = format!(
        "{}\n{}\n\n{files}\n{}\n",
        copy::twin(STATISTICS.1, written),
        text.md,
        credit.md
    );
    Ok(Page {
        body: Piece { html, md },
        // The tables' own words are the script's.
        searched: vec![(String::new(), STATISTICS.1.to_owned(), words)],
        ..own
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pages_with_one_row_id_are_refused() {
        let pages = ["/one/two/", "/one-two/"].map(|path| Page {
            path: path.to_owned(),
            ..Page::default()
        });
        assert_eq!(
            rows(pages.iter()).unwrap_err(),
            "Statistics: /one/two/ and /one-two/ have the same row id page-one-two"
        );
    }
}
