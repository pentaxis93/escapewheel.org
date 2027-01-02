//! The Research: the list of its studies, and each study's page.

use super::{Page, Site, article, copy, day, time};
use crate::piece::{Piece, Step, join, link, path, text};
use crate::study::{self, Study};

/// The list of the studies, the newest first, where there is one.
pub(super) fn list(site: &Site) -> Option<Page> {
    if site.studies.is_empty() {
        return None;
    }
    let mut html = format!(
        "<p>{}</p>\n<p>Follow new research by <a href=\"/research/feed.xml\">its own feed</a>.</p>\n",
        study::DESCRIPTION
    );
    let mut md = copy::twin(study::LIST.1, study::DESCRIPTION)
        + "\nFollow new research by [its own feed](/research/feed.xml).\n";
    for study in &site.studies {
        let (name, opening) = (link(&study.title, &study.path()), text(&study.opening));
        let published = &study.published;
        html += &format!(
            "<h2 class=\"study\">{}</h2>\n<p>{}</p>\n<div class=\"published\">{}</div>\n",
            name.html,
            opening.html,
            time(published)
        );
        md += &format!(
            "\n## {}\n\n{}\n\n{}\n",
            name.md,
            study.opening,
            day(published)
        );
    }
    let html = article("method library", study::LIST.1, &html);
    Some(site.page(study::LIST, study::DESCRIPTION, Piece { html, md }))
}

/// A page for each study, between its neighbors in the list: the day it was
/// published, its passes, its corrections, and its text.
pub(super) fn studies(site: &Site) -> Vec<Page> {
    let studies = &site.studies;
    let step = |i: usize| {
        let study = studies.get(i)?;
        Some(Step::new(&study.title, &study.path()))
    };
    let page = |(i, study): (usize, &Study)| {
        let up = Step::new(study::LIST.1, study::LIST.0);
        let way = path(i.checked_sub(1).and_then(step), Some(up), step(i + 1));
        let passes = study.about.iter().map(|(path, name)| link(name, path));
        let passes = join(passes, ", ");
        let (mut about, mut about_md) = (time(&study.published), day(&study.published));
        if !passes.md.is_empty() {
            about += &format!(" · About {}", passes.html);
            about_md += &format!(" · About {}", passes.md);
        }
        let mut html = format!("<div class=\"published\">Published {about}</div>\n");
        let mut md = format!("Published {about_md}\n\n");
        for correction in &study.corrections {
            let (on, changed) = (&correction.day, correction.changed.trim());
            html += &format!("<p>Corrected {}: {}</p>\n", time(on), correction.html);
            md += &format!("Corrected {}: {changed}\n\n", day(on));
        }
        html += &format!("<div class=\"research-body\">{}</div>", study.html);
        md += &format!("{}\n{}", study.text.trim_end(), way.md);
        let body = Piece {
            html: article("method library", &study.title, &html) + &way.html,
            md: copy::twin(&study.title, &md),
        };
        Page {
            changed: Some(day(study.last_change())),
            ..site.page((&study.path(), &study.title), &study.opening, body)
        }
    };
    studies.iter().enumerate().map(page).collect()
}
