const ATOM: &str = "http://www.w3.org/2005/Atom";

#[derive(Debug)]
pub struct Live {
    /// The item's Atom ID, which names the song for good: in the ledger, and
    /// in the closing line of its video. An entry that moves keeps it.
    pub entry: String,
    /// Where the entry's Markdown twin is served today.
    pub twin: String,
    pub mp3: String,
    pub place: usize,
}

/// The live songs, oldest first; place counts every feed item from the oldest.
pub fn songs(feed: &str, origin: &str) -> Result<Vec<Live>, String> {
    let doc = roxmltree::Document::parse(feed).map_err(|_| "The feed is not valid XML.")?;
    let root = doc.root_element();
    if !root.has_tag_name((ATOM, "feed")) {
        return Err("The feed is not an Atom feed.".into());
    }
    let entries: Vec<_> = root
        .children()
        .filter(|node| node.has_tag_name((ATOM, "entry")))
        .collect();
    let mut songs = Vec::new();
    let prefix = format!("{}/", origin.trim_end_matches('/'));
    for (place, item) in entries.into_iter().rev().enumerate() {
        let Some(id) = item
            .children()
            .find(|node| node.has_tag_name((ATOM, "id")))
            .and_then(|node| node.text())
        else {
            continue;
        };
        if !id.starts_with(&prefix) {
            continue;
        }
        let Some(audio) = item.children().find(|node| {
            node.has_tag_name((ATOM, "link"))
                && node.attribute("rel") == Some("enclosure")
                && node.attribute("type") == Some("audio/mpeg")
        }) else {
            continue;
        };
        let hash = audio
            .attribute("href")
            .and_then(|href| href.rsplit('/').next())
            .and_then(|file| file.strip_suffix(".mp3"))
            .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or("The audio enclosure has no MP3 hash.")?;
        songs.push(Live {
            entry: id.into(),
            twin: twin(item, &prefix)?,
            mp3: hash.into(),
            place,
        });
    }
    Ok(songs)
}

/// The address in the item's one Markdown alternate, which must be an entry's
/// twin under `prefix`.
fn twin(item: roxmltree::Node, prefix: &str) -> Result<String, String> {
    let mut alternates = item.children().filter(|node| {
        node.has_tag_name((ATOM, "link"))
            && node.attribute("rel").unwrap_or("alternate") == "alternate"
            && node.attribute("type") == Some("text/markdown")
    });
    let (Some(alternate), None) = (alternates.next(), alternates.next()) else {
        return Err("A song's feed item does not have one Markdown alternate.".into());
    };
    alternate
        .attribute("href")
        .filter(|href| {
            href.strip_prefix(prefix)
                .and_then(|path| path.strip_prefix("entries/"))
                .and_then(|path| path.strip_suffix("/index.md"))
                .is_some_and(slug)
        })
        .map(str::to_owned)
        .ok_or_else(|| "A song's Markdown alternate is not an entry's twin on the site.".into())
}

/// Whether `text` is one segment of an entry's address: lowercase words of
/// ASCII letters and digits, joined by single hyphens.
fn slug(text: &str) -> bool {
    text.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}
