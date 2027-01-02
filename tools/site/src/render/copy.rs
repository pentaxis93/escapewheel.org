//! The pages that are written copy under a title: the method, the colophon,
//! Installation, Approaches, and the offer of The First Turn.

use super::places::named;
use super::{
    APPROACHES, COLOPHON, INSTALL, METHOD, PHILOSOPHY, Page, Site, WHEEL, article, face_path,
    sections,
};
use crate::copy::{CHECKOUT, FIRST_TURN};
use crate::entry::Entry;
use crate::face::Face;
use crate::html::{Token, escape, tokens};
use crate::markdown;
use crate::piece::{Piece, Step, facts, link, path, text};

/// Written copy, its terms linked; the twin has it under the page's title.
fn copy(site: &Site, title: &str, copy: &str) -> Result<Piece, String> {
    Ok(Piece {
        html: markdown::render_linked(copy, &site.links)?,
        md: twin(title, copy),
    })
}

/// A page of copy's twin.
pub(super) fn twin(title: &str, copy: &str) -> String {
    format!("# {title}\n\n{}\n", copy.trim_end())
}

/// The entries whose face's code is kept, in the Wheel's order.
fn kept<'a>(site: &'a Site) -> impl Iterator<Item = (&'a Entry, &'a Face)> {
    site.entries
        .iter()
        .filter_map(|entry| Some((entry, entry.kept.as_ref()?)))
}

/// The method. It stands after the last part, and its place is the Wheel.
pub(super) fn method(site: &Site) -> Result<Page, String> {
    let written = &site.copy["method"];
    let html = markdown::set(written, &site.links, &sections(written))?.concat();
    let last = site.parts.last();
    let last = last.map(|part| Step::new(&part.label, &part.path()));
    let way = path(last, Some(Step::new(WHEEL.1, WHEEL.0)), None);
    let html = paired(&html) + &way.html;
    Ok(site.page(
        METHOD,
        "How the Wheel makes a sigil in two operations and renders it in a face and a song.",
        Piece {
            html: article("method", METHOD.1, &html),
            md: twin(METHOD.1, written) + &way.md,
        },
    ))
}

/// `html` with each letter of a code block held to its number by a no-break
/// space, as `T 19`, and each dot between pairs to the pair before it, so that a
/// row too long for a phone turns between two pairs and never inside one.
fn paired(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut code = false;
    for token in tokens(html) {
        match token {
            Token::Tag(tag) => {
                code = tag.starts_with("pre") || code && tag != "/pre";
                out += &format!("<{tag}>");
            }
            Token::Text(text) if code => {
                let chars: Vec<char> = text.chars().collect();
                let at = |i: usize| chars.get(i).copied().unwrap_or(' ');
                for (i, c) in text.chars().enumerate() {
                    let letter = i > 0
                        && at(i - 1).is_ascii_uppercase()
                        && (i < 2 || !at(i - 2).is_alphanumeric())
                        && at(i + 1).is_ascii_digit();
                    let dot = i > 0 && at(i - 1).is_ascii_digit() && at(i + 1) == '·';
                    out.push(if c == ' ' && (letter || dot) {
                        '\u{a0}'
                    } else {
                        c
                    });
                }
            }
            Token::Text(text) => out += text,
        }
    }
    out
}

/// The Installation page under its copy: what every package declares, then
/// each kept face with what its code reads. The package's facts are read from
/// the record face-unpack wrote of it and what the code reads from the code
/// ([`crate::face`]), so the page says nothing a check has not proven. It offers
/// no package: the repository keeps none (ADR 0043).
pub(super) fn install(site: &Site) -> Result<Page, String> {
    let written = &site.copy["install"];
    let copy = copy(site, INSTALL.1, written)?;
    let packages = packages(&kept(site).collect::<Vec<_>>(), |entry| {
        named(entry, &site.parts).to(&entry.path())
    });
    Ok(site.page(
        INSTALL,
        "How a face of the Wheel reaches a watch: Pujie's public library, what every face's package declares, and what each face's code reads.",
        Piece {
            html: article("colophon install", INSTALL.1, &(copy.html + &packages.html)),
            md: copy.md + &packages.md,
        },
    ))
}

/// What every kept face's package declares, and then each face by its name with
/// what its own declares and its code reads. A line that all packages share
/// stands once for every package, and one that differs stands with each face.
fn packages(kept: &[(&Entry, &Face)], name: impl Fn(&Entry) -> Piece) -> Piece {
    let Some((_, first)) = kept.first() else {
        return Piece::default();
    };
    let declared = |face: &Face| {
        let format = format!("Watch Face Format, version {}", face.package.format);
        [("Requires", face.requires()), ("Format", format)]
    };
    let mut shared = declared(first).to_vec();
    shared.retain(|line| kept.iter().all(|(_, face)| declared(face).contains(line)));
    let mut faces = Piece::default();
    for (entry, face) in kept {
        let reads = [("Reads", text(&face.reading()))];
        let own = declared(face)
            .into_iter()
            .filter(|line| !shared.contains(line));
        let own = own.map(|(label, line)| (label, text(&line)));
        let facts = facts(reads.into_iter().chain(own));
        let name = name(entry);
        faces = faces
            + Piece {
                html: format!(
                    "<section class=\"package\" id=\"{}\"><h3>{}</h3>\n{}</section>\n",
                    escape(&face.name),
                    name.html,
                    facts.html
                ),
                md: format!("\n### {}\n\n{}", name.md, facts.md),
            };
    }
    let shared = shared.iter().map(|(label, line)| (*label, text(line)));
    let every = facts(shared.chain([
        ("Code", text("None")),
        ("Permissions", text("None declared")),
        ("Signed by", text(&first.package.signer)),
    ]));
    // The labels' ids hold an underscore, which no face's name can, so that none
    // is ever a face's anchor.
    Piece {
        html: format!(
            r#"<section aria-labelledby="every_package"><h2 class="label" id="every_package">Every package</h2>
{}</section>
<section aria-labelledby="the_faces"><h2 class="label" id="the_faces">The faces</h2>
{}</section>
"#,
            every.html, faces.html
        ),
        md: format!(
            "\n## Every package\n\n{}\n## The faces\n{}",
            every.md, faces.md
        ),
    }
}

/// Approaches: its copy, then every kept face's own address.
pub(super) fn approaches(site: &Site) -> Result<Page, String> {
    let written = &site.copy["approaches"];
    let mut out = copy(site, APPROACHES.1, written)?;
    let mut faces = Piece::default();
    for (entry, face) in kept(site) {
        let face = named(entry, &site.parts).to(&face_path(face));
        faces.html += &format!("<li>{}</li>\n", face.html);
        faces.md += &format!("- {}\n", face.md);
    }
    if !faces.md.is_empty() {
        out.html += &format!(
            "<h2 class=\"label\">The faces</h2>\n<ul class=\"approach-faces\">\n{}</ul>\n",
            faces.html
        );
        out.md += &format!("\n## The faces\n\n{}", faces.md);
    }
    out.html = article("approaches", APPROACHES.1, &out.html);
    let what =
        "The ways to have a face of the Wheel: on any screen, as a prayer wheel, and on a watch.";
    Ok(site.page(APPROACHES, what, out))
}

/// The offer page of The First Turn, where the site makes it: its copy, whose
/// checkout link leads to the merchant while buying is open and is set as its
/// words while it is paused.
pub(super) fn first_turn(site: &Site) -> Result<Option<Page>, String> {
    let Some(offer) = &site.offer else {
        return Ok(None);
    };
    let checkout = offer.checkout.as_ref().map(url::Url::as_str);
    let written = markdown::resolve(&offer.copy, CHECKOUT, checkout);
    let mut out = copy(site, &offer.title, &written)?;
    // The copy holds no other link off the site: each is the checkout.
    let (away, quiet) = (
        "<a href=\"https://",
        "<a rel=\"noreferrer\" href=\"https://",
    );
    out.html = article("first-turn", &offer.title, &out.html.replace(away, quiet));
    Ok(Some(site.page(
        (FIRST_TURN, &offer.title),
        &offer.description,
        out,
    )))
}

/// The colophon: a dedication where the site has one, its copy, and where its
/// parts are.
pub(super) fn colophon(site: &Site) -> Result<Page, String> {
    let mut written = site.copy["colophon"].clone();
    let copy = copy(site, COLOPHON.1, &written)?;
    let mut dedicated = String::new();
    if let Some(dedication) = &site.dedication {
        let dedication = dedication.trim_end();
        dedicated = markdown::render(dedication)?;
        dedicated = dedicated.replacen("<p>", "<p class=\"dedication\">", 1);
        written = format!("{dedication}\n\n{written}");
    }
    let repository = &site.settings.repository;
    let wheel = format!("{repository}/tree/site/wheel");
    let renderer: String = site
        .read("vendor/wff_web/COMMIT")?
        .chars()
        .take(7)
        .collect();
    let rows = [
        ("Repository", link("escapewheel.org on WeForge", repository)),
        ("The Wheel", link("site/wheel/ in the repository", &wheel)),
        ("Drawn by", text(&format!("wff_web at {renderer}"))),
        (
            INSTALL.1,
            link("The public library, and what each face reads", INSTALL.0),
        ),
        (
            APPROACHES.1,
            link(
                "Each face on any screen, as a prayer wheel, and on a watch",
                APPROACHES.0,
            ),
        ),
        (
            PHILOSOPHY.1,
            link(
                "The ideas the Wheel rests on, and magic as technique",
                PHILOSOPHY.0,
            ),
        ),
    ];
    let offer = site.offer.as_ref();
    let offer = offer.map(|o| (o.title.as_str(), link(&o.description, FIRST_TURN)));
    let facts = facts(rows.into_iter().chain(offer));
    Ok(site.page(
        COLOPHON,
        "How each face is kept as Watch Face Format code, and drawn live from it.",
        Piece {
            html: article(
                "colophon",
                COLOPHON.1,
                &(dedicated + &copy.html + &facts.html),
            ),
            md: format!("{}\n{}", twin(COLOPHON.1, &written), facts.md),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::example::face;

    /// What every package shares stands once; what two packages declare
    /// differently stands with each face, so the page stays true of both.
    #[test]
    fn a_line_two_packages_differ_in_stands_with_each_face() {
        let of = |min_sdk, format: &str| {
            let (one, mut two) = (face(1, "one"), face(2, "two"));
            let package = &mut two.kept.as_mut().unwrap().package;
            (package.min_sdk, package.format) = (min_sdk, format.to_owned());
            let kept = [&one, &two].map(|entry| (entry, entry.kept.as_ref().unwrap()));
            let all = packages(&kept, |entry| text(&entry.name));
            let (every, faces) = all.md.split_once("## The faces").unwrap();
            (every.to_owned(), faces.to_owned())
        };
        let (every, faces) = of(37, "4");
        assert!(
            every.contains("- Format: Watch Face Format, version 4\n"),
            "{every}"
        );
        assert!(!every.contains("Requires"), "{every}");
        assert!(
            faces.contains("- Requires: Wear OS 6 or later (API level 36)\n"),
            "{faces}"
        );
        assert!(
            faces.contains("- Requires: API level 37 or later\n"),
            "{faces}"
        );
        let (every, faces) = of(36, "5");
        assert!(
            every.contains("- Requires: Wear OS 6 or later (API level 36)\n"),
            "{every}"
        );
        assert!(
            faces.contains("- Format: Watch Face Format, version 5\n"),
            "{faces}"
        );
    }
}
