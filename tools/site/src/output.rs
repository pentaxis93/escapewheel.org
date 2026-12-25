//! The check of the rendered output, run at the end of `site render`: every
//! internal link resolves, every page's card exists, every page has one
//! title and gives no id to two elements, a Markdown twin links to a page's
//! twin where the page has one, an offer's checkout is linked from that
//! offer's page and twin alone, and `robots.txt` names the sitemap and keeps
//! no crawler out.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::{check, markdown, source};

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

/// The most a card may weigh: a feed on a phone loads a heavier one
/// slowly, and shows an empty box meanwhile. The operator's guidelines for
/// share cards set it.
pub const CARD_BYTES: usize = 300 * 1000;

/// Whether the site path `url` is under a path the host serves.
fn hosted(url: &str, hosted_paths: &[&str]) -> bool {
    let path = url.split(['#', '?']).next().unwrap_or("");
    hosted_paths.iter().any(|&parent| {
        path.strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with('/'))
    })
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
/// any of `hosted_paths` is the host's to serve.
///
/// # Errors
///
/// Each problem, naming the file.
pub fn check(
    out: &Path,
    origin: &str,
    cards: bool,
    hosted_paths: &[&str],
) -> Result<(), Vec<String>> {
    check_with_offers(out, origin, cards, hosted_paths, &[])
}

/// What `link`, found in the file `rel`, is refused as: an offer's checkout
/// anywhere but that offer's own page and twin.
fn misplaced<'a>(
    rel: &'a str,
    link: &'a str,
    checkouts: &'a [(&url::Url, &str)],
) -> impl Iterator<Item = String> + 'a {
    checkouts
        .iter()
        .filter(move |(checkout, page)| {
            check::same_destination(link, checkout)
                && rel != format!("{page}/index.html")
                && rel != format!("{page}/index.md")
        })
        .map(move |(_, page)| format!("{rel}: a checkout link belongs on /{page}/ alone"))
}

/// [`check`], and each checkout linked from its own offer's page and twin
/// alone, in HTML and in Markdown. A checkout is given with the folder its
/// offer's page is written to.
pub(crate) fn check_with_offers(
    out: &Path,
    origin: &str,
    cards: bool,
    hosted_paths: &[&str],
    checkouts: &[(&url::Url, &str)],
) -> Result<(), Vec<String>> {
    let hosted = |url: &str| hosted(url, hosted_paths);
    let mut all = Vec::new();
    files(out, out, &mut all).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    if out.join("course").exists() {
        problems.push("course: this path is reserved for the separate course origin".to_owned());
    }
    // A destination two offers share would be confined to neither.
    for (i, (checkout, page)) in checkouts.iter().enumerate() {
        if checkouts[i + 1..]
            .iter()
            .any(|(other, at)| at != page && check::same_destination(other.as_str(), checkout))
        {
            problems.push(format!("{checkout}: two offers share this checkout"));
        }
    }
    for rel in &all {
        let path = out.join(rel);
        if rel.ends_with(".html") {
            let Ok(html) = fs::read_to_string(&path) else {
                problems.push(format!("{rel}: not UTF-8"));
                continue;
            };
            let mut card = false;
            let mut titles = 0;
            let mut ids = HashSet::new();
            for tag in tags(&html) {
                if tag.name == "h1" {
                    titles += 1;
                }
                match tag.get("id") {
                    Some(id) if !ids.insert(id.to_owned()) => {
                        problems.push(format!("{rel}: two elements have the id {id}"));
                    }
                    _ => {}
                }
                for (key, value) in &tag.attrs {
                    if key == "href" {
                        problems.extend(misplaced(rel, value, checkouts));
                    }
                    let value = value.strip_prefix(origin).unwrap_or(value);
                    let internal = value.starts_with('/') && !value.starts_with("//");
                    match key.as_str() {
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
            // Read as Markdown, so that an autolink and a reference are
            // seen as an inline link is.
            for link in markdown::links(&text) {
                problems.extend(misplaced(rel, &link, checkouts));
            }
            for part in text.split("](").skip(1) {
                // A link's title stands after its address.
                let url = part.split(')').next().unwrap_or("");
                let url = url.split_whitespace().next().unwrap_or("");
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
            // A quoted import can bypass the asset rewriter's url() handling.
            let css = fs::read_to_string(&path).unwrap_or_default();
            if css.contains("@import") {
                problems.push(format!("{rel}: @import is not allowed"));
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
    fn a_checkout_stands_on_its_offers_page_and_twin_alone() {
        let buy = url::Url::parse("https://shop.example/buy").unwrap();
        let join = url::Url::parse("https://shop.example/join").unwrap();
        let checkouts = [(&buy, "a"), (&join, "b")];
        let own = format!(r#"{CARD}<a href="https://shop.example/buy">buy</a>"#);
        // The same place by another scheme, a query, a slash after its path
        // or a dot after its host; another path is another place.
        let strays = format!(
            r#"{CARD}<a href="http://shop.example/buy?from=c">q</a><a href="https://shop.example./buy/">d</a><a href="https://shop.example/other">o</a>"#
        );
        let dir = site(&[
            ("a/index.html", &own),
            (
                "a/index.md",
                "[buy](<https://shop.example/buy>) <https://shop.example/join>\n",
            ),
            ("c.html", &strays),
        ]);
        let found =
            check_with_offers(dir.path(), "https://e.org", false, &[], &checkouts).unwrap_err();
        let stray = "c.html: a checkout link belongs on /a/ alone";
        assert_eq!(
            found.iter().filter(|p| *p == stray).count(),
            2,
            "{found:#?}"
        );
        assert!(
            found.contains(&"a/index.md: a checkout link belongs on /b/ alone".to_owned()),
            "{found:#?}"
        );
        assert_eq!(found.len(), 3, "{found:#?}");
    }

    #[test]
    fn a_whole_site_passes() {
        let page = format!(
            r#"{CARD}<link rel="canonical" href="https://e.org/"><link rel="stylesheet" href="/s.css"><link rel="stylesheet" href="https://fonts.example/f.css"><script src="https://cdn.example/x.js"></script><script type="module" src="/f.js"></script><a href="/b/">b</a><a href="https://elsewhere.org/">out</a><canvas data-face="/faces/f/"></canvas>"#
        );
        let dir = site(&[
            ("index.html", &page),
            ("b/index.html", CARD),
            ("s.css", "a{background:url(https://x.example/i.png)}"),
            ("f.js", r#"import x from "https://x.example/m.js";"#),
            ("card.png", ""),
            ("faces/f/resources.json", "{}"),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", true, &["/audio"]),
            Ok(())
        );
    }

    #[test]
    fn names_each_problem() {
        let page = r#"<h1>t</h1><meta property="og:image" content="https://e.org/missing.png"><a href="/nowhere/">x</a>"#;
        let dir = site(&[
            ("index.html", page),
            ("b.html", "<h1>no card</h1>"),
            ("s.css", r#"@import "base.css";"#),
        ]);
        let mut found = check(dir.path(), "https://e.org", true, &["/audio"]).unwrap_err();
        found.sort();
        assert_eq!(
            found,
            [
                "b.html: names no card",
                "index.html: /nowhere/ does not resolve",
                "index.html: its card https://e.org/missing.png does not exist",
                "s.css: @import is not allowed",
            ]
        );
    }

    #[test]
    fn a_card_over_300_kb_is_too_heavy_for_a_feed() {
        let heavy = "x".repeat(CARD_BYTES + 1);
        let dir = site(&[("index.html", CARD), ("card.png", &heavy)]);
        assert_eq!(
            check(dir.path(), "https://e.org", true, &["/audio"]),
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
            check(dir.path(), "https://e.org", false, &["/audio"]),
            Err(vec!["llms.txt: /b/index.md does not resolve".to_owned()])
        );
    }

    #[test]
    fn robots_txt_names_the_sitemap_and_shuts_no_crawler_out() {
        const ROBOTS: &str = "User-agent: *\nAllow: /\n\nSitemap: https://e.org/sitemap.xml\n";
        let whole = site(&[("sitemap.xml", "<urlset/>"), ("robots.txt", ROBOTS)]);
        assert_eq!(
            check(whole.path(), "https://e.org", false, &["/audio"]),
            Ok(())
        );

        let unnamed = site(&[("sitemap.xml", "<urlset/>")]);
        assert_eq!(
            check(unnamed.path(), "https://e.org", false, &["/audio"]),
            Err(vec!["sitemap.xml: robots.txt does not name it".to_owned()])
        );

        let astray = site(&[(
            "robots.txt",
            "user-agent: *\nDisallow:\nDisallow: /entries/ # none\nsitemap: https://e.org/gone.xml\nSitemap: https://elsewhere.org/sitemap.xml\n",
        )]);
        assert_eq!(
            check(astray.path(), "https://e.org", false, &["/audio"]),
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
            check(dir.path(), "https://e.org", false, &["/audio"]),
            Err(vec!["index.html: /g/#gone finds no anchor gone".to_owned()])
        );
    }

    #[test]
    fn an_id_stands_once_on_a_page() {
        let one = format!(r#"{CARD}<h2 id="x">a</h2>"#);
        let two = format!(r#"{CARD}<h2 id="x">a</h2><p id="x">b</p>"#);
        let dir = site(&[("index.html", &one), ("b/index.html", &two)]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, &["/audio"]),
            Err(vec!["b/index.html: two elements have the id x".to_owned()])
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
            check(dir.path(), "https://e.org", false, &["/audio"]),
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
                "[m](/method/) [g](/method/#x) [t](/method/index.md \"Titled\") [f](/faces/f/) [h](/)",
            ),
            ("index.html", CARD),
            ("method/index.html", CARD),
            ("method/index.md", "# m"),
            ("faces/f/resources.json", "{}"),
        ]);
        assert_eq!(
            check(dir.path(), "https://e.org", false, &["/audio"]),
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
        assert_eq!(
            check(dir.path(), "https://e.org", false, &["/audio"]),
            Ok(())
        );
        assert!(check(dir.path(), "https://e.org", true, &["/audio"]).is_err());
    }

    #[test]
    fn the_output_check_leaves_the_counts_path_to_the_host() {
        let page = format!(
            r#"{CARD}<a href="/hosted/counts/index.md">Counts</a><audio src="/audio/a.mp3"></audio>"#
        );
        let dir = site(&[
            ("index.html", &page),
            ("index.md", "[Counts as text](/hosted/counts/index.md)"),
            (
                "llms.txt",
                "- [Counts](https://e.org/hosted/counts/index.md)",
            ),
        ]);
        let hosted_paths = ["/audio", "/hosted/counts"];
        assert_eq!(
            check(dir.path(), "https://e.org", false, &hosted_paths),
            Ok(())
        );

        fs::write(
            dir.path().join("index.html"),
            format!(r#"{page}<a href="/hosted/counts-old/index.md">Old counts</a>"#),
        )
        .unwrap();
        assert_eq!(
            check(dir.path(), "https://e.org", false, &hosted_paths),
            Err(vec![
                "index.html: /hosted/counts-old/index.md does not resolve".to_owned()
            ])
        );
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
        assert_eq!(
            check(dir.path(), "https://e.org", false, &["/audio"]),
            Ok(())
        );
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
        let found = check(astray.path(), "https://e.org", false, &["/audio"]).unwrap_err();
        assert_eq!(
            found,
            [
                "index.html: /songs/abc.mp3 does not resolve",
                "index.md: /songs/abc.mp3 does not resolve",
            ]
        );
    }
}
