//! site: checks, renders, previews and publishes escapewheel.org from its
//! repository.

pub mod assets;
pub mod check;
pub mod destination;
pub mod dial;
mod door;
pub mod git;
pub mod glossary;
pub mod html;
pub mod insight;
mod insight_page;
mod kept;
pub mod library;
pub mod links;
pub mod markdown;
pub mod output;
pub mod package;
pub mod preview;
pub mod publish;
pub mod radicle;
pub mod redirects;
pub mod render;
pub mod served;
pub mod song;
pub mod source;
pub mod study;
pub mod voice;

/// Problems found, one line each.
#[derive(Debug)]
pub struct Problems(pub Vec<String>);

impl std::fmt::Display for Problems {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}
