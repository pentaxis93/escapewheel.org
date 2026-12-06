const ATOM: &str = "http://www.w3.org/2005/Atom";

#[derive(Debug)]
pub struct Live {
    pub entry: String,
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
            twin: format!("{id}index.md"),
            mp3: hash.into(),
            place,
        });
    }
    Ok(songs)
}
