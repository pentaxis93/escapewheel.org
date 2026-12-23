#[derive(Debug)]
pub struct Song {
    pub title: String,
    pub credit: Option<String>,
    pub lyrics: Option<String>,
}

/// Read the Song and Lyrics sections of the live entry's Markdown twin.
pub fn song(twin: &str) -> Result<Song, String> {
    let section = |heading: &str| -> Option<String> {
        let mut lines = twin.lines();
        lines.find(|line| *line == heading)?;
        let mut body = Vec::new();
        for line in lines {
            if line.starts_with("## ") {
                // A custom heading anchor is the last paragraph before its heading.
                while body.last() == Some(&"") {
                    body.pop();
                }
                if let [.., "", anchor] = body.as_slice()
                    && anchor
                        .strip_prefix("<a id=\"")
                        .and_then(|id| id.strip_suffix("\"></a>"))
                        .is_some_and(|id| {
                            !id.is_empty()
                                && id
                                    .bytes()
                                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                        })
                {
                    body.pop();
                }
                break;
            }
            body.push(line);
        }
        Some(body.join("\n"))
    };
    let body = section("## Song").ok_or("The twin has no Song section.")?;
    let body = normal(&body);
    let mut paragraphs: Vec<_> = body.split("\n\n").collect();
    // Where the Wheel has a next song, the site closes the section with the
    // way to it, which is no part of this one.
    if paragraphs.last().is_some_and(|p| leads_on(p)) {
        paragraphs.pop();
    }
    let audio = paragraphs
        .iter()
        .position(|p| p.starts_with("[The audio, as MP3](") && p.ends_with(')'))
        .ok_or("The twin's Song section has no audio link.")?;
    if !(1..=2).contains(&audio)
        || audio + 1 != paragraphs.len()
        || paragraphs[..audio].iter().any(|p| p.lines().any(leads_on))
    {
        return Err("The twin's Song section has no readable title and credit.".into());
    }
    Ok(Song {
        title: paragraphs[0].into(),
        credit: (audio == 2).then(|| paragraphs[1].into()),
        lyrics: section("## Lyrics")
            .map(|text| normal(&text))
            .filter(|text| !text.is_empty()),
    })
}

/// Whether a paragraph is the twin's way to the next song, a line of the form
/// `Next song: [title](/entries/name/index.md#song)`.
fn leads_on(paragraph: &str) -> bool {
    !paragraph.contains('\n')
        && paragraph
            .strip_prefix("Next song: [")
            .and_then(|rest| rest.strip_suffix("/index.md#song)"))
            .and_then(|rest| rest.rsplit_once("](/entries/"))
            .is_some_and(|(title, name)| {
                !title.is_empty()
                    && !name.is_empty()
                    && !name.contains(['/', '?', '#', ' ', '(', ')'])
            })
}

/// Trim line endings and separate nonempty stanzas by one blank line.
pub(crate) fn normal(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim_end) {
        if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
            lines.push(line);
        }
    }
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines.join("\n")
}
