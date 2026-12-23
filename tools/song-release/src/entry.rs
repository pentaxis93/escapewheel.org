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
    let paragraphs: Vec<_> = body.split("\n\n").collect();
    let audio = paragraphs
        .iter()
        .position(|p| p.starts_with("[The audio, as MP3](") && p.ends_with(')'))
        .ok_or("The twin's Song section has no audio link.")?;
    if !(1..=2).contains(&audio) {
        return Err("The twin's Song section has no readable title and credit.".into());
    }
    // Under the audio stands at most the site's one line to the next song.
    match paragraphs[audio + 1..] {
        [] => {}
        [next] if next.starts_with("Next song: ") && !next.contains('\n') => {}
        _ => return Err("The twin's Song section holds more than its song.".into()),
    }
    Ok(Song {
        title: paragraphs[0].into(),
        credit: (audio == 2).then(|| paragraphs[1].into()),
        lyrics: section("## Lyrics")
            .map(|text| normal(&text))
            .filter(|text| !text.is_empty()),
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
