//! What a line, an address, a hash, and a day may be.

use sha2::{Digest, Sha256};
use toml::value::Datetime;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Whether `text` is one line that a page can hold as it is: not empty, with
/// no space at its ends, and with no control character or line separator.
#[must_use]
pub fn plain(text: &str) -> bool {
    let breaks = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    !text.is_empty() && text == text.trim() && !text.contains(breaks)
}

/// Whether `text` holds a word: at least one letter or digit.
#[must_use]
pub fn worded(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
}

/// `text` in lowercase without its marks: a letter under a macron, a dot, a
/// tilde, or an acute is its plain letter, and the signs for hamza and ayn go.
/// An anchor and the glossary's order are made from it, so that `Vāyus` stands
/// at `vayus`, among the Vs.
#[must_use]
pub fn unmarked(text: &str) -> String {
    let bare = text.nfd().filter(|&c| !is_combining_mark(c));
    bare.filter(|c| !matches!(c, 'ʻ' | 'ʼ'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// A name as an address: in lowercase without its marks, each run of
/// characters that are neither letters nor digits one hyphen, as
/// `the-gap-between-breaths`.
#[must_use]
pub fn anchor(name: &str) -> String {
    let name = unmarked(name);
    let words = name.split(|c: char| !c.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The directory a working's name takes, as Salt & Void's is `salt-and-void`:
/// the rule of the craft's package reference, which makes the address its
/// closing line gives.
#[must_use]
pub fn directory_name(name: &str) -> String {
    anchor(&name.replace('&', "and"))
}

/// Whether `name` may be a segment of an address: words of plain lowercase
/// letters and digits, joined by single hyphens.
#[must_use]
pub fn is_slug(name: &str) -> bool {
    !name.is_empty() && name.is_ascii() && anchor(name) == name
}

/// Whether `id` may be published as a bookmark: a slug that opens with a
/// letter.
#[must_use]
pub fn is_bookmark(id: &str) -> bool {
    is_slug(id) && !id.starts_with(|c: char| c.is_ascii_digit())
}

/// Whether `url` is an `https` address a page can link to: with a host, and no
/// space, control character, quote, or angle bracket.
#[must_use]
pub fn https(url: &str) -> bool {
    let breaks = |c: char| c.is_whitespace() || c.is_control() || "\"'<>\\".contains(c);
    url.strip_prefix("https://").is_some_and(|rest| {
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let named = |c: char| c.is_ascii_alphanumeric() || ".-:".contains(c);
        !host.is_empty() && host.chars().all(named) && !rest.contains(breaks)
    })
}

/// The lowercase hex SHA-256 of `bytes`.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether `hash` is written as `length` lowercase hex digits.
#[must_use]
pub fn is_hex(hash: &str, length: usize) -> bool {
    hash.len() == length && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `YYYY-MM-DD` of a TOML date with no time.
#[must_use]
pub fn date(value: &Datetime) -> Option<String> {
    let date = value.date.filter(|_| value.time.is_none())?;
    Some(date.to_string())
}

/// A message's lines as one.
#[must_use]
pub fn one_line(text: &str) -> String {
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    lines.collect::<Vec<_>>().join(" ")
}

/// `words` as a sentence lists them, with `last` before the last of them.
#[must_use]
pub fn listed(words: &[impl AsRef<str>], last: &str) -> String {
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    match words.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [one, other] => format!("{one} {last} {other}"),
        [rest @ .., end] => format!("{}, {last} {end}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_as_an_address() {
        for (name, address) in [
            ("Salt & Void", "salt-and-void"),
            ("Suññatā", "sunnata"),
            ("The Tide, at My Door!", "the-tide-at-my-door"),
            ("  Low  Water  ", "low-water"),
            ("Kuṇḍalinī", "kundalini"),
        ] {
            assert_eq!(directory_name(name), address);
            assert!(is_slug(address) && !is_slug(name), "{name}");
        }
        assert!(!is_slug("a--b") && !is_slug("-a") && !is_slug(""));
        assert!(is_bookmark("a-1") && !is_bookmark("1-a"));
    }

    #[test]
    fn an_address_a_page_can_link() {
        assert!(https("https://example.org/a?b#c"));
        for url in [
            "http://a.b",
            "https://",
            "https://a b",
            "https://a/\"",
            "https:///a",
        ] {
            assert!(!https(url), "{url}");
        }
    }
}
