use crate::{Wait, entry};
use serde::{Deserialize, Deserializer};
use std::collections::HashSet;

#[derive(Debug)]
pub struct Package {
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub sung: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    snippet: Snippet,
    status: Status,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Snippet {
    title: String,
    description: String,
    tags: Vec<String>,
    category_id: String,
    default_language: String,
    #[serde(default, deserialize_with = "sung")]
    default_audio_language: Option<String>,
}

fn sung<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Status {
    privacy_status: String,
    self_declared_made_for_kids: bool,
    contains_synthetic_media: bool,
    license: String,
    embeddable: bool,
}

/// Read the whole package's form without exposing its contents in errors.
pub fn read(json: &str) -> Result<Package, Wait> {
    let invalid = || Wait {
        check: "package",
        why: "The package does not have the required form.".into(),
    };
    let document: Document = serde_json::from_str(json).map_err(|_| invalid())?;
    let snippet = document.snippet;
    let status = document.status;
    if snippet.category_id != "10"
        || snippet.default_language != "en"
        || !(3..=8).contains(&snippet.tags.len())
        || snippet
            .default_audio_language
            .as_ref()
            .is_some_and(|language| language.trim().is_empty())
        || status.privacy_status != "public"
        || status.self_declared_made_for_kids
        || !status.contains_synthetic_media
        || status.license != "youtube"
        || !status.embeddable
    {
        return Err(invalid());
    }
    Ok(Package {
        title: snippet.title,
        description: snippet.description,
        tags: snippet.tags,
        sung: snippet.default_audio_language,
    })
}

pub fn limits(package: &Package) -> Result<(), Wait> {
    let failure = |why: &str| Wait {
        check: "limits",
        why: why.into(),
    };
    if package.title.chars().count() > 100 {
        return Err(failure("The title exceeds 100 characters."));
    }
    if package.description.len() > 5000 {
        return Err(failure("The description exceeds 5,000 UTF-8 bytes."));
    }
    if std::iter::once(&package.title)
        .chain(std::iter::once(&package.description))
        .chain(&package.tags)
        .any(|text| text.contains(['<', '>']))
    {
        return Err(failure(
            "The title, description, or a tag contains an angle bracket.",
        ));
    }
    let mut seen = HashSet::new();
    let mut total = package.tags.len().saturating_sub(1);
    for tag in &package.tags {
        let length = tag.chars().count();
        if !(2..=100).contains(&length) || !seen.insert(tag) {
            return Err(failure("A tag has an invalid length or is repeated."));
        }
        total += length + if tag.contains(' ') { 2 } else { 0 };
    }
    if total > 500 {
        return Err(failure("The tags exceed 500 characters together."));
    }
    Ok(())
}

pub fn description(song: &entry::Song, entry: &str) -> String {
    description_with(song, closing_line(entry))
}

pub(crate) fn closing_line(entry: &str) -> String {
    format!("The working this song belongs to: {entry}")
}

pub(crate) fn legacy_closing_line(entry: &str) -> String {
    format!("How this song was made, and the working it belongs to: {entry}")
}

fn description_with(song: &entry::Song, closing: String) -> String {
    let mut parts = Vec::new();
    for text in [&song.credit, &song.lyrics].into_iter().flatten() {
        let text = entry::normal(text);
        if !text.is_empty() {
            parts.push(text);
        }
    }
    parts.push(closing);
    parts.join("\n\n")
}

pub fn level(package: &Package, song: &entry::Song, entry: &str) -> Result<String, Wait> {
    let expected = description(song, entry);
    let why = if package.title != song.title {
        "The package's title differs from the live entry."
    } else if package.description != expected
        && package.description != description_with(song, legacy_closing_line(entry))
    {
        "The package's description differs from the live entry."
    } else if package.sung.is_some() != song.lyrics.is_some() {
        "The package's sung language differs from the live entry."
    } else {
        return Ok(expected);
    };
    Err(Wait {
        check: "entry",
        why: why.into(),
    })
}

pub(crate) fn for_upload(
    json: &str,
    package: &Package,
    description: String,
) -> Result<String, Wait> {
    if package.description == description {
        return Ok(json.to_owned());
    }

    // Retain every other field in the checked package when replacing the
    // closing line of a package gathered under the earlier wording.
    let invalid = || Wait {
        check: "package",
        why: "The package does not have the required form.".into(),
    };
    let mut document: serde_json::Value = serde_json::from_str(json).map_err(|_| invalid())?;
    *document
        .pointer_mut("/snippet/description")
        .ok_or_else(invalid)? = description.into();
    Ok(document.to_string())
}
