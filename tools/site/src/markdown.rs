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

/// What a form links to: a glossary term, by its anchor, or one of the
/// Wheel's own pages, by its address.
#[derive(Debug, Clone)]
struct Target {
    form: String,
    /// What a page links once: a term's anchor, or a page's address.
    key: String,
    href: String,
    /// Whether the target is a glossary term, which a page's use counts.
    term: bool,
}

/// The glossary's terms, as the forms that link to them, and the names of
/// the Wheel's workings and faces where a text may name them: each form
/// with what it links to, the longest form first.
///
/// A page links each term or name once, at its first use there: every text
/// one `Links` renders until [`Links::taken`] is called stands on one page,
/// in the order it is rendered. A fold links on its own, as a glossary
/// definition does: at the first use of each within it, and counting for
/// no first use outside it, since a reader who leaves it closed never meets
/// what it holds (the operator's decision of 2026-12-01).
#[derive(Debug, Clone, Default)]
pub struct Links {
    targets: Vec<Target>,
    except: BTreeSet<String>,
    /// The anchors linked since `taken` was last called.
    linked: RefCell<BTreeSet<String>>,
    /// What the page has linked so far: terms' anchors and pages' addresses.
    used: RefCell<BTreeSet<String>>,
}

impl Links {
    /// The links of `forms`, each a form and its term's anchor.
    #[must_use]
    pub fn new(forms: &[(String, String)]) -> Self {
        let mut links = Self {
            targets: forms
                .iter()
                .map(|(form, anchor)| Target {
                    form: form.clone(),
                    key: anchor.clone(),
                    href: format!("/glossary/#{anchor}"),
                    term: true,
                })
                .collect(),
            ..Self::default()
        };
        links.sort();
        links
    }

    fn sort(&mut self) {
        self.targets.sort_by(|a, b| {
            b.form
                .len()
                .cmp(&a.form.len())
                .then_with(|| a.form.cmp(&b.form))
                .then_with(|| b.term.cmp(&a.term))
        });
    }

    /// These links, and also `names`, each a name as a text writes it and
    /// the address of its page, as `Samāna` and `/wheel/hub/#samana`: for an
    /// entry's sections, so that a working or a face they name leads to its
    /// own place. A name that is also a term's form, case and all, links to
    /// the term.
    #[must_use]
    pub fn with_names(&self, names: &[(String, String)]) -> Self {
        let mut links = self.page();
        links.targets.extend(
            names
                .iter()
                .filter(|(name, _)| !self.targets.iter().any(|t| &t.form == name))
                .map(|(name, href)| Target {
                    form: name.clone(),
                    key: href.clone(),
                    href: href.clone(),
                    term: false,
                }),
        );
        links.sort();
        links
    }

    /// These links, but none to the term whose anchor is `anchor`, for its
    /// own definition, or to the page whose address is `anchor`, for the
    /// page itself.
    #[must_use]
    pub fn except(&self, anchor: &str) -> Self {
        let mut links = self.page();
        links.except.insert(anchor.to_owned());
        links
    }

    /// These links, for a page of their own, on which nothing is linked yet.
    #[must_use]
    pub fn page(&self) -> Self {
        Self {
            targets: self.targets.clone(),
            except: self.except.clone(),
            ..Self::default()
        }
    }

    /// A region of this page that links on its own, as a fold does: at the
    /// first use of each term within it, counting for no first use outside
    /// it, since a reader who leaves it closed never meets what it holds
    /// (the operator's decision of 2026-12-01).
    #[must_use]
    pub fn region(&self) -> Self {
        self.page()
    }

    /// Ends `region`: what it linked is still the page's use, for the
    /// glossary's locators.
    pub fn close(&self, region: Self) {
        self.linked.borrow_mut().extend(region.linked.take());
    }

    /// The anchors of the terms linked since this was last called: what a
    /// page uses, when it is called once the page is rendered. It ends the
    /// page, so the next text these links render begins another, on which
    /// each term links again at its first use.
    #[must_use]
    pub fn taken(&self) -> BTreeSet<String> {
        self.used.take();
        self.linked.take()
    }

    /// `text` as escaped HTML, linked to the term whose anchor is `anchor`
    /// when the glossary has it and the page has not linked it yet, and bare
    /// otherwise: for a label the site itself sets, as an entry's `Prayer`.
    #[must_use]
    pub fn named(&self, anchor: &str, text: &str) -> String {
        if self.targets.iter().any(|t| t.term && t.key == anchor)
            && !self.except.contains(anchor)
            && self.used.borrow_mut().insert(anchor.to_owned())
        {
            self.linked.borrow_mut().insert(anchor.to_owned());
            format!(
                "<a class=\"term\" href=\"/glossary/#{anchor}\">{}</a>",
                escape(text)
            )
        } else {
            escape(text)
        }
    }

    /// `text` as escaped HTML, with the first use on the page of each term
    /// or name linked to its target. A form matches as a whole word, case
    /// and all.
    fn link(&self, text: &str) -> String {
        let mut used = self.used.borrow_mut();
        let mut out = String::new();
        let mut plain = 0;
        let mut i = 0;
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        while i < text.len() {
            let before = text[..i].chars().next_back();
            let found = if word(before) {
                None
            } else {
                self.targets.iter().find(|t| {
                    text[i..].starts_with(t.form.as_str())
                        && !word(text[i + t.form.len()..].chars().next())
                })
            };
            match found {
                Some(t) => {
                    if !self.except.contains(&t.key) && used.insert(t.key.clone()) {
                        if t.term {
                            self.linked.borrow_mut().insert(t.key.clone());
                        }
                        out.push_str(&escape(&text[plain..i]));
                        out.push_str(&format!(
                            "<a class=\"term\" href=\"{}\">{}</a>",
                            escape(&t.href),
                            escape(&t.form)
                        ));
                        plain = i + t.form.len();
                    }
                    i += t.form.len();
                }
                None => i += text[i..].chars().next().map_or(1, char::len_utf8),
            }
        }
        out.push_str(&escape(&text[plain..]));
        out
    }
}

/// One plain line as HTML, with each term's first use on the page linked.
#[must_use]
pub fn link_plain(text: &str, links: &Links) -> String {
    links.link(text)
}

/// `text` as HTML, with each term's first use on the page linked, except
/// inside a link, a heading, code or a block quote.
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
    render_events(text, links, &[])
}

/// A rendered block set as a block of lines, where it is a paragraph
/// whose lines end in a hard break: `<p class="lines">`, each line in a
/// `<span class="line">`, with the breaks kept for a reader that has no
/// stylesheet. Any other block is returned as it is. A line holds its own
/// markup whole: emphasis or a link that runs across a break is not
/// written in a block of lines.
#[must_use]
pub fn lines(block: &str) -> String {
    let Some(text) = block
        .strip_prefix("<p>")
        .and_then(|text| text.strip_suffix("</p>\n"))
    else {
        return block.to_owned();
    };
    if !text.contains("<br />\n") {
        return block.to_owned();
    }
    format!(
        "<p class=\"lines\"><span class=\"line\">{}</span></p>\n",
        text.replace("<br />\n", "</span><br />\n<span class=\"line\">")
    )
}

/// The items of an entry's Morphology whose lists are folded, each a
/// making's specification: the face's, by the operator's decision of
/// 2026-12-01, and the song's, its sibling from the same reduction, set
/// alike beside it by the operator's decision of 2026-12-02.
pub const FOLDS: [&str; 2] = ["Horological Transmutation", "Sonic Transmutation"];

/// The song's making, which an entry's Morphology holds exactly when the
/// entry has a song.
pub const SONIC: &str = FOLDS[1];

/// `text` as HTML, linked as [`render_linked`] links it, with the list
/// under each top-level item named by one of `folds`, as an entry's
/// `Horological Transmutation`, set in a fold: closed, under a line that
/// names what each of its items is, so that a reader opens it at will and
/// the record stays whole on the page. Each fold links its own first uses,
/// which count for none of the page's uses outside it; what it links is
/// still the page's use.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn render_linked_folding(text: &str, links: &Links, folds: &[&str]) -> Result<String, String> {
    Ok(render_events(text, links, folds)?.concat())
}

/// The labels of `folds` whose lists `text` folds, in the text's order:
/// each a top-level item so named with a list under it.
#[must_use]
pub fn folded<'a>(text: &str, folds: &[&'a str]) -> Vec<&'a str> {
    checked(text).map_or_else(|_| Vec::new(), |events| fold(merged(events), folds).1)
}

/// What the line over a fold says: each item's lead, the words before its
/// first colon, without a closing aside in brackets, as `Palette and
/// material`.
fn fold_summary(items: &[String]) -> String {
    items
        .iter()
        .map(|item| {
            let lead = item
                .split_once(": ")
                .map_or(item.as_str(), |(lead, _)| lead);
            let lead = lead.trim();
            match lead.strip_suffix(')').and_then(|l| l.rsplit_once(" (")) {
                Some((bare, _)) => bare.trim(),
                None => lead,
            }
        })
        .map(escape)
        .collect::<Vec<_>>()
        .join(" · ")
}

/// How a fold opens, before its summary, and how it closes: the only raw
/// HTML a rendered text holds, since [`checked`] refuses the text's own.
const FOLD_OPENS: &str = "\n<details class=\"fold\">";
const FOLD_CLOSES: &str = "</details>\n";

/// `events` with the list under each top-level item whose text is one of
/// `labels` set in a `<details>`, its summary [`fold_summary`]'s line, and
/// the label of each fold so opened, in order.
fn fold<'a, 'l>(events: Vec<Event<'a>>, labels: &[&'l str]) -> (Vec<Event<'a>>, Vec<&'l str>) {
    let mut out = Vec::with_capacity(events.len() + 2);
    let mut lists = 0usize;
    let mut opened = Vec::new();
    // The label of the item that is open and whose list is not yet begun.
    let mut armed: Option<&'l str> = None;
    // Once the fold's list is open: where in `out` its opening goes, and
    // its items' leads.
    let mut open: Option<(usize, Vec<String>)> = None;
    // The words of one of the fold's items read so far, until its first
    // paragraph or its own list ends them.
    let mut lead: Option<String> = None;
    for event in events {
        match &event {
            Event::Start(Tag::List(_)) => {
                lists += 1;
                if lists == 2
                    && let Some(label) = armed.take()
                {
                    opened.push(label);
                    open = Some((out.len(), Vec::new()));
                }
            }
            Event::Start(Tag::Item) => {
                if lists == 1 {
                    armed = None;
                }
                if open.is_some() && lists == 2 {
                    lead = Some(String::new());
                }
            }
            Event::Text(text) | Event::Code(text) => {
                if lists == 1
                    && open.is_none()
                    && let Some(label) = labels.iter().find(|label| text.trim() == **label)
                {
                    armed = Some(label);
                }
                if let Some(words) = lead.as_mut() {
                    words.push_str(text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(words) = lead.as_mut() {
                    words.push(' ');
                }
            }
            _ => {}
        }
        // An item's lead ends with its first paragraph, its own list, or
        // the item.
        if matches!(
            &event,
            Event::End(TagEnd::Paragraph | TagEnd::Item) | Event::Start(Tag::List(_))
        ) && let (Some(words), Some((_, items))) = (lead.take(), open.as_mut())
        {
            items.push(words);
        }
        if let Event::End(TagEnd::List(_)) = &event {
            if lists == 2
                && let Some((at, items)) = open.take()
            {
                let summary = format!("{FOLD_OPENS}<summary>{}</summary>\n", fold_summary(&items));
                out.insert(at, Event::Html(CowStr::from(summary)));
                out.push(event);
                out.push(Event::Html(CowStr::from(FOLD_CLOSES)));
                lists -= 1;
                continue;
            }
            lists = lists.saturating_sub(1);
        }
        out.push(event);
    }
    (out, opened)
}

/// `events` with each run of text events made one.
fn merged(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut merged: Vec<Event> = Vec::new();
    for event in events {
        if let (Event::Text(next), Some(Event::Text(last))) = (&event, merged.last_mut()) {
            *last = CowStr::from(format!("{last}{next}"));
            continue;
        }
        merged.push(event);
    }
    merged
}

/// `text` as HTML, one string to each of its top-level blocks, linked, with
/// the list under each item named by `fold_at` folded.
fn render_events(text: &str, links: &Links, fold_at: &[&str]) -> Result<Vec<String>, String> {
    let mut merged = merged(checked(text)?);
    if !fold_at.is_empty() {
        merged = fold(merged, fold_at).0;
    }
    let mut bare = 0usize;
    // The links of the fold the events are inside, which begin afresh.
    let mut folded: Option<Links> = None;
    let mut out = Vec::new();
    for event in merged {
        match &event {
            Event::Html(html) if html.starts_with(FOLD_OPENS) => folded = Some(links.region()),
            Event::Html(html) if html.as_ref() == FOLD_CLOSES => {
                if let Some(fold) = folded.take() {
                    links.close(fold);
                }
            }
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
                let links = folded.as_ref().unwrap_or(links);
                out.push(Event::InlineHtml(CowStr::from(links.link(text))));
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

/// The block quote that opens `text`, as its Markdown source, where
/// `text`'s first block is one: an entry's statement of intent.
#[must_use]
pub fn opening_quote(text: &str) -> Option<&str> {
    match Parser::new(text).into_offset_iter().next() {
        Some((Event::Start(Tag::BlockQuote(_)), range)) => Some(&text[range]),
        _ => None,
    }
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

/// Where each of `text`'s links leads, in order.
#[must_use]
pub fn links(text: &str) -> Vec<String> {
    Parser::new_ext(text, Options::empty())
        .filter_map(|event| match event {
            Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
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

/// The words of each block quote in `text`, a soft break as a space.
#[must_use]
pub fn quotes(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0_usize;
    let mut words = String::new();
    for event in Parser::new_ext(text, Options::empty()) {
        match event {
            Event::Start(Tag::BlockQuote(_)) => depth += 1,
            Event::End(TagEnd::BlockQuote(_)) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    out.push(std::mem::take(&mut words));
                }
            }
            // A new paragraph of the same quote follows a space.
            Event::Start(Tag::Paragraph) if depth > 0 && !words.is_empty() => words.push(' '),
            Event::Text(t) | Event::Code(t) if depth > 0 => words.push_str(&t),
            Event::SoftBreak | Event::HardBreak if depth > 0 => words.push(' '),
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

/// The destinations of `text`'s links, in order, read by the parser and
/// options that render it.
#[must_use]
pub fn destinations(text: &str) -> Vec<String> {
    Parser::new_ext(text, Options::empty())
        .filter_map(|event| match event {
            Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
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
    fn a_paragraph_of_hard_breaks_is_set_as_lines() {
        let html = render("First line.\\\nSecond *line*.\\\nThird line.\n").unwrap();
        assert_eq!(
            lines(&html),
            "<p class=\"lines\"><span class=\"line\">First line.</span><br />\n<span class=\"line\">Second <em>line</em>.</span><br />\n<span class=\"line\">Third line.</span></p>\n"
        );
        // A paragraph with no hard break, and a block that is no paragraph,
        // are returned as they are.
        for plain in [
            "<p>One line\nand its turn.</p>\n",
            "<ul>\n<li>An item<br />\nof two</li>\n</ul>\n",
        ] {
            assert_eq!(lines(plain), plain);
        }
    }

    #[test]
    fn text_renders() {
        assert_eq!(
            render("A *plain* line.\n\n> A statement\n").unwrap(),
            "<p>A <em>plain</em> line.</p>\n<blockquote>\n<p>A statement</p>\n</blockquote>\n"
        );
    }

    #[test]
    fn a_block_quotes_words_are_read_with_a_soft_break_as_a_space() {
        assert_eq!(
            quotes("Intro.\n\n> One line\n> and the next.\n\nAfter.\n"),
            ["One line and the next."]
        );
        assert_eq!(quotes("Intro.\n\nAfter.\n"), Vec::<String>::new());
        assert_eq!(quotes("> One\n\nBetween.\n\n> Two\n"), ["One", "Two"]);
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
    fn names_link_to_their_pages_once_and_terms_keep_their_forms() {
        let names = [
            ("Samāna".to_owned(), "/wheel/hub/#samana".to_owned()),
            ("Athanor".to_owned(), "/entries/7-athanor/".to_owned()),
            ("Hub".to_owned(), "/wheel/hub/".to_owned()),
        ];
        let links = links().with_names(&names);
        let html = render_linked(
            "Athanor (Samāna), then Samāna and Athanors.\n\nThe Hub.\n",
            &links,
        )
        .unwrap();
        assert_eq!(
            html,
            "<p><a class=\"term\" href=\"/entries/7-athanor/\">Athanor</a> (<a class=\"term\" href=\"/wheel/hub/#samana\">Samāna</a>), then Samāna and Athanors.</p>\n<p>The <a class=\"term\" href=\"/glossary/#hub\">Hub</a>.</p>\n"
        );
        assert_eq!(links.taken(), BTreeSet::from(["hub".to_owned()]));
    }

    #[test]
    fn a_page_does_not_link_to_itself() {
        let names = [("Athanor".to_owned(), "/entries/7-athanor/".to_owned())];
        let html = render_linked(
            "Athanor and the Hub.\n",
            &links().with_names(&names).except("/entries/7-athanor/"),
        )
        .unwrap();
        assert_eq!(
            html,
            "<p>Athanor and the <a class=\"term\" href=\"/glossary/#hub\">Hub</a>.</p>\n"
        );
    }

    #[test]
    fn a_plain_line_links_and_escapes() {
        assert_eq!(
            link_plain("Hub & zero point", &links()),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a> &amp; <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>"
        );
    }

    #[test]
    fn a_page_links_a_term_once_across_its_texts() {
        let page = links();
        assert_eq!(
            link_plain("Hub, by zero", &page),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>, by <a class=\"term\" href=\"/glossary/#zero\">zero</a>"
        );
        assert_eq!(
            render_linked("The Hub, by zero point.\n", &page).unwrap(),
            "<p>The Hub, by <a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>.</p>\n"
        );
        assert_eq!(page.named("hub", "Hub"), "Hub");
        assert_eq!(
            page.taken(),
            BTreeSet::from(["hub".to_owned(), "zero".to_owned(), "zero-point".to_owned()])
        );
    }

    #[test]
    fn taken_ends_the_page() {
        let page = links();
        let _ = link_plain("Hub", &page);
        let _ = page.taken();
        assert_eq!(
            link_plain("Hub", &page),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>"
        );
        assert_eq!(
            page.named("zero", "zero"),
            "<a class=\"term\" href=\"/glossary/#zero\">zero</a>"
        );
        assert_eq!(page.named("zero", "zero"), "zero");
    }

    #[test]
    fn a_definition_links_on_its_own() {
        let page = links();
        let _ = link_plain("Hub", &page);
        assert_eq!(
            link_plain("Hub", &page.except("zero")),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>"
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
    fn the_list_under_the_named_item_folds_under_a_line_of_its_leads() {
        let text = "The name.\n\n- Engine: one.\n- Reduction\n  - Clauses: A B.\n- Transmutation\n  - Palette and material: a Hub & #000.\n  - Encoding (7 · 4): a zero.\n  - Stealth\n";
        let html = render_linked_folding(text, &links(), &["Transmutation"]).unwrap();
        assert_eq!(
            html,
            "<p>The name.</p>\n<ul>\n<li>Engine: one.</li>\n<li>Reduction\n<ul>\n<li>Clauses: A B.</li>\n</ul>\n</li>\n<li>Transmutation\n<details class=\"fold\"><summary>Palette and material · Encoding · Stealth</summary>\n<ul>\n<li>Palette and material: a <a class=\"term\" href=\"/glossary/#hub\">Hub</a> &amp; #000.</li>\n<li>Encoding (7 · 4): a <a class=\"term\" href=\"/glossary/#zero\">zero</a>.</li>\n<li>Stealth</li>\n</ul>\n</details>\n</li>\n</ul>\n"
        );
        assert_eq!(
            render_linked_folding(text, &links(), &["Nothing"]).unwrap(),
            render_linked(text, &links()).unwrap(),
            "a text without the item is rendered as it is"
        );
    }

    #[test]
    fn a_fold_links_its_own_first_uses_and_counts_for_none_outside_it() {
        let page = links();
        let text = "The Hub.\n\n- Transmutation\n  - Palette: a Hub, a zero.\n  - Encoding: zero, Hub.\n\nThen zero, and the Hub.\n";
        let html = render_linked_folding(text, &page, &["Transmutation"]).unwrap();
        let hub = "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>";
        let zero = "<a class=\"term\" href=\"/glossary/#zero\">zero</a>";
        assert!(html.contains(&format!("<p>The {hub}.</p>")), "{html}");
        assert!(
            html.contains(&format!(
                "<li>Palette: a {hub}, a {zero}.</li>\n<li>Encoding: zero, Hub.</li>"
            )),
            "a fold links a term at its own first use, whatever the page linked before it: {html}"
        );
        assert!(
            html.contains(&format!("<p>Then {zero}, and the Hub.</p>")),
            "a use in a fold is no first use for the open prose after it: {html}"
        );
        assert_eq!(
            link_plain("zero, Hub", &page),
            "zero, Hub",
            "the open prose's links hold for the page's next text"
        );
        assert_eq!(
            page.taken(),
            BTreeSet::from(["hub".to_owned(), "zero".to_owned()]),
            "what a fold links is the page's use"
        );
    }

    #[test]
    fn a_fold_links_a_name_at_its_own_first_use_but_never_the_page_itself() {
        let names = [
            ("Samāna".to_owned(), "/wheel/hub/#samana".to_owned()),
            ("Athanor".to_owned(), "/entries/7-athanor/".to_owned()),
        ];
        let page = links().with_names(&names).except("/entries/7-athanor/");
        let text = "Samāna.\n\n- Transmutation\n  - Palette: Samāna, Athanor.\n";
        let html = render_linked_folding(text, &page, &["Transmutation"]).unwrap();
        let samana = "<a class=\"term\" href=\"/wheel/hub/#samana\">Samāna</a>";
        assert!(html.contains(&format!("<p>{samana}.</p>")), "{html}");
        assert!(
            html.contains(&format!("<li>Palette: {samana}, Athanor.</li>")),
            "{html}"
        );
    }

    #[test]
    fn a_region_links_on_its_own_and_counts_for_no_first_use_outside_it() {
        let page = Links::new(&[("Hub".to_owned(), "hub".to_owned())]);
        let hub = "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>";
        assert_eq!(link_plain("the Hub", &page), format!("the {hub}"));

        let region = page.region();
        assert_eq!(
            link_plain("the Hub", &region),
            format!("the {hub}"),
            "a region links a term at its own first use, whatever the page linked before it"
        );
        page.close(region);

        assert_eq!(
            link_plain("the Hub", &page),
            "the Hub",
            "the page's first use stands, whatever its regions linked"
        );
        assert_eq!(
            page.taken(),
            BTreeSet::from(["hub".to_owned()]),
            "what a region linked is the page's use, once"
        );
    }

    #[test]
    fn a_term_only_a_fold_links_is_the_pages_use() {
        let page = links();
        let text = "- Transmutation\n  - Palette: a zero point.\n";
        let html = render_linked_folding(text, &page, &["Transmutation"]).unwrap();
        assert!(html.contains("href=\"/glossary/#zero-point\""), "{html}");
        assert_eq!(
            link_plain("zero point", &page),
            "<a class=\"term\" href=\"/glossary/#zero-point\">zero point</a>"
        );
        assert_eq!(page.taken(), BTreeSet::from(["zero-point".to_owned()]));
    }

    #[test]
    fn two_sibling_makings_fold_each_under_its_own_line() {
        let page = links();
        let text = "- Reduction\n  - Clauses: one.\n  - Syntax: two.\n- Transmutation\n  - Palette: a Hub, a zero.\n  - Pulse: three.\n- Sonic\n  - Voice: a zero, a Hub.\n  - Tempo: four.\n\nThen zero, and the Hub.\n";
        let html = render_linked_folding(text, &page, &["Transmutation", "Sonic"]).unwrap();
        assert_eq!(
            html.matches("<details class=\"fold\">").count(),
            2,
            "{html}"
        );
        assert!(
            html.contains(
                "<li>Transmutation\n<details class=\"fold\"><summary>Palette · Pulse</summary>"
            ),
            "the first fold is under its own line, with its own items' leads: {html}"
        );
        assert!(
            html.contains("<li>Sonic\n<details class=\"fold\"><summary>Voice · Tempo</summary>"),
            "the second fold is under its own line, with its own items' leads: {html}"
        );
        assert!(
            html.contains("<li>Reduction\n<ul>\n<li>Clauses: one.</li>"),
            "a list not named stands open: {html}"
        );
        let hub = "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>";
        let zero = "<a class=\"term\" href=\"/glossary/#zero\">zero</a>";
        assert!(
            html.contains(&format!("<li>Palette: a {hub}, a {zero}.</li>")),
            "the first fold links its own first uses: {html}"
        );
        assert!(
            html.contains(&format!("<li>Voice: a {zero}, a {hub}.</li>")),
            "a term used in the first fold links again in the second: {html}"
        );
        assert!(
            html.contains(&format!("<p>Then {zero}, and the {hub}.</p>")),
            "a use in either fold is no first use for the open prose after them: {html}"
        );

        assert_eq!(
            folded(text, &["Transmutation", "Sonic"]),
            ["Transmutation", "Sonic"]
        );
        assert_eq!(
            folded(
                "- Transmutation\n  - Palette: one.\n- Sonic\n",
                &["Transmutation", "Sonic"]
            ),
            ["Transmutation"],
            "an item with no list folds nothing"
        );
        assert_eq!(
            folded(
                "- Reduction\n  - Clauses: one.\n",
                &["Transmutation", "Sonic"]
            ),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn a_leads_markup_and_a_loose_list_keep_it_whole_in_the_summary() {
        let text = "- Transmutation\n\n  - **Palette** and `material`: black.\n\n  - Living pulse *core*\n    and choreography (1:2): a turn.\n\n    - deeper: not a lead.\n";
        let html = render_linked_folding(text, &links(), &["Transmutation"]).unwrap();
        assert!(
            html.contains(
                "<details class=\"fold\"><summary>Palette and material · Living pulse core and choreography</summary>"
            ),
            "{html}"
        );
        assert_eq!(html.matches("<details").count(), 1, "{html}");
    }

    #[test]
    fn every_entrys_morphology_folds_its_transmutation() {
        let entries = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../entries");
        let mut count = 0;
        for dir in std::fs::read_dir(&entries).unwrap() {
            let path = dir.unwrap().path().join("crafting.md");
            if let Ok(text) = std::fs::read_to_string(&path) {
                let html = render_linked_folding(&text, &Links::default(), &FOLDS).unwrap();
                assert!(
                    html.contains("<details class=\"fold\">"),
                    "{}",
                    path.display()
                );
                // Whether it holds `SONIC` follows the entry's `[song]`,
                // which the check holds; the Horological stands in each.
                assert!(
                    folded(&text, &FOLDS).contains(&FOLDS[0]),
                    "{}",
                    path.display()
                );
                count += 1;
            }
        }
        assert!(count > 0);
    }

    #[test]
    fn markup_in_text_is_escaped() {
        assert_eq!(render("a & b < c\n").unwrap(), "<p>a &amp; b &lt; c</p>\n");
    }

    #[test]
    fn the_quote_that_opens_a_text_is_its_first_block() {
        // Whether the range holds the quote's last newline is
        // pulldown-cmark's, so the two sides are compared trimmed.
        assert_eq!(
            opening_quote("> THIS MY WISH\n> ONE BELL\n\nThe prose.\n").map(str::trim_end),
            Some("> THIS MY WISH\n> ONE BELL")
        );
        assert_eq!(opening_quote("The prose.\n\n> A later quote\n"), None);
        assert_eq!(opening_quote(""), None);
    }
}
