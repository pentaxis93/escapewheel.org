//! Escaping, and filling the page template.

/// `text` escaped for HTML text and attribute values.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// `text` with what `escape` writes read as the characters it stands for.
#[must_use]
pub fn unescape(text: &str) -> String {
    [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&#47;", "/"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(text.to_owned(), |text, (from, to)| text.replace(from, to))
}

/// A tag of a page's HTML, by what stands between its `<` and its `>`, or the
/// text between two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    Tag(&'a str),
    Text(&'a str),
}

/// The tags and texts of `html`, in order, without its comments.
pub fn tokens(html: &str) -> impl Iterator<Item = Token<'_>> {
    let mut rest = html;
    std::iter::from_fn(move || {
        while let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
        }
        let (token, after) = match rest.strip_prefix('<') {
            Some(tag) => {
                // A `>` within an attribute's quotes ends no tag.
                let mut quote = None;
                let end = tag.find(|c| match quote {
                    Some(opened) => {
                        quote = quote.filter(|_| c != opened);
                        false
                    }
                    None => {
                        quote = Some(c).filter(|c| matches!(c, '"' | '\''));
                        c == '>'
                    }
                });
                let (tag, after) = tag.split_at(end.unwrap_or(tag.len()));
                (Token::Tag(tag), after.get(1..).unwrap_or_default())
            }
            None if rest.is_empty() => return None,
            None => {
                let (text, after) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
                (Token::Text(text), after)
            }
        };
        rest = after;
        Some(token)
    })
}

/// The start tags of `html`, in order.
pub fn tags(html: &str) -> impl Iterator<Item = Tag<'_>> {
    tokens(html).filter_map(|token| match token {
        Token::Tag(tag) if tag.starts_with(|c: char| c.is_ascii_alphabetic()) => Some(Tag(tag)),
        _ => None,
    })
}

/// A start tag, by what stands between its `<` and its `>`.
#[derive(Debug, Clone, Copy)]
pub struct Tag<'a>(pub &'a str);

impl<'a> Tag<'a> {
    pub fn name(self) -> &'a str {
        let end = self.0.find(|c: char| c.is_whitespace() || c == '/');
        &self.0[..end.unwrap_or(self.0.len())]
    }

    /// Its attributes, each with its value as written, entities and all.
    pub fn attributes(self) -> impl Iterator<Item = (&'a str, &'a str)> {
        let space = |c: char| c.is_whitespace() || c == '/';
        let mut rest = &self.0[self.name().len()..];
        std::iter::from_fn(move || {
            rest = rest.trim_start_matches(space);
            let end = rest.find(|c| c == '=' || space(c)).unwrap_or(rest.len());
            let (key, after) = rest
                .split_at_checked(end)
                .filter(|(key, _)| !key.is_empty())?;
            let value;
            (value, rest) = match after.strip_prefix('=') {
                None => ("", after),
                Some(after) => match after.chars().next() {
                    Some(quote @ ('"' | '\'')) => {
                        after[1..].split_once(quote).unwrap_or((&after[1..], ""))
                    }
                    _ => after.split_at(after.find(char::is_whitespace).unwrap_or(after.len())),
                },
            };
            Some((key, value))
        })
    }

    pub fn get(self, key: &str) -> Option<&'a str> {
        self.attributes()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }
}

/// `template` with each `{{key}}` replaced by its value, which is HTML
/// already. Every placeholder must have a value and every value a place.
///
/// # Errors
///
/// A placeholder with no value, or a value with no placeholder.
pub fn fill(template: &str, values: &[(&str, &str)]) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut used = vec![false; values.len()];
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after.find("}}").ok_or("an unclosed {{ in the template")?;
        let key = &after[..end];
        let i = values
            .iter()
            .position(|(k, _)| *k == key)
            .ok_or_else(|| format!("the template's {{{{{key}}}}} has no value"))?;
        used[i] = true;
        out.push_str(values[i].1);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    match values.iter().zip(&used).find(|(_, u)| !**u) {
        Some(((key, _), _)) => Err(format!("the template has no {{{{{key}}}}}")),
        None => Ok(out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup() {
        assert_eq!(
            escape(r#"Salt & Void <"x">'"#),
            "Salt &amp; Void &lt;&quot;x&quot;&gt;&#39;"
        );
    }

    #[test]
    fn reads_tags_and_attributes() {
        let found: Vec<_> =
            tags(r#"<!-- <b> --><a class=x href="/a > b/">x</a><img src='/b' alt><br/>"#)
                .map(|tag| (tag.name(), tag.attributes().collect::<Vec<_>>()))
                .collect();
        assert_eq!(
            found,
            [
                ("a", vec![("class", "x"), ("href", "/a > b/")]),
                ("img", vec![("src", "/b"), ("alt", "")]),
                ("br", vec![]),
            ]
        );
    }

    #[test]
    fn fills_and_refuses() {
        assert_eq!(
            fill("<p>{{a}}</p>{{b}}", &[("a", "1"), ("b", "2")]).unwrap(),
            "<p>1</p>2"
        );
        assert!(fill("{{a}}", &[]).is_err());
        assert!(fill("x", &[("a", "1")]).is_err());
        assert!(fill("{{a", &[("a", "1")]).is_err());
    }
}
