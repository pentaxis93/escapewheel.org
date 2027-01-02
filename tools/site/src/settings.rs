//! `site/site.toml`: what the site says of itself, and what its host serves.

use serde::Deserialize;
use toml::value::Datetime;

use crate::text::{https, is_slug};
use crate::tree::Tree;

/// The settings' file.
pub const FILE: &str = "site/site.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The canonical origin, as `https://escapewheel.org`.
    pub origin: String,
    /// The repository's page on WeForge's Explorer.
    pub repository: String,
    /// What the site is, in a line: the feed's subtitle and the line that
    /// opens `/llms.txt`.
    pub description: String,
    /// What is inside, for a stranger: the home page's description.
    pub summary: String,
    /// The feed's date while no entry is published.
    pub founded: Datetime,
    /// The path at which the host serves a song's audio, as `/audio`.
    pub audio: String,
    /// The path at which the host serves the counts, as `/counts`.
    pub counts: String,
    /// The offer of The First Turn, once its copy is installed.
    pub first_turn: Option<FirstTurn>,
    /// The contact served at `/.well-known/security.txt` (RFC 9116).
    pub security: Option<Security>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Security {
    /// A `mailto:` or `https:` URI.
    pub contact: String,
    /// The moment after which the file is stale.
    pub expires: Datetime,
}

/// What the site's lists say of The First Turn, and where it is sold. The
/// page's own words are its copy.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirstTurn {
    pub title: String,
    pub description: String,
    /// The merchant's checkout; none while buying is paused.
    pub checkout: Option<String>,
}

pub fn load(tree: &mut Tree) -> Option<Settings> {
    let settings: Settings = tree.needed_toml(FILE)?;
    for (name, path) in [("audio", &settings.audio), ("counts", &settings.counts)] {
        let path = path.strip_prefix('/').unwrap_or_default();
        if !path.split('/').all(is_slug) {
            let why = "a path that the host serves, as /audio";
            tree.refuse(FILE, format!("{name} is {why}"));
        }
    }
    if settings.audio == settings.counts {
        tree.refuse(FILE, "audio and counts are two paths");
    }
    if let Some(Security { contact, expires }) = &settings.security {
        let mail = contact.strip_prefix("mailto:");
        let mail = mail.is_some_and(|to| to.contains('@') && !to.contains(char::is_whitespace));
        if !mail && !https(contact) {
            tree.refuse(FILE, "security.contact is a mailto: or https URI");
        }
        if expires.date.is_none() || expires.time.is_none() || expires.offset.is_none() {
            let why = "a date, a time, and an offset";
            tree.refuse(FILE, format!("security.expires is {why}"));
        }
    }
    Some(settings)
}
