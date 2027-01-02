//! The cards that stand for a page where its link is shared: what each shows,
//! their drawing, and the names they are served under.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;
use tempfile::NamedTempFile;

use super::places::Place;
use super::{Mode, Page, Site, tagged};
use crate::check::Checked;
use crate::destination::Kind;
use crate::entry::Entry;
use crate::markdown;
use crate::text::sha256;

/// One social preview card to draw, at `path` in the output. The render then
/// names it by its bytes, as `card-<hash>.png` in the same directory. It is
/// read by `tools/frames/cards.mjs`, which says how each kind is drawn.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Card {
    Home {
        path: String,
        /// The door's first paragraph, as `Three ancient ideas. One escape
        /// wheel.`, or the home copy's where the site has no door.
        hook: String,
    },
    Entry {
        path: String,
        name: String,
        /// The station's lineage and operation, as `Solve · Calcination`.
        sign: Option<String>,
        /// The face's tree in the output, as `faces/salt-and-void`.
        tree: String,
        /// 10:09:15 UTC on the day the entry was published.
        instant: String,
        sample: serde_json::Value,
    },
}

impl Card {
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Home { path, .. } | Self::Entry { path, .. } => path,
        }
    }
}

/// What draws the cards into the output.
pub trait Cards {
    /// Draws every card of the sources at `root` into `out`, each at its path.
    ///
    /// # Errors
    ///
    /// Why the cards could not be drawn.
    fn draw(&self, root: &Path, out: &Path, cards: &[Card]) -> Result<(), String>;
}

/// The cards drawn in the pinned Chromium by the sources' own
/// `tools/frames/cards.mjs`.
pub struct Chromium;

impl Cards for Chromium {
    fn draw(&self, root: &Path, out: &Path, cards: &[Card]) -> Result<(), String> {
        let jobs = NamedTempFile::new().map_err(|e| format!("the cards: {e}"))?;
        serde_json::to_writer(&jobs, cards).map_err(|e| format!("the cards: {e}"))?;
        let status = Command::new("node")
            .arg(root.join("tools/frames/cards.mjs"))
            .arg(out)
            .arg(jobs.path())
            .status()
            .map_err(|e| format!("cannot run node: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("tools/frames/cards.mjs failed: {status}"))
        }
    }
}

/// How many hex digits of a card's SHA-256 its name carries.
const CARD_HASH: usize = 12;

/// Names a drawn card by its bytes, moving it from its path to
/// `card-<hash>.png` in the same directory, and gives its address, as
/// `/entries/0-salt-and-void/card-<hash>.png`. A card that changes takes a
/// new address of its own, while its page's address stays as it is. An app
/// that keeps a shared page's preview image by the image's address, as
/// WhatsApp does, so fetches the changed card again.
fn named(out: &Path, path: &str) -> Result<String, String> {
    let from = out.join(path);
    let bytes = fs::read(&from).map_err(|e| format!("{path}: {e}"))?;
    let hash = &sha256(&bytes)[..CARD_HASH];
    let named = format!("{}-{hash}.png", path.trim_end_matches(".png"));
    fs::rename(&from, out.join(&named)).map_err(|e| format!("{path}: {e}"))?;
    Ok(format!("/{named}"))
}

/// The cards of `pages`, drawn into `out`: each page's path with its card's
/// address. The preview draws none, and names each at the path it would be
/// drawn at.
pub(super) fn draw(
    site: &Site,
    out: &Path,
    mode: Mode,
    pages: &[Page],
) -> Result<BTreeMap<String, String>, String> {
    let (paths, cards): (Vec<&str>, Vec<Card>) = pages
        .iter()
        .filter_map(|page| Some((page.path.as_str(), page.card.clone()?)))
        .unzip();
    if let Mode::Publication(drawn_by) = mode {
        for card in &cards {
            let dir = out.join(card.path());
            let dir = dir.parent().unwrap_or(out);
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        drawn_by.draw(site.root, out, &cards)?;
    }
    let preview = matches!(mode, Mode::Preview);
    let mut addresses = BTreeMap::new();
    for (page, card) in paths.into_iter().zip(&cards) {
        let address = if preview {
            format!("/{}", card.path())
        } else {
            named(out, card.path())?
        };
        addresses.insert(page.to_owned(), address);
    }
    // A page shared before it moved names the card it had then, at its old
    // address, where the entry's present card answers.
    for moved in site.redirects.entries.iter().filter(|_| !preview) {
        let now = addresses.get(&Kind::Working.path(&moved.entry));
        if let (Some(name), Some(now)) = (&moved.card, now) {
            let dir = out.join(&moved.path()[1..]);
            fs::create_dir_all(&dir)
                .and_then(|()| fs::copy(out.join(&now[1..]), dir.join(name)))
                .map_err(|e| format!("{}{name}: {e}", moved.path()))?;
        }
    }
    Ok(addresses)
}

/// What an entry's card names under its name: its station's lineage and
/// operation: the station's sign or else its pass's, with the station's name
/// for `{}`; or, where neither has one, the pass's tradition or else the
/// entry's first lineage, then the station's name.
pub(super) fn sign(site: &Site, entry: &Entry, place: &Place) -> String {
    let name = &place.station.name;
    if let Some(form) = place.station.sign.as_ref().or(place.pass.sign.as_ref()) {
        return form.replace("{}", name);
    }
    let tradition = place.pass.tradition.clone();
    let tradition = tradition.or_else(|| tagged(site, entry, "lineage"));
    match tradition {
        Some(t) if !t.eq_ignore_ascii_case(name) => {
            let mut chars = t.chars();
            let first = chars.next().map(char::to_uppercase).into_iter().flatten();
            format!("{}{} · {name}", first.collect::<String>(), chars.as_str())
        }
        _ => name.clone(),
    }
}

/// The home card's words: the door's heading, where the door opens with one, as
/// the operator's welcome does, and otherwise its first paragraph. A site with
/// no door has the site's description.
pub(super) fn hook(checked: &Checked) -> Result<String, String> {
    let Some(welcome) = &checked.welcome else {
        return Ok(checked.settings.description.clone());
    };
    let copy = &welcome.greeting;
    let hook = match markdown::headings(copy).into_iter().next() {
        Some(heading) if copy.trim_start().starts_with('#') => heading.words.trim().to_owned(),
        _ => markdown::first_paragraph(copy),
    };
    if hook.trim().is_empty() {
        return Err("site/copy/door.md: its heading, or its first paragraph, is the home card's words, and it has neither".to_owned());
    }
    Ok(hook)
}
