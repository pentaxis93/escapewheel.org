//! An entry's section and the general pages' copy: CommonMark with no raw
//! HTML and no images, so that a section can only be text.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd, TextMergeWithOffset, html};

use crate::piece::Piece;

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

/// What links, by the forms that a text writes it in: each form with a glossary
/// term's anchor, or with the address of one of the Wheel's pages.
///
/// A page links each term or name once, at its first use there: every text
/// rendered with one `Links`, or with one made of it for a part of the page,
/// stands on one page, in the order it is rendered. [`Links::page`] begins
/// another.
#[derive(Debug, Clone, Default)]
pub struct Links {
    /// The longest form first.
    targets: Vec<(String, String)>,
    except: BTreeSet<String>,
    /// What the page has linked so far: terms' anchors and pages' addresses.
    used: Rc<RefCell<BTreeSet<String>>>,
}

impl Links {
    /// The links of `forms`, each a form and its term's anchor.
    #[must_use]
    pub fn new(forms: Vec<(String, String)>) -> Self {
        let mut links = Self {
            targets: forms,
            ..Self::default()
        };
        links.sort();
        links
    }

    fn sort(&mut self) {
        let order = |(form, _): &(String, String)| (Reverse(form.len()), form.clone());
        self.targets.sort_by_cached_key(order);
    }

    /// These links, and also `names`, each a name as a text writes it and
    /// the address of its page, as `Samāna` and `/wheel/hub/#samana`: for an
    /// entry's sections, so that a working or a face they name leads to its
    /// own place. A name that is also a term's form, case and all, links to
    /// the term.
    #[must_use]
    pub fn with_names(&self, names: &[(String, String)]) -> Self {
        let mut links = self.clone();
        let new =
            |(name, _): &&(String, String)| !self.targets.iter().any(|(form, _)| form == name);
        links.targets.extend(names.iter().filter(new).cloned());
        links.sort();
        links
    }

    /// These links, but none to `target`, a term's anchor in its own
    /// definition or a page's address on the page itself.
    #[must_use]
    pub fn except(&self, target: &str) -> Self {
        let mut links = self.clone();
        links.except.insert(target.to_owned());
        links
    }

    /// These links, for a page of their own, on which nothing is linked yet.
    #[must_use]
    pub fn page(&self) -> Self {
        Self {
            used: Rc::default(),
            ..self.clone()
        }
    }

    /// The anchors of the terms that the page linked. It ends the page, so the
    /// next text these links render begins another.
    #[must_use]
    pub fn taken(&self) -> BTreeSet<String> {
        let mut used = self.used.take();
        used.retain(|target| !target.starts_with('/'));
        used
    }

    /// `words` as HTML, linked to `target` where the page has not linked it.
    fn first(&self, target: &str, words: &str) -> String {
        let words = escape(words);
        if self.except.contains(target) || !self.used.borrow_mut().insert(target.to_owned()) {
            return words;
        }
        let glossary = if target.starts_with('/') {
            ""
        } else {
            "/glossary/#"
        };
        format!(
            "<a class=\"term\" href=\"{glossary}{}\">{words}</a>",
            escape(target)
        )
    }

    /// `text`, a label the site itself sets, as an entry's `Chord`, linked to
    /// the term whose anchor is `anchor` where the glossary has it.
    #[must_use]
    pub fn named(&self, anchor: &str, text: &str) -> String {
        match self.targets.iter().any(|(_, target)| target == anchor) {
            true => self.first(anchor, text),
            false => escape(text),
        }
    }

    /// The same, for both readers of a page.
    pub(crate) fn piece(&self, anchor: &str, text: &str) -> Piece {
        Piece {
            html: self.named(anchor, text),
            md: text.to_owned(),
        }
    }

    /// `text` as escaped HTML, with the first use on the page of each term
    /// or name linked to its target. A form matches as a whole word, case
    /// and all.
    fn link(&self, text: &str) -> String {
        let mut out = String::new();
        let mut plain = 0;
        let mut i = 0;
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        while i < text.len() {
            let begins = !word(text[..i].chars().next_back());
            let found = self.targets.iter().filter(|_| begins).find(|(form, _)| {
                let after = text[i..].strip_prefix(form.as_str());
                after.is_some_and(|after| !word(after.chars().next()))
            });
            if let Some((form, target)) = found {
                out += &escape(&text[plain..i]);
                out += &self.first(target, form);
                i += form.len();
                plain = i;
            } else {
                i += text[i..].chars().next().map_or(1, char::len_utf8);
            }
        }
        out + &escape(&text[plain..])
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
    Ok(set(text, links, &[])?.concat())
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

/// `text` as [`render_linked`] sets it, one string to each of its top-level
/// blocks, with each of `bookmarks` as the id of the heading, the paragraph, or
/// the block quote that starts at its place.
///
/// # Errors
///
/// What the text holds that a section may not: raw HTML or an image.
pub fn set<'a>(
    text: &'a str,
    links: &Links,
    bookmarks: &[(usize, String)],
) -> Result<Vec<String>, String> {
    checked(text)?;
    let mut bare = 0usize;
    let events = Parser::new_ext(text, Options::empty()).into_offset_iter();
    let mut set = |(event, range): (Event<'a>, Range<usize>)| {
        match &event {
            Event::Start(
                Tag::Link { .. } | Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::BlockQuote(_),
            ) => bare += 1,
            Event::End(
                TagEnd::Link | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::BlockQuote(_),
            ) => bare -= 1,
            Event::Text(text) if bare == 0 => return Event::InlineHtml(links.link(text).into()),
            _ => {}
        }
        let bookmark = bookmarks.iter().find(|(at, _)| *at == range.start);
        match (event, bookmark) {
            (Event::Start(Tag::Heading { level, .. }), Some((_, id))) => {
                Event::Start(Tag::Heading {
                    level,
                    id: Some(id.as_str().into()),
                    classes: Vec::new(),
                    attrs: Vec::new(),
                })
            }
            (Event::Start(Tag::Paragraph), Some((_, id))) => {
                Event::Html(format!("<p id=\"{id}\">").into())
            }
            (Event::Start(Tag::BlockQuote(_)), Some((_, id))) => {
                Event::Html(format!("<blockquote id=\"{id}\">\n").into())
            }
            (event, _) => event,
        }
    };
    let blocks = blocks(TextMergeWithOffset::new(events)).into_iter();
    Ok(blocks
        .map(|block| event_html(block.into_iter().map(&mut set).collect()))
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

/// A text's events, each with its place, cut into its top-level blocks.
fn blocks<'a>(
    events: impl Iterator<Item = (Event<'a>, Range<usize>)>,
) -> Vec<Vec<(Event<'a>, Range<usize>)>> {
    let mut out = Vec::new();
    let mut open = Vec::new();
    let mut depth = 0usize;
    for event in events {
        match &event.0 {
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
    blocks(Parser::new_ext(text, Options::empty()).into_offset_iter())
        .iter()
        .map(|block| {
            matches!(
                block.as_slice(),
                [
                    (Event::Start(Tag::Paragraph), _),
                    (Event::Start(Tag::Strong), _),
                    ..
                ]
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
    let links = Parser::new_ext(text, Options::empty()).filter_map(|event| match event {
        Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
        _ => None,
    });
    links.collect()
}

/// `text`, a page's, with each of its links to a page that has a twin led to
/// that twin: `/method/#a` becomes `/method/index.md#a`, in the link itself or
/// in the definition that links refer to.
#[must_use]
pub fn to_twins(text: &str, twins: &BTreeSet<&str>) -> String {
    let mut parser = Parser::new_ext(text, Options::empty()).into_offset_iter();
    // Each address, and a place before it with none of the link's words between.
    let (mut given, mut words) = (Vec::new(), false);
    for (event, range) in parser.by_ref() {
        match event {
            Event::Start(Tag::Link {
                link_type: link_type @ (LinkType::Inline | LinkType::Autolink),
                dest_url,
                ..
            }) => {
                words = link_type == LinkType::Inline;
                given.push((range.start, dest_url.into_string()));
            }
            Event::End(TagEnd::Link) => words = false,
            _ if words => given.last_mut().into_iter().for_each(|at| at.0 = range.end),
            _ => {}
        }
    }
    for (label, to) in parser.reference_definitions().iter() {
        given.push((to.span.start + label.len(), to.dest.to_string()));
    }
    given.sort();
    let mut out = text.to_owned();
    for (from, to) in given.into_iter().rev() {
        let page = to.split(['#', '?']).next().unwrap_or_default();
        if let Some(at) = text[from..].find(page).filter(|_| twins.contains(page)) {
            out.insert_str(from + at + page.len(), "index.md");
        }
    }
    out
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

/// A heading of a text.
pub struct Heading {
    /// Where it starts.
    pub at: usize,
    pub level: u8,
    pub words: String,
}

#[must_use]
pub fn headings(text: &str) -> Vec<Heading> {
    let mut out: Vec<Heading> = Vec::new();
    let mut open = false;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                open = true;
                out.push(Heading {
                    at: range.start,
                    level: level as u8,
                    words: String::new(),
                });
            }
            Event::End(TagEnd::Heading(_)) => open = false,
            event => {
                if let Some(heading) = out.last_mut().filter(|_| open) {
                    match event {
                        Event::Text(t) | Event::Code(t) => heading.words += &t,
                        // One written over two lines is one line of words.
                        Event::SoftBreak | Event::HardBreak => heading.words.push(' '),
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

/// Each of `text`'s top-level blocks: where it stands, its tag, and the words
/// of its first line.
#[must_use]
pub fn tops(text: &str) -> Vec<(Range<usize>, Tag<'_>, String)> {
    let blocks = blocks(Parser::new_ext(text, Options::empty()).into_offset_iter());
    let tops = blocks.into_iter().filter_map(|block| {
        let ends = |event: &Event| match event {
            Event::End(tag) => matches!(tag, TagEnd::Paragraph | TagEnd::Heading(_)),
            event => matches!(event, Event::SoftBreak | Event::HardBreak),
        };
        let line = block.iter().map(|(event, _)| event);
        let line = line.take_while(|event| !ends(event));
        let words = line.filter_map(|event| match event {
            Event::Text(words) | Event::Code(words) => Some(&**words),
            _ => None,
        });
        let words = words.collect();
        match block.into_iter().next()? {
            (Event::Start(tag), range) => Some((range, tag, words)),
            _ => None,
        }
    });
    tops.collect()
}

/// `source` without the lines that keep an address, and each address with the
/// place its line stood over. Such a line is `{#the-address}` alone, over a
/// heading or a paragraph, and is no part of the text.
#[must_use]
pub fn kept(source: &str) -> (String, Vec<(usize, String)>) {
    let (mut text, mut kept, mut from) = (String::new(), Vec::new(), 0);
    for (range, tag, _) in tops(source) {
        let line = source[range.clone()].trim_end();
        let address = line
            .strip_prefix("{#")
            .and_then(|rest| rest.strip_suffix('}'));
        let below = &source[range.end..];
        let blank = below.len() - below.trim_start().len();
        let next = range.end + below[..blank].rfind('\n').map_or(0, |end| end + 1);
        // Without the line, an indented line below it could pass into a list
        // above it, and a quote has its own address: there it keeps none.
        let other = source[next..].starts_with([' ', '\t', '>']);
        if let Some(address) = address.filter(|_| tag == Tag::Paragraph && !other) {
            text += &source[from..range.start];
            kept.push((text.len(), address.to_owned()));
            from = next;
        }
    }
    (text + &source[from..], kept)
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
        Links::new(vec![
            ("Hub".to_owned(), "hub".to_owned()),
            ("zero point".to_owned(), "zero-point".to_owned()),
            ("zero".to_owned(), "zero".to_owned()),
        ])
    }

    #[test]
    fn a_link_leads_to_a_twin_by_its_address_alone() {
        let text = "[/a/](/a/#b \"On /a/\") `](/a/)` [c][d] [f](/a/?q=1&amp;r) [e](/e/)\n\n[d]: /a/ \"/a/\"\n";
        assert_eq!(
            to_twins(text, &BTreeSet::from(["/a/"])),
            "[/a/](/a/index.md#b \"On /a/\") `](/a/)` [c][d] [f](/a/index.md?q=1&amp;r) [e](/e/)\n\n[d]: /a/index.md \"/a/\"\n"
        );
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
    fn a_part_of_the_page_links_what_the_page_has_not() {
        let names = [("Athanor".to_owned(), "/entries/7-athanor/".to_owned())];
        let page = links();
        let _ = link_plain("Hub", &page);
        let part = page.with_names(&names);
        assert_eq!(
            link_plain("Hub, zero, Athanor", &part),
            "Hub, <a class=\"term\" href=\"/glossary/#zero\">zero</a>, <a class=\"term\" href=\"/entries/7-athanor/\">Athanor</a>"
        );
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
            link_plain("Hub", &page.page().except("zero")),
            "<a class=\"term\" href=\"/glossary/#hub\">Hub</a>"
        );
    }

    #[test]
    fn a_bookmark_leaves_its_block_whole_and_a_term_links_once_in_all() {
        let text = "**One** and the Hub.\n\nThe Hub again.\n\n- a list\n- of two\n";
        let blocks = set(text, &links(), &[(0, "one".to_owned())]).unwrap();
        assert_eq!(blocks.len(), 3);
        assert!(blocks[0].starts_with("<p id=\"one\"><strong>One</strong> and"));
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
