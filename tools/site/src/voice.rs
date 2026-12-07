//! The voice's four enumerable rules, applied to the words a text shows.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// Where a text stands, for the rules that depend on its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The door, where the text speaks to its visitor and the maker speaks
    /// for themselves.
    Door,
    /// An entry's Field notes or Reflections, where a first person stands.
    Witness,
    /// Any other text of the site.
    Elsewhere,
}

/// A word the voice refuses, with the clause of `site/voice.md` it breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub clause: u8,
    pub word: String,
}

/// One of the reference's cases: a text, where it stands, and how it is
/// marked, as passing or as refused by one clause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub refused_by: Option<u8>,
    pub place: Place,
    pub text: String,
}

/// The cases of the reference's one block of cases.
///
/// # Errors
///
/// A reference with no such block, or more than one, or a line of the
/// block that is not a case.
pub fn cases(reference: &str) -> Result<Vec<Case>, String> {
    let mut block = None::<String>;
    let mut reading = false;
    for event in Parser::new_ext(reference, Options::empty()) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.as_ref() == "cases" =>
            {
                if block.replace(String::new()).is_some() {
                    return Err("more than one cases block".to_owned());
                }
                reading = true;
            }
            Event::Text(text) if reading => block.as_mut().unwrap().push_str(&text),
            Event::End(TagEnd::CodeBlock) => reading = false,
            _ => {}
        }
    }
    let block = block.ok_or_else(|| "no cases block".to_owned())?;
    block
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let invalid = || format!("cases block line {} is not a case: {line}", index + 1);
            let (mark, text) = line.split_once('|').ok_or_else(invalid)?;
            let words: Vec<_> = mark.split_whitespace().collect();
            let refused_by = match words.as_slice() {
                ["pass"] | ["pass", "witness" | "door"] => None,
                ["refuse", clause] | ["refuse", clause, "witness" | "door"] => {
                    Some(match *clause {
                        "1" => 1,
                        "2" => 2,
                        "3" => 3,
                        "12" => 12,
                        _ => return Err(invalid()),
                    })
                }
                _ => return Err(invalid()),
            };
            Ok(Case {
                refused_by,
                place: match words.last() {
                    Some(&"door") => Place::Door,
                    Some(&"witness") => Place::Witness,
                    _ => Place::Elsewhere,
                },
                text: text.trim().to_owned(),
            })
        })
        .collect()
}

/// Each of the reference's cases that is judged otherwise than it is
/// marked, one line to a case: its text, its mark, and what it drew.
///
/// # Errors
///
/// What `cases` refuses.
pub fn misjudged(reference: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for case in cases(reference)? {
        let found: Vec<_> = prose(&case.text)
            .iter()
            .flat_map(|block| refusals(block, case.place))
            .collect();
        let agrees = match case.refused_by {
            None => found.is_empty(),
            Some(clause) => !found.is_empty() && found.iter().all(|r| r.clause == clause),
        };
        if !agrees {
            let mut mark = case
                .refused_by
                .map_or_else(|| "pass".to_owned(), |clause| format!("refuse {clause}"));
            match case.place {
                Place::Door => mark.push_str(" door"),
                Place::Witness => mark.push_str(" witness"),
                Place::Elsewhere => {}
            }
            out.push(format!("{:?}, marked {mark}: drew {found:?}", case.text));
        }
    }
    Ok(out)
}

/// The sections the reference's companion models, as it labels a passage:
/// each as the section's file is named.
pub const MODELED: [&str; 5] = [
    "function",
    "synthesis",
    "formulation",
    "reflections",
    "field-notes",
];

/// A passage of the companion: the label of its block, the line of the
/// companion at which the block opens, and its Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub label: &'static str,
    pub line: usize,
    pub text: String,
}

impl Passage {
    /// Where the passage stands: a Reflection and a Field note where a
    /// first person may, and any other section elsewhere.
    #[must_use]
    pub fn place(&self) -> Place {
        match self.label {
            "reflections" | "field-notes" => Place::Witness,
            _ => Place::Elsewhere,
        }
    }
}

/// The companion's passages, in its order, and what is wrong with the form
/// of its blocks. A block labeled `fails` or `recording` is passed over.
/// By CommonMark a fence left open closes at the text's end, so it is not
/// refused as such; it swallows what follows, and a section left with no
/// passage is refused.
#[must_use]
pub fn passages(companion: &str) -> (Vec<Passage>, Vec<String>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut open = None::<Passage>;
    for (event, range) in Parser::new_ext(companion, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let line = companion[..range.start].matches('\n').count() + 1;
                match kind {
                    CodeBlockKind::Indented => problems.push(format!(
                        "its code block at line {line} is indented, and has no label"
                    )),
                    CodeBlockKind::Fenced(info) => {
                        match info.split_whitespace().next() {
                            Some("fails" | "recording") => {}
                            Some(label) => {
                                match MODELED.iter().copied().find(|known| *known == label) {
                                Some(label) => {
                                    open = Some(Passage {
                                        label,
                                        line,
                                        text: String::new(),
                                    });
                                }
                                None => problems.push(format!(
                                    "its block at line {line} is labeled {label:?}, which is no label of the companion's"
                                )),
                            }
                            }
                            None => problems.push(format!("its block at line {line} has no label")),
                        }
                    }
                }
            }
            Event::Text(text) => {
                if let Some(passage) = open.as_mut() {
                    passage.text.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(passage) = open.take() {
                    if !prose(&passage.text)
                        .iter()
                        .any(|block| block.chars().any(char::is_alphanumeric))
                    {
                        problems.push(format!(
                            "its {} passage at line {} holds no word",
                            passage.label, passage.line
                        ));
                    }
                    found.push(passage);
                }
            }
            _ => {}
        }
    }
    for label in MODELED {
        if !found.iter().any(|passage| passage.label == label) {
            problems.push(format!("it has no {label} passage"));
        }
    }
    (found, problems)
}

/// What the companion holds that the check refuses, one line to each: the
/// problems of its blocks' form, and each word the voice refuses in a
/// passage, read as its section's text in an entry.
#[must_use]
pub fn unkept(companion: &str) -> Vec<String> {
    let (found, mut problems) = passages(companion);
    for passage in &found {
        for block in prose(&passage.text) {
            for refusal in refusals(&block, passage.place()) {
                problems.push(format!(
                    "its {} passage at line {}: \"{}\" breaks clause {} of site/voice.md: {}",
                    passage.label,
                    passage.line,
                    refusal.word,
                    refusal.clause,
                    rule(refusal.clause)
                ));
            }
        }
    }
    problems
}

/// A clause's rule, as a problem states it.
#[must_use]
pub fn rule(clause: u8) -> &'static str {
    match clause {
        1 => "the text never speaks to its reader",
        2 => "no \"we\" and no \"our\"",
        3 => "a first person stands only in an entry's Field notes and Reflections",
        _ => "no exclamation mark",
    }
}

/// The words `markdown` shows, one string to each block of its text: a
/// link's label and never its address, and neither code nor a block quote.
#[must_use]
pub fn prose(markdown: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut hidden = 0;
    let mut depth = 0;
    for event in Parser::new_ext(markdown, Options::empty()) {
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::CodeBlock(_)) => {
                finish(&mut text, &mut out);
                hidden += 1;
            }
            Event::End(TagEnd::BlockQuote(_) | TagEnd::CodeBlock) => hidden -= 1,
            _ if hidden > 0 => {}
            Event::Start(Tag::Paragraph | Tag::Heading { .. } | Tag::Item) => {
                finish(&mut text, &mut out);
                depth += 1;
            }
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => {
                finish(&mut text, &mut out);
                depth -= 1;
            }
            Event::Text(words) if depth > 0 => text.push_str(&words),
            Event::Code(_) | Event::SoftBreak | Event::HardBreak if depth > 0 => {
                text.push(' ');
            }
            _ => {}
        }
    }
    finish(&mut text, &mut out);
    out
}

fn finish(text: &mut String, out: &mut Vec<String>) {
    if !text.trim().is_empty() {
        out.push(std::mem::take(text));
    } else {
        text.clear();
    }
}

/// What `line`, one block of prose, holds that the voice refuses.
#[must_use]
pub fn refusals(line: &str, place: Place) -> Vec<Refusal> {
    let mut out = Vec::new();
    let mut quotation = None;
    let mut start = 0;
    for (i, c) in line.char_indices() {
        let before = line[..i].chars().next_back();
        let after = line[i + c.len_utf8()..].chars().next();
        let single = matches!(c, '\'' | '‘' | '’');
        match quotation {
            Some('"') if matches!(c, '"' | '”') => {
                quotation = None;
                start = i + c.len_utf8();
            }
            Some('\'') if single && !after.is_some_and(char::is_alphanumeric) => {
                quotation = None;
                start = i + c.len_utf8();
            }
            None if matches!(c, '"' | '“')
                || (single && !before.is_some_and(char::is_alphanumeric)) =>
            {
                judge(&line[start..i], place, &mut out);
                quotation = Some(if single { '\'' } else { '"' });
            }
            _ => {}
        }
    }
    if quotation.is_none() {
        judge(&line[start..], place, &mut out);
    }
    out
}

/// A word's byte range within one unquoted stretch, including its apostrophes.
struct Word<'a> {
    text: &'a str,
    start: usize,
    end: usize,
}

fn apostrophe(c: char) -> bool {
    matches!(c, '\'' | '‘' | '’')
}

fn words(text: &str) -> Vec<Word<'_>> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        let joined = apostrophe(c)
            && text[..i]
                .chars()
                .next_back()
                .is_some_and(char::is_alphabetic)
            && text[i + c.len_utf8()..]
                .chars()
                .next()
                .is_some_and(char::is_alphabetic);
        if c.is_alphabetic() || joined {
            start.get_or_insert(i);
        } else if let Some(begin) = start.take() {
            out.push(Word {
                text: &text[begin..i],
                start: begin,
                end: i,
            });
        }
    }
    if let Some(begin) = start {
        out.push(Word {
            text: &text[begin..],
            start: begin,
            end: text.len(),
        });
    }
    out
}

/// Only lowercase, an initial capital, and all capitals match a rule's word.
fn form(word: &str, lower: &str) -> bool {
    let mut chars = word.chars();
    word == lower
        || word == lower.to_ascii_uppercase()
        || (chars.next() == lower.chars().next().map(|c| c.to_ascii_uppercase())
            && chars.as_str() == &lower[1..])
}

fn capitals(word: &str) -> bool {
    let mut letters = word.chars().filter(|c| c.is_alphabetic());
    letters.clone().count() >= 2 && letters.all(char::is_uppercase)
}

fn letter(word: &str) -> bool {
    word.len() == 1 && word.as_bytes()[0].is_ascii_uppercase()
}

fn spaces_and_commas(text: &str) -> bool {
    text.chars().all(|c| matches!(c, ' ' | ','))
}

/// The letter-list and Roman-numeral exceptions apply to the capital alone.
fn non_pronoun_i(text: &str, words: &[Word<'_>], i: usize) -> bool {
    let word = &words[i];
    if word.text != "I" {
        return false;
    }
    // A letter-wheel pair writes the letter I beside its position, 8.
    // Keep this narrower than a capital followed by an arbitrary number.
    if let Some(after) = text[word.end..].strip_prefix(" 8")
        && (after.is_empty() || after.starts_with([' ', '·', ',', '.', ')']))
    {
        return true;
    }
    let before = i.checked_sub(1).map(|j| &words[j]);
    let after = words.get(i + 1);
    let left = |w: &Word<'_>| spaces_and_commas(&text[w.end..word.start]);
    let right = |w: &Word<'_>| spaces_and_commas(&text[word.end..w.start]);
    before.is_some_and(|w| letter(w.text) && left(w))
        || after.is_some_and(|w| letter(w.text) && right(w))
        || (before.is_some_and(|w| matches!(w.text, "and" | "or") && left(w))
            && i.checked_sub(2).is_some_and(|j| {
                letter(words[j].text)
                    && left(&words[j + 1])
                    && spaces_and_commas(&text[words[j].end..words[j + 1].start])
            }))
        || (after.is_some_and(|w| matches!(w.text, "and" | "or") && right(w))
            && words.get(i + 2).is_some_and(|w| {
                letter(w.text) && spaces_and_commas(&text[words[i + 1].end..w.start])
            }))
        || before.is_some_and(|w| w.text == "Quarter" && &text[w.end..word.start] == " ")
        || text[word.end..]
            .strip_prefix(':')
            .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
        || (text[..word.start].ends_with(", ") && text[word.end..].starts_with([')', ']']))
}

fn judge(text: &str, place: Place, out: &mut Vec<Refusal>) {
    let words = words(text);
    let mut found = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let head = word.text.split(apostrophe).next().unwrap_or("");
        let clause = if place != Place::Door
            && ["you", "your", "yours", "yourself", "yourselves"]
                .iter()
                .any(|w| form(head, w))
        {
            1
        } else if ["we", "us", "our", "ours", "ourselves"]
            .iter()
            .any(|w| form(head, w))
            || form(&word.text.replace(['‘', '’'], "'"), "let's")
        {
            2
        } else if place == Place::Elsewhere
            && (head == "I" || ["me", "my", "mine", "myself"].iter().any(|w| form(head, w)))
        {
            3
        } else {
            continue;
        };
        let neighbors: Vec<_> = i
            .checked_sub(1)
            .into_iter()
            .chain((i + 1 < words.len()).then_some(i + 1))
            .collect();
        let statement = if word.text == "I" {
            !neighbors.is_empty() && neighbors.iter().all(|&j| capitals(words[j].text))
        } else {
            capitals(word.text) && neighbors.iter().any(|&j| capitals(words[j].text))
        };
        if !statement && !non_pronoun_i(text, &words, i) {
            found.push((
                word.start,
                Refusal {
                    clause,
                    word: word.text.to_owned(),
                },
            ));
        }
    }
    found.extend(
        text.char_indices()
            .filter(|&(_, c)| c == '!')
            .map(|(i, _)| {
                (
                    i,
                    Refusal {
                        clause: 12,
                        word: "!".to_owned(),
                    },
                )
            }),
    );
    found.sort_by_key(|(i, _)| *i);
    out.extend(found.into_iter().map(|(_, refusal)| refusal));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clauses(line: &str, place: Place) -> Vec<u8> {
        refusals(line, place).iter().map(|r| r.clause).collect()
    }

    #[test]
    fn prose_is_the_words_a_page_shows() {
        assert_eq!(
            prose(
                "## A heading\n\nA *plain* line\nof two.\n\n> A quotation.\n\n- An item with `code` in it.\n- [A label](/an/address/)\n\n```\ncode\n```\n"
            ),
            [
                "A heading",
                "A plain line of two.",
                "An item with   in it.",
                "A label"
            ]
        );
        // Emphasis adds nothing, so a word in it keeps the marks beside it.
        assert_eq!(
            prose("Being (*you*) is born of *wu*.\n"),
            ["Being (you) is born of wu."]
        );
        // A block of marks alone is still a block; one of nothing is none.
        assert_eq!(prose("!\n\n`code`\n"), ["!"]);
    }

    #[test]
    fn each_rule_refuses_its_word_in_the_texts_order() {
        for (line, place, want) in [
            ("The route to your watch.", Place::Elsewhere, vec![1]),
            (
                "We keep the faces, and they are ours.",
                Place::Elsewhere,
                vec![2, 2],
            ),
            ("I kept my notes.", Place::Elsewhere, vec![3, 3]),
            ("I kept my notes.", Place::Witness, vec![]),
            ("I kept my notes for you.", Place::Door, vec![]),
            ("You're welcome. I'll read it myself.", Place::Door, vec![]),
            ("We keep our notes for you.", Place::Door, vec![2, 2]),
            ("You are welcome!", Place::Door, vec![12]),
            (
                "You would have seen it, as we did.",
                Place::Witness,
                vec![1, 2],
            ),
            ("The face is live!", Place::Witness, vec![12]),
            ("A watch of one's own.", Place::Elsewhere, vec![]),
        ] {
            assert_eq!(clauses(line, place), want, "{line}");
        }
        assert_eq!(
            refusals("It is yours.", Place::Elsewhere),
            [Refusal {
                clause: 1,
                word: "yours".to_owned()
            }]
        );
    }

    #[test]
    fn a_quotation_is_passed_over_and_a_possessive_is_no_quotation() {
        for (line, want) in [
            ("The source says \"you turn it\" and no more.", vec![]),
            ("The source says “you turn it” and no more.", vec![]),
            ("It reads 'being (you) is born' there.", vec![]),
            (
                "It reads 'the cauldron's space, yours to hold' there.",
                vec![],
            ),
            (
                "The faces' code is your code, and the entries' text.",
                vec![1],
            ),
            // A plural possessive inside a single quotation closes it, by the
            // rule taken to the letter; double marks hold such a quotation.
            ("It reads 'the faces' code is yours' there.", vec![1]),
            ("It reads \"the faces' code is yours\" there.", vec![]),
            ("They read 'the gods' and your 'wheels' there.", vec![1]),
            (
                "An open \"quotation runs to the block's end, you see",
                vec![],
            ),
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), want, "{line}");
        }
    }

    #[test]
    fn capitals_letters_and_numerals_are_taken_for_what_they_are() {
        for line in [
            "The line is THIS MY WISH, then the state.",
            "Clauses: THIS MY WISH (T H I S M Y W, 7).",
            "It holds 4 vowels (I, A, E, U).",
            "It holds the vowels (A, E, O, and I).",
            "Quarter I",
            "It is given in The Equinox I:2 (1909).",
            "It is cited there (The Sublime Attitudes, Introduction, I).",
            "The transform is defined in §1.14(i).",
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), Vec::<u8>::new(), "{line}");
        }
        for line in [
            "It is MY wish.",
            "The LBRP I performed.",
            "Then I, alone, turned it.",
            "I",
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), [3], "{line}");
        }
    }

    /// The repository's own reference.
    fn reference() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/voice.md");
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn the_references_cases_are_read_from_its_one_block() {
        let found = cases(&reference()).unwrap();
        assert!(found.len() >= 40, "{}", found.len());
        assert!(found.contains(&Case {
            refused_by: Some(3),
            place: Place::Elsewhere,
            text: "I chose copper for the hands.".to_owned(),
        }));
        assert!(found.contains(&Case {
            refused_by: None,
            place: Place::Witness,
            text: "I chose copper for the hands.".to_owned(),
        }));
        for (text, refused_by) in [
            ("You are welcome here.", None),
            ("I read it the other way around.", None),
            ("We keep each face as its code.", Some(2)),
            ("The face is live!", Some(12)),
        ] {
            assert!(found.contains(&Case {
                refused_by,
                place: Place::Door,
                text: text.to_owned(),
            }));
        }
        // No block, two blocks, and a line that is no case are each refused.
        assert!(cases("# A reference\n\nNo block.\n").is_err());
        let block = "```cases\npass | A line.\n```\n";
        assert!(cases(&format!("{block}\n{block}")).is_err());
        for line in [
            "A line with no mark.",
            "maybe | A line.",
            "refuse | A line.",
            "refuse 4 | A line.",
            "pass 3 | A line.",
            "pass doorway | A line.",
            "pass door witness | A line.",
            "refuse 2 witness door | A line.",
        ] {
            assert!(
                cases(&format!("```cases\n{line}\n```\n")).is_err(),
                "{line}"
            );
        }
    }

    #[test]
    fn the_references_cases_are_judged_as_they_are_marked() {
        assert_eq!(misjudged(&reference()), Ok(Vec::<String>::new()));
        // A case marked wrongly is named, with what it drew.
        let wrong = "```cases\npass | It is your watch.\nrefuse 2 | A watch of one's own.\nrefuse 1 | We turn it for you.\n```\n";
        assert_eq!(misjudged(wrong).unwrap().len(), 3);
        let wrong = "```cases\npass door | We keep it.\n```\n";
        assert_eq!(
            misjudged(wrong).unwrap(),
            ["\"We keep it.\", marked pass door: drew [Refusal { clause: 2, word: \"We\" }]"]
        );
    }

    /// A companion with one passage for each section, each with a word.
    fn companion() -> String {
        MODELED
            .iter()
            .map(|label| format!("```{label}\nThe dial is still.\n```\n\n"))
            .collect()
    }

    #[test]
    fn the_companions_passages_are_its_blocks_labeled_with_a_section() {
        let text = format!(
            "# A companion\n\n```fails\nIt steadies you.\n```\n\n```recording\nI love it!\n```\n\n{}",
            companion()
        );
        let (found, problems) = passages(&text);
        assert_eq!(problems, Vec::<String>::new());
        let labels: Vec<_> = found.iter().map(|p| p.label).collect();
        assert_eq!(labels, MODELED);
        assert_eq!(found[0].line, 11);
        assert_eq!(found[0].text, "The dial is still.\n");
        assert_eq!(found[0].place(), Place::Elsewhere);
        assert_eq!(found[3].place(), Place::Witness);
        assert_eq!(found[4].place(), Place::Witness);
        // The failing telling and the recording are passed over, whatever
        // they hold.
        assert_eq!(unkept(&text), Vec::<String>::new());
    }

    #[test]
    fn a_passage_is_held_to_the_four_refusals_as_its_section() {
        let text = companion().replacen(
            "```synthesis\nThe dial is still.",
            "```synthesis\nI turn the dial for you.",
            1,
        );
        assert_eq!(
            unkept(&text),
            [
                "its synthesis passage at line 5: \"I\" breaks clause 3 of site/voice.md: a first person stands only in an entry's Field notes and Reflections",
                "its synthesis passage at line 5: \"you\" breaks clause 1 of site/voice.md: the text never speaks to its reader",
            ]
        );
        // A first person stands in a Field note, and a second never does.
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\nI turn the dial for you.",
            1,
        );
        assert_eq!(
            unkept(&text),
            [
                "its field-notes passage at line 17: \"you\" breaks clause 1 of site/voice.md: the text never speaks to its reader"
            ]
        );
        // A block quote in a passage is passed over, as in an entry.
        let text = companion().replacen(
            "```formulation\nThe dial is still.",
            "```formulation\n> THIS MY WISH\n\nThe dial is still.",
            1,
        );
        assert_eq!(unkept(&text), Vec::<String>::new());
    }

    #[test]
    fn a_block_of_another_form_and_a_section_with_no_passage_are_refused() {
        for (block, problem) in [
            (
                "```notes\nA line.\n```\n",
                "its block at line 1 is labeled \"notes\", which is no label of the companion's",
            ),
            ("```\nA line.\n```\n", "its block at line 1 has no label"),
            (
                "    A line.\n",
                "its code block at line 1 is indented, and has no label",
            ),
        ] {
            assert_eq!(unkept(&format!("{block}\n{}", companion())), [problem]);
        }
        let text = companion().replacen(
            "```reflections\nThe dial is still.",
            "```reflections\n> A quotation alone.",
            1,
        );
        assert_eq!(
            unkept(&text),
            ["its reflections passage at line 13 holds no word"]
        );
        let text = companion().replacen("```reflections\n", "```fails\n", 1);
        assert_eq!(unkept(&text), ["it has no reflections passage"]);
        assert_eq!(unkept("").len(), 5);
    }

    #[test]
    fn a_block_is_known_wherever_and_however_it_is_fenced() {
        // A tilde fence, an info string with further words, and a block in
        // a list or a block quote are each a passage; a line is counted
        // through a carriage return; and a passage of punctuation alone,
        // or of a heading alone, is judged as it would be in an entry.
        let text = companion()
            .replacen(
                "```function\nThe dial is still.\n```",
                "~~~function\nThe dial is yours.\n~~~",
                1,
            )
            .replacen("```synthesis\n", "```synthesis as dialing gives it\n", 1)
            .replacen(
                "```formulation\nThe dial is still.\n```",
                "- An item.\n\n  ```formulation\n  The dial is ours.\n  ```",
                1,
            )
            .replacen(
                "```reflections\nThe dial is still.\n```",
                "> ```reflections\n> # The dial is still!\n> ```",
                1,
            )
            .replace('\n', "\r\n");
        assert_eq!(
            unkept(&text),
            [
                "its function passage at line 1: \"yours\" breaks clause 1 of site/voice.md: the text never speaks to its reader",
                "its formulation passage at line 11: \"ours\" breaks clause 2 of site/voice.md: no \"we\" and no \"our\"",
                "its reflections passage at line 15: \"!\" breaks clause 12 of site/voice.md: no exclamation mark",
            ]
        );
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\n...",
            1,
        );
        assert_eq!(
            unkept(&text),
            ["its field-notes passage at line 17 holds no word"]
        );
    }

    #[test]
    fn the_repositorys_own_companion_is_kept() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/voice-passages.md");
        let text = std::fs::read_to_string(path).unwrap();
        assert_eq!(unkept(&text), Vec::<String>::new());
        assert_eq!(passages(&text).0.len(), 10);
    }
}
