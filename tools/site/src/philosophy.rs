//! The Philosophy: its manuscript, an essay under each of its titles, and what
//! its companion file says of each.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use pulldown_cmark::{HeadingLevel, Tag};
use serde::Deserialize;

use crate::claim::Claim;
use crate::copy;
use crate::destination::Kind;
use crate::markdown;
use crate::text::{anchor, is_slug};
use crate::tree::Tree;

/// What the site says of each essay, by its address's last part.
pub const FACTS: &str = "site/copy/philosophy.toml";

#[derive(Debug, Default)]
pub struct Philosophy {
    pub intro: String,
    pub essays: Vec<Essay>,
}

/// An essay, or a concept of one, which has a page of its own below it.
#[derive(Debug)]
pub struct Essay {
    /// Its name in an address: an essay's, as `the-gap`, or a concept's under
    /// its essay's, as `the-gap/chora`.
    pub id: String,
    /// Whether its title writes that name, as `# The gap {#the-gap}`.
    pub explicit_id: bool,
    pub title: String,
    pub body: String,
    /// The address and the words of each of its headings.
    pub sections: Vec<(String, String)>,
    pub line: String,
    pub claims: Vec<Claim>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Facts {
    line: String,
    #[serde(default, rename = "claim")]
    claims: Vec<Claim>,
}

impl Essay {
    #[must_use]
    pub fn path(&self) -> String {
        Kind::Philosophy.path(&self.id)
    }

    /// Its bookmark in the index and, for a concept, in its essay's opening.
    #[must_use]
    pub fn fragment(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }

    /// The essay that a concept is of.
    #[must_use]
    pub fn parent(&self) -> Option<&str> {
        self.id.split_once('/').map(|(parent, _)| parent)
    }
}

pub fn load(tree: &mut Tree) -> Philosophy {
    let at = copy::path("philosophy");
    let text = tree.needed(&at).unwrap_or_default();
    let mut facts: BTreeMap<String, Facts> = tree.toml(FACTS).unwrap_or_default();
    let level = HeadingLevel::H1;
    let titles = markdown::tops(&text)
        .into_iter()
        .filter_map(|(range, tag, _)| {
            matches!(tag, Tag::Heading { level: of, .. } if of == level).then_some(range)
        });
    let titles: Vec<Range<usize>> = titles.collect();
    let starts = titles.iter().map(|title| title.start).chain([text.len()]);
    let starts: Vec<usize> = starts.collect();
    let intro = text[..starts[0]].to_owned();
    copied(tree, &at, &intro);
    let mut essays: Vec<Essay> = Vec::new();
    // Every essay and section has its bookmark in the index.
    let mut ids = BTreeSet::from(["main".to_owned()]);
    for (title, next) in titles.into_iter().zip(&starts[1..]) {
        let (written, body) = (text[title.clone()].trim(), text[title.end..*next].trim());
        let named = written.strip_prefix("# ").unwrap_or_default();
        let explicit = named
            .strip_suffix('}')
            .and_then(|named| named.rsplit_once(" {#"));
        let (title, id) =
            explicit.map_or((named, anchor(named)), |(title, id)| (title, id.to_owned()));
        let at = format!("{at}: {title}");
        tree.plain(format_args!("{at}: its title"), title);
        copied(tree, &at, body);
        let sections = markdown::headings(body);
        let essay = Essay {
            explicit_id: explicit.is_some(),
            title: title.to_owned(),
            body: body.to_owned(),
            sections: sections
                .iter()
                .map(|heading| (anchor(&heading.words), heading.words.clone()))
                .collect(),
            claims: Vec::new(),
            line: String::new(),
            id,
        };
        let name = essay
            .id
            .split_once('/')
            .map_or(&*essay.id, |(_, concept)| concept);
        let of = essay
            .parent()
            .is_none_or(|of| essays.iter().any(|essay| essay.id == of));
        if !is_slug(name) || !of || title.contains(['[', ']', '#', '\\']) || body.is_empty() {
            let why = "an essay has a plain title, as # Title or # Title {#its-address}, a concept's address under its essay's, and a body";
            tree.refuse(&at, why);
        }
        if sections.iter().any(|h| !matches!(h.level, 2 | 3)) {
            tree.refuse(&at, "its headings are of level 2 or 3");
        }
        let own = essay
            .sections
            .iter()
            .map(|(id, _)| id.as_str())
            .chain([essay.fragment()]);
        for id in own {
            if id.is_empty() || !ids.insert(id.to_owned()) {
                tree.refuse(
                    &at,
                    format!("#{id} is another bookmark's on the Philosophy's page"),
                );
            }
        }
        let Some(Facts { line, claims }) = facts.remove(&essay.id) else {
            tree.refuse(FACTS, format!("it has no table for {}", essay.id));
            continue;
        };
        essays.push(Essay {
            line,
            claims,
            ..essay
        });
    }
    for id in facts.keys() {
        tree.refuse(FACTS, format!("there is no essay {id}"));
    }
    Philosophy { intro, essays }
}

fn copied(tree: &mut Tree, at: &str, text: &str) {
    tree.markdown(at, text);
    tree.take(at, opening(&markdown::named(text)));
}

/// Whether a text opens with the three ideas that the Wheel rests on, which its
/// page draws as one figure: two, their alternation, each a paragraph that
/// opens with its name in bold, and then a paragraph on what comes of them.
/// `named` says of each block whether it opens with a name in bold.
///
/// # Errors
///
/// It names ideas in another form, which the figure cannot draw.
pub fn opening(named: &[bool]) -> Result<bool, &'static str> {
    if !named.contains(&true) {
        return Ok(false);
    }
    let ideas = named.iter().take_while(|named| **named).count();
    if ideas == 3 && named.len() > 3 && !named[3..].contains(&true) {
        return Ok(true);
    }
    Err(
        "its ideas are its first three paragraphs, each opening with its name in bold, and a paragraph follows on what comes of them; no other paragraph opens in bold",
    )
}
