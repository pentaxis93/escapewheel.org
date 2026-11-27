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
