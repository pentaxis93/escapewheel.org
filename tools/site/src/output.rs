//! The check of the rendered output, run at the end of `site render`: every
//! internal link resolves, every page's card exists, every page has one
//! title and gives no id to two elements, a Markdown twin links to a page's
//! twin where the page has one, The First Turn's checkout is linked from its
//! page and twin alone, and `robots.txt` names the sitemap and keeps
//! no crawler out.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use crate::html::tags;
use crate::{assets, copy, markdown};

/// The most a card may weigh: a feed on a phone loads a heavier one
/// slowly, and shows an empty box meanwhile. The operator's guidelines for
/// share cards set it.
pub const CARD_BYTES: u64 = 300 * 1000;

/// What the output is checked against.
pub struct Output<'a> {
    pub root: &'a Path,
    pub origin: &'a str,
    /// Whether each page's card must exist, as in a render for publishing.
    pub cards: bool,
    /// The paths the host serves, under which the output holds nothing.
    pub hosted: &'a [&'a str],
    /// Where The First Turn is bought.
    pub checkout: Option<&'a url::Url>,
}

/// Every file, with the anchors it has where it is a page.
type Files = BTreeMap<String, HashSet<String>>;

impl Output<'_> {
    /// Checks the output.
    ///
    /// # Errors
    ///
    /// Each problem, after the file it is in.
    pub fn check(&self) -> Result<(), Vec<String>> {
        let one = |e: String| vec![e];
        let mut files = Files::new();
        let mut texts = Vec::new();
        for file in assets::files(self.root).map_err(one)? {
            let mut anchors = HashSet::new();
            if let Some((_, kind @ ("html" | "md" | "txt" | "css" | "js"))) = file.rsplit_once('.')
            {
                let text = fs::read_to_string(self.root.join(&file));
                let text = text.map_err(|e| vec![format!("{file}: {e}")])?;
                if kind == "html" {
                    anchors = tags(&text)
                        .filter_map(|tag| tag.get("id").map(str::to_owned))
                        .collect();
                }
                texts.push((file.clone(), kind.to_owned(), text));
            }
            files.insert(file, anchors);
        }
        let mut all = Vec::new();
        for (file, kind, text) in &texts {
            let problems = match (file.as_str(), kind.as_str()) {
                (_, "html") => self.page(&files, file, text),
                (_, "md") | ("llms.txt", _) => self.twin(&files, file, text),
                ("robots.txt", _) => self.robots(&files, text),
                (_, "css" | "js") if elsewhere(text) => {
                    vec!["it names a file otherwise than as /assets/…".to_owned()]
                }
                _ => Vec::new(),
            };
            all.extend(problems.iter().map(|problem| format!("{file}: {problem}")));
        }
        if all.is_empty() { Ok(()) } else { Err(all) }
    }

    fn page(&self, files: &Files, file: &str, html: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let (mut card, mut titles) = (false, 0);
        let mut ids = HashSet::new();
        for tag in tags(html) {
            titles += usize::from(tag.name().eq_ignore_ascii_case("h1"));
            for (key, value) in tag.attributes() {
                match key.to_ascii_lowercase().as_str() {
                    "id" if value.is_empty() || !ids.insert(value) => {
                        problems.push(format!("the id {value:?} is empty, or another's"));
                    }
                    "href" | "src" | "data-face" => problems.extend(self.link(files, file, value)),
                    _ => {}
                }
            }
            if tag.get("property") == Some("og:image") {
                card = true;
                problems.extend(self.card(tag.get("content").unwrap_or_default()));
            }
        }
        if !card {
            problems.push("names no card".to_owned());
        }
        if titles != 1 {
            problems.push(format!("{titles} level-1 headings; a page has exactly one"));
        }
        problems
    }

    fn card(&self, card: &str) -> Option<String> {
        let Some(path) = card.strip_prefix(self.origin) else {
            return Some(format!("its card {card} is not under {}", self.origin));
        };
        let file = fs::metadata(self.root.join(path.trim_start_matches('/')));
        match file {
            _ if !self.cards => None,
            Ok(file) if file.is_file() => (file.len() > CARD_BYTES).then(|| {
                format!(
                    "its card {card} is {} bytes, over the {CARD_BYTES} a feed loads quickly",
                    file.len()
                )
            }),
            _ => Some(format!("its card {card} does not exist")),
        }
    }

    /// The links of a page's Markdown, read as Markdown, so that an autolink
    /// and a reference are seen as an inline link is.
    fn twin(&self, files: &Files, file: &str, text: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for link in markdown::links(text) {
            problems.extend(self.link(files, file, &link));
            let page = self.internal(&link).and_then(|to| leads(files, to));
            let twin =
                page.and_then(|page| Some(format!("{}index.md", page.strip_suffix("index.html")?)));
            if let Some(twin) = twin.filter(|twin| files.contains_key(twin)) {
                problems.push(format!("links to {link}, whose twin is /{twin}"));
            }
        }
        problems
    }

    /// What is wrong with a link, and where it leads.
    fn link(&self, files: &Files, file: &str, link: &str) -> Option<String> {
        let buys = |checkout| copy::is_checkout(link, checkout);
        if self.checkout.is_some_and(buys) && !file.starts_with("first-turn/index.") {
            return Some("a checkout link belongs on /first-turn/ alone".to_owned());
        }
        let to = self.internal(link)?;
        let Some(held) = leads(files, to) else {
            return Some(format!("{to} does not resolve"));
        };
        let anchor = to.split_once('#').map_or("", |(_, anchor)| anchor);
        let missing =
            held.ends_with(".html") && !anchor.is_empty() && !files[held].contains(anchor);
        missing.then(|| format!("{to} finds no anchor {anchor}"))
    }

    /// The address of a link within the site, but for one the host serves.
    fn internal<'a>(&self, link: &'a str) -> Option<&'a str> {
        let to = link.strip_prefix(self.origin).unwrap_or(link);
        let under = |path: &&str| {
            to.strip_prefix(*path)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        let here = to.starts_with('/') && !to.starts_with("//");
        (here && !self.hosted.iter().any(under)).then_some(to)
    }

    fn robots(&self, files: &Files, text: &str) -> Vec<String> {
        let sitemap = format!("{}/sitemap.xml", self.origin);
        let lines = text
            .lines()
            .filter_map(|line| line.split('#').next()?.split_once(':'));
        let (mut problems, mut named) = (Vec::new(), false);
        for (key, value) in lines.map(|(key, value)| (key.trim().to_lowercase(), value.trim())) {
            match key.as_str() {
                "disallow" if !value.is_empty() => {
                    problems.push(format!("keeps crawlers out of {value}"))
                }
                "sitemap" if value == sitemap => named = true,
                "sitemap" => problems.push(format!("its sitemap {value} is not {sitemap}")),
                _ => {}
            }
        }
        if named != files.contains_key("sitemap.xml") {
            problems.push("names a sitemap there is not, or not the one there is".to_owned());
        }
        problems
    }
}

/// Whether a stylesheet or a script names a file by an address that is not led
/// to the asset's own (see [`assets::version`]).
fn elsewhere(text: &str) -> bool {
    let quote = ['"', '\''];
    let urls = text.split("url(").skip(1);
    let urls = urls.map(|url| url.trim_start().trim_start_matches(quote));
    // A string, after the code that loads what it names. Code that follows a
    // string begins with neither a letter, a digit, a `/`, nor a `.`.
    let loads = [" from", "}from", "import", "fetch", "URL"];
    let begins = |c: char| c.is_alphanumeric() || c == '/' || c == '.';
    let pieces: Vec<&str> = text.split(quote).collect();
    let loaded = pieces.windows(2).filter(|two| {
        let code = two[0].trim_end().trim_end_matches('(').trim_end();
        loads.iter().any(|loads| code.ends_with(loads)) && two[1].starts_with(begins)
    });
    let mut named = loaded.map(|two| two[1]).chain(urls);
    named.any(|name| !name.starts_with("/assets/") && !name.starts_with('#'))
}

/// The file of the output that an address of the site leads to.
fn leads<'a>(files: &'a Files, address: &str) -> Option<&'a str> {
    let path = address.split(['#', '?']).next()?.strip_prefix('/')?;
    let names = if path.is_empty() || path.ends_with('/') {
        ["index.html", "resources.json"]
            .map(|file| format!("{path}{file}"))
            .to_vec()
    } else {
        vec![path.to_owned()]
    };
    let held = names.iter().find_map(|name| files.get_key_value(name));
    held.map(|(file, _)| file.as_str())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const HEAD: &str = r#"<h1>t</h1><meta property="og:image" content="https://e.org/card.png">"#;

    /// The problems of a whole site with these files added or changed.
    fn problems(changed: &[(&str, &str)]) -> Vec<String> {
        let dir = tempfile::tempdir().unwrap();
        let page = format!(
            r##"{HEAD}<link rel="canonical" href="https://e.org/"><script src="https://cdn.example/x.js"></script><h2 id="a"></h2><a href="/b/#b">b</a><a href="#a">a</a><canvas data-face="/faces/f/"></canvas><audio src="/audio/a.mp3"></audio>"##
        );
        let whole = [
            ("index.html", page.as_str()),
            (
                "index.md",
                "[The audio](/audio/a.mp3) [b](/b/index.md#b) [f](/faces/f/)",
            ),
            ("b/index.html", &format!(r#"{HEAD}<h2 id="b"></h2>"#)),
            ("b/index.md", "b"),
            (
                "first-turn/index.html",
                &format!(r#"{HEAD}<a href="https://shop.example/buy">"#),
            ),
            ("first-turn/index.md", "[buy](<https://shop.example/buy>)"),
            ("faces/f/resources.json", "{}"),
            (
                "s.js",
                "let a = of(\"from\", \"to import\"); a[\"now\"].json?.title ?? \"None\"",
            ),
            ("card.png", ""),
            ("llms.txt", "- [b](https://e.org/b/index.md)"),
            (
                "robots.txt",
                "User-agent: *\nDisallow: # nothing\nSitemap: https://e.org/sitemap.xml\n",
            ),
            ("sitemap.xml", ""),
        ];
        for (rel, text) in whole.iter().chain(changed) {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let output = Output {
            root: dir.path(),
            origin: "https://e.org",
            cards: true,
            hosted: &["/audio"],
            checkout: Some(&url::Url::parse("https://shop.example/buy").unwrap()),
        };
        output.check().err().unwrap_or_default()
    }

    #[test]
    fn a_whole_site_passes_and_each_fault_is_named() {
        assert_eq!(problems(&[]), [""; 0]);
        let heavy = "x".repeat(CARD_BYTES as usize + 1);
        let page = |more: &str| format!("{HEAD}{more}");
        let named = "it names a file otherwise than as /assets/…";
        let stray = "a checkout link belongs on /first-turn/ alone";
        for (file, text, problem) in [
            (
                "x.html",
                page(r#"<a href="/no/">"#),
                "/no/ does not resolve",
            ),
            (
                "x.html",
                page(r#"<a href="https://e.org/no">"#),
                "/no does not resolve",
            ),
            (
                "x.html",
                page(r#"<a href="/b/#no">"#),
                "/b/#no finds no anchor no",
            ),
            (
                "x.html",
                page(r#"<audio src="/audio-old/a.mp3">"#),
                "/audio-old/a.mp3 does not resolve",
            ),
            (
                "x.html",
                page(r#"<a id="i"></a><a id="i">"#),
                "the id \"i\" is empty, or another's",
            ),
            (
                "x.html",
                page("<h1>u</h1>"),
                "2 level-1 headings; a page has exactly one",
            ),
            // The same place by another scheme, a query, a dot after its host,
            // or a slash after its path.
            (
                "x.html",
                page(r#"<a href="http://shop.example./buy/?from=c">"#),
                stray,
            ),
            ("x.html", "<h1>t</h1>".to_owned(), "names no card"),
            (
                "x.html",
                HEAD.replace("card.png", "no.png"),
                "its card https://e.org/no.png does not exist",
            ),
            (
                "x.html",
                HEAD.replace("e.org", "x.org"),
                "its card https://x.org/card.png is not under https://e.org",
            ),
            (
                "x.md",
                "<https://shop.example/buy?from=x>".to_owned(),
                stray,
            ),
            (
                "x.md",
                "[b](/b/)".to_owned(),
                "links to /b/, whose twin is /b/index.md",
            ),
            (
                "x.md",
                "[x][1]\n\n[1]: /no/".to_owned(),
                "/no/ does not resolve",
            ),
            ("x.css", "@import '/y.css';".to_owned(), named),
            ("x.css", "a { src: url('y.woff2') }".to_owned(), named),
            ("x.js", "import {y} from './y,z.js';".to_owned(), named),
            ("x.js", "import (\"y.json?v=a b\")".to_owned(), named),
            (
                "x.html",
                page(r#"<a HREF="/no/">"#),
                "/no/ does not resolve",
            ),
        ] {
            assert_eq!(
                problems(&[(file, &text)]),
                [format!("{file}: {problem}")],
                "{text}"
            );
        }
        assert!(problems(&[("card.png", &heavy)])[0].contains("300001 bytes, over the 300000"));
        let robots = "User-agent: *\nDisallow: /private/\nSitemap: https://e.org/other.xml\n";
        assert_eq!(problems(&[("robots.txt", robots)]).len(), 3);
    }
}
