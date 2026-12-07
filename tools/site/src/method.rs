//! The methods an Engine item can name, and the links the site draws for it.

use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

use crate::markdown;

/// A method's published name and its stable section on the Method page.
pub struct Method {
    pub name: &'static str,
    pub heading: &'static str,
    pub href: &'static str,
}

/// Longer names precede their prefixes. These headings are held by the check.
pub const METHODS: [Method; 2] = [
    Method {
        name: "Spare Direct, letter wheel",
        heading: "The letter wheel",
        href: "/method/#the-letter-wheel",
    },
    Method {
        name: "Spare Direct",
        heading: "Spare Direct",
        href: "/method/#spare-direct",
    },
];

/// An Engine item's method and the source span of its plain name. An unknown
/// or linked name has no span: a draft supplies a name, never its link.
struct Engine {
    method: Option<&'static Method>,
    span: Option<Range<usize>>,
}

fn engines(text: &str) -> Vec<Engine> {
    let mut lists = 0usize;
    let mut quotes = 0usize;
    let mut links = 0usize;
    let mut item = None;
    let mut words = String::new();
    let mut runs = Vec::new();
    let mut out = Vec::new();
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes = quotes.saturating_sub(1),
            Event::Start(Tag::Link { .. }) => links += 1,
            Event::End(TagEnd::Link) => links = links.saturating_sub(1),
            Event::Start(Tag::List(_)) => lists += 1,
            Event::End(TagEnd::List(_)) => lists = lists.saturating_sub(1),
            Event::Start(Tag::Item) if lists == 1 && quotes == 0 => {
                item = Some(range);
                words.clear();
                runs.clear();
            }
            Event::Text(value) if lists == 1 && item.is_some() => {
                let start = words.len();
                words.push_str(&value);
                // Only an ordinary text run can take the generated link.
                // The exact source slice also excludes Markdown escapes.
                if links == 0 && text.get(range.clone()) == Some(value.as_ref()) {
                    runs.push((start, range));
                }
            }
            Event::Code(value) if lists == 1 && item.is_some() => words.push_str(&value),
            Event::SoftBreak | Event::HardBreak if lists == 1 && item.is_some() => {
                words.push(' ');
            }
            Event::End(TagEnd::Item) if lists == 1 && item.take().is_some() => {
                let Some(value) = words.strip_prefix("Engine:").map(str::trim_start) else {
                    continue;
                };
                let method = METHODS.iter().find(|method| {
                    value.strip_prefix(method.name).is_some_and(|rest| {
                        (rest.is_empty() || rest.starts_with([',', '.', ' ']))
                            && !(method.name == "Spare Direct"
                                && rest.starts_with(", letter wheel"))
                    })
                });
                let span = method.and_then(|method| {
                    let name_at = words.len() - value.len();
                    runs.iter()
                        .find_map(|(start, range): &(usize, Range<usize>)| {
                            let offset = name_at.checked_sub(*start)?;
                            let name_start = range.start + offset;
                            let name_end = name_start + method.name.len();
                            (name_end <= range.end
                                && text.get(name_start..name_end) == Some(method.name))
                            .then_some(name_start..name_end)
                        })
                });
                out.push(Engine { method, span });
            }
            _ => {}
        }
    }
    out
}

/// Refuses an Engine item unless its name has a section on the Method page.
/// No reduction arithmetic is checked here; both methods' records remain text.
#[must_use]
pub fn problems(text: &str, copy: &str) -> Vec<String> {
    let headings = markdown::headings(copy);
    engines(text)
        .into_iter()
        .filter_map(|engine| match (engine.method, engine.span) {
            (Some(method), Some(_))
                if headings.iter().any(|(level, heading)| {
                    *level == 2 && heading == method.heading
                }) => None,
            _ => Some(
                "an Engine item must name a supported method in plain text with its own section on the Method page: Spare Direct or Spare Direct, letter wheel"
                    .to_owned(),
            ),
        })
        .collect()
}

/// Adds only the method's link to each Engine item. Explicit links are passed
/// over by the glossary linker and leave its first-use accounting untouched.
/// The twin uses this same Markdown, with its usual destination rewriting.
#[must_use]
pub fn linked(text: &str) -> String {
    let mut out = text.to_owned();
    for engine in engines(text).into_iter().rev() {
        if let (Some(method), Some(span)) = (engine.method, engine.span) {
            out.replace_range(span, &format!("[{}]({})", method.name, method.href));
        }
    }
    out
}
