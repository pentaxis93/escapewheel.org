//! The voice's check: the rules a machine can enumerate, applied to the
//! words a text shows. The rules and their cases are the craft's, kept in
//! the voice reference (`craft/voice/voice.md` of this repository); this
//! module holds only how a text is read and judged.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// Where a text stands, for the rules that depend on its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The door, the welcome on the home page.
    Door,
    /// An entry's Field notes or Reflections, where a witness stands.
    Witness,
    /// A song's title, the song's own words as its lyrics are.
    Title,
    /// Any other text of the site.
    Elsewhere,
}

impl Place {
    fn named(name: &str) -> Option<Place> {
        match name {
            "door" => Some(Place::Door),
            "witness" => Some(Place::Witness),
            "title" => Some(Place::Title),
            "elsewhere" => Some(Place::Elsewhere),
            _ => None,
        }
    }
}

/// One rule of the reference's `rules` block: the clause it holds, the
/// places where it holds, the words it refuses, and the marks it refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub clause: u8,
    pub places: Vec<Place>,
    /// A word with an apostrophe is matched whole; a word with a capital
    /// is matched exactly; any other word is matched in lowercase, with an
    /// initial capital, or in capitals, before any apostrophe.
    pub words: Vec<String>,
    /// A character refused wherever it stands outside a quotation.
    pub marks: Vec<char>,
}

/// The rules of the voice, in the reference's order: a word is refused by
/// the first rule that holds at its place and names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    pub rules: Vec<Rule>,
}

/// The text of the reference's one fenced block labeled `label`.
fn block(reference: &str, label: &str) -> Result<String, String> {
    let mut block = None::<String>;
    let mut reading = false;
    for event in Parser::new_ext(reference, Options::empty()) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if info.as_ref() == label => {
                if block.replace(String::new()).is_some() {
                    return Err(format!("more than one {label} block"));
                }
                reading = true;
            }
            Event::Text(text) if reading => block.as_mut().unwrap().push_str(&text),
            Event::End(TagEnd::CodeBlock) => reading = false,
            _ => {}
        }
    }
    block.ok_or_else(|| format!("no {label} block"))
}

impl Voice {
    /// The rules of the reference's one block of rules. Each nonempty line
    /// is a clause's number, a bar, the places where it holds, a bar, and
    /// the words and marks it refuses, each set apart by spaces.
    ///
    /// # Errors
    ///
    /// A reference with no such block, or more than one, or a line of the
    /// block that is not a rule.
    pub fn read(reference: &str) -> Result<Voice, String> {
        let block = block(reference, "rules")?;
        let mut rules = Vec::new();
        for (index, line) in block.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let invalid = || format!("rules block line {} is not a rule: {line}", index + 1);
            let fields: Vec<_> = line.split('|').map(str::trim).collect();
            let [clause, places, refused] = fields.as_slice() else {
                return Err(invalid());
            };
            let clause: u8 = clause.parse().map_err(|_| invalid())?;
            let places = places
                .split_whitespace()
                .map(Place::named)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(invalid)?;
            let mut words = Vec::new();
            let mut marks = Vec::new();
            for item in refused.split_whitespace() {
                if item.chars().any(char::is_alphabetic) {
                    words.push(item.replace(['‘', '’'], "'"));
                } else {
                    let mut chars = item.chars();
                    match (chars.next(), chars.next()) {
                        (Some(mark), None) => marks.push(mark),
                        _ => return Err(invalid()),
                    }
                }
            }
            if places.is_empty()
                || (words.is_empty() && marks.is_empty())
                || rules.iter().any(|rule: &Rule| rule.clause == clause)
            {
                return Err(invalid());
            }
            rules.push(Rule {
                clause,
                places,
                words,
                marks,
            });
        }
        if rules.is_empty() {
            return Err("the rules block holds no rule".to_owned());
        }
        Ok(Voice { rules })
    }

    fn holds(&self, clause: u8) -> bool {
        self.rules.iter().any(|rule| rule.clause == clause)
    }
}

/// A word the voice refuses, with the clause of the reference it breaks.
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

/// The cases of the reference's one block of cases, each refusing by a
/// clause of `voice`.
///
/// # Errors
///
/// A reference with no such block, or more than one, or a line of the
/// block that is not a case.
pub fn cases(reference: &str, voice: &Voice) -> Result<Vec<Case>, String> {
    let block = block(reference, "cases")?;
    block
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let invalid = || format!("cases block line {} is not a case: {line}", index + 1);
            let (mark, text) = line.split_once('|').ok_or_else(invalid)?;
            let words: Vec<_> = mark.split_whitespace().collect();
            let refused_by = match words.as_slice() {
                ["pass"] | ["pass", "witness" | "door" | "title"] => None,
                ["refuse", clause] | ["refuse", clause, "witness" | "door" | "title"] => {
                    match clause.parse::<u8>() {
                        Ok(clause) if voice.holds(clause) => Some(clause),
                        _ => return Err(invalid()),
                    }
                }
                _ => return Err(invalid()),
            };
            Ok(Case {
                refused_by,
                place: match words.last() {
                    Some(&"door") => Place::Door,
                    Some(&"witness") => Place::Witness,
                    Some(&"title") => Place::Title,
                    _ => Place::Elsewhere,
                },
                text: text.trim().to_owned(),
            })
        })
        .collect()
}

/// Each of the reference's cases that its own rules judge otherwise than
/// it is marked, one line to a case: its text, its mark, and what it drew.
///
/// # Errors
///
/// What `Voice::read` or `cases` refuses.
pub fn misjudged(reference: &str) -> Result<Vec<String>, String> {
    let voice = Voice::read(reference)?;
    let mut out = Vec::new();
    for case in cases(reference, &voice)? {
        let found: Vec<_> = prose(&case.text)
            .iter()
            .flat_map(|block| refusals(block, case.place, &voice))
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
                Place::Title => mark.push_str(" title"),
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
    /// Where the passage stands: a Reflection and a Field note as a
    /// witness, and any other section elsewhere.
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
/// problems of its blocks' form, and each word `voice` refuses in a
/// passage, read as its section's text in an entry.
#[must_use]
pub fn unkept(companion: &str, voice: &Voice) -> Vec<String> {
    let (found, mut problems) = passages(companion);
    for passage in &found {
        for block in prose(&passage.text) {
            for refusal in refusals(&block, passage.place(), voice) {
                problems.push(format!(
                    "its {} passage at line {}: \"{}\" breaks clause {} of the voice reference",
                    passage.label, passage.line, refusal.word, refusal.clause,
                ));
            }
        }
    }
    problems
}

/// The words `markdown` shows, one string to each block of its text: a
/// link's label and never its address, and neither code nor a block quote.
#[must_use]
pub fn prose(markdown: &str) -> Vec<String> {
    prose_with_options(markdown, Options::empty())
}

/// Research uses the same event rules as its rendered page.
#[must_use]
pub fn research_prose(markdown: &str) -> Vec<String> {
    prose_with_options(markdown, crate::markdown::research_options())
}

fn prose_with_options(markdown: &str, options: Options) -> Vec<String> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut hidden = 0;
    let mut depth = 0;
    for event in Parser::new_ext(markdown, options) {
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::CodeBlock(_)) => {
                finish(&mut text, &mut out);
                hidden += 1;
            }
            Event::End(TagEnd::BlockQuote(_) | TagEnd::CodeBlock) => hidden -= 1,
            _ if hidden > 0 => {}
            Event::Start(
                Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::Item
                | Tag::TableCell
                | Tag::FootnoteDefinition(_),
            ) => {
                finish(&mut text, &mut out);
                depth += 1;
            }
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::TableCell
                | TagEnd::FootnoteDefinition,
            ) => {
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

/// What `line`, one block of prose, holds that `voice` refuses at `place`.
#[must_use]
pub fn refusals(line: &str, place: Place, voice: &Voice) -> Vec<Refusal> {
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
                judge(&line[start..i], place, voice, &mut out);
                quotation = Some(if single { '\'' } else { '"' });
            }
            _ => {}
        }
    }
    if quotation.is_none() {
        judge(&line[start..], place, voice, &mut out);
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
    let mut rule = lower.chars();
    word == lower
        || word == lower.to_uppercase()
        || (chars
            .next()
            .is_some_and(|c| rule.next().is_some_and(|r| r.to_uppercase().eq([c])))
            && chars.as_str() == rule.as_str())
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

/// Whether a word of one capital stands as a letter, not as a word: in a
/// list of letters, beside its position on the letter wheel (A 0 to Z 25),
/// after "Quarter", or as a numeral in a citation.
fn as_letter(text: &str, words: &[Word<'_>], i: usize) -> bool {
    let word = &words[i];
    if !letter(word.text) {
        return false;
    }
    // A letter-wheel pair writes a letter beside its position. Keep this
    // narrower than a capital followed by an arbitrary number.
    let position = format!(" {}", word.text.as_bytes()[0] - b'A');
    if let Some(after) = text[word.end..].strip_prefix(position.as_str())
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

/// Whether `word`, with `head` its part before any apostrophe, is the
/// rule's word `refused`.
fn names(word: &str, head: &str, refused: &str) -> bool {
    if refused.contains('\'') {
        form(&word.replace(['‘', '’'], "'"), refused)
    } else if refused.chars().any(char::is_uppercase) {
        head == refused
    } else {
        form(head, refused)
    }
}

fn judge(text: &str, place: Place, voice: &Voice, out: &mut Vec<Refusal>) {
    let words = words(text);
    let mut found = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let head = word.text.split(apostrophe).next().unwrap_or("");
        let Some(clause) = voice
            .rules
            .iter()
            .filter(|rule| rule.places.contains(&place))
            .find(|rule| rule.words.iter().any(|w| names(word.text, head, w)))
            .map(|rule| rule.clause)
        else {
            continue;
        };
        let neighbors: Vec<_> = i
            .checked_sub(1)
            .into_iter()
            .chain((i + 1 < words.len()).then_some(i + 1))
            .collect();
        let statement = if letter(word.text) {
            !neighbors.is_empty() && neighbors.iter().all(|&j| capitals(words[j].text))
        } else {
            capitals(word.text) && neighbors.iter().any(|&j| capitals(words[j].text))
        };
        if !statement && !as_letter(text, &words, i) {
            found.push((
                word.start,
                Refusal {
                    clause,
                    word: word.text.to_owned(),
                },
            ));
        }
    }
    for (i, c) in text.char_indices() {
        if let Some(rule) = voice
            .rules
            .iter()
            .filter(|rule| rule.places.contains(&place))
            .find(|rule| rule.marks.contains(&c))
        {
            found.push((
                i,
                Refusal {
                    clause: rule.clause,
                    word: c.to_string(),
                },
            ));
        }
    }
    found.sort_by_key(|(i, _)| *i);
    out.extend(found.into_iter().map(|(_, refusal)| refusal));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up voice, which holds no rule of the site's: each rule's
    /// words are nonsense, so that a test shows how the machinery reads.
    const MADE_UP: &str = "```rules\n1 | witness elsewhere | zorp zorps zorpself\n2 | door witness elsewhere | blick blicks fro'm\n3 | elsewhere | Q quim\n12 | door witness elsewhere | ~\n```\n";

    fn voice() -> Voice {
        Voice::read(MADE_UP).unwrap()
    }

    fn clauses(line: &str, place: Place) -> Vec<u8> {
        refusals(line, place, &voice())
            .iter()
            .map(|r| r.clause)
            .collect()
    }

    #[test]
    fn a_rule_of_any_script_matches_without_splitting_a_letter() {
        let voice = Voice::read("```rules\n1 | elsewhere | échec\n```\n").unwrap();
        let found = |line| refusals(line, Place::Elsewhere, &voice).len();
        assert_eq!(found("Une école."), 0);
        assert_eq!(found("Un échec, Échec, ÉCHEC."), 3);
    }

    #[test]
    fn the_rules_are_read_from_their_one_block() {
        let voice = voice();
        assert_eq!(voice.rules.len(), 4);
        assert_eq!(voice.rules[0].places, [Place::Witness, Place::Elsewhere]);
        assert_eq!(voice.rules[1].words, ["blick", "blicks", "fro'm"]);
        assert_eq!(voice.rules[3].marks, ['~']);
        assert!(Voice::read("# No block.\n").is_err());
        let block = "```rules\n1 | door | zorp\n```\n";
        assert!(Voice::read(&format!("{block}\n{block}")).is_err());
        for line in [
            "1 | door",
            "one | door | zorp",
            "1 | doorway | zorp",
            "1 | | zorp",
            "1 | door |",
            "1 | door | ~~",
            "1 | door | zorp\n1 | witness | blick",
        ] {
            assert!(
                Voice::read(&format!("```rules\n{line}\n```\n")).is_err(),
                "{line}"
            );
        }
        assert!(Voice::read("```rules\n\n```\n").is_err());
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
            prose("Being (*zorp*) is born of *wu*.\n"),
            ["Being (zorp) is born of wu."]
        );
        // A block of marks alone is still a block; one of nothing is none.
        assert_eq!(prose("~\n\n`code`\n"), ["~"]);
    }

    #[test]
    fn each_rule_refuses_its_word_in_the_texts_order_at_its_places() {
        for (line, place, want) in [
            ("The route to zorp watch.", Place::Elsewhere, vec![1]),
            (
                "Blick keep the faces, and blicks.",
                Place::Elsewhere,
                vec![2, 2],
            ),
            ("Q kept quim notes.", Place::Elsewhere, vec![3, 3]),
            ("Q kept quim notes.", Place::Witness, vec![]),
            ("Q kept quim notes for zorp.", Place::Door, vec![]),
            ("Zorp'd read it. Zorpself.", Place::Door, vec![]),
            ("Blick keep quim notes for zorp.", Place::Door, vec![2]),
            ("Zorp is welcome~", Place::Door, vec![12]),
            ("Zorp saw it, as blick did.", Place::Witness, vec![1, 2]),
            ("The face is live~", Place::Witness, vec![12]),
            // An apostrophe's word is matched whole, and curled alike.
            (
                "Fro'm the dial, and fro’m it.",
                Place::Elsewhere,
                vec![2, 2],
            ),
            ("A fro of one's own.", Place::Elsewhere, vec![]),
            // A word with a capital is matched exactly; others in three forms.
            (
                "The q and the QUIM and the Quim.",
                Place::Elsewhere,
                vec![3, 3],
            ),
            ("The zOrp.", Place::Elsewhere, vec![]),
        ] {
            assert_eq!(clauses(line, place), want, "{line}");
        }
        assert_eq!(
            refusals("It is zorps.", Place::Elsewhere, &voice()),
            [Refusal {
                clause: 1,
                word: "zorps".to_owned()
            }]
        );
    }

    #[test]
    fn a_quotation_is_passed_over_and_a_possessive_is_no_quotation() {
        for (line, want) in [
            ("The source says \"zorp turn it\" and no more.", vec![]),
            ("The source says “zorp turn it” and no more.", vec![]),
            ("It reads 'being (zorp) is born' there.", vec![]),
            (
                "It reads 'the cauldron's space, zorps to hold' there.",
                vec![],
            ),
            (
                "The faces' code is zorp code, and the entries' text.",
                vec![1],
            ),
            // A plural possessive inside a single quotation closes it, by the
            // rule taken to the letter; double marks hold such a quotation.
            ("It reads 'the faces' code is zorps' there.", vec![1]),
            ("It reads \"the faces' code is zorps\" there.", vec![]),
            ("They read 'the gods' and zorp 'wheels' there.", vec![1]),
            (
                "An open \"quotation runs to the block's end, zorp see",
                vec![],
            ),
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), want, "{line}");
        }
    }

    #[test]
    fn capitals_letters_and_numerals_are_taken_for_what_they_are() {
        for line in [
            "The line is QUIM THE WISH, then the state.",
            "Clauses: SEE Q NOW (S E Q N, 4).",
            "It holds 4 letters (Q, A, E, U).",
            "It holds the letters (A, E, O, and Q).",
            "It sits at Q 16 on the wheel.",
            "Quarter Q",
            "It is given in The Equinox Q:2 (1909).",
            "It is cited there (The Sublime Attitudes, Introduction, Q).",
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), Vec::<u8>::new(), "{line}");
        }
        for line in [
            "It is QUIM wish.",
            "The LBRP Q performed.",
            "Then Q, alone, turned it.",
            "Q",
            "It sits at Q 15 on the wheel.",
        ] {
            assert_eq!(clauses(line, Place::Elsewhere), [3], "{line}");
        }
    }

    #[test]
    fn the_references_cases_are_read_from_its_one_block() {
        let voice = voice();
        let reference = format!(
            "{MADE_UP}\n```cases\nrefuse 3 | Q chose copper.\npass witness | Q chose copper.\nrefuse 12 door | The face is live~\n```\n"
        );
        assert_eq!(
            cases(&reference, &voice).unwrap(),
            [
                Case {
                    refused_by: Some(3),
                    place: Place::Elsewhere,
                    text: "Q chose copper.".to_owned()
                },
                Case {
                    refused_by: None,
                    place: Place::Witness,
                    text: "Q chose copper.".to_owned()
                },
                Case {
                    refused_by: Some(12),
                    place: Place::Door,
                    text: "The face is live~".to_owned()
                },
            ]
        );
        // No block, two blocks, and a line that is no case are each refused.
        assert!(cases("# A reference\n\nNo block.\n", &voice).is_err());
        let block = "```cases\npass | A line.\n```\n";
        assert!(cases(&format!("{block}\n{block}"), &voice).is_err());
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
                cases(&format!("```cases\n{line}\n```\n"), &voice).is_err(),
                "{line}"
            );
        }
    }

    #[test]
    fn the_references_cases_are_judged_by_its_own_rules() {
        let right = format!(
            "{MADE_UP}\n```cases\npass | A watch of its own.\nrefuse 1 | It is zorp watch.\n```\n"
        );
        assert_eq!(misjudged(&right), Ok(Vec::<String>::new()));
        // A case marked wrongly is named, with what it drew.
        let wrong = format!(
            "{MADE_UP}\n```cases\npass | It is zorp watch.\nrefuse 2 | A watch of its own.\nrefuse 1 | Blick turn it for zorp.\n```\n"
        );
        assert_eq!(misjudged(&wrong).unwrap().len(), 3);
        let wrong = format!("{MADE_UP}\n```cases\npass door | Blick keep it.\n```\n");
        assert_eq!(
            misjudged(&wrong).unwrap(),
            ["\"Blick keep it.\", marked pass door: drew [Refusal { clause: 2, word: \"Blick\" }]"]
        );
        // A reference with no rules has no cases to judge.
        assert!(misjudged("```cases\npass | A line.\n```\n").is_err());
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
            "# A companion\n\n```fails\nIt steadies zorp.\n```\n\n```recording\nQ love it~\n```\n\n{}",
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
        assert_eq!(unkept(&text, &voice()), Vec::<String>::new());
    }

    #[test]
    fn a_passage_is_held_to_the_rules_as_its_section() {
        let text = companion().replacen(
            "```synthesis\nThe dial is still.",
            "```synthesis\nQ turn the dial for zorp.",
            1,
        );
        assert_eq!(
            unkept(&text, &voice()),
            [
                "its synthesis passage at line 5: \"Q\" breaks clause 3 of the voice reference",
                "its synthesis passage at line 5: \"zorp\" breaks clause 1 of the voice reference",
            ]
        );
        // A rule that gives way to a witness gives way in a Field note.
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\nQ turn the dial for zorp.",
            1,
        );
        assert_eq!(
            unkept(&text, &voice()),
            ["its field-notes passage at line 17: \"zorp\" breaks clause 1 of the voice reference"]
        );
        // A block quote in a passage is passed over, as in an entry.
        let text = companion().replacen(
            "```formulation\nThe dial is still.",
            "```formulation\n> ZORP THE WISH zorp\n\nThe dial is still.",
            1,
        );
        assert_eq!(unkept(&text, &voice()), Vec::<String>::new());
    }

    #[test]
    fn a_block_of_another_form_and_a_section_with_no_passage_are_refused() {
        let voice = voice();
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
            assert_eq!(
                unkept(&format!("{block}\n{}", companion()), &voice),
                [problem]
            );
        }
        let text = companion().replacen(
            "```reflections\nThe dial is still.",
            "```reflections\n> A quotation alone.",
            1,
        );
        assert_eq!(
            unkept(&text, &voice),
            ["its reflections passage at line 13 holds no word"]
        );
        let text = companion().replacen("```reflections\n", "```fails\n", 1);
        assert_eq!(unkept(&text, &voice), ["it has no reflections passage"]);
        assert_eq!(unkept("", &voice).len(), 5);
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
                "~~~function\nThe dial is zorps.\n~~~",
                1,
            )
            .replacen("```synthesis\n", "```synthesis as dialing gives it\n", 1)
            .replacen(
                "```formulation\nThe dial is still.\n```",
                "- An item.\n\n  ```formulation\n  The dial is blicks.\n  ```",
                1,
            )
            .replacen(
                "```reflections\nThe dial is still.\n```",
                "> ```reflections\n> # The dial is still~\n> ```",
                1,
            )
            .replace('\n', "\r\n");
        assert_eq!(
            unkept(&text, &voice()),
            [
                "its function passage at line 1: \"zorps\" breaks clause 1 of the voice reference",
                "its formulation passage at line 11: \"blicks\" breaks clause 2 of the voice reference",
                "its reflections passage at line 15: \"~\" breaks clause 12 of the voice reference",
            ]
        );
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\n...",
            1,
        );
        assert_eq!(
            unkept(&text, &voice()),
            ["its field-notes passage at line 17 holds no word"]
        );
    }
}
