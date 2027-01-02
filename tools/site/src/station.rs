//! What a station's account gives an address, and the rules it is held to. An
//! address cannot be taken back once it is published.

use pulldown_cmark::Tag;

use crate::markdown;
use crate::text::{directory_name, is_bookmark, worded};
use crate::tree::Tree;
use crate::wheel::Station;

/// A station's account, read.
pub struct Account<'a> {
    /// Its line of place, where the account opens as a primer: with the
    /// station's name as its title, and then that line.
    pub place: Option<&'a str>,
    /// Its text, without the lines that keep an address.
    pub text: String,
    /// The addresses its lines keep, each by the place of its line.
    kept: Vec<(usize, String)>,
    /// Every address in it, by the place of the wish, the section, or the
    /// paragraph that it leads to, in order.
    pub bookmarks: Vec<(usize, String)>,
}

/// The address of a section by its heading, without the number that opens a
/// harmonic's, as `a-fortified-circle` for `1 · A fortified circle`: the order
/// may change.
fn harmonic(heading: &str) -> String {
    let numbered = heading.split_once(" · ");
    let numbered = numbered.filter(|(number, _)| number.parse::<u32>().is_ok());
    directory_name(numbered.map_or(heading, |(_, name)| name))
}

/// The address of a wish: the words after THIS MY WISH on the first line of its
/// quote alone, so that neither a heading nor a note moves it.
fn wish(line: &str) -> Option<String> {
    let words = line.strip_prefix(markdown::WISH)?;
    (words.is_empty() || words.starts_with(' ')).then(|| directory_name(words))
}

impl Station {
    #[must_use]
    pub fn account(&self) -> Option<Account<'_>> {
        let text = self.text.as_deref()?;
        let primer = || {
            let text = text.strip_prefix("# ")?.strip_prefix(self.name.as_str())?;
            text.strip_prefix("\n\n")?.split_once("\n\n")
        };
        let (place, text) = primer().map_or((None, text), |(place, text)| (Some(place), text));
        let (text, kept) = markdown::kept(text);
        let (mut bookmarks, mut paragraphs) = (Vec::new(), Vec::new());
        for (range, tag, line) in markdown::tops(&text) {
            match tag {
                Tag::BlockQuote(_) => {
                    bookmarks.extend(wish(&line).map(|wish| (range.start, wish)));
                }
                Tag::Paragraph => {
                    paragraphs.extend(kept.iter().find(|(at, _)| *at == range.start).cloned());
                }
                _ => {}
            }
        }
        let wishes: Vec<String> = bookmarks.iter().map(|(_, wish)| wish.clone()).collect();
        for heading in markdown::headings(&text) {
            if matches!(heading.level, 2 | 3) {
                let kept = kept.iter().find(|(at, _)| *at == heading.at);
                let mut named = harmonic(&heading.words);
                // A section named in the words of a wish stands beside it.
                if wishes.contains(&named) {
                    named += "-section";
                }
                let address = kept.map_or(named, |(_, address)| address.clone());
                bookmarks.push((heading.at, address));
            }
        }
        bookmarks.extend(paragraphs);
        bookmarks.sort();
        Some(Account {
            place,
            text,
            kept,
            bookmarks,
        })
    }

    pub(crate) fn check(&self, tree: &mut Tree, at: &str) {
        let (Some(written), Some(account)) = (&self.text, self.account()) else {
            return;
        };
        tree.markdown(at, written);
        if !worded(written) || self.compact().is_empty() {
            tree.refuse(at, "its page needs an account, and a caption or a line");
        }
        let own = format!("*№ {} · ", self.number);
        if let Some(place) = account.place
            && (!place.starts_with(&own) || place.contains('\n'))
        {
            let why = format!("under its title is its place, one line that opens with {own}");
            tree.refuse(at, why);
        }
        let Account { text, kept, .. } = &account;
        tree.sourced(at, text);
        if markdown::headings(text).iter().any(|h| h.level == 1) {
            let why = "its name, on the first line with a blank line after it, is its one title";
            tree.refuse(at, why);
        }
        let led = kept.iter().all(|kept| account.bookmarks.contains(kept)) && !text.contains("{#");
        let once = kept.windows(2).all(|two| two[0].0 != two[1].0);
        if !led || !once || !kept.is_empty() && account.place.is_none() {
            let why = "a kept address is {#the-address} on a line of its own, in a primer, over a heading or a paragraph that is not indented";
            tree.refuse(at, why);
        }
        for (start, address) in &account.bookmarks {
            let mut lines = text[*start..].lines();
            let quoted = lines.next().is_some_and(|line| line.starts_with('>'));
            let below = lines.next().unwrap_or_default();
            if quoted && !below.trim_matches(['>', ' ', '\t']).is_empty() {
                tree.refuse(
                    at,
                    format!("the wish at #{address} is one line, and a blank line follows it"),
                );
            }
            if !is_bookmark(address) {
                let why = "an address opens with a letter, and holds the letters a to z, digits, and hyphens alone";
                tree.refuse(at, format!("#{address}: {why}"));
            }
        }
    }
}
