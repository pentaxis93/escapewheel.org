//! The voice's four enumerable rules, applied to the words a text shows.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// Where a text stands, for the one rule that depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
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
        let clause = if ["you", "your", "yours", "yourself", "yourselves"]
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
}
