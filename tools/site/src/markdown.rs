//! An entry's section and the general pages' copy: CommonMark with no raw
//! HTML and no images, so that a section can only be text.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ops::Range;

use pulldown_cmark::{CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd, html};

/// Whether a link's destination is one a section may hold: a web or mail
/// address, or a path within the site.
pub(crate) fn safe(url: &str) -> bool {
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
/// in the order it is rendered. A glossary definition links on its own.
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

    /// `part`, one of these links made for a part of this page, as
    /// [`Links::with_names`] makes one, but one that knows what this page has
    /// linked so far, so that a term or name linked above links no more in
    /// the part. The part's links stand on this page: end it with
    /// [`Links::close`], which gives back what it linked.
    #[must_use]
    pub fn within(&self, part: Self) -> Self {
        *part.used.borrow_mut() = self.used.borrow().clone();
        part
    }

    /// Ends `part`, one of these links made for a part of this page by
    /// [`Links::within`]: what it linked is this page's, for the glossary's
    /// locators and for the first use of what follows.
    pub fn close(&self, part: Self) {
        self.linked.borrow_mut().extend(part.linked.take());
        self.used.borrow_mut().extend(part.used.take());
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

/// `text` with each inline link to `reserved` leading to `address`, or set
/// as its words where there is none.
#[must_use]
pub fn resolve(text: &str, reserved: &str, address: Option<&str>) -> String {
    let found: Vec<Range<usize>> = Parser::new_ext(text, Options::empty())
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                dest_url,
                ..
            }) if *dest_url == *reserved => Some(range),
            _ => None,
        })
        .collect();
    let mut out = text.to_owned();
    for range in found.into_iter().rev() {
        let link = &text[range.clone()];
        // From its opening bracket to the one that opens its destination.
        let words = &link[1..link.rfind("](").unwrap_or(link.len())];
        let replacement = match address {
            Some(address) => format!("[{words}](<{address}>)"),
            None => words.to_owned(),
        };
        out.replace_range(range, &replacement);
    }
    out
}

/// `text` as HTML, one string to each of its top-level blocks, linked as
/// [`render_linked`] links the whole: a term's first use in any block is
/// its first in the text.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn render_linked_blocks(text: &str, links: &Links) -> Result<Vec<String>, String> {
    let merged = merged(checked(text)?);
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
    Ok(event_html(checked(text)?))
}

pub(crate) fn event_html(events: Vec<Event<'_>>) -> String {
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

pub(crate) fn reading(text: &str, images: bool) -> Result<Vec<Event<'_>>, String> {
    allowed(
        Parser::new_ext(text, Options::ENABLE_HEADING_ATTRIBUTES),
        images,
    )
}

/// The Research reading, shared by its checks and rendered page.
pub(crate) fn research_options() -> Options {
    Options::ENABLE_HEADING_ATTRIBUTES | Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES
}

pub(crate) fn research(text: &str) -> Result<Vec<Event<'_>>, String> {
    allowed(Parser::new_ext(text, research_options()), true)
}

/// One checked paragraph, returned as its inline events.
pub(crate) fn inline(text: &str) -> Result<Vec<Event<'_>>, String> {
    if text.trim().is_empty() {
        return Err("it is blank".to_owned());
    }
    // Unresolved references also become references when the twin includes definitions.
    for (i, _) in text.match_indices("[^") {
        let slashes = text[..i].bytes().rev().take_while(|b| *b == b'\\').count();
        if slashes % 2 == 0 && text[i + 2..].contains(']') {
            return Err("it holds a footnote reference".to_owned());
        }
    }
    let mut events = allowed(Parser::new_ext(text, research_options()), false)?;
    if !matches!(events.first(), Some(Event::Start(Tag::Paragraph)))
        || !matches!(events.last(), Some(Event::End(TagEnd::Paragraph)))
        || events[1..events.len() - 1].iter().any(|e| {
            matches!(
                e,
                Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph)
            )
        })
    {
        return Err("it must be one paragraph".to_owned());
    }
    events.remove(0);
    events.pop();
    Ok(events)
}

pub(crate) fn opening(events: &[Event<'_>]) -> String {
    let mut out = String::new();
    let mut inside = false;
    for event in events {
        match event {
            Event::Start(Tag::Paragraph) => inside = true,
            Event::End(TagEnd::Paragraph) if inside => break,
            Event::Text(t) | Event::Code(t) if inside => out.push_str(t),
            Event::SoftBreak | Event::HardBreak if inside => out.push(' '),
            _ => {}
        }
    }
    out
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
    opening(&Parser::new_ext(text, Options::empty()).collect::<Vec<_>>())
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
            // A heading written over two lines is one line of words.
            Event::SoftBreak | Event::HardBreak => {
                if let Some((_, text)) = &mut open {
                    text.push(' ');
                }
            }
            Event::End(TagEnd::Heading(_)) => out.extend(open.take()),
            _ => {}
        }
    }
    out
}

/// A station's text, read for everything on its page that an address stands
/// on. A line `{#the-address}` alone keeps an address for the heading or the
/// paragraph below it, and is no part of the text.
pub struct Addressed {
    /// The text without those lines.
    pub text: String,
    /// The addresses kept, in order.
    pub kept: Vec<Kept>,
    /// Each heading of level 2 or 3, in order.
    pub headings: Vec<Heading>,
    /// The address kept for each paragraph, in order.
    pub paragraphs: Vec<Option<String>>,
    /// Each block quote in the order they open: for one that stands in no
    /// other block, where it starts and the words of its first line.
    pub quotes: Vec<Option<(usize, String)>>,
}

/// An address that a text keeps.
pub struct Kept {
    /// Where its line stood in the text that is left.
    pub at: usize,
    pub address: String,
    /// Whether a heading or a paragraph below its line takes it.
    pub leads: bool,
}

/// A heading of a station's text.
pub struct Heading {
    /// Where it starts in the text that is left.
    pub at: usize,
    pub words: String,
    /// The address kept for it.
    pub kept: Option<String>,
}

/// `source`, read for its addresses. What an address stands on is found by
/// its place, never by its words.
#[must_use]
pub fn addressed(source: &str) -> Addressed {
    let mut text = String::with_capacity(source.len());
    let mut kept = Vec::new();
    let mut from = 0;
    let mut depth = 0_usize;
    for (event, range) in Parser::new_ext(source, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let line = source[range.clone()].trim_end_matches('\n');
                let address = line
                    .trim_end()
                    .strip_prefix("{#")
                    .and_then(|rest| rest.strip_suffix('}'));
                // Without the line, an indented line below it could pass into
                // a list above it, so there the line keeps no address.
                let indented = source[range.end..]
                    .lines()
                    .find(|below| !below.trim_ascii().is_empty())
                    .is_some_and(|below| below.starts_with([' ', '\t']));
                if depth == 0
                    && tag == Tag::Paragraph
                    && !indented
                    && let Some(address) = address
                {
                    // The whole line goes, with whatever follows the brace.
                    text.push_str(&source[from..range.start]);
                    kept.push(Kept {
                        at: text.len(),
                        address: address.to_owned(),
                        leads: false,
                    });
                    from = range.start + line.len();
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    text.push_str(&source[from..]);

    let mut words = headings(&text)
        .into_iter()
        .filter(|(level, _)| matches!(level, 2 | 3));
    let (mut titles, mut paragraphs, mut quotes) = (Vec::new(), Vec::new(), Vec::new());
    let mut depth = 0_usize;
    // The kept addresses passed, and the quote whose first line is being read.
    let mut passed = 0;
    let mut reading: Option<usize> = None;
    for (event, range) in Parser::new_ext(&text, Options::empty()).into_offset_iter() {
        // An address is for the first block that opens below its line, and of
        // two lines above one block, the nearer.
        let mut above = None;
        if depth == 0 && !matches!(event, Event::End(_)) {
            while kept.get(passed).is_some_and(|k| k.at <= range.start) {
                above = Some(passed);
                passed += 1;
            }
        }
        let mut take = || {
            let kept = &mut kept[above?];
            kept.leads = true;
            Some(kept.address.clone())
        };
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading {
                        level: HeadingLevel::H2 | HeadingLevel::H3,
                        ..
                    } => titles.extend(words.next().map(|(_, words)| Heading {
                        at: range.start,
                        words,
                        kept: take(),
                    })),
                    Tag::Paragraph => paragraphs.push(take()),
                    Tag::BlockQuote(_) => {
                        if depth == 0 {
                            reading = Some(quotes.len());
                        }
                        quotes.push((depth == 0).then(|| (range.start, String::new())));
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(end) => {
                depth -= 1;
                if matches!(
                    end,
                    TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::BlockQuote(_)
                ) {
                    reading = None;
                }
            }
            Event::Text(words) | Event::Code(words) => {
                if let Some((_, line)) = reading.and_then(|at| quotes[at].as_mut()) {
                    line.push_str(&words);
                }
            }
            Event::SoftBreak | Event::HardBreak => reading = None,
            _ => {}
        }
    }
    Addressed {
        text,
        kept,
        headings: titles,
        paragraphs,
        quotes,
    }
}

/// `text`'s events, once it is known to hold no raw HTML, no image and no
/// unsafe link.
fn checked(text: &str) -> Result<Vec<Event<'_>>, String> {
    allowed(Parser::new_ext(text, Options::empty()), false)
}

/// `events`, once they are known to hold no raw HTML, no unsafe link and,
/// but where `images` stand, no image.
fn allowed<'a>(
    events: impl Iterator<Item = Event<'a>>,
    images: bool,
) -> Result<Vec<Event<'a>>, String> {
    let mut out = Vec::new();
    for event in events {
        match &event {
            Event::Html(_) | Event::InlineHtml(_) => {
                return Err("it holds raw HTML, which a section may not".to_owned());
            }
            Event::Start(Tag::Image { .. }) if !images => {
                return Err("it holds an image, which a section may not".to_owned());
            }
            Event::Start(Tag::Heading { classes, attrs, .. })
                if !classes.is_empty() || !attrs.is_empty() =>
            {
                return Err("a heading takes only an ID".to_owned());
            }
            Event::Start(Tag::Link { dest_url, .. }) if !safe(dest_url) => {
                return Err(format!(
                    "it links to {dest_url}; a link is https, http, mailto or within the site"
                ));
            }
            _ => out.push(event),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_ignores_content_before_the_first_paragraph() {
        let events = research("## Heading\n\nFirst *paragraph*.\n").unwrap();
        assert_eq!(opening(&events), "First paragraph.");
    }

    #[test]
    fn a_reading_heading_takes_only_its_id() {
        assert!(reading("## Two {#two title=aside}", true).is_err());
    }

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
    fn a_part_of_the_page_links_what_the_page_has_not_and_gives_back_what_it_did() {
        let names = [("Athanor".to_owned(), "/entries/7-athanor/".to_owned())];
        let page = links();
        let _ = link_plain("Hub", &page);
        let part = page.within(page.with_names(&names));
        assert_eq!(
            link_plain("Hub, zero, Athanor", &part),
            "Hub, <a class=\"term\" href=\"/glossary/#zero\">zero</a>, <a class=\"term\" href=\"/entries/7-athanor/\">Athanor</a>"
        );
        page.close(part);
        // The page links none of it again, and counts the term the part linked.
        assert_eq!(link_plain("Hub, zero", &page), "Hub, zero");
        assert_eq!(
            page.taken(),
            BTreeSet::from(["hub".to_owned(), "zero".to_owned()])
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
