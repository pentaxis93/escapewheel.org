//! The welcome's prose and its checked selections from the destination projection.

use std::collections::BTreeSet;
use std::ops::Range;

use crate::destination::{DestinationId, DestinationKind, Destinations};

const MARKER: &str = "{{cards:";
const PATH: &str = "site/copy/door.md";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowKind {
    Station,
    Quarter,
    Domain,
    Working,
    Philosophy,
    Mix,
}

impl RowKind {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "station" => Self::Station,
            "quarter" => Self::Quarter,
            "domain" => Self::Domain,
            "working" => Self::Working,
            "philosophy" => Self::Philosophy,
            "mix" => Self::Mix,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Station => "station",
            Self::Quarter => "quarter",
            Self::Domain => "domain",
            Self::Working => "working",
            Self::Philosophy => "philosophy",
            Self::Mix => "mix",
        }
    }

    fn destination(self, token: &str) -> Result<Selection, &'static str> {
        const BAD_ID: &str = "invalid destination token";
        if token.is_empty() {
            return Err(BAD_ID);
        }
        let (kind, id) = if self == Self::Mix {
            let (kind, id) = token.split_once(':').ok_or(BAD_ID)?;
            (Self::parse(kind).ok_or(BAD_ID)?, id)
        } else {
            (self, token)
        };
        if id.is_empty() {
            return Err(BAD_ID);
        }
        let id = match kind {
            Self::Station => DestinationId::Station(id.parse().map_err(|_| BAD_ID)?),
            Self::Quarter if id == "hub" => return Err("quarter rows cannot name the Hub"),
            Self::Quarter | Self::Domain => DestinationId::Quarter(id.to_owned()),
            Self::Working => DestinationId::Working(id.to_owned()),
            Self::Philosophy => DestinationId::Philosophy(id.to_owned()),
            Self::Mix => return Err(BAD_ID),
        };
        Ok(Selection { id, kind })
    }
}

struct Selection {
    id: DestinationId,
    kind: RowKind,
}

pub(crate) struct Row {
    pub(crate) kind: RowKind,
    selections: Vec<Selection>,
    span: Range<usize>,
    line: usize,
}

impl Row {
    fn parse(copy: &str, span: Range<usize>, line: usize) -> Result<Self, &'static str> {
        let row = copy
            .strip_prefix(MARKER)
            .and_then(|row| row.strip_suffix("}}"))
            .ok_or("expected a standalone directive")?;
        if row.contains("{{") || row.contains("}}") {
            return Err("expected one directive on its line");
        }
        let mut tokens = row.split_whitespace();
        let kind = tokens
            .next()
            .and_then(RowKind::parse)
            .ok_or("unknown row kind")?;
        let selections = tokens
            .map(|token| kind.destination(token))
            .collect::<Result<Vec<_>, _>>()?;
        if selections.is_empty() {
            return Err("expected at least one destination");
        }
        Ok(Self {
            kind,
            selections,
            span,
            line,
        })
    }

    pub(crate) fn ids(&self) -> impl Iterator<Item = &DestinationId> {
        self.selections.iter().map(|selection| &selection.id)
    }
}

pub(crate) enum Block {
    Prose(Range<usize>),
    Cards(Row),
}

pub(crate) struct Welcome {
    pub(crate) source: String,
    pub(crate) greeting: Range<usize>,
    pub(crate) intro: Option<Range<usize>>,
    pub(crate) directory: Option<Vec<Block>>,
}

impl Welcome {
    pub(crate) fn parse(source: String) -> (Self, Vec<String>) {
        let mut rules = Vec::new();
        let mut blocks = Vec::new();
        let mut problems = Vec::new();
        let mut offsets = source.split_inclusive('\n').enumerate().peekable();
        let mut offset = 0;
        let mut prose = 0;
        let mut previous_blank = None;
        while let Some((index, line)) = offsets.next() {
            let start = offset;
            offset += line.len();
            let text = line.trim();
            let next_blank = offsets.peek().map(|(_, next)| next.trim().is_empty());
            if rules.len() < 2
                && text == "---"
                && previous_blank == Some(true)
                && next_blank == Some(true)
            {
                rules.push(start..offset);
                prose = offset;
            } else if text.contains(MARKER) {
                let line = index + 1;
                let parsed = if rules.len() < 2 {
                    Err("card rows belong after the second rule")
                } else if previous_blank == Some(false) || next_blank == Some(false) {
                    Err("card rows need blank lines on both sides")
                } else {
                    Row::parse(text, start..offset, line)
                };
                match parsed {
                    Ok(row) => {
                        if prose < start {
                            blocks.push(Block::Prose(prose..start));
                        }
                        blocks.push(Block::Cards(row));
                        prose = offset;
                    }
                    Err(reason) => {
                        problems.push(format!("{PATH}:{line}: invalid card row: {reason}"))
                    }
                }
            }
            previous_blank = Some(text.is_empty());
        }
        let greeting = 0..rules.first().map_or(source.len(), |rule| rule.start);
        let intro = rules
            .first()
            .map(|rule| rule.end..rules.get(1).map_or(source.len(), |rule| rule.start));
        let directory = (rules.len() == 2).then(|| {
            if prose < source.len() {
                blocks.push(Block::Prose(prose..source.len()));
            }
            blocks
        });
        (
            Self {
                source,
                greeting,
                intro,
                directory,
            },
            problems,
        )
    }

    pub(crate) fn prose(&self) -> String {
        let mut copy = String::new();
        let mut start = 0;
        for block in self.directory.iter().flatten() {
            if let Block::Cards(row) = block {
                copy.push_str(&self.source[start..row.span.start]);
                start = row.span.end;
            }
        }
        copy.push_str(&self.source[start..]);
        copy
    }

    pub(crate) fn check(
        &self,
        destinations: &Destinations,
        philosophy_loaded: bool,
        problems: &mut Vec<String>,
    ) {
        for block in self.directory.iter().flatten() {
            let Block::Cards(row) = block else {
                continue;
            };
            let mut seen = BTreeSet::new();
            for selection in &row.selections {
                let id = &selection.id;
                if !seen.insert(id) {
                    problems.push(format!("{PATH}:{}: duplicate destination {id:?}", row.line));
                    continue;
                }
                match destinations.get(id) {
                    Some(page)
                        if selection.kind == RowKind::Quarter
                            && matches!(&page.kind, DestinationKind::Domain(domain) if domain.center) =>
                    {
                        problems.push(format!(
                            "{PATH}:{}: quarter rows cannot name the Hub",
                            row.line
                        ));
                    }
                    None if philosophy_loaded || !matches!(id, DestinationId::Philosophy(_)) => {
                        problems.push(format!("{PATH}:{}: no destination for {id:?}", row.line));
                    }
                    _ => {}
                }
            }
        }
    }
}
