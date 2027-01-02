//! The home page: the operator's welcome beside the latest working, three
//! earlier songs, and the cards of the destinations the welcome names.

use unicase::UniCase;

use super::card::Card;
use super::entry::song_path;
use super::places::{Place, entries_of, places};
use super::{
    FIRST_SEQUENCE, Page, SONGS, Site, WHEEL, audio, date, publication_order, small_linked,
};
use crate::claim::Stance;
use crate::destination::{Destination, Kind, compose};
use crate::door::{Block, Welcome};
use crate::entry::Entry;
use crate::markdown;
use crate::philosophy::Essay;
use crate::piece::{Piece, link, text};
use crate::text::unmarked;
use crate::wheel::Station;

/// The page, under the site's name where the welcome opens with no title.
pub(super) fn page(site: &Site) -> Result<Page, String> {
    let mut body = match &site.welcome {
        Some(welcome) => door(site, welcome)?,
        None => {
            let wheel = link(WHEEL.1, WHEEL.0);
            Piece {
                html: format!("<p>{}</p>\n", wheel.html),
                md: format!("# escapewheel.org\n\n{}\n", wheel.md),
            }
        }
    };
    let greeting = site
        .welcome
        .as_ref()
        .map(|welcome| welcome.greeting.trim_start());
    if !greeting.is_some_and(|greeting| greeting.starts_with("# ")) {
        body.html
            .insert_str(0, "<h1 class=\"label\">escapewheel.org</h1>\n");
    }
    let name = ("/", "escapewheel.org · a horological grimoire");
    Ok(Page {
        card: Some(Card::Home {
            path: "card.png".to_owned(),
            hook: site.hook.clone(),
        }),
        ..site.page(name, &site.settings.summary, body)
    })
}

/// The greeting stands beside the latest working. Above the directory stand up
/// to three earlier workings with songs.
fn door(site: &Site, welcome: &Welcome) -> Result<Piece, String> {
    let written = |md: &str| {
        let html = markdown::render(md)?;
        Ok::<_, String>(Piece {
            html,
            md: md.to_owned(),
        })
    };
    let greeting = written(welcome.greeting.trim())?;
    let mut out = Piece {
        html: format!(
            "<div class=\"door\">\n<div class=\"door-copy\">\n{}</div>\n",
            greeting.html
        ),
        md: greeting.md + "\n",
    };
    let candidates: Vec<&Entry> = publication_order(&site.entries).collect();
    let featured = featured(site, &candidates);
    if let Some(entry) = featured {
        out = out + latest(site, entry);
    }
    out.html += "</div>\n";
    if let Some(introduction) = &welcome.introduction {
        let introduction = written(introduction.trim())?;
        out.html += &format!("<div class=\"home-rows\">\n{}", introduction.html);
        out.md += &format!("\n{}\n", introduction.md);
        let earlier = candidates.iter().filter(|entry| {
            let shown = featured.is_some_and(|featured| featured.slug == entry.slug);
            entry.song.is_some() && !shown
        });
        let earlier: Vec<_> = earlier
            .take(3)
            .map(|e| (Kind::Working, e.slug.clone()))
            .collect();
        if welcome.directory.is_some() && !earlier.is_empty() {
            out.md += "\n";
            out = out + row(site, &earlier, "workings", site.active);
        }
        for block in welcome.directory.iter().flatten() {
            out = out
                + match block {
                    Block::Prose(prose) => written(prose)?,
                    Block::Cards(cards) => row(site, &cards.cards, &cards.name, false),
                };
        }
        out.html += "</div>\n";
    }
    if out.html.contains("<audio") {
        out.html += SONGS;
    }
    Ok(out)
}

/// The working the page opens with: the latest or, once the first sequence has
/// its page, the latest after it, and until one is cast the latest face with a
/// song.
fn featured<'a>(site: &Site, candidates: &[&'a Entry]) -> Option<&'a Entry> {
    if !site.active {
        return candidates.first().copied();
    }
    let sung = |entry: &&&Entry| entry.face().is_some() && entry.song.is_some();
    let after = candidates.iter().find(|entry| !entry.in_first_sequence());
    after.or_else(|| candidates.iter().find(sung)).copied()
}

/// Where a working of the first sequence comes from.
fn from_first() -> Piece {
    let first = link("the first sequence", FIRST_SEQUENCE.0);
    Piece {
        html: format!("<p>From {}.</p>", first.html),
        md: format!("From {}.", first.md),
    }
}

/// The latest working: its face, its name and day, what it is, and its song.
fn latest(site: &Site, entry: &Entry) -> Piece {
    let page = &site.destinations[&entry.path()];
    let (name, day) = (link(&page.title, &entry.path()), date(&entry.published));
    let what = line(&page.compact);
    let mut out = Piece {
        html: format!(
            "<section class=\"latest\" aria-labelledby=\"latest\">\n{}<h2 id=\"latest\">{} {}</h2>\n<p>{}</p>\n",
            small_linked(entry),
            name.html,
            day.html,
            what.html
        ),
        md: format!("\n## {} · {}\n\n{}\n", name.md, day.md, what.md),
    };
    if let Some(song) = &entry.song {
        let title = text(&song.title);
        out.html += &format!(
            "<p>Press play for <cite>{}</cite>.</p>\n{}\n",
            title.html,
            audio(site, song, &song.title)
        );
        let play = format!("Play {}", song.title);
        out.md += &format!("\n{}\n", link(&play, &song_path(&site.settings, song)).md);
    }
    if site.active && entry.in_first_sequence() {
        let from = from_first();
        out.html += &format!("{}\n", from.html);
        out.md += &format!("\n{}\n", from.md);
    }
    out.html += "</section>\n";
    out
}

/// A row of cards, by what its line calls it. `archived` says whether a working
/// of the first sequence tells where it comes from.
fn row(site: &Site, cards: &[(Kind, String)], name: &str, archived: bool) -> Piece {
    let cards = cards
        .iter()
        .map(|(kind, page)| card(site, *kind, page, name == "mix", archived));
    let mut out = cards.fold(Piece::default(), |all, card| all + card);
    let class = if name == "workings" {
        name.to_owned()
    } else {
        format!("{name}-cards")
    };
    out.html = format!("<ul class=\"card-row {class}\">\n{}</ul>\n", out.html);
    out
}

/// What a page's card says: its place, a domain's theme, what it is, and what
/// stands under that.
struct Told {
    place: Vec<String>,
    theme: Option<String>,
    body: String,
    foot: Vec<String>,
}

/// What the card of the page `name` says. In a row that mixes them, it names
/// its kind.
fn told(site: &Site, kind: Kind, name: &str, mixed: bool) -> Told {
    let page = &site.destinations[&kind.path(name)];
    let mut told = Told {
        place: Vec::new(),
        theme: None,
        body: page.description(),
        foot: touchstones(page, &[&page.title]).into_iter().collect(),
    };
    let place = &mut told.place;
    match kind {
        Kind::Working => {
            place.extend(mixed.then(|| "Working".to_owned()));
            let entry = site.entries.iter().find(|entry| entry.slug == name);
            place.extend(entry.map(|entry| format!("#{}", entry.thread)));
            let station = entry.and_then(|entry| site.place(entry));
            place.extend(station.map(|station| station.title()));
        }
        Kind::Station => {
            place.extend(mixed.then(|| "Station".to_owned()));
            let stands = places(&site.parts).find(|place| place.station.slug() == name);
            if let Some(Place { pass, station, .. }) = stands {
                place.extend([format!("№ {}", station.number), pass.short().to_owned()]);
                let drawn = drawn(site, station);
                if !drawn.is_empty() {
                    let count = counted(drawn.len(), "face");
                    told.foot.push(format!("{count} · {}", drawn.join(", ")));
                }
            }
        }
        Kind::Domain => {
            if let Some(part) = site.parts.iter().find(|part| part.slug == name) {
                place.push(part.label.clone());
                place.extend(part.aspect());
                told.theme = Some(part.theme.clone());
                // A compact phrase that only repeats the theme is left out.
                let compact = Some(page.compact.as_str()).filter(|line| *line != part.theme);
                told.body = compose(compact.unwrap_or_default(), page.lead.as_deref());
                let mut shown = vec![page.title.as_str()];
                shown.extend(part.seeds.iter().map(|seed| seed.name.as_str()));
                let holds = if part.seeds.is_empty() {
                    let faces = part.stations().map(|station| drawn(site, station).len());
                    let stations = counted(part.stations().count(), "station");
                    format!("{stations} · {}", counted(faces.sum(), "published face"))
                } else {
                    shown[1..].join(" · ")
                };
                told.foot = [holds]
                    .into_iter()
                    .chain(touchstones(page, &shown))
                    .collect();
            }
        }
        Kind::Philosophy => {
            let essays = &site.philosophy.essays;
            let essay = essays.iter().find(|essay| essay.id == name);
            let of = essay.and_then(Essay::parent).unwrap_or(name);
            let chapters = essays.iter().filter(|essay| essay.parent() == Some(of));
            let chapters: Vec<&str> = chapters.map(|essay| essay.id.as_str()).collect();
            if let Some(at) = chapters.iter().position(|chapter| *chapter == name) {
                place.extend(mixed.then(|| "Philosophy".to_owned()));
                place.push(site.destinations[&kind.path(of)].title.clone());
                place.push(format!("{} of {}", at + 1, chapters.len()));
            } else {
                place.push("Essay".to_owned());
                let held = !chapters.is_empty();
                place.extend(held.then(|| counted(chapters.len(), "page")));
            }
        }
    }
    told
}

/// A page's card: what it says, and a working's face and song.
fn card(site: &Site, kind: Kind, name: &str, mixed: bool, archived: bool) -> Piece {
    let path = kind.path(name);
    let told = told(site, kind, name, mixed);
    let entries = site.entries.iter();
    let working = entries
        .filter(|_| kind == Kind::Working)
        .find(|entry| entry.slug == name);
    let (mut html, mut lines) = (String::new(), Vec::new());
    let mut set = |html: &mut String, before: &str, piece: Piece, after: &str| {
        *html += &format!("{before}{}{after}\n", piece.html);
        lines.push(piece.md);
    };
    let place = line(&told.place.join(" · "));
    set(&mut html, "<p class=\"home-card-kicker\">", place, "</p>");
    let title = link(&site.destinations[&path].title, &path);
    set(&mut html, "<h3>", title, "</h3>");
    if let Some(theme) = told.theme.as_deref().map(text) {
        let theme = Piece {
            html: format!("<em>{}</em>", theme.html),
            md: format!("*{}*", theme.md),
        };
        set(&mut html, "<p class=\"home-card-theme\">", theme, "</p>");
    }
    if !told.body.is_empty() {
        set(
            &mut html,
            "<p class=\"home-card-summary\">",
            line(&told.body),
            "</p>",
        );
    }
    let mut class = "home-card";
    if let Some(entry) = working {
        class = "home-card home-card--working";
        if archived && entry.in_first_sequence() {
            set(&mut html, "", from_first(), "");
        }
        let dial = entry
            .dial()
            .map(|_| small_linked(entry))
            .unwrap_or_default();
        html = format!("{dial}<div class=\"home-card-copy\">\n{html}</div>\n");
    }
    if !told.foot.is_empty() {
        html += "<div class=\"home-card-footing\">\n";
        for said in &told.foot {
            set(&mut html, "<p>", line(said), "</p>");
        }
        html += "</div>\n";
    }
    if let Some(song) = working.and_then(|entry| entry.song.as_ref()) {
        let style = song.style.iter().map(|style| format!(" · {style}"));
        let label = song.title.clone() + &style.collect::<String>();
        html += &format!(
            "<div class=\"home-card-song\">\n<p>{}</p>\n{}\n</div>\n",
            text(&label).html,
            audio(site, song, &label)
        );
        let play = format!("Play {label}");
        lines.push(link(&play, &song_path(&site.settings, song)).md);
    }
    Piece {
        html: format!("<li class=\"{class}\">\n{html}</li>\n"),
        md: format!("- {}\n", lines.join("\\\n  ")),
    }
}

/// Plain words at the start of a line, whose first mark opens no list,
/// heading, or quote of Markdown's.
fn line(words: &str) -> Piece {
    let mut line = text(words);
    let digits = words.chars().take_while(char::is_ascii_digit).count();
    let opens = match words.chars().nth(digits) {
        Some('.' | ')') => digits > 0,
        Some('#' | '-' | '+' | '=') => digits == 0,
        _ => false,
    };
    if opens {
        line.md.insert(digits, '\\');
    }
    line
}

fn counted(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

/// The titles of a station's present faces that can be drawn.
fn drawn<'a>(site: &'a Site, station: &Station) -> Vec<&'a str> {
    let faces = entries_of(station, &site.current).into_iter();
    let drawn = faces.filter(|entry| entry.dial().is_some());
    drawn.map(|entry| entry.name.as_str()).collect()
}

/// Up to three of a page's touchstones: what it figures, and then the concepts
/// it names, but none that the card has `shown` already.
fn touchstones(page: &Destination, shown: &[&str]) -> Option<String> {
    let figures = page
        .claims
        .iter()
        .filter(|claim| claim.stance == Stance::Figures);
    let concepts = page.concepts().into_iter();
    let touchstones: Vec<&str> = figures
        .map(|claim| claim.text.as_str())
        .chain(concepts.filter(|name| !shown.iter().any(|said| says(said, name))))
        .take(3)
        .collect();
    (!touchstones.is_empty()).then(|| touchstones.join(" · "))
}

/// Whether `shown` already says `name`, as a word or a run of words, whatever
/// the case and the marks of either.
fn says(shown: &str, name: &str) -> bool {
    let words = |text: &str| {
        let folded = UniCase::unicode(unmarked(text)).to_folded_case();
        let words = folded.split(|c: char| !c.is_alphanumeric());
        let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
        format!(" {} ", words.join(" "))
    };
    words(shown).contains(&words(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_says_a_name_as_its_whole_words_in_any_case_and_marks() {
        assert!(says("Chora, Zoe, and the Braid", "Zōē"));
        assert!(says("Wu Wei", "Wu wei"));
        assert!(says("Sama\u{304}na", "SAMĀNA"));
        assert!(says("Straße", "STRASSE"));
        assert!(!says("Samāna", "Samāna Vāyu"));
        assert!(!says("Separation", "Separatio"));
    }

    #[test]
    fn a_count_of_one_is_singular() {
        let counts = [0, 1, 2].map(|n| counted(n, "station"));
        assert_eq!(counts, ["0 stations", "1 station", "2 stations"]);
    }
}
