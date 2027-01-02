//! site: checks, renders, previews and publishes escapewheel.org from its
//! repository.

pub mod assets;
pub mod check;
mod claim;
mod copy;
mod destination;
pub mod dial;
mod door;
pub mod entry;
mod face;
pub mod git;
pub mod glossary;
pub mod html;
pub mod insight;
mod kept;
pub mod lens;
pub mod library;
pub mod links;
pub mod markdown;
pub mod output;
mod philosophy;
mod piece;
mod prayers;
pub mod preview;
pub mod publish;
pub mod radicle;
pub mod redirects;
pub mod render;
pub mod served;
pub mod settings;
pub mod song;
mod station;
pub mod study;
mod tags;
pub mod text;
pub mod tree;
pub mod voice;
pub mod voiced;
pub mod wheel;

/// Problems found, one line each.
#[derive(Debug)]
pub struct Problems(pub Vec<String>);

impl std::fmt::Display for Problems {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}
