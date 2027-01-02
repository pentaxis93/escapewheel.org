//! The Wheel's own page, which maps its domains, and each domain's.

use super::insights::insights;
use super::places::{
    Place, answer, answer_to, entries_of, latest, linked, places, standing, titled,
};
use super::{FIRST_SEQUENCE, METHOD, Page, STATIONS, Site, THREAD, WHEEL, small_linked};
use crate::dial::{self, Dial, Domain, Hand, Tick};
use crate::html::escape;
use crate::markdown;
use crate::piece::{Piece, Step, join, link, path, text};
use crate::study;
use crate::text::anchor;
use crate::wheel::{Layers, Part, Pass};

/// An anchor seed's mark, which is no strand's: a lozenge.
const SEED: &str = "<span class=\"seed-mark\" aria-hidden=\"true\"></span>";

/// A small count in words, as a heading gives it; a larger one in figures.
fn count_word(count: usize) -> String {
    const WORDS: [&str; 13] = [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    let word = WORDS.get(count).map(|word| (*word).to_owned());
    word.unwrap_or_else(|| count.to_string())
}

/// The Wheel's page: its dial, its domains, the indexes of what they hold, the
/// faces with no station, and the Wheel's own insights. The last two link
/// after what stands above them.
pub(super) fn index(site: &Site) -> Result<Page, String> {
    let count = count_word(site.parts.len());
    let mut out = Piece {
        html: format!(
            "<header class=\"part-head wheel-head\"><div class=\"part-label\">The {count} domains</div><h1>{}</h1></header>\n{}{}",
            WHEEL.1,
            figure(site),
            zones(site)
        ),
        md: format!("# {}\n\n## The {count} domains\n\n", WHEEL.1),
    };
    if let Some(latest) = latest_working(site) {
        out.md += &format!("Latest working: {}.\n\n", latest.md);
    }
    for part in &site.parts {
        let domain = link(&format!("{} · {}", part.label, part.name), &part.path());
        out.md += &format!("- {}: {}\n", domain.md, aspected(part));
        if !part.seeds.is_empty() {
            let seeds: Vec<&str> = part.seeds.iter().map(|s| s.name.as_str()).collect();
            out.md += &format!("  - Anchor seeds: {}\n", seeds.join("; "));
        }
    }
    let indexes: Vec<Piece> = [
        (
            STATIONS,
            site.parts
                .iter()
                .flat_map(Part::stations)
                .any(|station| station.text.is_some()),
        ),
        (THREAD, !site.entries.is_empty()),
        (FIRST_SEQUENCE, site.active),
    ]
    .into_iter()
    .filter(|(_, held)| *held)
    .map(|((path, name), _)| link(name, path))
    .collect();
    if !indexes.is_empty() {
        let links: String = indexes.iter().map(|i| format!("{}\n", i.html)).collect();
        out.html +=
            &format!("<nav class=\"stations-link\" aria-label=\"Indexes\">\n{links}</nav>\n");
        out.md += &format!("\n{}\n", join(indexes, " · ").md);
    }
    out = out + apart(site)? + insights(site, false, WHEEL.0)?;
    let description = format!(
        "A map of the Wheel's {count} domains, the Hub at the center and the Quarters round it, each leading to its page, which holds its stations and faces."
    );
    Ok(site.page(WHEEL, &description, out))
}

/// A part's aspect and theme, as one line: `Air · Dawn. Lucidity…`.
fn aspected(part: &Part) -> String {
    match part.aspect() {
        Some(aspect) => format!("{aspect}. {}", part.theme),
        None => part.theme.clone(),
    }
}

/// The last cast of all the workings, and where it stands. Once the first
/// sequence has its page, the last is named only while a later face stands at
/// a station, and a song cast late for one of its faces is named alone.
fn latest_working(site: &Site) -> Option<Piece> {
    let entry = latest(&site.entries)?;
    let working = linked(entry);
    if site.active {
        standing(&site.parts, &site.current)?;
        if entry.face().is_none() && !site.current.iter().any(|e| e.slug == entry.slug) {
            return Some(working);
        }
    }
    if let Some(place) = site.place(entry) {
        return Some(working + ", at " + place.linked() + " (in " + text(&place.name()) + ")");
    }
    let heading = match site.apart.heading.as_str() {
        "Station not yet known" if !site.active => "station not yet known",
        heading => heading,
    };
    Some(working + " (" + text(heading) + ")")
}

/// What the dial's tick shows for each station of a pass.
fn ticks(site: &Site, pass: &Pass) -> Vec<Tick> {
    let tick = |station| match entries_of(station, &site.current).len() {
        0 => Tick::Coming,
        1 => Tick::Made,
        _ => Tick::Chord,
    };
    pass.stations.iter().map(tick).collect()
}

/// The figure: the Wheel's domains as one dial (see [`dial`]), and under it a
/// key to its marks, which names the latest working.
pub(super) fn figure(site: &Site) -> String {
    let parts = &site.parts;
    let mut domains = parts.iter().map(|part| Domain {
        href: part.path(),
        label: &part.label,
        name: &part.name,
        aspect: part.aspect(),
        passes: part.passes.iter().map(|p| ticks(site, p)).collect(),
        seeds: part.seeds.len(),
    });
    let Some(center) = domains.next() else {
        return String::new();
    };
    let names: Vec<String> = parts
        .iter()
        .map(|part| match part.center() {
            true => part.label.clone(),
            false => format!("{} · {}", part.label, part.name),
        })
        .collect();
    let (count, names) = (count_word(parts.len()), names.join("; "));
    let drawn = dial::draw(&Dial {
        center,
        ring: domains.collect(),
        hand: hand(site),
        title: &format!("The Wheel's {count} domains: {names}"),
    });
    let passes = parts.iter().flat_map(|part| &part.passes);
    let ticks: Vec<Tick> = passes.flat_map(|pass| ticks(site, pass)).collect();
    let seeded = |part: &Part| !part.seeds.is_empty() && part.stations().next().is_none();
    let latest = latest_working(site).map(|latest| format!("Latest working: {}", latest.html));
    let keys: String = [
        (
            ticks.iter().any(|tick| *tick != Tick::Coming),
            r#"<line class="tick made" x1="10" y1="1" x2="10" y2="13"/>"#,
            "A station with a face",
        ),
        (
            ticks.contains(&Tick::Chord),
            r#"<line class="tick made" x1="10" y1="5" x2="10" y2="13"/><line class="chord-mark" x1="10" y1="0" x2="10" y2="3"/>"#,
            "A station holding a chord",
        ),
        (
            ticks.contains(&Tick::Coming),
            r#"<line class="tick" x1="10" y1="3" x2="10" y2="13"/>"#,
            "A station still to come",
        ),
        (
            parts.iter().any(seeded),
            r#"<path class="seed" d="M10 1L14 7L10 13L6 7Z"/>"#,
            "An anchor seed",
        ),
        (
            latest.is_some(),
            r#"<line class="hand" x1="1" y1="7" x2="19" y2="7"/>"#,
            latest.as_deref().unwrap_or_default(),
        ),
    ]
    .iter()
    .filter(|(shown, ..)| *shown)
    .map(|(_, mark, what)| {
        format!(
            "<li><svg class=\"key-mark\" viewBox=\"0 0 20 14\" aria-hidden=\"true\" focusable=\"false\">{mark}</svg><span>{what}</span></li>\n"
        )
    })
    .collect();
    format!(
        "<figure class=\"wheel-figure\">\n{drawn}\n<figcaption><ul class=\"dial-key\">\n{keys}</ul></figcaption>\n</figure>\n"
    )
}

/// Where the dial's hand stands: on the station of the last cast.
fn hand(site: &Site) -> Option<Hand> {
    let slug = standing(&site.parts, &site.current)?.1.station.slug();
    for (domain, part) in site.parts.iter().enumerate() {
        for (pass, held) in part.passes.iter().enumerate() {
            if let Some(station) = held.stations.iter().position(|s| s.slug() == slug) {
                return Some(Hand {
                    domain,
                    pass,
                    station,
                });
            }
        }
    }
    None
}

/// The directory of the domains, under the figure: the Hub in a row of its
/// own, and under it the Quarters. Each zone's heading is one link to its
/// page; under it stand its theme and, in the zone of the last cast stationed
/// working, a line that links the working, its station, and its pass; then its
/// anchor seeds. Its passes and stations are its page's to show.
pub(super) fn zones(site: &Site) -> String {
    let standing = standing(&site.parts, &site.current);
    let zone = |part: &Part, class: &str| -> String {
        let path = part.path();
        let kicker = [Some(part.label.clone()), part.aspect()];
        let kicker: Vec<String> = kicker.into_iter().flatten().collect();
        let mut out = format!(
            "<div class=\"{class}\">\n<h2 class=\"zone-head\"><a href=\"{path}\"><span class=\"zone-kicker\">{}</span><span class=\"zone-name\">{}</span><span class=\"zone-arrow\" aria-hidden=\"true\">→</span></a></h2>\n<p class=\"theme\">{}</p>\n",
            escape(&kicker.join(" · ")),
            escape(&part.name),
            escape(&part.theme),
        );
        if let Some((entry, place)) = &standing
            && place.part.slug == part.slug
        {
            // A later working with no station is named in the figure's key.
            let last = latest(&site.entries).is_some_and(|last| last.slug == entry.slug);
            let pass = link(&place.pass.name, &format!("{path}#{}", place.pass.anchor()));
            out += &format!(
                "<p class=\"standing\">Latest working{}: {} at {} · {}</p>\n",
                if last { "" } else { " at a station" },
                linked(entry).html,
                place.linked().html,
                pass.html
            );
        }
        if !part.seeds.is_empty() {
            let seeds = part.seeds.iter().map(|seed| {
                let to = format!("{path}#{}", anchor(&seed.name));
                format!("<li>{SEED}{}</li>", link(&seed.name, &to).html)
            });
            out += &format!("<ul class=\"seeds\">{}</ul>\n", seeds.collect::<String>());
        }
        out + "</div>\n"
    };
    let (hub, quarters): (Vec<&Part>, Vec<&Part>) = site.parts.iter().partition(|p| p.center());
    let hub: String = hub.iter().map(|part| zone(part, "zone-hub")).collect();
    let mut quarters: String = quarters.iter().map(|part| zone(part, "zone")).collect();
    if !quarters.is_empty() {
        quarters = format!("<div class=\"quarters\">\n{quarters}</div>\n");
    }
    format!("<section class=\"zones\">\n{hub}{quarters}</section>\n")
}

/// The Wheel's faces that have no station, outside the count of its domains:
/// the heading, and for each face its sentence and its small face, leading to
/// its entry. Nothing here says where such a face belongs (the operator's
/// decisions of 2 December 2026).
///
/// A sentence links as the page's own copy does, once at a term's first use on
/// the page, and the Wheel's names besides, but not the face's own, which its
/// figure links.
fn apart(site: &Site) -> Result<Piece, String> {
    let mut out = Piece::default();
    for face in &site.apart.faces {
        let Some(entry) = site
            .entries
            .iter()
            .find(|entry| entry.face() == Some(&face.face))
        else {
            continue;
        };
        let links = site.links.with_names(&site.names).except(&entry.path());
        let (name, song) = (
            linked(entry),
            answer_to(&site.entries, &face.face).map(answer),
        );
        out.html += &markdown::render_linked(&face.text, &links)?;
        out.html += &format!(
            "<figure class=\"map-face\">\n{}<figcaption>{}</figcaption>\n",
            small_linked(entry),
            name.html
        );
        out.md += &format!("\n{}\n\n- {}\n", face.text.trim_end(), name.md);
        if let Some(song) = song {
            out.html += &format!("<p class=\"answer\">{}</p>\n", song.html);
            out.md += &format!("  - {}\n", song.md);
        }
        out.html += "</figure>\n";
    }
    if !out.md.is_empty() {
        let heading = &site.apart.heading;
        let id = anchor(heading);
        out.html = format!(
            "<section class=\"apart\" aria-labelledby=\"{id}\">\n<h2 class=\"label\" id=\"{id}\">{}</h2>\n{}</section>\n",
            escape(heading),
            out.html
        );
        out.md = format!("\n## {heading}\n{}", out.md);
    }
    Ok(out)
}

/// A plain line, its terms linked.
fn plain(site: &Site, line: &str) -> Piece {
    Piece {
        html: markdown::link_plain(line, &site.links),
        md: line.to_owned(),
    }
}

/// Written copy in a block of its own.
fn told(site: &Site, class: &str, written: &str) -> Result<Piece, String> {
    let written = written.trim_end();
    Ok(Piece {
        html: format!(
            "<div class=\"{class}\">{}</div>\n",
            markdown::render_linked(written, &site.links)?
        ),
        md: format!("\n{written}\n"),
    })
}

/// A paragraph, of `class` where it has one.
fn paragraph(class: &str, words: &Piece) -> Piece {
    let class = match class {
        "" => String::new(),
        class => format!(" class=\"{class}\""),
    };
    Piece {
        html: format!("<p{class}>{}</p>\n", words.html),
        md: format!("\n{}\n", words.md),
    }
}

/// A domain's page: its head, its telling, its anchor seeds, the layers, for a
/// domain round the center, its insights, and its passes, each with its
/// stations. The path ends at the method.
pub(super) fn part(site: &Site, i: usize) -> Result<Page, String> {
    let part = &site.parts[i];
    let aspect = part.aspect().map(|aspect| format!(" · {aspect}"));
    let mut out = Piece {
        html: format!(
            "<article class=\"part-page\">\n<header class=\"part-head\"><div class=\"part-label\">{}</div><h1>{}</h1>\n<p class=\"theme\">{}</p></header>\n",
            escape(&(part.label.clone() + &aspect.unwrap_or_default())),
            escape(&part.name),
            escape(&part.theme),
        ),
        md: format!("# {} · {}\n\n{}\n", part.label, part.name, aspected(part)),
    };
    if !part.telling.trim().is_empty() {
        out = out
            + told(site, "telling", &part.telling).map_err(|e| format!("{}: {e}", part.file()))?;
    }
    out = out + seeds(site, part);
    if let Some(layers) = site.layers.as_ref().filter(|_| !part.center()) {
        out = out + layered(site, part, layers)?;
    }
    out = out + insights(site, false, &part.path())?;
    // A part of several passes, as the Hub is, opens with their index.
    if part.passes.len() > 1 {
        let passes = part.passes.iter();
        let passes = passes.map(|pass| link(&pass.name, &format!("#{}", pass.anchor())).html);
        let passes: String = passes.map(|pass| format!("<li>{pass}</li>")).collect();
        out.html +=
            &format!("<nav class=\"passes\" aria-label=\"On this page\"><ol>{passes}</ol></nav>\n");
    }
    for of in &part.passes {
        out = out + pass(site, part, of).map_err(|e| format!("{}: {e}", part.file()))?;
    }
    let step = |part: &Part| Step::new(&part.label, &part.path());
    let before = i.checked_sub(1).map(|i| step(&site.parts[i]));
    let after = site.parts.get(i + 1).map(step);
    let after = after.unwrap_or_else(|| Step::new(METHOD.1, METHOD.0));
    let up = Step::new(WHEEL.1, WHEEL.0);
    out = out + path(before, Some(up), Some(after));
    out.html += "</article>\n";
    let of = &site.destinations[&part.path()];
    let title = format!("{} · {}", part.label, of.title);
    Ok(Page {
        name: Some(part.label.clone()),
        part: Some(part.path()),
        ..site.page((&part.path(), &title), &of.description(), out)
    })
}

/// A domain's anchor seeds, each under its anchor, with its line and its
/// source.
fn seeds(site: &Site, part: &Part) -> Piece {
    let mut out = Piece::default();
    for seed in &part.seeds {
        let (id, name) = (anchor(&seed.name), text(&seed.name));
        let mut line = Piece::default();
        if let Some(written) = &seed.line {
            line = plain(site, written);
            if let Some(source) = &seed.source {
                line = line + " (" + link(&source.cite, &source.url) + ")";
            }
            line.html = format!("<span class=\"line\">{}</span>", line.html);
            line.md.insert_str(0, ": ");
        }
        out.html += &format!(
            "<li id=\"{id}\">{SEED}<div class=\"what\"><span class=\"name\">{}</span>{}</div></li>\n",
            name.html, line.html
        );
        out.md += &format!("- <a id=\"{id}\"></a>**{}**{}\n", name.md, line.md);
    }
    if !out.md.is_empty() {
        out.html = format!(
            "<section class=\"seeds-of\">\n<h2 class=\"label\">Anchor seeds</h2>\n<ul class=\"seed-list\">\n{}</ul>\n</section>\n",
            out.html
        );
        out.md = format!("\n## Anchor seeds\n\n{}", out.md);
    }
    out
}

/// The layers a domain round the center is worked out in: their heading and
/// text, the line that stands with them while the domain has no pass, and each
/// layer in order.
fn layered(site: &Site, part: &Part, layers: &Layers) -> Result<Piece, String> {
    let mut out = Piece {
        html: format!(
            "<section class=\"layers-of\">\n<h2 class=\"label\">{}</h2>\n",
            escape(&layers.title)
        ),
        md: format!("\n## {}\n", layers.title),
    };
    if let Some(written) = &layers.text {
        out = out + told(site, "layers-text", written)?;
    }
    if let Some(pending) = layers
        .pending
        .as_ref()
        .filter(|_| part.stations().next().is_none())
    {
        out = out + paragraph("pending", &plain(site, pending));
    }
    out.html += "<ol class=\"layers\">\n";
    out.md += "\n";
    for (n, layer) in (1..).zip(&layers.layers) {
        let (name, line) = (text(&layer.name), plain(site, &layer.line));
        out.html += &format!(
            "<li><div class=\"what\"><span class=\"name\">{}</span><span class=\"line\">{}</span></div></li>\n",
            name.html, line.html
        );
        out.md += &format!("{n}. **{}**: {}\n", name.md, line.md);
    }
    out.html += "</ol>\n</section>\n";
    Ok(out)
}

/// A pass: its shelf and studies, its tradition, its text, its stations, and
/// its insights. An old bookmark on the page leads to the pass that took its
/// place.
fn pass(site: &Site, part: &Part, pass: &Pass) -> Result<Piece, String> {
    let id = pass.anchor();
    let mut former = Piece::default();
    for old in site.redirects.bookmarks(&part.slug, &id) {
        former.html += &format!("<span id=\"{old}\"></span>");
        former.md += &format!("<a id=\"{old}\"></a>\n\n");
    }
    let mut out = Piece {
        html: format!(
            "<section class=\"pass\" id=\"{id}\">\n{}<h2 class=\"group\">{}</h2>\n",
            former.html,
            escape(&pass.name)
        ),
        md: format!("\n{}## {}\n", former.md, pass.name),
    };
    if let Some(shelf) = site.library.shelf(&pass.name) {
        out = out + paragraph("", &link("Its source texts", &shelf.path()));
    }
    for study in study::about(&site.studies, part, pass) {
        let study = link(&study.title, &study.path());
        out = out + paragraph("", &(text(study::AT_PASS) + ": " + study));
    }
    if let Some(tradition) = &pass.tradition {
        out = out + paragraph("tradition", &plain(site, tradition));
    }
    if let Some(written) = &pass.text {
        out = out + told(site, "pass-theme", written)?;
    }
    if !pass.stations.is_empty() {
        let held = places(&site.parts).filter(|place| std::ptr::eq(place.pass, pass));
        let held = held.map(|place| cell(site, &place));
        let held = held.fold(Piece::default(), |all, one| all + one);
        out.html += &format!("<ol class=\"turns\">\n{}</ol>\n", held.html);
        out.md += &format!("\n{}", held.md);
    }
    out = out + insights(site, false, &format!("{}#{id}", part.path()))?;
    out.html += "</section>\n";
    Ok(out)
}

/// A station under its slug, whether it holds no face, one, or a chord: its
/// number and name, its line, and each of its faces in casting order, with the
/// song that answers it. On the page a face is its dial, linked for a pointer,
/// over its number and name, which is the link a keyboard meets.
fn cell(site: &Site, place: &Place) -> Piece {
    let (station, slug, seq) = (place.station, place.station.slug(), place.station.number);
    let of = entries_of(station, &site.current);
    let (mut faces, mut names) = (String::new(), Vec::new());
    for entry in &of {
        let (mut song, mut name) = (String::new(), linked(entry).md);
        if let Some(answers) = answer_to(&site.current, entry.pictured()).map(answer) {
            song = format!("<span class=\"answer\">{}</span>", answers.html);
            name += &format!(" ({})", answers.md);
        }
        names.push(name);
        faces += &format!(
            "<li>{}<a class=\"face-name\" href=\"{}\">{}</a>{song}</li>",
            small_linked(entry).trim_end(),
            entry.path(),
            titled(entry).html
        );
    }
    if !faces.is_empty() {
        faces = format!("<ul class=\"station-faces\">{faces}</ul>");
    }
    let class = match of.len() {
        0 => "",
        1 => " made",
        _ => " made chord",
    };
    let shown = text(&station.name);
    let name = match station.page() {
        Some(path) => Piece {
            html: format!("<a class=\"name\" href=\"{path}\">{}</a>", shown.html),
            md: link(&station.name, &path).md,
        },
        None => Piece {
            html: format!("<span class=\"name\">{}</span>", shown.html),
            md: format!("**{}**", shown.md),
        },
    };
    let line = station.line.as_deref().map(|line| plain(site, line));
    let set = line
        .as_ref()
        .map(|line| format!("<span class=\"line\">{}</span>", line.html));
    let told: Vec<String> = [
        (!names.is_empty()).then(|| names.join(", ")),
        line.map(|l| l.md),
    ]
    .into_iter()
    .flatten()
    .collect();
    let told = match told.as_slice() {
        [] => String::new(),
        told => format!(": {}", told.join(" — ")),
    };
    Piece {
        html: format!(
            "<li class=\"turn{class}\" id=\"{slug}\"><div class=\"what\"><div class=\"station-head\"><span class=\"station-num\">№ {seq}</span> {}</div>{}{faces}</div></li>\n",
            name.html,
            set.unwrap_or_default()
        ),
        md: format!("- <a id=\"{slug}\"></a>№ {seq} {}{told}\n", name.md),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::example::{answer, face, site};

    /// What the Wheel's page says of the latest working, as the twin reads.
    fn latest_of(entries: Vec<crate::entry::Entry>, heading: &str, active: bool) -> Option<String> {
        latest_working(&site(entries, heading, active)).map(|latest| latest.md)
    }

    #[test]
    fn a_station_with_no_current_face_is_still_to_come() {
        let entries = vec![face(1, "salt-and-void"), face(34, "panthera")];
        let of = |active| {
            let site = site(entries.clone(), "", active);
            let ticks = ticks(&site, &site.parts[0].passes[0]);
            (ticks[0], standing(&site.parts, &site.current).is_some())
        };
        assert_eq!(of(false), (Tick::Chord, true));
        assert_eq!(of(true), (Tick::Made, true));
        let old = site(vec![face(1, "salt-and-void")], "", true);
        assert_eq!(ticks(&old, &old.parts[0].passes[0])[0], Tick::Coming);
        assert!(standing(&old.parts, &old.current).is_none());
    }

    #[test]
    fn the_latest_working_waits_for_a_current_face_at_a_station() {
        let apart = "Apart & unknown";
        let old = || vec![face(1, "salt-and-void"), face(33, "athanor")];
        assert_eq!(latest_of(old(), apart, true), None);
        // A song cast late for a face of the first sequence is named alone.
        let mut all = old();
        all.extend([face(34, "panthera"), answer(35, "late", 1, "salt-and-void")]);
        let late = "[#35 late](/entries/late/)";
        assert_eq!(latest_of(all.clone(), apart, true).unwrap(), late);
        assert!(zones(&site(all, apart, true)).contains("Latest working at a station: "));
    }

    #[test]
    fn a_latest_working_with_no_station_stands_under_their_heading() {
        for active in [false, true] {
            let all = vec![face(33, "panthera"), face(34, "athanor")];
            let latest = latest_working(&site(all, "Apart & unknown", active)).unwrap();
            assert!(
                latest.html.ends_with(" (Apart &amp; unknown)"),
                "{}",
                latest.html
            );
            assert!(latest.md.ends_with(" (Apart & unknown)"), "{}", latest.md);
        }
    }
}
