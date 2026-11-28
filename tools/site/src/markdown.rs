//! An entry's section and the general pages' copy: CommonMark with no raw
//! HTML and no images, so that a section can only be text.

use std::cell::RefCell;
use std::collections::BTreeSet;

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

/// Whether a link's destination is one a section may hold: a web or mail
/// address, or a path within the site.
fn safe(url: &str) -> bool {
    // A browser reads `//host` and `/\host` as another site, and a
    // backslash as a slash.
    let trimmed = url.trim_start();
    if trimmed.starts_with('\\')
        || trimmed
            .get(1..)
            .is_some_and(|rest| trimmed.starts_with('/') && rest.starts_with(['/', '\\']))
    {
        return false;
    }
    let lower = url.to_ascii_lowercase();
    match lower.split_once(':') {
        Some((scheme, _)) if !scheme.contains(['/', '?', '#']) => {
            matches!(scheme, "https" | "http" | "mailto")
        }
        _ => true,
    }
}

/// `text` escaped for HTML text as pulldown-cmark escapes it, so a linked
/// text differs from an unlinked one only by its links.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// The glossary's terms, as the forms that link to them: each form with its
/// term's anchor, the longest form first.
#[derive(Debug, Clone, Default)]
pub struct Links {
    forms: Vec<(String, String)>,
    except: Option<String>,
    /// The anchors linked since `taken` was last called.
    linked: RefCell<BTreeSet<String>>,
}

impl Links {
    /// The links of `forms`, each a form and its term's anchor.
    #[must_use]
    pub fn new(forms: &[(String, String)]) -> Self {
        let mut forms = forms.to_vec();
        forms.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        Self {
            forms,
            except: None,
            linked: RefCell::default(),
        }
    }

    /// These links, but none to the term whose anchor is `anchor`, for its
    /// own definition.
    #[must_use]
    pub fn except(&self, anchor: &str) -> Self {
        Self {
            forms: self.forms.clone(),
            except: Some(anchor.to_owned()),
            linked: RefCell::default(),
        }
    }

    /// The anchors of the terms linked since this was last called: what a
    /// page uses, when it is called once the page is rendered.
    #[must_use]
    pub fn taken(&self) -> BTreeSet<String> {
        self.linked.take()
    }

    /// `text` as escaped HTML, linked to the term whose anchor is `anchor`
    /// when the glossary has it, and bare when it does not: for a label the
    /// site itself sets, as an entry's `Prayer`.
    #[must_use]
    pub fn named(&self, anchor: &str, text: &str) -> String {
        if self.forms.iter().any(|(_, a)| a == anchor) {
            self.linked.borrow_mut().insert(anchor.to_owned());
            format!(
                "<a class=\"term\" href=\"/glossary/#{anchor}\">{}</a>",
                escape(text)
            )
        } else {
            escape(text)
        }
    }

    /// `text` as escaped HTML, with the first use of each term not yet in
    /// `used` linked to its anchor. A form matches as a whole word, case and
    /// all.
    fn link(&self, text: &str, used: &mut BTreeSet<String>) -> String {
        let mut out = String::new();
        let mut plain = 0;
        let mut i = 0;
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        while i < text.len() {
            let before = text[..i].chars().next_back();
            let found = if word(before) {
                None
            } else {
                self.forms.iter().find(|(form, _)| {
                    text[i..].starts_with(form.as_str())
                        && !word(text[i + form.len()..].chars().next())
                })
            };
            match found {
                Some((form, anchor)) => {
                    if self.except.as_deref() != Some(anchor) && used.insert(anchor.clone()) {
                        self.linked.borrow_mut().insert(anchor.clone());
                        out.push_str(&escape(&text[plain..i]));
                        out.push_str(&format!(
                            "<a class=\"term\" href=\"/glossary/#{anchor}\">{}</a>",
                            escape(form)
                        ));
                        plain = i + form.len();
                    }
                    i += form.len();
                }
                None => i += text[i..].chars().next().map_or(1, char::len_utf8),
            }
        }
        out.push_str(&escape(&text[plain..]));
        out
    }
}

/// One plain line as HTML, with each term's first use linked.
#[must_use]
pub fn link_plain(text: &str, links: &Links) -> String {
    links.link(text, &mut BTreeSet::new())
}

/// One plain line among several that share `used`, as HTML: the first use
/// of each term not yet in `used` is linked, and joins it. For lines that
/// stand together on a page, as a part's strand headings, so that a term
/// they repeat is linked once.
#[must_use]
pub fn link_among(text: &str, links: &Links, used: &mut BTreeSet<String>) -> String {
    links.link(text, used)
}

/// `text` as HTML, with each term's first use linked, except inside a link,
/// a heading, code or a block quote.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn render_linked(text: &str, links: &Links) -> Result<String, String> {
    Ok(render_linked_blocks(text, links)?.concat())
}

/// `text` as HTML, one string to each of its top-level blocks, linked as
/// [`render_linked`] links the whole: a term's first use in any block is
/// its first in the text.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn render_linked_blocks(text: &str, links: &Links) -> Result<Vec<String>, String> {
    let events = checked(text)?;
    let mut merged: Vec<Event> = Vec::new();
    for event in events {
        if let (Event::Text(next), Some(Event::Text(last))) = (&event, merged.last_mut()) {
            *last = CowStr::from(format!("{last}{next}"));
            continue;
        }
        merged.push(event);
    }
    let mut used = BTreeSet::new();
    let mut bare = 0usize;
    let mut out = Vec::new();
    for event in merged {
        match &event {
            Event::Start(
                Tag::Link { .. } | Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::BlockQuote(_),
            ) => {
                bare += 1;
            }
            Event::End(
                TagEnd::Link | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::BlockQuote(_),
            ) => {
                bare = bare.saturating_sub(1);
            }
            Event::Text(text) if bare == 0 => {
                out.push(Event::InlineHtml(CowStr::from(links.link(text, &mut used))));
                continue;
            }
            _ => {}
        }
        out.push(event);
    }
    Ok(blocks(out)
        .into_iter()
        .map(|block| {
            let mut html_out = String::new();
            html::push_html(&mut html_out, block.into_iter());
            html_out
        })
        .collect())
}

/// `events` cut into their top-level blocks, each block's events in order.
fn blocks(events: Vec<Event<'_>>) -> Vec<Vec<Event<'_>>> {
    let mut out = Vec::new();
    let mut open = Vec::new();
    let mut depth = 0usize;
    for event in events {
        match &event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
        open.push(event);
        if depth == 0 {
            out.push(std::mem::take(&mut open));
        }
    }
    if !open.is_empty() {
        out.push(open);
    }
    out
}

/// For each of `text`'s top-level blocks, whether it is a paragraph that
/// opens with a name in bold, as `**Chora** is the receptacle…`.
#[must_use]
pub fn named(text: &str) -> Vec<bool> {
    blocks(Parser::new_ext(text, Options::empty()).collect())
        .iter()
        .map(|block| {
            matches!(
                block.as_slice(),
                [Event::Start(Tag::Paragraph), Event::Start(Tag::Strong), ..]
            )
        })
        .collect()
}

/// `text` as HTML.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn render(text: &str) -> Result<String, String> {
    let mut out = String::new();
    html::push_html(&mut out, checked(text)?.into_iter());
    Ok(out)
}

/// The text of `text`'s first paragraph, with its markup and links' targets
/// left out and its lines joined.
#[must_use]
pub fn first_paragraph(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for event in Parser::new_ext(text, Options::empty()) {
        match event {
            Event::Start(Tag::Paragraph) => inside = true,
            Event::End(TagEnd::Paragraph) => break,
            Event::Text(t) | Event::Code(t) if inside => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak if inside => out.push(' '),
            _ => {}
        }
    }
    out
}

/// `text`'s headings: each one's level and its text.
#[must_use]
pub fn headings(text: &str) -> Vec<(u8, String)> {
    let mut out = Vec::new();
    let mut open: Option<(u8, String)> = None;
    for event in Parser::new_ext(text, Options::empty()) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => open = Some((level as u8, String::new())),
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, text)) = &mut open {
                    text.push_str(&t);
                }
            }
            Event::End(TagEnd::Heading(_)) => out.extend(open.take()),
            _ => {}
        }
    }
    out
}

/// `text`'s events, once it is known to hold no raw HTML, no image and no
/// unsafe link.
fn checked(text: &str) -> Result<Vec<Event<'_>>, String> {
    let parser = Parser::new_ext(text, Options::empty());
    let mut events = Vec::new();
    for event in parser {
        match &event {
            Event::Html(_) | Event::InlineHtml(_) => {
                return Err("it holds raw HTML, which a section may not".to_owned());
            }
            Event::Start(Tag::Image { .. }) => {
                return Err("it holds an image, which a section may not".to_owned());
            }
            Event::Start(Tag::Link { dest_url, .. }) if !safe(dest_url) => {
                return Err(format!(
                    "it links to {dest_url}; a link is https, http, mailto or within the site"
                ));
            }
            _ => events.push(event),
        }
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_renders() {
        assert_eq!(
            render("A *plain* line.\n\n> A statement\n").unwrap(),
            "<p>A <em>plain</em> line.</p>\n<blockquote>\n<p>A statement</p>\n</blockquote>\n"
        );
    }

    #[test]
    fn html_and_images_are_refused() {
        for text in [
            "<div>x</div>\n",
            "a <b>bold</b> word\n",
            "![face](face.png)\n",
            "[x](javascript:alert(1))\n",
            "[x](data:text/html,hi)\n",
            "[x](//evil.example/)\n",
            "[x](/\\evil.example/)\n",
            "[x](<\\\\evil.example>)\n",
        ] {
            assert!(render(text).is_err(), "{text}");
        }
    }

    #[test]
    fn web_and_site_links_pass() {
        for text in [
            "[a](https://x.org/)\n",
            "[b](/entries/0-x/)\n",
            "[c](#top)\n",
            "[d](mailto:a@x.org)\n",
        ] {
            assert!(render(text).is_ok(), "{text}");
        }
    }

    fn links() -> Links {
        Links::new(&[
            ("Hub".to_owned(), "hub".to_owned()),
            ("zero point".to_owned(), "zero-point".to_owned()),
            ("zero".to_owned(), "zero".to_owned()),
        ])
    }

    #[test]
    fn a_terms_first_use_links_and_no_word_changes() {
        let html = render_linked(
            "The Hub, the Hub.\n\n# Hub\n\n[the Hub](/x/) `Hub`\n\n> Hub\n\nA zero point, and zero. Hubs.\n",
            &links(),
        )
        .unwrap();
        assert_eq!(
            html,
            "<p>The <a class=\"term\" href=\"/glossary/#hub\">Hub</a>, the Hub.</p>\n<h1>Hub</h1>\n<p><a href=\"/x/\">the Hub</a> <code>Hub</code></p>\n<blockquote>\n<p>Hub</p>\n</blockquote>\n<p>A <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>, and <a class=\"term\" href=\"/glossary/#zero\">zero</a>. Hubs.</p>\n"
        );
    }

    #[test]
    fn a_term_does_not_link_to_itself() {
        let html = render_linked("The Hub.\n", &links().except("hub")).unwrap();
        assert_eq!(html, "<p>The Hub.</p>\n");
    }

    #[test]
    fn a_plain_line_links_and_escapes() {
        assert_eq!(
            link_plain("Hub & zero point", &links()),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a> &amp; <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>"
        );
    }

    #[test]
    fn lines_that_stand_together_link_a_term_once() {
        let mut used = BTreeSet::new();
        assert_eq!(
            link_among("Hub, by zero", &links(), &mut used),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>, by <a class=\"term\" href=\"/glossary/#zero\">zero</a>"
        );
        assert_eq!(
            link_among("Hub, by zero point", &links(), &mut used),
            "Hub, by <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>"
        );
    }

    #[test]
    fn blocks_link_as_the_whole_does() {
        let text = "**One** and the Hub.\n\nThe Hub again.\n\n- a list\n- of two\n";
        let blocks = render_linked_blocks(text, &links()).unwrap();
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks.concat(), render_linked(text, &links()).unwrap());
        assert!(blocks[0].contains("href=\"/glossary/#hub\""));
        assert!(!blocks[1].contains("href="));
        assert_eq!(named(text), [true, false, false]);
    }

    #[test]
    fn markup_in_text_is_escaped() {
        assert_eq!(render("a & b < c\n").unwrap(), "<p>a &amp; b &lt; c</p>\n");
    }
}
