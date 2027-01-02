//! The search: its page, and the index the page's script reads.

use serde::Serialize;

use super::tags::TAGS;
use super::{GLOSSARY, Page, SEARCH, Site};
use crate::html::{self, Token, tokens};
use crate::piece::{Piece, link};
use crate::study;

/// One record of the index: a page, or a place on one.
#[derive(Serialize)]
struct Record<'a> {
    path: String,
    title: &'a str,
    text: String,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    tags: &'a [Tag],
}

/// An entry's tag in the index: its facet's label, its value as shown, and its
/// value as written, as `["Lineage","five vāyus","five-vayus"]`.
pub(super) type Tag = (&'static str, String, String);

/// What a page holds that no reader searches for, as a stylesheet would select
/// it: what its record carries apart, as its title and an entry's numbers, day,
/// and tags; the labels every entry shares; the navigation, controls, and
/// scripts; the long text of a library's page; and what other pages hold in its
/// place, as the Wheel's dial and the names of a zone's latest faces.
const UNSEARCHED: &str = "h1 h2.label section.package section.apart div.station-id \
    div.working-id div.published div.part-label nav script noscript div.forms \
    dl.data dl.tags p.share div.reading a.anchor a.up p.standing figure.wheel-figure \
    span.zone-arrow sup.footnote-reference sup.footnote-definition-label";

fn unsearched(tag: html::Tag) -> bool {
    let classes = tag.get("class").unwrap_or_default();
    UNSEARCHED.split_whitespace().any(|selector| {
        let (name, class) = selector.split_once('.').unwrap_or((selector, ""));
        tag.name() == name && (class.is_empty() || classes.split(' ').any(|of| of == class))
    })
}

/// The tags that set words within a line, so that what stands on either side
/// of one is a single word.
const INLINE: [&str; 7] = ["a", "em", "strong", "code", "time", "cite", "sup"];

/// The words of a page's HTML, with one space between them.
pub(super) fn words(html: &str) -> String {
    let mut out = String::new();
    // The unsearched element that is open, and how many of its name within it.
    let mut skipped: Option<(&str, usize)> = None;
    for token in tokens(html) {
        let tag = match token {
            Token::Text(text) => {
                if skipped.is_none() {
                    out += text;
                }
                continue;
            }
            Token::Tag(tag) => tag,
        };
        let (closes, tag) = (tag.starts_with('/'), html::Tag(tag.trim_start_matches('/')));
        let name = tag.name();
        if let Some((of, depth)) = &mut skipped {
            if name == *of {
                *depth = if closes { *depth - 1 } else { *depth + 1 };
            }
            skipped = skipped.filter(|(_, depth)| *depth > 0);
            continue;
        }
        if !closes && unsearched(tag) {
            skipped = Some((name, 1));
        }
        // A note's mark leaves the word it stands at whole.
        if name != "sup" && (skipped.is_some() || !INLINE.contains(&name)) {
            out.push(' ');
        }
    }
    let out = html::unescape(&out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `/assets/search.json`: a record to a line. The tags' pages have none, since
/// each entry's record carries its tags.
pub(super) fn index(site: &Site, pages: &[Page]) -> Result<String, String> {
    let mut lines = Vec::new();
    for page in pages.iter().filter(|page| !page.path.starts_with(TAGS)) {
        let whole = [(String::new(), page.title.clone(), page.body.html.clone())];
        let places = if page.searched.is_empty() {
            whole.as_slice()
        } else {
            &page.searched
        };
        for (fragment, title, html) in places {
            let record = Record {
                path: format!("{}{fragment}", page.path),
                // The home page is found under the words its card carries.
                title: if page.path == "/" { &site.hook } else { title },
                text: words(html),
                tags: &page.tags,
            };
            let record = serde_json::to_string(&record).map_err(|e| e.to_string())?;
            // An address a text names is no asset's, which would take a name
            // of its own.
            lines.push(record.replace("/assets/", r"\u002fassets\u002f"));
        }
    }
    Ok(format!("[\n{}\n]\n", lines.join(",\n")))
}

/// The search page: a field its title labels, a line that says what was found,
/// and the results' place. Without its script it leads to the pages that lead
/// to every other, and to the tags, where there are any.
pub(super) fn page(site: &Site, pages: &[Page]) -> Page {
    let has = |path: &str| pages.iter().any(|page| page.path == path);
    let the = |(path, name): (&str, &str)| link(name, path).html;
    let (wheel, glossary) = (
        the(("/wheel/", "the Wheel")),
        the((GLOSSARY.0, "the glossary")),
    );
    // A study about no pass is reached from neither of the two.
    let leads = if has(study::LIST.0) {
        format!("{wheel}, {glossary}, and {}", the(study::LIST))
    } else {
        format!("{wheel} and {glossary}")
    };
    let tags = if has(TAGS) {
        format!("<p class=\"search-tags\">{}</p>\n", the((TAGS, "Tags")))
    } else {
        String::new()
    };
    let html = format!(
        r#"<article class="search">
<form class="search-form" role="search" action="{}" method="get">
<h1><label for="q">Search</label></h1>
<input id="q" name="q" type="search" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="search">
</form>
<p class="search-status" role="status"></p>
<ol class="search-results"></ol>
<noscript><p class="search-note">Search runs by script. Without it, {leads} lead to every page.</p></noscript>
{tags}</article>
<script type="module" src="/assets/search.js"></script>
"#,
        SEARCH.0
    );
    Page {
        hidden: true,
        ..site.page(
            SEARCH,
            "Search the grimoire.",
            Piece {
                html,
                md: String::new(),
            },
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_notes_mark_is_left_out_and_a_raised_figure_kept_in_its_word() {
        let html = "<p>Word<sup class=\"footnote-reference\"><a href=\"#n\">1</a></sup>, H<sup>2</sup>O.</p><div class=\"footnote-definition\" id=\"n\"><sup class=\"footnote-definition-label\">1</sup><p>Note words.</p></div>";
        assert_eq!(super::words(html), "Word, H2O. Note words.");
    }
}
