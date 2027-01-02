//! An address once given holds: what a rendering would lose of a publication.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;

use crate::assets::files;
use crate::html::tags;
use crate::redirects::{FILE, Withdrawn};

fn read(file: &Path) -> Result<String, String> {
    fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))
}

/// The bookmarks an address of the site at `site` can be given with, or `None`
/// where it leads to no page. An address that leads on passes a bookmark to
/// the page it ends on where each page on the way runs `redirect.js`.
fn bookmarks(site: &Path, address: &str) -> Result<Option<HashSet<String>>, String> {
    let mut address = address.to_owned();
    let mut passed = true;
    for _ in 0..4 {
        let mut file = site.join(address.trim_start_matches('/'));
        if address.ends_with('/') {
            file.push("index.html");
        }
        if !file.is_file() {
            return Ok(None);
        }
        let html = read(&file)?;
        let (head, text) = html.split_once("<main").unwrap_or((&html, ""));
        let head: Vec<_> = tags(head).collect();
        let refresh = head
            .iter()
            .find(|tag| tag.get("http-equiv") == Some("refresh"));
        let Some((_, to)) = refresh.and_then(|tag| tag.get("content")?.split_once("url=")) else {
            let text = text.split("</main>").next().filter(|_| passed);
            let tags = tags(text.unwrap_or_default());
            let ids = tags.filter_map(|tag| tag.get("id").map(str::to_owned));
            return Ok(Some(ids.collect()));
        };
        passed &= head
            .iter()
            .any(|tag| tag.get("src").is_some_and(|src| src.contains("/redirect-")));
        address = to.split('#').next().unwrap_or_default().to_owned();
    }
    Ok(None)
}

/// The `id` of every item of a feed.
fn items(feed: &Path) -> Result<BTreeSet<String>, String> {
    let text = read(feed)?;
    let feed = roxmltree::Document::parse(&text).map_err(|e| format!("{}: {e}", feed.display()))?;
    let root = feed.root_element();
    let entries = root.children().filter(|node| node.has_tag_name("entry"));
    let ids = entries.filter_map(|entry| {
        let id = entry.children().find(|node| node.has_tag_name("id"))?;
        id.text().map(str::to_owned)
    });
    Ok(ids.collect())
}

/// Each address of the publication at `old` that the rendering at `new` loses:
/// a page's, a twin's or a feed's, a bookmark's in a page's text, and a feed
/// item's `id`.
fn lost(old: &Path, new: &Path) -> Result<BTreeSet<String>, String> {
    let mut lost = BTreeSet::new();
    for file in files(old)? {
        let mut address = format!("/{file}");
        if address.ends_with("/index.html") {
            address.truncate(address.len() - "index.html".len());
        }
        let feed = file.ends_with("feed.xml");
        if file.ends_with(".html") {
            let Some(was) = bookmarks(old, &address)? else {
                continue;
            };
            match bookmarks(new, &address)? {
                Some(now) => lost.extend(was.difference(&now).map(|id| format!("{address}#{id}"))),
                None => _ = lost.insert(address),
            }
        } else if (feed || file.ends_with(".md")) && !new.join(&file).is_file() {
            lost.insert(address);
        } else if feed {
            lost.extend(&items(&old.join(&file))? - &items(&new.join(&file))?);
        }
    }
    Ok(lost)
}

/// Checks that the rendering at `new` keeps the addresses of the publication at
/// `old` that are not withdrawn.
pub(crate) fn check(old: &Path, new: &Path, withdrawn: &[Withdrawn]) -> Result<(), Vec<String>> {
    let mut lost = lost(old, new).map_err(|e| vec![e])?;
    for gone in withdrawn {
        lost.remove(&gone.address);
    }
    if lost.is_empty() {
        return Ok(());
    }
    let lost = lost
        .iter()
        .map(|address| format!("{address}: published, and lost by this rendering"));
    let last = format!("restore, redirect, or withdraw each address in {FILE}");
    Err(lost.chain([last]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str =
        r#"<nav id="menu"></nav><main id="main"><h2 id="one">1</h2><h2 id="two">2</h2></main>"#;
    const SHORT: &str = r#"<nav id="nav"></nav><main><h2 id="one">1</h2></main>"#;
    const FEED: &str = "<feed><id>f</id><entry><id>tag:1</id></entry></feed>";

    fn leads(to: &str) -> String {
        format!(
            r#"<meta http-equiv="refresh" content="0; url={to}"><script src="/assets/redirect-0.js"></script>"#
        )
    }

    fn lost_of(old: &[(&str, &str)], new: &[(&str, &str)]) -> Vec<String> {
        let [old, new] = [old, new].map(|files| {
            let dir = tempfile::tempdir().unwrap();
            for (rel, text) in files {
                let path = dir.path().join(rel);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            dir
        });
        lost(old.path(), new.path()).unwrap().into_iter().collect()
    }

    #[test]
    fn a_page_a_twin_a_feed_and_an_item_are_addresses_and_an_asset_is_not() {
        let old = [
            ("a/index.html", PAGE),
            ("a/index.md", "a"),
            ("feed.xml", FEED),
            ("assets/x-0.js", ""),
        ];
        assert_eq!(lost_of(&old, &[]), ["/a/", "/a/index.md", "/feed.xml"]);
        let other = FEED.replace("tag:1", "tag:2");
        assert_eq!(lost_of(&old[2..3], &[("feed.xml", &other)]), ["tag:1"]);
    }

    #[test]
    fn a_bookmark_is_an_address_in_a_pages_text_alone() {
        let lost = lost_of(&[("a/index.html", PAGE)], &[("a/index.html", SHORT)]);
        assert_eq!(lost, ["/a/#two"]);
    }

    #[test]
    fn a_page_that_moves_takes_its_bookmarks_along_or_loses_them() {
        let (old, to) = ([("a/index.html", PAGE)], leads("/b/#one"));
        let moved = |page| lost_of(&old, &[("a/index.html", &to), ("b/index.html", page)]);
        assert!(moved(PAGE).is_empty());
        assert_eq!(moved(SHORT), ["/a/#two"]);
        let plain = to.replace("redirect-", "other-");
        let lost = lost_of(&old, &[("a/index.html", &plain), ("b/index.html", PAGE)]);
        assert_eq!(lost, ["/a/#one", "/a/#two"]);
        assert_eq!(lost_of(&old, &[("a/index.html", &leads("/a/"))]), ["/a/"]);
    }

    #[test]
    fn a_publication_that_cannot_be_read_is_no_answer() {
        let old = tempfile::tempdir().unwrap();
        fs::write(old.path().join("index.html"), b"\xff").unwrap();
        assert!(lost(old.path(), old.path()).is_err());
    }
}
