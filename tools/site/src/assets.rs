//! Content addresses for the rendering's assets. Dependencies are rewritten
//! before their users are hashed; pages are rewritten after every asset.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::source;

/// Only this rendering's assets, never the carried set. Publishing reads it
/// from historical trees so that carried files cannot renew their own lives.
pub const MANIFEST: &str = ".site-assets.json";
pub type Addresses = BTreeMap<String, String>;

pub fn files(dir: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        for (_, path) in source::listing(dir)? {
            if path.is_dir() {
                walk(base, &path, out)?;
            } else {
                out.push(
                    path.strip_prefix(base)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    Ok(out)
}

pub fn text_file(rel: &str) -> bool {
    [
        ".html", ".css", ".js", ".mjs", ".json", ".md", ".txt", ".xml", ".svg",
    ]
    .iter()
    .any(|ext| rel.ends_with(ext))
}

/// A path's 12 lowercase hex digits, immediately before its extension.
pub fn hash_in_name(rel: &str) -> Option<&str> {
    let stem = rel.rsplit_once('.')?.0;
    let hash = stem.rsplit_once('-')?.1;
    (hash.len() == 12
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then_some(hash)
}

fn addressed(rel: &str, bytes: &[u8]) -> Result<String, String> {
    let (stem, ext) = rel
        .rsplit_once('.')
        .ok_or_else(|| format!("{rel}: an asset needs an extension"))?;
    Ok(format!("{stem}-{}.{}", &source::sha256(bytes)[..12], ext))
}

fn local(base: &str, url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    if path.is_empty() || path.contains(':') || path.starts_with("//") || path.starts_with('#') {
        return None;
    }
    let mut parts: Vec<&str> = if path.starts_with('/') {
        Vec::new()
    } else {
        base.rsplit_once('/')
            .map_or(Vec::new(), |(dir, _)| dir.split('/').collect())
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Byte ranges of explicit asset addresses, CSS url()s, and local module
/// specifiers. Source spellings can stay readable; output names the bytes.
pub fn references(text: &str, rel: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut refs = BTreeMap::new();
    for (start, _) in text.match_indices("/assets/") {
        let len = text[start..]
            .find(|c: char| !c.is_ascii_alphanumeric() && !"/._-".contains(c))
            .unwrap_or(text.len() - start);
        refs.insert(
            start,
            (start..start + len, text[start + 1..start + len].to_owned()),
        );
    }
    if rel.ends_with(".css") {
        for (at, _) in text.match_indices("url(") {
            let start = at + 4;
            let Some(end) = text[start..].find(')').map(|n| start + n) else {
                continue;
            };
            let url = text[start..end].trim().trim_matches(['\'', '"']);
            if let Some(path) = local(rel, url) {
                let offset = text[start..end].find(url).unwrap_or(0) + start;
                refs.insert(offset, (offset..offset + url.len(), path));
            }
        }
    }
    if rel.ends_with(".js") || rel.ends_with(".mjs") {
        // Static imports/exports and literal dynamic imports. Other explicit
        // /assets/ fetches were found above, including the search index.
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i..].starts_with(b"//") {
                i += text[i..].find('\n').unwrap_or(text.len() - i);
                continue;
            }
            if bytes[i..].starts_with(b"/*") {
                i += text[i..].find("*/").map_or(text.len() - i, |n| n + 2);
                continue;
            }
            // Quotes inside regex literals and templates are not JavaScript
            // string delimiters. The renderer bundle contains both.
            if bytes[i] == b'/' {
                let before = text[..i].trim_end();
                let expression = before.is_empty()
                    || before.ends_with(['=', '(', ':', ',', '[', '!', '&', '|', '?', '{', ';'])
                    || before.ends_with("return")
                    || before.ends_with("throw");
                if expression {
                    i += 1;
                    let mut class = false;
                    while i < bytes.len() {
                        match bytes[i] {
                            b'\\' => i += 1,
                            b'[' => class = true,
                            b']' => class = false,
                            b'/' if !class => {
                                i += 1;
                                break;
                            }
                            b'\n' => break,
                            _ => {}
                        }
                        i += 1;
                    }
                    continue;
                }
            }
            if !matches!(bytes[i], b'\'' | b'"' | b'`') {
                i += 1;
                continue;
            }
            let quote = bytes[i];
            let start = i + 1;
            i = start;
            while i < bytes.len() && bytes[i] != quote {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            if i >= bytes.len() {
                break;
            }
            if quote == b'`' {
                i += 1;
                continue;
            }
            let url = &text[start..i];
            let before = text[..start - 1].trim_end();
            let module = before.ends_with("from")
                || before.ends_with("import")
                || before
                    .strip_suffix('(')
                    .is_some_and(|p| p.trim_end().ends_with("import"));
            let relative_file = (url.starts_with("./") || url.starts_with("../"))
                && !url.chars().any(char::is_whitespace)
                && url
                    .rsplit('/')
                    .next()
                    .is_some_and(|name| name.contains('.'));
            if (module || relative_file)
                && let Some(path) = local(rel, url)
            {
                refs.insert(start, (start..i, path));
            }
            i += 1;
        }
    }
    // A relative URL such as ../assets/image.svg also contains /assets/.
    // Keep its complete range once, so rewriting cannot overlap itself.
    let mut found: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for (range, path) in refs.into_values() {
        if found
            .last()
            .is_none_or(|(previous, _)| range.start >= previous.end)
        {
            found.push((range, path));
        }
    }
    found
}

fn rewritten(text: &str, rel: &str, addresses: &Addresses) -> String {
    let mut result = text.to_owned();
    for (range, path) in references(text, rel).into_iter().rev() {
        if let Some(address) = addresses.get(&path) {
            let original = &text[range.clone()];
            let suffix = original.find(['?', '#']).map_or("", |at| &original[at..]);
            result.replace_range(range, &format!("/{address}{suffix}"));
        }
    }
    result
}

/// Hash all assets, then rewrite every emitted text file. The SVG icon also
/// keeps its public fixed address; pages use its content address.
pub fn version(out: &Path) -> Result<Addresses, String> {
    let all = files(out)?;
    let mut pending: BTreeSet<String> = all
        .iter()
        .filter(|p| p.starts_with("assets/"))
        .cloned()
        .collect();
    let mut addresses = Addresses::new();
    while !pending.is_empty() {
        let mut progressed = false;
        for rel in pending.clone() {
            let mut bytes = fs::read(out.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
            if text_file(&rel) && !rel.starts_with("assets/research/") {
                let text = std::str::from_utf8(&bytes).map_err(|e| format!("{rel}: {e}"))?;
                let refs = references(text, &rel);
                if refs.iter().any(|(_, path)| pending.contains(path)) {
                    continue;
                }
                for (_, path) in &refs {
                    if !addresses.contains_key(path) {
                        return Err(format!("{rel}: {path} is not a versioned asset"));
                    }
                }
                bytes = rewritten(text, &rel, &addresses).into_bytes();
            }
            let name = addressed(&rel, &bytes)?;
            fs::write(out.join(&name), bytes).map_err(|e| e.to_string())?;
            if rel != "assets/mark-small.svg" {
                fs::remove_file(out.join(&rel)).map_err(|e| e.to_string())?;
            }
            addresses.insert(rel.clone(), name);
            pending.remove(&rel);
            progressed = true;
        }
        if !progressed {
            return Err(format!(
                "asset dependency cycle: {}",
                pending.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    for rel in all
        .iter()
        .filter(|rel| !rel.starts_with("assets/") && text_file(rel))
    {
        let text = fs::read_to_string(out.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        fs::write(out.join(rel), rewritten(&text, rel, &addresses)).map_err(|e| e.to_string())?;
    }
    fs::write(
        out.join(MANIFEST),
        serde_json::to_vec(&addresses).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(addresses)
}

/// Check explicit references in all text files and the bytes of every hashed
/// asset, including carried assets after a publish.
pub fn check(out: &Path) -> Result<(), Vec<String>> {
    check_with_legacy(out, &BTreeSet::new())
}

pub(crate) fn check_with_legacy(out: &Path, legacy: &BTreeSet<String>) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for rel in files(out).map_err(|e| vec![e])? {
        if rel == MANIFEST {
            continue;
        }
        let bytes = fs::read(out.join(&rel)).map_err(|e| vec![e.to_string()])?;
        if rel.starts_with("assets/")
            && rel != "assets/mark-small.svg"
            && !legacy.contains(&rel)
            && hash_in_name(&rel) != Some(&source::sha256(&bytes)[..12])
        {
            problems.push(format!("{rel}: its name does not match its bytes"));
        }
        if text_file(&rel) && !rel.starts_with("assets/research/") {
            let text = String::from_utf8_lossy(&bytes);
            for (_, path) in references(&text, &rel) {
                if !out.join(&path).is_file() {
                    problems.push(format!("{rel}: /{path} does not resolve"));
                } else if path.starts_with("assets/")
                    && hash_in_name(&path).is_none()
                    && !legacy.contains(&path)
                {
                    problems.push(format!("{rel}: /{path} has no content address"));
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn write(dir: &Path, path: &str, bytes: &[u8]) {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn dependencies_are_hashed_before_their_users_and_every_surface_is_rewritten() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path();
        for (rel, text) in [
            ("assets/fonts/f.woff2", "font bytes"),
            ("assets/image.svg", "<svg/>"),
            (
                "assets/style.css",
                "@font-face{src:url('fonts/f.woff2')}a{background:url(/assets/image.svg)}",
            ),
            ("assets/child.js", "export const value = 1;"),
            (
                "assets/main.js",
                "// A module's imports and image.\nimport {value} from './child.js'; export {value} from '../assets/child.js'; import( \n './child.js'); const image = new URL('./image.svg#mark', import.meta.url);",
            ),
            (
                "proof/index.html",
                "<link href='/assets/style.css'><script src='/assets/main.js'></script>",
            ),
            ("404.html", "<link href='/assets/style.css'>"),
            ("index.md", "[Script](/assets/main.js)"),
            ("llms.txt", "[Style](https://e.org/assets/style.css)"),
            ("sitemap.xml", "<loc>https://e.org/assets/image.svg</loc>"),
        ] {
            write(out, rel, text.as_bytes());
        }
        let addresses = version(out).unwrap();
        check(out).unwrap();
        let css = fs::read_to_string(out.join(&addresses["assets/style.css"])).unwrap();
        assert!(css.contains(&format!("url('/{}')", addresses["assets/fonts/f.woff2"])));
        let js = fs::read_to_string(out.join(&addresses["assets/main.js"])).unwrap();
        assert_eq!(
            js.matches(&format!("/{}", addresses["assets/child.js"]))
                .count(),
            3
        );
        assert!(js.contains(&format!("/{}#mark", addresses["assets/image.svg"])));
        for rel in ["proof/index.html", "404.html", "llms.txt"] {
            let text = fs::read_to_string(out.join(rel)).unwrap();
            assert!(text.contains(&addresses["assets/style.css"]));
        }
        // A dependency's change changes each user, while unrelated assets keep
        // their addresses. A fresh rendering never contains carried assets.
        let next = tempfile::tempdir().unwrap();
        for (source, address) in &addresses {
            let mut text = fs::read_to_string(out.join(address)).unwrap();
            for (original, addressed) in &addresses {
                text = text.replace(&format!("/{addressed}"), &format!("/{original}"));
            }
            write(next.path(), source, text.as_bytes());
        }
        write(next.path(), "assets/fonts/f.woff2", b"changed font");
        let changed = version(next.path()).unwrap();
        assert_ne!(
            addresses["assets/fonts/f.woff2"],
            changed["assets/fonts/f.woff2"]
        );
        assert_ne!(addresses["assets/style.css"], changed["assets/style.css"]);
        assert_eq!(addresses["assets/main.js"], changed["assets/main.js"]);
        fs::remove_file(next.path().join(&changed["assets/fonts/f.woff2"])).unwrap();
        assert!(
            check(next.path())
                .unwrap_err()
                .iter()
                .any(|e| e.contains("does not resolve"))
        );
        let path = next.path().join(&changed["assets/main.js"]);
        fs::write(path, "wrong bytes").unwrap();
        assert!(
            check(next.path())
                .unwrap_err()
                .iter()
                .any(|e| e.contains("does not match"))
        );
    }

    #[test]
    fn regexes_templates_and_comments_do_not_become_module_specifiers() {
        let bundle = include_str!("../../../vendor/wff_web/dist/index.js");
        assert!(references(bundle, "assets/wff_web.js").is_empty());
        let js = r#"const quote = /["']/g;
const message = `a 'quotation' from "somewhere"`;
// import './not-a-module.js';
/* export {a} from './also-not-a-module.js'; */
import {a} from './child.js';
"#;
        let refs = references(js, "assets/main.js");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].1, "assets/child.js");
        let css = "a{background:url('../assets/image.svg#mark')}";
        let map = Addresses::from([(
            "assets/image.svg".to_owned(),
            "assets/image-0123456789ab.svg".to_owned(),
        )]);
        assert_eq!(
            rewritten(css, "assets/site.css", &map),
            "a{background:url('/assets/image-0123456789ab.svg#mark')}"
        );
    }

    #[test]
    fn missing_dependencies_and_cycles_refuse_the_rendering() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "assets/a.js", b"import './missing.js';");
        assert!(
            version(dir.path())
                .unwrap_err()
                .contains("not a versioned asset")
        );
        write(dir.path(), "assets/a.js", b"import './b.js';");
        write(dir.path(), "assets/b.js", b"import './a.js';");
        assert!(
            version(dir.path())
                .unwrap_err()
                .contains("dependency cycle")
        );
    }
}
