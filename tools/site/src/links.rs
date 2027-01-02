//! The term links of a rendering, one to a line.

use std::fs;
use std::path::Path;

use crate::assets;
use crate::html::{Tag, Token, tokens, unescape};

/// The term links of the rendering at `rendering`, or of its one `page`, as
/// lines of the page's address, the section, the words linked and the
/// address linked to, separated by tabs. A term link is an `<a>` whose `class`
/// has the word `term`; its section is the last `id` any element had before
/// it, or empty.
///
/// # Errors
///
/// Why the rendering could not be read, or that `page` is not in it.
pub fn list(rendering: &Path, page: Option<&str>) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let mut found = false;
    for file in assets::files(rendering)? {
        let at = format!("/{}", file.strip_suffix("index.html").unwrap_or(&file));
        if !file.ends_with(".html") || page.is_some_and(|page| page != at) {
            continue;
        }
        found = true;
        let text = fs::read_to_string(rendering.join(&file)).map_err(|e| format!("{file}: {e}"))?;
        let (mut section, mut link) = ("", None::<(&str, String)>);
        for token in tokens(&text) {
            match (token, &mut link) {
                (Token::Tag("/a"), Some((href, words))) => {
                    lines.push(format!(
                        "{at}\t{section}\t{}\t{}",
                        unescape(words),
                        unescape(href)
                    ));
                    link = None;
                }
                (Token::Tag(tag), None) => {
                    let tag = Tag(tag);
                    let class = tag.get("class").unwrap_or_default();
                    if tag.name() == "a" && class.split(' ').any(|word| word == "term") {
                        link = Some((tag.get("href").unwrap_or_default(), String::new()));
                    }
                    section = tag.get("id").unwrap_or(section);
                }
                (Token::Text(text), Some((_, words))) => *words += text,
                _ => {}
            }
        }
    }
    match page {
        Some(page) if !found => Err(format!("no page {page} in the rendering")),
        _ => Ok(lines),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::list;

    #[test]
    fn each_term_link_is_listed_with_its_page_section_and_words() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("glossary")).unwrap();
        for (file, page) in [
            (
                "index.html",
                r##"<a class="term" href="/g/#a">before</a><a href="/x/">no term</a>
                <h2 id="one" data-id="no">One</h2><a class="term more" href="/g/#b"><em>b</em> &amp; c</a>
                <a class="terms" href="/x/">no term</a>"##,
            ),
            ("404.html", r#"<a class="term" href="/g/#c">gone</a>"#),
            (
                "glossary/index.html",
                r#"<a class="term" href="/g/#d">d</a>"#,
            ),
        ] {
            std::fs::write(dir.path().join(file), page).unwrap();
        }
        let home = ["/\t\tbefore\t/g/#a", "/\tone\tb & c\t/g/#b"];
        let others = ["/404.html\t\tgone\t/g/#c", "/glossary/\t\td\t/g/#d"];
        assert_eq!(list(dir.path(), None).unwrap(), [others, home].concat());
        assert_eq!(list(dir.path(), Some("/")).unwrap(), home);
        assert!(
            list(dir.path(), Some("/nowhere/"))
                .unwrap_err()
                .contains("/nowhere/")
        );
    }
}
