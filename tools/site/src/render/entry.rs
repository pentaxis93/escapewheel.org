//! An entry's page, its twin, and its words in the feed: the face, the song,
//! and the sections, each made once and set by each reader in its own order.

use std::fmt::Write as _;

use super::card::{self, Card};
use super::places::{Place, entries_of, name, named, walked};
use super::tags::tag_path;
use super::{
    EMPTY, FIRST_SEQUENCE, INSTALL, Page, SHARE, Site, WHEEL, answering, as_typed, canvas, code,
    day, dial, face_path, small, small_linked, tagged, time,
};
use crate::entry::{Entry, Song};
use crate::face::Face;
use crate::html::escape;
use crate::markdown::{self, Links};
use crate::piece::{Piece, Section, Step, facts, heading, join, link, path, text};
use crate::redirects::MovedEntry;
use crate::settings::Settings;
use crate::text::anchor;

/// An entry's way on: the faces before and after it on the path, which runs
/// through the faces that have a station, and the next song in the Wheel's
/// order, with its entry. A working that answers has its face's next song
/// alone.
#[derive(Default)]
struct Way<'a> {
    before: Option<&'a Entry>,
    after: Option<&'a Entry>,
    song: Option<(&'a Entry, &'a Song)>,
}

fn way<'a>(site: &'a Site, entry: &Entry) -> Way<'a> {
    let walk: Vec<&Entry> = walked(&site.entries)
        .filter(|e| site.beside(e, entry))
        .collect();
    let Some(at) = walk.iter().position(|e| e.pictured() == entry.pictured()) else {
        return Way::default();
    };
    let own = entry.face().is_some();
    Way {
        before: at.checked_sub(1).map(|i| walk[i]).filter(|_| own),
        after: walk.get(at + 1).copied().filter(|_| own),
        song: walk[at + 1..]
            .iter()
            .find_map(|e| Some((*e, e.song.as_ref()?))),
    }
}

/// The statement of intent, which links no term.
fn statement(entry: &Entry) -> Result<Option<Section>, String> {
    let Some(quote) = entry.statement() else {
        return Ok(None);
    };
    Ok(Some(Section {
        id: "statement-of-intent",
        label: "Statement of intent",
        named: "Statement of intent".to_owned(),
        body: Piece {
            html: markdown::render(quote)?,
            md: quote.to_owned(),
        },
    }))
}

/// The song's lyrics, which link no term: each line a line and each blank
/// line a stanza.
fn lyrics(entry: &Entry) -> Result<Option<Section>, String> {
    let (Some(_), Some(lyrics)) = (&entry.song, &entry.lyrics) else {
        return Ok(None);
    };
    let lines: Vec<&str> = lyrics.lines().map(str::trim_end).collect();
    let stanzas = lines
        .split(|line| line.is_empty())
        .filter(|s| !s.is_empty());
    Ok(Some(Section {
        id: "lyrics",
        label: "Lyrics",
        named: "Lyrics".to_owned(),
        body: Piece {
            html: stanzas
                .map(|stanza| markdown::render(&stanza.join("  \n")))
                .collect::<Result<_, _>>()?,
            md: lyrics.clone(),
        },
    }))
}

/// The sections it tells, in their files' order.
fn sections(entry: &Entry, links: &Links) -> Result<Vec<Section>, String> {
    let sections = entry.told().map(|(id, label, words)| {
        Ok(Section {
            id,
            label,
            named: links.named(&anchor(label), label),
            body: Piece {
                html: markdown::render_linked(words, links).map_err(|e| format!("{label}: {e}"))?,
                md: words.to_owned(),
            },
        })
    });
    sections.collect()
}

/// A song's address under the origin: the audio path, its hash, `.mp3`.
pub(super) fn song_path(settings: &Settings, song: &Song) -> String {
    format!("{}/{}.mp3", settings.audio, song.sha256)
}

/// The song: its title, which search finds, its audio, its credit, and the
/// way to the next song, so that a listener goes from song to song without the
/// path at the page's foot, whose next face may have none.
fn song(settings: &Settings, song: &Song, next: Option<(&Entry, &Song)>) -> Piece {
    let (title, audio) = (escape(&song.title), song_path(settings, song));
    let mut out = Piece {
        html: format!(
            r##"<section class="song" aria-label="Song">
<h2 class="song-title" id="song">{title} <a class="anchor" href="#song" aria-label="Link to the song">#</a></h2>
<audio controls preload="none" src="{audio}" aria-label="{title}"></audio>
"##
        ),
        // The twin has no dial above the title to say what it is the title of.
        md: format!("\n## Song\n\n{}\n", song.title),
    };
    if let Some(credit) = &song.credit {
        let _ = writeln!(out.html, r#"<p class="song-credit">{}</p>"#, escape(credit));
        let _ = write!(out.md, "\n{credit}\n");
    }
    let _ = write!(out.md, "\n[The audio, as MP3]({audio})\n");
    if let Some((entry, song)) = next {
        let (to, title) = (format!("{}#song", entry.path()), &song.title);
        let _ = writeln!(
            out.html,
            r#"<nav class="song-next" aria-label="Next song">Next song <a href="{to}">{} <span class="dir">→</span></a></nav>"#,
            escape(title)
        );
        let _ = write!(out.md, "\nNext song: [{title}]({to})\n");
    }
    out.html += "</section>\n";
    out
}

/// The face a working answers, small, as a chord draws one.
fn answers(entry: &Entry) -> Piece {
    let Some(answered) = &entry.answered else {
        return Piece::default();
    };
    let (to, name) = (answered.path(), escape(&answered.name));
    Piece {
        html: format!(
            r#"<section class="section answers" aria-labelledby="answers">{}
<ul class="chord-faces">
<li><a class="face-link" href="{to}" tabindex="-1" aria-hidden="true">{}</a><a class="name" href="{to}">{name}</a></li>
</ul>
<p>This working is a song cast for {name}.</p>
</section>
"#,
            heading("answers", "Answers", "Answers"),
            small(answered.dial()).trim_end(),
        ),
        md: format!("- Answers: {}\n", link(&answered.name, &to).md),
    }
}

/// Its station's faces, in casting order, each but its own leading to its
/// entry. A station's only face has no chord. The heading names this
/// navigation alone, so that what follows does not fall under it in the page's
/// outline.
fn chord(site: &Site, entry: &Entry, links: &Links) -> Piece {
    let of: Vec<&Entry> = entry
        .face()
        .and_then(|_| site.place(entry))
        .map(|p| entries_of(p.station, &site.entries))
        .unwrap_or_default()
        .into_iter()
        .filter(|e| site.beside(e, entry))
        .collect();
    if of.len() < 2 {
        return Piece::default();
    }
    let faces: String = of
        .iter()
        .map(|e| {
            let name = escape(&e.name);
            if e.slug == entry.slug {
                let dial = small(e.dial());
                let dial = dial.trim_end();
                format!("<li aria-current=\"page\">{dial}<span class=\"name\">{name}</span></li>\n")
            } else {
                let (dial, to) = (small_linked(e), e.path());
                let dial = dial.trim_end();
                format!("<li>{dial}<a class=\"name\" href=\"{to}\">{name}</a></li>\n")
            }
        })
        .collect();
    let names = of.iter().map(|e| match e.slug == entry.slug {
        true => text(&e.name),
        false => link(&e.name, &e.path()),
    });
    Piece {
        html: format!(
            "<nav class=\"section chord\" aria-labelledby=\"chord\">{}\n<ol class=\"chord-faces\">\n{faces}</ol></nav>\n",
            heading("chord", "Chord", &links.named("chord", "Chord")),
        ),
        md: format!("- Chord: {}\n", join(names, ", ").md),
    }
}

/// The control of a face's two forms. A face starts in its active form.
pub(super) const FORMS: &str = "<div class=\"forms\" role=\"group\" aria-label=\"Form\" hidden><button type=\"button\" data-form=\"active\" aria-pressed=\"true\">Active</button><button type=\"button\" data-form=\"ambient\" aria-pressed=\"false\">Ambient</button></div>\n";

/// What an entry's link to its face's place on the Installation page says.
const INSTALLED: &str = "What it reads, and how it reaches a watch";

/// The face's code, its own page, its prayer, and its place on the
/// Installation page, which says how a face reaches a watch (ADR 0042). No
/// package is offered: the repository keeps none (ADR 0043).
fn data(face: &Face, settings: &Settings, links: &Links) -> Piece {
    let (name, hash, repository) = (&face.name, &face.hash, &settings.repository);
    let tree = format!("{repository}/tree/faces/{name}");
    let prayer = format!("{repository}/tree/wheel/{hash}.xml");
    let own = face_path(face);
    let rows = [
        (
            text("Code"),
            link(&face.watchface, &code(face))
                + " · "
                + link(&format!("faces/{name}/"), &tree)
                + " in the repository",
        ),
        (text("Full screen"), link(&as_typed(settings, &own), &own)),
        (
            links.piece("prayer", "Prayer"),
            link(hash, &prayer) + " in the " + links.piece("escape-wheel", "Escape Wheel"),
        ),
        (
            text(INSTALL.1),
            Piece {
                html: link(INSTALLED, &format!("{}#{name}", INSTALL.0)).html,
                md: link(INSTALLED, INSTALL.0).md,
            },
        ),
    ];
    facts(rows)
}

/// Its tags, each leading to its own page.
fn tags(site: &Site, entry: &Entry) -> Piece {
    let mut out = Piece::default();
    for (facet, values) in entry.facets() {
        let links = values
            .iter()
            .map(|v| link(&site.words.shown(v), &tag_path(facet, v)));
        let links = join(links, ", ");
        let html = links.html.replace("<a ", "<a rel=\"tag\" ");
        let label = facet.label;
        let _ = writeln!(out.html, "<div><dt>{label}</dt><dd>{html}</dd></div>");
        let _ = writeln!(out.md, "- {label}: {}", links.md);
    }
    if !out.html.is_empty() {
        out.html = format!(
            "<dl class=\"tags\" aria-label=\"Tags\">\n{}</dl>\n",
            out.html
        );
    }
    out
}

/// Where it stands in the Wheel, at the page's head.
fn stands(site: &Site, entry: &Entry, place: Option<&Place>) -> Piece {
    let nav = |html: String| format!(r#"<nav class="place" aria-label="Place">{html}</nav>"#);
    if let Some(p) = place {
        let (part, label) = (p.part.path(), &p.part.label);
        let pass = link(&p.pass.name, &format!("{part}#{}", p.pass.anchor()));
        let station = link(&p.station.name, &p.page()).html;
        let titled = match p.station.text {
            Some(_) => link(&p.title(), &p.page()),
            None => text(&p.title()),
        };
        return Piece {
            html: format!(
                r#"{}<div class="station-id"><span class="number">№ {}</span> · {station}</div>"#,
                nav((link(label, &part) + " / " + pass).html),
                p.station.number,
            ),
            md: format!(
                "- Place: {} / {}: {}\n",
                link(label, &part).md,
                p.pass.name,
                titled.md
            ),
        };
    }
    match site.apart_heading(entry) {
        Some(heading) => Piece {
            html: nav(link(heading, &format!("{}#{}", WHEEL.0, anchor(heading))).html),
            md: format!("- Place: {}\n", link(heading, WHEEL.0).md),
        },
        None => Piece::default(),
    }
}

/// An entry's page: its body, and what its head and the lists say of it. It is
/// described by its station's own line, or by what the site holds where that has
/// none, so as not to repeat its title.
pub(super) fn page(site: &Site, entry: &Entry) -> Result<Page, String> {
    let (place, links) = (site.place(entry), site.links_of(entry));
    let body = body(site, entry, &links)?;
    let line = place.as_ref().and_then(|p| p.station.line.clone());
    let described = answering(entry).or_else(|| entry.apart.as_ref().map(|a| a.line.clone()));
    let description = described.or(line);
    let description = description.unwrap_or_else(|| site.settings.summary.clone());
    let path = entry.path();
    let card = entry.dial().map(|face| Card::Entry {
        path: format!("{}card.png", path.trim_start_matches('/')),
        name: entry.name.clone(),
        sign: place.as_ref().map(|place| card::sign(site, entry, place)),
        tree: face_path(face).trim_matches('/').to_owned(),
        instant: format!("{}T10:09:15Z", day(&entry.published)),
        sample: face.sample.clone(),
    });
    let tags = entry.facets().into_iter().flat_map(|(facet, values)| {
        let values = values.into_iter();
        values.map(move |v| (facet.label, site.words.shown(v), v.to_owned()))
    });
    let former = site.redirects.entry(&entry.slug);
    Ok(Page {
        terms: links.taken(),
        name: Some(entry.name.clone()),
        card_alt: card.is_some().then(|| alt(entry)),
        card,
        shared: Some(shared(site, entry)),
        part: place.as_ref().map(|place| place.part.path()),
        published: Some(day(&entry.published)),
        changed: Some(changed(entry)),
        face: entry.kept.as_ref().map(face_path),
        former: former.map(MovedEntry::path),
        tags: tags.collect(),
        ..site.page((&path, &name(entry, &site.parts)), &description, body)
    })
}

/// The page of an entry's face alone and live, over its line, which leads to
/// the entry. Its head is the entry's, where its text is. Its well has no
/// `well-large`, so that no track is drawn, and holds the line after the dial,
/// since the script finds the control of the forms within the well.
pub(super) fn alone(site: &Site, entry: &Entry, face: &Face) -> Page {
    let (path, parts) = (entry.path(), &site.parts);
    let html = format!(
        "<div class=\"well\">\n{}<div class=\"alone-line\"><h1 class=\"alone-name\">{}</h1>{FORMS}<button type=\"button\" class=\"full\" hidden>Full screen</button></div>\n</div>\n",
        canvas(face),
        named(entry, parts).to(&path).html,
    );
    let body = Piece {
        html,
        ..Piece::default()
    };
    let what = format!("{}, alone and live, drawn from its code.", entry.name);
    Page {
        card_alt: Some(alt(entry)),
        shared: Some(shared(site, entry)),
        published: Some(day(&entry.published)),
        ..site.page((&path, &name(entry, parts)), &what, body)
    }
}

/// What an entry's card shows, for a reader who cannot see it.
fn alt(entry: &Entry) -> String {
    let (face, over) = match &entry.answered {
        Some(answered) => (&answered.name, format!("the name {}", entry.name)),
        None => (&entry.name, "its name".to_owned()),
    };
    format!("The watch face {face} on a dark ground, over {over}")
}

/// An entry's title where it is shared: its name, what it is, and what it is
/// for, the first state among its tags.
fn shared(site: &Site, entry: &Entry) -> String {
    let name = &entry.name;
    if let Some(answered) = &entry.answered {
        return format!("{name}, a song cast for {}", answered.name);
    }
    let state = tagged(site, entry, "state").map(|state| format!(" for {state}"));
    format!("{name}, a horological sigil{}", state.unwrap_or_default())
}

/// The day an entry last changed: when it was published, or corrected.
pub(super) fn changed(entry: &Entry) -> String {
    let days = entry.corrected.iter().chain([&entry.published]);
    days.map(day).max().unwrap_or_default()
}

/// The page and its twin.
fn body(site: &Site, entry: &Entry, links: &Links) -> Result<Piece, String> {
    let face = entry.kept.as_ref();
    let place = site.place(entry);
    let way = way(site, entry);
    let stands = stands(site, entry, place.as_ref());
    let from = if site.active && entry.in_first_sequence() {
        let first = link("the first sequence", FIRST_SEQUENCE.0);
        Piece {
            html: format!("<p>From {}.</p>\n", first.html),
            md: format!("\nFrom {}.\n", first.md),
        }
    } else {
        Piece::default()
    };
    // Its station's line, or, for a face with no station, its own, and then
    // its note, so that their terms are the page's first uses. The note tells
    // of the face, so a working that answers it has none.
    let mut intro = Piece::default();
    let station = place.as_ref().and_then(|p| p.station.line.as_deref());
    if let Some(line) = entry.apart_line().or(station) {
        let linked = markdown::link_plain(line, links);
        intro.html = format!("<p class=\"standfirst\">{linked}</p>\n");
        intro.md = format!("\n{line}\n");
    }
    if let Some(apart) = entry.apart.as_ref().filter(|_| entry.face().is_some()) {
        let note = markdown::render_linked(&apart.note, links)?;
        let _ = write!(intro.html, "<div class=\"apart-note\">\n{note}</div>");
        let _ = write!(intro.md, "\n{}\n", apart.note.trim_end());
    }
    let dial = match face {
        Some(face) => dial(face, true),
        None if entry.face().is_some() => format!(
            "<div class=\"well well-unkept\">\n{EMPTY}\n<p class=\"dial-note\">This face's code is not kept yet, so it is not drawn.</p>\n</div>\n"
        ),
        // A working that answers is a song alone.
        None => String::new(),
    };
    let song = entry
        .song
        .as_ref()
        .map(|s| song(&site.settings, s, way.song))
        .unwrap_or_default();
    let answers = answers(entry);
    let (statement, lyrics) = (statement(entry)?, lyrics(entry)?);
    // The facts take their glossary links before the sections, which stand
    // above them.
    let chord = chord(site, entry, links);
    let data = match face {
        Some(face) => data(face, &site.settings, links),
        None if entry.face().is_some() => Piece {
            html: String::new(),
            md: "- Code: not kept yet\n".to_owned(),
        },
        None => Piece::default(),
    };
    let tags = tags(site, entry);
    let sections = sections(entry, links)?;
    // The twin leads up to a whole page.
    let up = match (&place, site.apart_heading(entry)) {
        (Some(p), _) if p.station.text.is_some() => Some(Step::new(&p.title(), &p.page())),
        (Some(p), _) => Some(Step {
            twin: p.part.path(),
            ..Step::new(&p.name(), &p.page())
        }),
        (None, Some(heading)) => Some(Step {
            twin: WHEEL.0.to_owned(),
            ..Step::new(WHEEL.1, &format!("{}#{}", WHEEL.0, anchor(heading)))
        }),
        (None, None) => None,
    };
    let step = |e: &Entry| Step::new(&e.name, &e.path());
    let path = path(way.before.map(step), up, way.after.map(step));

    let shared = face.is_some() || entry.answered.is_some();
    let metadata = if shared || !tags.html.is_empty() {
        format!(
            "<section class=\"section\" aria-labelledby=\"metadata\">{}\n<div class=\"facts\">\n{}{}{}</div></section>\n",
            heading("metadata", "Metadata", "Metadata"),
            data.html,
            tags.html,
            if shared { SHARE } else { "" },
        )
    } else {
        String::new()
    };
    let html = format!(
        r#"<article class="entry">
<div class="entry-opening">
<header class="entry-head">{}<div class="working-id">{}</div><h1>{}</h1>
{}</header>
<div class="entry-face">
{dial}{}{}{}{}</div>
</div>
<div class="entry-body">
{}{}</div>
<div class="entry-end">
{}{metadata}<div class="section"><div class="published">Published {}</div></div>
</div>
{}</article>
"#,
        stands.html,
        format_args!("#{}", entry.thread),
        escape(&entry.name),
        from.html,
        song.html,
        answers.html,
        lyrics.as_ref().map_or_else(String::new, |lyrics| format!(
            "<section class=\"section\" aria-labelledby=\"lyrics\"><h2 class=\"label lyrics-label\" id=\"lyrics\">Lyrics</h2>\n<div class=\"lyrics\">\n{}</div>\n</section>\n",
            lyrics.body.html
        )),
        statement.as_ref().map_or_else(String::new, |s| s
            .html()
            .replacen("<blockquote>", "<blockquote class=\"statement\">", 1)),
        intro.html,
        sections.iter().map(Section::html).collect::<String>(),
        chord.html,
        time(&entry.published),
        path.html,
    );
    let md = format!(
        "# {}\n{}{}\n- Thread: {}\n{}{}{}- Published: {}\n{}{}{}{}{}{}{}",
        entry.name,
        from.md,
        intro.md,
        format_args!("#{}", entry.thread),
        stands.md,
        chord.md,
        answers.md,
        day(&entry.published),
        tags.md,
        data.md,
        statement.iter().map(Section::md).collect::<String>(),
        song.md,
        lyrics.iter().map(Section::md).collect::<String>(),
        sections.iter().map(Section::md).collect::<String>(),
        path.md,
    );
    Ok(Piece { html, md })
}

/// Its words in the feed, which is read away from the site, so that every
/// address is whole. It stands there as on a page of its own.
pub(super) fn feed(entry: &Entry, settings: &Settings, links: &Links) -> Result<String, String> {
    let origin = escape(&settings.origin);
    let set = |s: &Section| format!("<h2>{}</h2>\n{}", escape(s.label), s.body.html);
    let mut out: String = statement(entry)?.iter().map(set).collect();
    if let Some(song) = &entry.song {
        let (title, audio) = (escape(&song.title), song_path(settings, song));
        let _ = write!(
            out,
            "<h2>Song</h2>\n<p>{title}</p>\n<audio controls preload=\"none\" src=\"{origin}{audio}\"></audio>\n"
        );
        if let Some(credit) = &song.credit {
            let _ = writeln!(out, "<p>{}</p>", escape(credit));
        }
    }
    out.extend(lyrics(entry)?.iter().map(set));
    out.extend(sections(entry, &links.page())?.iter().map(set));
    Ok(out
        .replace("<a class=\"term\" href=\"/", "<a href=\"/")
        .replace(" href=\"/", &format!(" href=\"{origin}/"))
        .replace(" href=\"#", &format!(" href=\"{origin}{}#", entry.path())))
}
