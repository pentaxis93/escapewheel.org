//! The term links of a rendering, one to a line.

use std::fs;
use std::path::Path;

/// The term links of the rendering at `rendering`, or of its one `page`, as
/// lines of the page's address, the section, the words linked and the
/// address linked to, separated by tabs.
///
/// The pages are the rendering's `.html` files in path order, a page's
/// links in its order. A link is an `<a>` whose `class` has the word `term`;
/// its section is the last `id` any element had before it, or empty.
///
/// # Errors
///
/// Why the rendering could not be read, or that `page` is not in it.
pub fn list(rendering: &Path, page: Option<&str>) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    walk(rendering, "", &mut files)?;
    files.sort();
    if let Some(page) = page
        && !files.iter().any(|file| address(file) == page)
    {
        return Err(format!("no page {page} in the rendering"));
    }
    let mut lines = Vec::new();
    for file in &files {
        let at = address(file);
        if page.is_some_and(|page| page != at) {
            continue;
        }
        let path = rendering.join(file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (section, words, href) in term_links(&text) {
            lines.push(format!("{at}\t{section}\t{words}\t{href}"));
        }
    }
    Ok(lines)
}

/// The `.html` files under `dir`, as paths relative to the rendering's root
/// with `/` between their parts.
fn walk(root: &Path, rel: &str, files: &mut Vec<String>) -> Result<(), String> {
    let dir = root.join(rel);
    let items = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for item in items {
        let item = item.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = item.file_name().to_string_lossy().into_owned();
        let path = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        let kind = item
            .file_type()
            .map_err(|e| format!("{}: {e}", item.path().display()))?;
        if kind.is_dir() {
            walk(root, &path, files)?;
        } else if path.ends_with(".html") {
            files.push(path);
        }
    }
    Ok(())
}

/// The address a page is served at: its folder for an `index.html`, else
/// its path.
fn address(file: &str) -> String {
    match file.strip_suffix("index.html") {
        Some("") => "/".to_owned(),
        Some(folder) if folder.ends_with('/') => format!("/{folder}"),
        _ => format!("/{file}"),
    }
}

/// A page's term links, each as its section, its words and its address.
fn term_links(text: &str) -> Vec<(String, String, String)> {
    let mut links = Vec::new();
    let mut section = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        rest = &rest[open..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").map_or("", |end| &after[end + 3..]);
            continue;
        }
        let Some((name, attributes, after)) = start_tag(rest) else {
            rest = &rest[1..];
            continue;
        };
        rest = after;
        if name == "script" || name == "style" {
            let close = format!("</{name}");
            rest = rest
                .to_ascii_lowercase()
                .find(&close)
                .map_or("", |end| &rest[end..]);
            continue;
        }
        let attribute = |wanted: &str| {
            attributes
                .iter()
                .find(|(name, _)| name == wanted)
                .map(|(_, value)| value.as_str())
        };
        if name == "a"
            && attribute("class").is_some_and(|c| c.split_whitespace().any(|w| w == "term"))
        {
            let (content, after) = rest.split_once("</a>").unwrap_or((rest, ""));
            rest = after;
            links.push((
                section.clone(),
                decode(&strip(content)),
                decode(attribute("href").unwrap_or_default()),
            ));
        }
        if let Some(id) = attribute("id") {
            section = id.to_owned();
        }
    }
    links
}

/// The start tag at the head of `text` (which opens with `<`): its
/// lowercased name, its attributes as lowercased names and raw values, and
/// the text after it. `None` for what is not a start tag.
#[allow(clippy::type_complexity)]
fn start_tag(text: &str) -> Option<(String, Vec<(String, String)>, &str)> {
    let body = text.strip_prefix('<')?;
    if !body.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let name_end = body
        .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
        .unwrap_or(body.len());
    let name = body[..name_end].to_ascii_lowercase();
    let mut rest = &body[name_end..];
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '/');
        if rest.is_empty() {
            return Some((name, attributes, rest));
        }
        if let Some(after) = rest.strip_prefix('>') {
            return Some((name, attributes, after));
        }
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '>' || c == '/')
            .unwrap_or(rest.len())
            .max(1);
        let attribute = rest[..end].to_ascii_lowercase();
        rest = rest[end..].trim_start_matches(|c: char| c.is_ascii_whitespace());
        let mut value = String::new();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start_matches(|c: char| c.is_ascii_whitespace());
            if let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let inner = &after[1..];
                let close = inner.find(quote).unwrap_or(inner.len());
                value = inner[..close].to_owned();
                rest = inner.get(close + 1..).unwrap_or("");
            } else {
                let close = after
                    .find(|c: char| c.is_ascii_whitespace() || c == '>')
                    .unwrap_or(after.len());
                value = after[..close].to_owned();
                rest = &after[close..];
            }
        }
        attributes.push((attribute, value));
    }
}

/// `text` without its tags.
fn strip(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        rest = rest[open..]
            .find('>')
            .map_or("", |end| &rest[open + end + 1..]);
    }
    out.push_str(rest);
    out
}

/// `text` with `&amp;`, `&lt;`, `&gt;`, `&quot;` and `&#39;` decoded, each
/// once.
fn decode(text: &str) -> String {
    const ENTITIES: [(&str, char); 5] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&#39;", '\''),
    ];
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((entity, ch)) = ENTITIES.iter().find(|(entity, _)| rest.starts_with(entity)) {
            out.push(*ch);
            rest = &rest[entity.len()..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
