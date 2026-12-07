//! The check of the rendered output, run at the end of `site render`: every
//! internal link resolves, nothing is fetched from another host, every
//! page's card exists, every page has one title, a Markdown twin links to a
//! page's twin where the page has one, and `robots.txt` names the sitemap
//! and keeps no crawler out.

use std::fs;
use std::path::Path;

use crate::source;

/// One tag's name and attributes.
struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
}

impl Tag {
    fn get(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The start tags of an HTML document, with entities in attribute values
/// left as written (`&amp;` stays), which the links here never need.
fn tags(html: &str) -> Vec<Tag> {
    let bytes = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = html[i..].find('<') {
        i += at + 1;
        if html[i..].starts_with("!--") {
            i = html[i..].find("-->").map_or(html.len(), |e| i + e + 3);
            continue;
        }
        let name_end = html[i..]
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .map_or(html.len(), |e| i + e);
        let name = html[i..name_end].to_ascii_lowercase();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
            continue;
        }
        let mut j = name_end;
        let mut attrs = Vec::new();
        loop {
            while let Some(c) = html[j..].chars().next().filter(|c| c.is_whitespace()) {
                j += c.len_utf8();
            }
            if j >= bytes.len() || bytes[j] == b'>' || bytes[j] == b'/' {
                break;
            }
            let key_end = html[j..]
                .find(|c: char| c.is_whitespace() || c == '=' || c == '>')
                .map_or(html.len(), |e| j + e);
            let key = html[j..key_end].to_ascii_lowercase();
            j = key_end;
            let mut value = String::new();
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                let quote = bytes.get(j).copied();
                if quote == Some(b'"') || quote == Some(b'\'') {
                    let q = quote.unwrap_or(b'"') as char;
                    let end = html[j + 1..].find(q).map_or(html.len(), |e| j + 1 + e);
                    value = html[j + 1..end].to_owned();
                    j = (end + 1).min(html.len());
                } else {
                    let end = html[j..]
                        .find(|c: char| c.is_whitespace() || c == '>')
                        .map_or(html.len(), |e| j + e);
                    value = html[j..end].to_owned();
                    j = end;
                }
            }
            attrs.push((key, value));
        }
        out.push(Tag { name, attrs });
        i = j.min(html.len());
    }
    out
}

fn external(url: &str) -> bool {
    url.starts_with("http:") || url.starts_with("https:") || url.starts_with("//")
}

/// The most a card may weigh: a feed on a phone loads a heavier one
/// slowly, and shows an empty box meanwhile. The operator's guidelines for
/// share cards set it.
pub const CARD_BYTES: usize = 300 * 1000;

/// Whether the site path `url` is under `audio`, the path the host serves
/// and the render writes nothing under, so that no file of `out` is to be
/// found there.
fn hosted(url: &str, audio: &str) -> bool {
    let path = url.split(['#', '?']).next().unwrap_or("");
    path.strip_prefix(audio)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether the site path `url` (from `/`) names a file in `out`.
fn resolves(out: &Path, url: &str) -> bool {
    let path = url.split(['#', '?']).next().unwrap_or("");
    let rel = path.trim_start_matches('/');
    if rel.contains("..") {
        return false;
    }
    let target = out.join(rel);
    if path.ends_with('/') || rel.is_empty() {
        target.join("index.html").is_file() || target.join("resources.json").is_file()
    } else {
        target.is_file()
    }
}

fn files(dir: &Path, base: &Path, found: &mut Vec<String>) -> Result<(), String> {
    for (_, path) in source::listing(dir)? {
        if path.is_dir() {
            files(&path, base, found)?;
        } else if let Ok(rel) = path.strip_prefix(base) {
            found.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Whether the site path `url`'s fragment, if it has one, names an anchor in
/// the page it leads to.
fn anchored(out: &Path, url: &str) -> bool {
    let Some((path, fragment)) = url.split_once('#') else {
        return true;
    };
    if fragment.is_empty() {
        return true;
    }
    let rel = path.trim_start_matches('/');
    let file = if path.ends_with('/') || rel.is_empty() {
        out.join(rel).join("index.html")
    } else {
        out.join(rel)
    };
    match fs::read_to_string(file) {
        Ok(html) => tags(&html).iter().any(|t| t.get("id") == Some(fragment)),
        Err(_) => true,
    }
}

/// The twin of the page the site path `url` names, as `/method/index.md`,
/// when the page has one.
fn twin(out: &Path, url: &str) -> Option<String> {
    let path = url.split(['#', '?']).next().unwrap_or("");
    let rel = path.trim_start_matches('/');
    (path.ends_with('/') && !rel.contains("..") && out.join(rel).join("index.md").is_file())
        .then(|| format!("{path}index.md"))
}

/// The lines of a `robots.txt`, each as its field's name in lower case and
/// its value, without comments.
fn robots(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.split('#').next()?.split_once(':'))
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect()
}

/// Every problem in the output at `out`. `cards` says whether each page's
/// card must exist, as it must in a render for publishing. An address under
/// `audio` is the host's to serve, so no file of `out` need hold it.
///
/// # Errors
///
/// Each problem, naming the file.
pub fn check(out: &Path, origin: &str, cards: bool, audio: &str) -> Result<(), Vec<String>> {
    let hosted = |url: &str| hosted(url, audio);
    let mut all = Vec::new();
    files(out, out, &mut all).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    for rel in &all {
        let path = out.join(rel);
        if rel.ends_with(".html") {
            let Ok(html) = fs::read_to_string(&path) else {
                problems.push(format!("{rel}: not UTF-8"));
                continue;
            };
            let mut card = false;
            let mut titles = 0;
            for tag in tags(&html) {
                if tag.name == "h1" {
                    titles += 1;
                }
                for (key, value) in &tag.attrs {
                    let internal = value.starts_with('/') && !value.starts_with("//");
                    match key.as_str() {
                        "src" if external(value) => problems.push(format!(
                            "{rel}: <{}> fetches {value} from another host",
                            tag.name
                        )),
                        "href"
                            if tag.name == "link"
                                && external(value)
                                && !matches!(tag.get("rel"), Some("canonical" | "alternate")) =>
                        {
                            problems
                                .push(format!("{rel}: <link> fetches {value} from another host"));
                        }
                        "src" | "href" | "data-face"
                            if internal && !hosted(value) && !resolves(out, value) =>
                        {
                            problems.push(format!("{rel}: {value} does not resolve"));
                        }
                        "href" if internal && !anchored(out, value) => {
                            let fragment = value.split_once('#').map_or("", |(_, f)| f);
                            problems.push(format!("{rel}: {value} finds no anchor {fragment}"));
                        }
                        _ => {}
                    }
                }
                if tag.name == "meta" && tag.get("property") == Some("og:image") {
                    let content = tag.get("content").unwrap_or("");
                    card = true;
                    match content.strip_prefix(origin) {
                        Some(path) if cards && resolves(out, path) => {
                            let file = out.join(path.trim_start_matches('/'));
                            let bytes = fs::metadata(file).map_or(0, |m| m.len());
                            if bytes > CARD_BYTES as u64 {
                                problems.push(format!(
                                    "{rel}: its card {content} is {bytes} bytes, over the {CARD_BYTES} a feed loads quickly"
                                ));
                            }
                        }
                        Some(_) if !cards => {}
                        Some(_) => {
                            problems.push(format!("{rel}: its card {content} does not exist"))
                        }
                        None => problems
                            .push(format!("{rel}: its card {content} is not under {origin}")),
                    }
                }
            }
            if !card {
                problems.push(format!("{rel}: names no card"));
            }
            if titles != 1 {
                problems.push(format!(
                    "{rel}: {titles} level-1 headings; a page has exactly one"
                ));
            }
        } else if rel.ends_with(".md") || rel == "llms.txt" {
            let text = fs::read_to_string(&path).unwrap_or_default();
            for part in text.split("](").skip(1) {
                let url = part.split(')').next().unwrap_or("");
                let site = url.strip_prefix(origin).unwrap_or(url);
                if !site.starts_with('/') || site.starts_with("//") {
                    continue;
                }
                if hosted(site) {
                    continue;
                }
                if !resolves(out, site) {
                    problems.push(format!("{rel}: {site} does not resolve"));
                } else if let Some(twin) = twin(out, site) {
                    problems.push(format!("{rel}: links to {site}, whose twin is {twin}"));
                }
            }
        } else if rel == "robots.txt" {
            for (key, value) in robots(&fs::read_to_string(&path).unwrap_or_default()) {
                if key == "disallow" && !value.is_empty() {
                    problems.push(format!("{rel}: keeps crawlers out of {value}"));
                } else if key == "sitemap" {
                    match value.strip_prefix(origin) {
                        Some(site) if resolves(out, site) => {}
                        Some(_) => {
                            problems.push(format!("{rel}: its sitemap {value} does not exist"));
                        }
                        None => problems
                            .push(format!("{rel}: its sitemap {value} is not under {origin}")),
                    }
                }
            }
        } else if rel == "sitemap.xml" {
            let robots = robots(&fs::read_to_string(out.join("robots.txt")).unwrap_or_default());
            let named = format!("{origin}/{rel}");
            if !robots.contains(&("sitemap".to_owned(), named)) {
                problems.push(format!("{rel}: robots.txt does not name it"));
            }
        } else if rel.ends_with(".css") {
            let css = fs::read_to_string(&path).unwrap_or_default();
            for part in css.split("url(").skip(1) {
                let url = part.trim_start_matches(['"', '\'']);
                if external(url) {
                    problems.push(format!("{rel}: fetches from another host"));
                }
            }
            if css.contains("@import") {
                problems.push(format!("{rel}: @import is not allowed"));
            }
        } else if rel.ends_with(".js") && !rel.starts_with("assets/wff_web-") {
            let js = fs::read_to_string(&path).unwrap_or_default();
            for needle in [
                "from \"http",
                "from 'http",
                "import(\"http",
                "fetch(\"http",
                "fetch('http",
            ] {
                if js.contains(needle) {
                    problems.push(format!("{rel}: fetches from another host"));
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
    use super::*;

    #[test]
    fn a_no_break_space_between_attributes_ends() {
        let t = tags("<a href=/x\u{a0}class=y>x</a>");
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].get("href"), Some("/x"));
        assert_eq!(t[0].get("class"), Some("y"));
        let t = tags("<a \u{a0} href=\"/x\">x</a>");
        assert_eq!(t[0].get("href"), Some("/x"));
    }

    #[test]
    fn reads_tags_and_attributes() {
        let t =
            tags(r#"<!-- <a href="x"> --><a class=x href="/a/">x</a><img src='/b.png' alt><br/>"#);
        assert_eq!(t.len(), 3);
        assert_eq!(t[0].name, "a");
        assert_eq!(t[0].get("href"), Some("/a/"));
        assert_eq!(t[0].get("class"), Some("x"));
        assert_eq!(t[1].get("src"), Some("/b.png"));
        assert_eq!(t[1].get("alt"), Some(""));
        assert_eq!(t[2].name, "br");
    }

    fn site(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let p = dir.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        dir
    }

    const CARD: &str = r#"<meta property="og:image" content="https://e.org/card.png"><h1>t</h1>"#;

    #[test]
    fn a_whole_site_passes() {
        let page = format!(
            r#"{CARD}<link rel="canonical" href="https://e.org/"><link rel="stylesheet" href="/s.css"><a href="/b/">b</a><a href="https://elsewhere.org/">out</a><canvas data-face="/faces/f/"></canvas>"#
        );
        let dir = site(&[
            ("index.html", &page),
            ("b/index.html", CARD),
            ("s.css", "a{}"),
            ("card.png", ""),
            ("faces/f/resources.json", "{}"),
        ]);
        assert_eq!(check(dir.path(), "https://e.org", true, "/audio"), Ok(()));
    }

    #[test]
    fn names_each_problem() {
        let page = r#"<h1>t</h1><meta property="og:image" content="https://e.org/missing.png"><script src="https://cdn.example/x.js"></script><link rel="stylesheet" href="https://fonts.example/f.css"><a href="/nowhere/">x</a>"#;
        let dir = site(&[
            ("index.html", page),
            ("b.html", "<h1>no card</h1>"),
            ("s.css", "a{background:url(https://x.example/i.png)}"),
            ("f.js", "import x from \"https://x.example/m.js\";"),
        ]);
        let mut found = check(dir.path(), "https://e.org", true, "/audio").unwrap_err();
        found.sort();
        assert_eq!(
            found,
            [
                "b.html: names no card",
                "f.js: fetches from another host",
                "index.html: /nowhere/ does not resolve",
                "index.html: <link> fetches https://fonts.example/f.css from another host",
                "index.html: <script> fetches https://cdn.example/x.js from another host",
                "index.html: its card https://e.org/missing.png does not exist",
                "s.css: fetches from another host",
            ]
        );
    }

    #[test]
    fn a_card_over_300_kb_is_too_heavy_for_a_feed() {
        let heavy = "x".repeat(CARD_BYTES + 1);
        let dir = site(&[("index.html", CARD), ("card.png", &heavy)]);
        assert_eq!(
            check(dir.path(), "https://e.org", true, "/audio"),
            Err(vec![format!(
                "index.html: its card https://e.org/card.png is {} bytes, over the {CARD_BYTES} a feed loads quickly",
                CARD_BYTES + 1
            )])
        );
    }

    #[test]
    fn the_twins_and_llms_txt_link_only_to_what_exists() {
        let dir = site(&[
            ("index.md", "[a](/a/index.md) [out](https://elsewhere.org/)"),
            ("a/index.md", "[home](/index.md)"),
            (
                "llms.txt",
                "# e\n\n- [A](https://e.org/a/index.md)\n- [B](https://e.org/b/index.md)\n",
            ),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, "/audio"),
            Err(vec!["llms.txt: /b/index.md does not resolve".to_owned()])
        );
    }

    #[test]
    fn robots_txt_names_the_sitemap_and_shuts_no_crawler_out() {
        const ROBOTS: &str = "User-agent: *\nAllow: /\n\nSitemap: https://e.org/sitemap.xml\n";
        let whole = site(&[("sitemap.xml", "<urlset/>"), ("robots.txt", ROBOTS)]);
        assert_eq!(
            check(whole.path(), "https://e.org", false, "/audio"),
            Ok(())
        );

        let unnamed = site(&[("sitemap.xml", "<urlset/>")]);
        assert_eq!(
            check(unnamed.path(), "https://e.org", false, "/audio"),
            Err(vec!["sitemap.xml: robots.txt does not name it".to_owned()])
        );

        let astray = site(&[(
            "robots.txt",
            "user-agent: *\nDisallow:\nDisallow: /entries/ # none\nsitemap: https://e.org/gone.xml\nSitemap: https://elsewhere.org/sitemap.xml\n",
        )]);
        assert_eq!(
            check(astray.path(), "https://e.org", false, "/audio"),
            Err(vec![
                "robots.txt: keeps crawlers out of /entries/".to_owned(),
                "robots.txt: its sitemap https://e.org/gone.xml does not exist".to_owned(),
                "robots.txt: its sitemap https://elsewhere.org/sitemap.xml is not under https://e.org"
                    .to_owned(),
            ])
        );
    }

    #[test]
    fn a_links_fragment_finds_its_anchor() {
        let page = format!(r#"{CARD}<a href="/g/#here">ok</a><a href="/g/#gone">x</a>"#);
        let dir = site(&[
            ("index.html", &page),
            ("g/index.html", &format!("{CARD}<dt id=\"here\">h</dt>")),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, "/audio"),
            Err(vec!["index.html: /g/#gone finds no anchor gone".to_owned()])
        );
    }

    #[test]
    fn a_page_has_one_title() {
        let card = r#"<meta property="og:image" content="https://e.org/card.png">"#;
        let dir = site(&[
            ("index.html", &format!("{card}<h2>none</h2>")),
            ("b/index.html", &format!("{card}<h1>one</h1><h1>two</h1>")),
            ("c/index.html", CARD),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, "/audio"),
            Err(vec![
                "b/index.html: 2 level-1 headings; a page has exactly one".to_owned(),
                "index.html: 0 level-1 headings; a page has exactly one".to_owned(),
            ])
        );
    }

    #[test]
    fn a_twin_links_to_a_pages_twin_where_it_has_one() {
        let dir = site(&[
            (
                "index.md",
                "[m](/method/) [g](/method/#x) [t](/method/index.md) [f](/faces/f/) [h](/)",
            ),
            ("index.html", CARD),
            ("method/index.html", CARD),
            ("method/index.md", "# m"),
            ("faces/f/resources.json", "{}"),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, "/audio"),
            Err(vec![
                "index.md: links to /method/, whose twin is /method/index.md".to_owned(),
                "index.md: links to /method/#x, whose twin is /method/index.md".to_owned(),
                "index.md: links to /, whose twin is /index.md".to_owned(),
            ])
        );
    }

    #[test]
    fn a_preview_needs_no_card_files() {
        let dir = site(&[(
            "index.html",
            r#"<h1>t</h1><meta property="og:image" content="https://e.org/card.png">"#,
        )]);
        assert_eq!(check(dir.path(), "https://e.org", false, "/audio"), Ok(()));
        assert!(check(dir.path(), "https://e.org", true, "/audio").is_err());
    }

    #[test]
    fn the_output_check_leaves_the_audio_path_to_the_host() {
        let page = format!(
            r#"{CARD}<audio controls src="/audio/abc.mp3"></audio><a href="/audio/abc.mp3">x</a>"#
        );
        let dir = site(&[
            ("index.html", &page),
            ("index.md", "[The audio, as MP3](/audio/abc.mp3)"),
            ("card.png", ""),
        ]);
        assert_eq!(check(dir.path(), "https://e.org", false, "/audio"), Ok(()));
        // Only the audio path is the host's: any other address that does
        // not resolve is still refused.
        let astray = site(&[
            (
                "index.html",
                &format!(
                    r#"{CARD}<audio src="/audio/abc.mp3"></audio><audio src="/songs/abc.mp3"></audio>"#
                ),
            ),
            ("index.md", "[a](/songs/abc.mp3)"),
        ]);
        let found = check(astray.path(), "https://e.org", false, "/audio").unwrap_err();
        assert_eq!(
            found,
            [
                "index.html: /songs/abc.mp3 does not resolve",
                "index.md: /songs/abc.mp3 does not resolve",
            ]
        );
    }
}
