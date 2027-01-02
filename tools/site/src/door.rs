//! The operator's welcome, `site/copy/door.md`: a greeting, an introduction,
//! and a directory, parted by rules, with rows of cards set by their lines
//! `{{cards:<kind> <page>…}}`.

use crate::copy;
use crate::destination::{Destinations, Kind};
use crate::markdown;
use crate::tree::Tree;

const CARDS: &str = "{{cards:";

pub struct Welcome {
    pub greeting: String,
    pub introduction: Option<String>,
    pub directory: Option<Vec<Block>>,
}

pub enum Block {
    Prose(String),
    Cards(Row),
}

/// A row of cards, each by its page's kind and name.
pub struct Row {
    /// What its line calls it, as `station` or `mix`.
    pub name: String,
    pub cards: Vec<(Kind, String)>,
}

/// The row that the directive `line` sets.
fn row(line: &str) -> Option<Row> {
    let written = line.strip_prefix(CARDS)?.strip_suffix("}}")?;
    let mut words = written.split_whitespace();
    let name = words.next()?;
    let card = |word: &str| match name {
        "mix" => {
            let (kind, page) = word.split_once(':')?;
            Some((Kind::named(kind)?, page.to_owned()))
        }
        // A Quarter stands round the Hub.
        "quarter" if word == "hub" => None,
        _ => Some((Kind::named(name)?, word.to_owned())),
    };
    let cards: Vec<_> = words.map(card).collect::<Option<_>>()?;
    (!cards.is_empty()).then(|| Row {
        name: name.to_owned(),
        cards,
    })
}

/// The welcome, where the site has one.
pub fn load(tree: &mut Tree) -> Option<Welcome> {
    let at = copy::path("door");
    let text = tree.text(&at).filter(|text| !text.trim().is_empty())?;
    tree.markdown(&at, &text);
    for (i, heading) in markdown::headings(&text).iter().enumerate() {
        if heading.level == 1 && (i > 0 || !text.trim_start().starts_with("# ")) {
            let why = "only the heading that opens the door is the page's title";
            tree.refuse(&at, format!("the level-1 heading {}: {why}", heading.words));
        }
    }
    // The operator's decisions of 2026-12-01 and 2026-12-06.
    if !markdown::links(&text).iter().any(|link| link == "/wheel/") {
        let why = "it links to /wheel/, where the faces are browsed";
        tree.refuse(&at, why);
    }
    let mut parts = text.splitn(3, "\n\n---\n\n");
    let mut part = || parts.next().map(|part| format!("\n{part}"));
    let (greeting, introduction, directory) = (part().unwrap_or_default(), part(), part());
    let directory = directory.map(|directory| {
        let mut blocks = Vec::new();
        let mut prose = String::new();
        for line in directory.split_inclusive('\n') {
            match row(line.trim()) {
                Some(row) => {
                    blocks.push(Block::Prose(std::mem::take(&mut prose)));
                    blocks.push(Block::Cards(row));
                }
                None => prose += line,
            }
        }
        blocks.push(Block::Prose(prose));
        blocks.retain(|block| !matches!(block, Block::Prose(prose) if prose.is_empty()));
        blocks
    });
    let prose = directory.iter().flatten().filter_map(|block| match block {
        Block::Prose(prose) => Some(prose),
        Block::Cards(_) => None,
    });
    let shown: Vec<&String> = [&greeting]
        .into_iter()
        .chain(&introduction)
        .chain(prose)
        .collect();
    let stray = shown.iter().flat_map(|text| text.lines());
    for line in stray.filter(|line| line.contains("{{")) {
        let why = "a row of cards is {{cards:<kind> <page>…}} on a line of its own, after the second rule";
        tree.refuse(&at, format!("{line}: {why}"));
    }
    Some(Welcome {
        greeting,
        introduction,
        directory,
    })
}

impl Welcome {
    /// Holds each card to a page of the site, which a row names once.
    pub fn check(&self, tree: &mut Tree, pages: &Destinations) {
        let at = format!("{}: a row of cards", copy::path("door"));
        for block in self.directory.iter().flatten() {
            if let Block::Cards(row) = block {
                let paths: Vec<String> = row
                    .cards
                    .iter()
                    .map(|(kind, page)| kind.path(page))
                    .collect();
                tree.each_once(&at, &paths, |path| pages.contains_key(path));
            }
        }
    }
}
