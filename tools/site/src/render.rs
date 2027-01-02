//! `site render`: the site, from the checked sources, into a directory. Every
//! page is made first, each with its twin, and then what reads them all: their
//! cards, their frame, the search, and the lists.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::check::Checked;
use crate::destination::Kind;
use crate::entry::{Entry, Song};
use crate::face::Face;
use crate::html::escape;
use crate::markdown::{self, Links};
use crate::output::Output;
use crate::piece::{Piece, link};
use crate::served;
use crate::settings::Settings;
use crate::text;
use crate::tree::Tree;

mod card;
mod copy;
mod entry;
#[cfg(test)]
mod example;
mod feed;
mod frame;
mod home;
mod insights;
mod library;
mod lists;
mod philosophy;
mod places;
mod research;
mod search;
mod station;
mod statistics;
mod tags;
mod thread;
mod wheel;

pub use card::{Card, Cards, Chromium};

/// The file that marks a directory as one `site render` made.
pub const MARK: &str = ".site-render";

/// What to render.
#[derive(Clone, Copy)]
pub enum Mode<'a> {
    /// The preview, with the specimen and with no cards.
    Preview,
    /// The site as it is published, its cards drawn by these.
    Publication(&'a dyn Cards),
}

/// The site's own pages, each by its address and its name.
const WHEEL: (&str, &str) = ("/wheel/", "The Wheel");
const STATIONS: (&str, &str) = ("/wheel/stations/", "Stations");
const THREAD: (&str, &str) = ("/wheel/thread/", "The Thread");
const FIRST_SEQUENCE: (&str, &str) = ("/wheel/first-sequence/", "The first sequence");
const METHOD: (&str, &str) = ("/method/", "The method");
const PHILOSOPHY: (&str, &str) = ("/philosophy/", "Philosophy");
const GLOSSARY: (&str, &str) = ("/glossary/", "Glossary");
const LIBRARY: (&str, &str) = ("/library/", "Library");
const APPROACHES: (&str, &str) = ("/approaches/", "Approaches");
const INSTALL: (&str, &str) = ("/install/", "Installation");
const COLOPHON: (&str, &str) = ("/colophon/", "Colophon");
const STATISTICS: (&str, &str) = ("/statistics/", "Statistics");
const SEARCH: (&str, &str) = ("/search/", "Search");
/// The address under which a face's code is served, and its page.
const FACES: &str = "/faces/";

/// The script that keeps a page's songs from playing over each other.
const SONGS: &str = "<script type=\"module\" src=\"/assets/songs.js\"></script>\n";

/// The site as its pages read it.
struct Site<'a> {
    root: &'a Path,
    sources: &'a Checked,
    /// Whether the first sequence stands on a page of its own.
    active: bool,
    /// The workings the Wheel's pages show.
    current: Vec<Entry>,
    /// The links of the glossary's terms.
    links: Links,
    /// The names an entry's sections link, each with its page: every station's
    /// name as the Wheel writes it, and every face's. A name two stations bear
    /// leads to neither, and a working that answers gives none, since its
    /// title may be a phrase that another page holds.
    names: Vec<(String, String)>,
    /// The small mark.
    mark: String,
    /// The home card's words.
    hook: String,
}

impl std::ops::Deref for Site<'_> {
    type Target = Checked;
    fn deref(&self) -> &Checked {
        self.sources
    }
}

impl<'a> Site<'a> {
    fn new(root: &'a Path, sources: &'a Checked) -> Result<Self, String> {
        let active = sources.first_sequence.is_some();
        let stations: Vec<_> = places::places(&sources.parts).collect();
        let alone = |name: &str| stations.iter().filter(|p| p.station.name == name).count() == 1;
        let stations = stations.iter().filter(|p| alone(&p.station.name));
        let faces = sources
            .entries
            .iter()
            .filter(|entry| entry.face().is_some());
        let names = stations
            .map(|place| (place.station.name.clone(), place.bookmark()))
            .chain(faces.map(|face| (face.name.clone(), face.path())))
            .collect();
        let forms = sources.terms.iter().flat_map(|term| {
            let forms = term.forms.iter();
            forms.map(|form| (form.clone(), term.anchor()))
        });
        Ok(Self {
            root,
            active,
            current: places::current(&sources.entries, active),
            links: Links::new(forms.collect()),
            names,
            mark: read(root, "design/mark-small.svg")?,
            hook: card::hook(sources)?,
            sources,
        })
    }

    fn read(&self, rel: &str) -> Result<String, String> {
        read(self.root, rel)
    }

    /// A page, with the terms its body linked. Make the body first.
    fn page(&self, (path, title): (&str, &str), description: &str, body: Piece) -> Page {
        Page {
            path: path.to_owned(),
            title: title.to_owned(),
            description: description.to_owned(),
            body,
            terms: self.links.taken(),
            ..Page::default()
        }
    }

    /// Whether two workings stand beside each other on chords and walks: once
    /// the first sequence has its page, its workings keep to themselves.
    fn beside(&self, one: &Entry, other: &Entry) -> bool {
        !self.active || one.in_first_sequence() == other.in_first_sequence()
    }

    /// Where the station of the face that pictures a working stands.
    fn place(&self, entry: &Entry) -> Option<places::Place<'_>> {
        places::place(&self.parts, entry.pictured())
    }

    /// The heading of the Wheel's faces with no station, for one of them.
    fn apart_heading(&self, entry: &Entry) -> Option<&str> {
        entry.apart.as_ref().map(|_| self.apart.heading.as_str())
    }

    /// The links of an entry's sections: the glossary's terms and the Wheel's
    /// names, but none to the entry itself or to its own station.
    fn links_of(&self, entry: &Entry) -> Links {
        let own = self
            .links
            .page()
            .with_names(&self.names)
            .except(&entry.path());
        match self.place(entry) {
            Some(place) => own.except(&place.bookmark()),
            None => own,
        }
    }
}

/// A page: where it stands, its body, and what its head and the site's lists
/// say of it.
#[derive(Default)]
struct Page {
    /// Its path, as `/` or `/entries/salt-and-void/`.
    path: String,
    /// Its title, without the site's name.
    title: String,
    description: String,
    /// What it holds. A page with no Markdown has no twin.
    body: Piece,
    /// The anchors of the glossary's terms it links.
    terms: BTreeSet<String>,
    /// Its name where a list wants a shorter one than its title.
    name: Option<String>,
    /// Its own card, and what that shows, for a reader who cannot see it. Any
    /// other page has the home page's.
    card: Option<Card>,
    card_alt: Option<String>,
    /// Its title where it is shared, when that is another: an entry's, which a
    /// feed shows with none of the site around it.
    shared: Option<String>,
    /// The path of the part it is, or is in.
    part: Option<String>,
    /// The day it was published, when it is an entry.
    published: Option<String>,
    /// The day it last changed, when its record says.
    changed: Option<String>,
    /// The address of an entry's kept face, whose counts are this page's too.
    face: Option<String>,
    /// The address it had before, whose counts are this page's too.
    former: Option<String>,
    /// An entry's tags, as the search finds it by them.
    tags: Vec<search::Tag>,
    /// What the search reads in place of the whole body: each place on the
    /// page by its fragment, its title, and its HTML.
    searched: Vec<(String, String, String)>,
    /// Where it leads on, when it stands at a former address.
    redirect: Option<String>,
    /// Whether it is kept out of search engines' results.
    hidden: bool,
}

impl Page {
    fn name(&self) -> &str {
        self.name.as_ref().unwrap_or(&self.title)
    }

    fn full_title(&self) -> String {
        match self.path.as_str() {
            "/" => self.title.clone(),
            _ => format!("{} · escapewheel.org", self.title),
        }
    }

    fn has_twin(&self) -> bool {
        !self.body.md.is_empty()
    }
}

/// A page's article, under its title.
fn article(class: &str, title: &str, body: &str) -> String {
    format!(
        "<article class=\"{class}\">\n<h1>{}</h1>\n{body}</article>\n",
        escape(title)
    )
}

/// Every page of the site, in the order its lists give them. The glossary
/// follows every page whose terms it locates.
fn pages(site: &Site) -> Result<Vec<Page>, String> {
    let mut pages = vec![home::page(site)?, wheel::index(site)?];
    pages.extend(thread::stations(site));
    pages.extend(thread::thread(site));
    pages.extend(thread::first(site)?);
    for i in 0..site.parts.len() {
        pages.push(wheel::part(site, i)?);
    }
    for place in places::places(&site.parts) {
        pages.extend(station::page(site, &place)?);
    }
    pages.extend([copy::method(site)?, philosophy::index(site)?]);
    pages.extend(philosophy::essays(site)?);
    for entry in &site.entries {
        let page = entry::page(site, entry);
        pages.push(page.map_err(|e| format!("entries/{}: {e}", entry.slug))?);
    }
    pages.extend([
        copy::colophon(site)?,
        copy::install(site)?,
        copy::approaches(site)?,
    ]);
    pages.extend(copy::first_turn(site)?);
    pages.extend(tags::pages(site));
    pages.extend(library::page(site));
    pages.extend(library::texts(site)?);
    pages.extend(research::list(site));
    pages.extend(research::studies(site));
    pages.push(library::glossary(site, &pages)?);
    Ok(pages)
}

/// A page at each former address, which leads to the page it named and takes
/// the bookmark it is opened at along. It is in no list, and its counts are
/// that page's.
fn moved(site: &Site) -> Vec<Page> {
    let entries = site.redirects.entries.iter();
    let entries = entries.map(|moved| (moved.path(), Kind::Working.path(&moved.entry)));
    let stations = site.redirects.stations.iter();
    let stations = stations.map(|moved| (moved.path(), Kind::Station.path(&moved.station)));
    let moved = entries.chain(stations).map(|(old, to)| {
        let title = site.destinations[&to].title.clone();
        (old, to, title)
    });
    let pages = moved.chain(philosophy::moved(site));
    pages
        .map(|(old, to, title)| {
            let leads = link(&title, &to);
            let body = Piece {
                html: format!("<h1>{}</h1>\n", leads.html),
                md: format!("{}\n", leads.md),
            };
            Page {
                redirect: Some(to),
                ..site.page((&old, &title), &title, body)
            }
        })
        .collect()
}

/// Renders the site from its `sources` at `root` into `out`, then checks the
/// output, and weighs it unless it is a preview.
///
/// # Errors
///
/// Every problem with the output, or why it could not be written.
pub fn render(root: &Path, sources: &Checked, out: &Path, mode: Mode) -> Result<(), Vec<String>> {
    let preview = matches!(mode, Mode::Preview);
    let unkept = sources.entries.iter();
    let unkept = unkept.filter(|entry| entry.kept.is_none() && entry.face().is_some());
    let why = "its face's code is not kept yet, so it cannot be published";
    let unkept: Vec<String> = unkept
        .map(|entry| format!("{}: {why}", entry.file()))
        .collect();
    if !preview && !unkept.is_empty() {
        return Err(unkept);
    }
    let one = |e: String| vec![e];
    let site = Site::new(root, sources).map_err(one)?;
    prepare(out)
        .and_then(|()| assets(&site, out, mode))
        .and_then(|()| write_pages(&site, out, mode))
        .map_err(one)?;

    // The host serves the audio and the counts.
    let (audio, counts) = (&site.settings.audio, &site.settings.counts);
    for (what, path) in [("audio", audio), ("counts", counts)] {
        if out.join(path.trim_start_matches('/')).exists() {
            return Err(vec![format!(
                "{path}: the render writes nothing under the {what} path, which the host serves"
            )]);
        }
    }
    crate::assets::version(out).map_err(one)?;
    let offer = site.offer.as_ref();
    Output {
        root: out,
        origin: &site.settings.origin,
        cards: !preview,
        hosted: &[audio, counts],
        checkout: offer.and_then(|offer| offer.checkout.as_ref()),
    }
    .check()?;
    if !preview {
        weigh(out, CEILING).map_err(one)?;
    }
    Ok(())
}

/// Writes every page, and what reads them all.
fn write_pages(site: &Site, out: &Path, mode: Mode) -> Result<(), String> {
    let mut pages = pages(site)?;
    let search = search::page(site, &pages);
    pages.push(statistics::page(site, &pages, &search)?);
    let mut others = moved(site);
    others.push(search);
    // A missing page leads back to the directory of the Wheel's zones.
    let missing = "Nothing is kept at this address.";
    let html = format!(
        "{}<h2 class=\"label\">{}</h2>\n{}",
        article("colophon", "Not here", &format!("<p>{missing}</p>\n")),
        WHEEL.1,
        wheel::zones(site)
    );
    let bare = |html| Piece {
        html,
        md: String::new(),
    };
    others.push(Page {
        hidden: true,
        ..site.page(("/404.html", "Not here"), missing, bare(html))
    });
    if matches!(mode, Mode::Preview) {
        let specimen = bare(site.read("design/specimen/specimen.html")?);
        let what = "The design system's specimen, for review.";
        others.push(site.page(("/design/", "Specimen"), what, specimen));
    }

    let cards = card::draw(site, out, mode, &pages)?;
    let mut addresses = BTreeSet::new();
    for page in pages.iter().chain(&others) {
        if !addresses.insert(&page.path) {
            return Err(format!("{}: two pages have this address", page.path));
        }
    }
    let frame = frame::Frame::new(site, &cards, &pages, &others)?;
    for page in pages.iter().chain(&others) {
        frame.write(out, page)?;
    }
    for entry in &site.entries {
        if let Some(face) = &entry.kept {
            frame.write_face(out, &face_path(face), &entry::alone(site, entry, face))?;
        }
    }
    let mut lists = vec![
        ("assets/search.json", search::index(site, &pages)?),
        ("sitemap.xml", lists::sitemap(site, &pages)),
        ("llms.txt", lists::llms(site, &pages)),
        ("robots.txt", lists::robots(site)),
        ("feed.xml", feed::entries(site)?),
    ];
    if !site.studies.is_empty() {
        lists.push(("research/feed.xml", feed::research(site)));
    }
    let security = lists::security(site);
    lists.extend(security.map(|text| (".well-known/security.txt", text)));
    for (file, text) in lists {
        write(out, file, text.as_bytes())?;
    }
    Ok(())
}

/// Writes what the pages draw from: the stylesheet and scripts, the renderer,
/// the marks, the fonts, every kept face, and the figures of the Library and
/// the Research.
fn assets(site: &Site, out: &Path, mode: Mode) -> Result<(), String> {
    let root = site.root;
    write(out, "assets/site.css", stylesheet(root)?.as_bytes())?;
    let copy = |from: &str, to: &str| {
        let bytes = fs::read(root.join(from)).map_err(|e| format!("{from}: {e}"))?;
        write(out, to, &bytes)
    };
    for (dir, kind) in [("site", ".js"), ("design/fonts", ".woff2")] {
        let to = dir
            .strip_prefix("design/")
            .map_or(String::new(), |dir| format!("{dir}/"));
        for name in names(root, dir)? {
            if name.ends_with(kind) {
                copy(&format!("{dir}/{name}"), &format!("assets/{to}{name}"))?;
            }
        }
    }
    copy("vendor/wff_web/dist/index.js", "assets/wff_web.js")?;
    copy("design/mark.svg", "assets/mark.svg")?;
    copy("design/mark-small.svg", "assets/mark-small.svg")?;
    // The small mark as the two images a browser asks for by name: the tab's
    // icon for one that reads no SVG, and the icon of a home screen.
    copy("design/favicon.ico", "favicon.ico")?;
    copy("design/apple-touch-icon.png", "apple-touch-icon.png")?;
    let kept = site.entries.iter().filter_map(|entry| entry.kept.as_ref());
    let kept = kept.map(|face| (face.name.clone(), face.sample.to_string()));
    let mut faces: BTreeMap<String, String> = kept.collect();
    if matches!(mode, Mode::Preview) {
        let specimen = site.read("design/specimen/faces.txt")?;
        for name in specimen
            .lines()
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            faces.entry(name.to_owned()).or_default();
        }
    }
    for (face, sample) in &faces {
        copy_face(root, face, sample, out)?;
    }
    for text in &site.library.texts {
        for (file, bytes) in &text.figures {
            write(out, &format!("{}{file}", &text.assets()[1..]), bytes)?;
        }
    }
    for study in &site.studies {
        for (file, bytes) in &study.evidence {
            write(out, &format!("{}{file}", &study.assets()[1..]), bytes)?;
        }
    }
    Ok(())
}

/// The names in the directory `rel`, in order.
fn names(root: &Path, rel: &str) -> Result<Vec<String>, String> {
    let mut tree = Tree::new(root);
    let names = tree.names(rel);
    tree.sound(Some(names))
        .map_err(|problems| problems.join("; "))
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))
}

fn write(out: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    let path = out.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// What a face draws from, as its `resources.json` lists it.
#[derive(Deserialize, Serialize)]
struct Resources {
    assets: Vec<Asset>,
    #[serde(default)]
    strings: Vec<String>,
    xml: String,
}

#[derive(Deserialize, Serialize)]
struct Asset {
    key: String,
    path: String,
}

/// Copies of a kept face what drawing it needs, its images and fonts served
/// lighter (see [`served`]). The resource `preview`, the still bundled in every
/// package, is left out unless a file of the face names it. Every other is
/// kept, since the XML may name one by an expression.
fn copy_face(root: &Path, name: &str, sample: &str, out: &Path) -> Result<(), String> {
    let tree = format!("faces/{name}/face");
    let target = out.join("faces").join(name);
    let file = |rel: &str| {
        let at = format!("{tree}/{rel}");
        if rel.contains("..") || Path::new(rel).has_root() {
            return Err(format!("{at} leaves the tree"));
        }
        fs::read(root.join(&at)).map_err(|e| format!("{at}: {e}"))
    };
    let parsed = |rel: &str, e: &dyn std::fmt::Display| format!("{tree}/{rel}: {e}");
    let map = "resources.json";
    let mut kept: Resources = serde_json::from_slice(&file(map)?).map_err(|e| parsed(map, &e))?;
    // What may be drawn: every text and attribute's value of the face's XML, and
    // its sample data.
    let mut written = vec![sample.to_owned()];
    let mut any = false;
    for rel in kept.strings.iter().chain([&kept.xml]) {
        let bytes = file(rel)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| parsed(rel, &e))?;
        let xml = roxmltree::Document::parse(text).map_err(|e| parsed(rel, &e))?;
        for node in xml.descendants() {
            written.extend(node.attributes().map(|a| a.value().to_owned()));
            written.extend(node.text().filter(|_| node.is_text()).map(str::to_owned));
            // A date in another language has its own letters.
            any |= node.has_attribute("locales");
        }
        write(&target, rel, &bytes)?;
    }
    any |= written.iter().any(|text| served::any_letter(text));
    let named = written
        .iter()
        .any(|w| w.rsplit('/').next() == Some("preview"));
    kept.assets.retain(|asset| named || asset.key != "preview");
    for Asset { path, .. } in &kept.assets {
        let mut bytes = file(path)?;
        if path.ends_with(".png") {
            bytes = served::png(&bytes).map_err(|e| parsed(path, &e))?;
        } else if path.ends_with(".ttf") && !any {
            bytes = served::font(&bytes, &written).map_err(|e| parsed(path, &e))?;
        }
        write(&target, path, &bytes)?;
    }
    let text = serde_json::to_string_pretty(&kept).map_err(|e| e.to_string())?;
    write(&target, map, format!("{text}\n").as_bytes())
}

/// Makes `out` ready: refuses one holding files `site render` did not make.
fn prepare(out: &Path) -> Result<(), String> {
    if out.exists() {
        let holds = fs::read_dir(out)
            .map_err(|e| format!("{}: {e}", out.display()))?
            .next()
            .is_some();
        if holds && !out.join(MARK).exists() {
            return Err(format!(
                "{} holds files site render did not make; render into an empty or new directory",
                out.display()
            ));
        }
        fs::remove_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    fs::write(out.join(MARK), "").map_err(|e| format!("{}: {e}", out.display()))
}

/// The site's stylesheet: the tokens, then every component in name order.
fn stylesheet(root: &Path) -> Result<String, String> {
    // The served file's first line from before the tokens were written as CSS.
    // It may go once a page may change: each names the file by its bytes.
    let mut css = String::from("/* Written by tools/tokens from design/. Do not edit. */\n");
    css.push_str(&read(root, "design/tokens.css")?);
    let components = "design/components";
    for name in names(root, components)? {
        if name.ends_with(".css") {
            css += &read(root, &format!("{components}/{name}"))?;
        }
    }
    Ok(css)
}

/// A bookmark on each section of `written`, made from its heading's words.
fn sections(written: &str) -> Vec<(usize, String)> {
    let headings = markdown::headings(written).into_iter();
    let sections = headings.filter(|heading| matches!(heading.level, 2 | 3));
    sections
        .map(|heading| (heading.at, text::anchor(&heading.words)))
        .collect()
}

/// A face's address, as `/faces/<name>/`.
fn face_path(face: &Face) -> String {
    format!("{FACES}{}/", face.name)
}

/// An address as a reader types it: the origin's host, then the path, as
/// `escapewheel.org/faces/x/`.
fn as_typed(settings: &Settings, path: &str) -> String {
    let host = settings
        .origin
        .split_once("://")
        .map_or(settings.origin.as_str(), |(_, host)| host);
    format!("{host}{path}")
}

/// A face's dial, with the canvas the face is drawn on, as every page that
/// draws a face sets it.
fn canvas(face: &Face) -> String {
    let (w, h) = face.size;
    format!(
        "<div class=\"dial\"><canvas data-face=\"{}\" data-width=\"{w}\" data-height=\"{h}\" data-sample=\"{}\"></canvas></div>\n",
        escape(&face_path(face)),
        escape(&face.sample.to_string()),
    )
}

/// A face's well: its dial, with the canvas the face is drawn on. A large
/// well also holds the control of the face's two forms, the active and the
/// ambient, which names both and shows which is chosen; it is hidden until
/// the face is drawn. The well holds no caption: a face that is not drawn
/// leaves it an empty instrument.
fn dial(face: &Face, large: bool) -> String {
    let mut out = format!(
        "<div class=\"well{}\">\n{}",
        if large { " well-large" } else { "" },
        canvas(face),
    );
    if large {
        out.push_str(entry::FORMS);
    }
    out.push_str("</div>\n");
    out
}

/// An empty dial: a face whose code is not kept yet, with no picture in its
/// place.
const EMPTY: &str =
    "<div class=\"dial dial-empty\" role=\"img\" aria-label=\"Face not kept yet\"></div>";

/// A small dial: the face drawn live, or, while its code is not kept, an
/// empty well.
fn small(face: Option<&Face>) -> String {
    match face {
        Some(face) => dial(face, false),
        None => format!("<div class=\"well\">{EMPTY}</div>\n"),
    }
}

/// An entry's small dial, which leads to it as the entry's name beside it
/// does. The name is the link a keyboard and a screen reader meet; the dial
/// is the same link for a pointer, so it is kept out of both.
fn small_linked(entry: &Entry) -> String {
    format!(
        "<a class=\"face-link\" href=\"{}\" tabindex=\"-1\" aria-hidden=\"true\">{}</a>\n",
        entry.path(),
        small(entry.dial()).trim_end()
    )
}

/// The share action, under an entry's data: one button, which
/// `site/share.js` shows where the device can share or copy a link, and a
/// place for its quiet word that the link was copied. The paragraph keeps
/// its height while the button is hidden, so nothing moves when it shows.
const SHARE: &str = "<p class=\"share\"><button type=\"button\" hidden>Share this entry</button><span role=\"status\"></span></p>\n<script type=\"module\" src=\"/assets/share.js\"></script>\n";

/// The face's code, as served beside the pages.
fn code(face: &Face) -> String {
    format!("/faces/{}/{}", face.name, face.watchface)
}

/// A mark of one of the Braid's strands, named by its class: an open circle
/// for the clearing, a closed one for the charging, and a ringed dot for the
/// third force.
fn strand_mark(strand: &str) -> String {
    format!("<span class=\"strand-mark {strand}\" aria-hidden=\"true\"></span>")
}

/// What a working that answers is, in a line: the face it answers, and its own.
fn answering(entry: &Entry) -> Option<String> {
    let answered = entry.answered.as_ref()?;
    Some(format!("A song cast for {}. {}", answered.name, entry.line))
}

/// What an entry is, in a line: its place in the Wheel, its station, and the
/// station's line, when it has one; or, for a face with no station, its own
/// line.
fn describe(site: &Site, entry: &Entry) -> String {
    if let Some(answers) = answering(entry) {
        return answers;
    }
    if let Some(apart) = &entry.apart {
        return apart.line.clone();
    }
    let Some(place) = site.place(entry) else {
        return format!("{}.", entry.name);
    };
    let line = place.station.line.iter().map(|line| format!(" {line}"));
    format!(
        "{}, {}: {}.{}",
        place.part.label,
        place.pass.name,
        place.station.name,
        line.collect::<String>()
    )
}

/// The first of an entry's tags in a facet, as the site shows it.
fn tagged(site: &Site, entry: &Entry, facet: &str) -> Option<String> {
    let facets = entry.facets();
    let (_, values) = facets.into_iter().find(|(f, _)| f.key == facet)?;
    values.first().map(|value| site.words.shown(value))
}

/// Publication order for the feed and the home page: the newest day first,
/// and on one day the later casting first.
fn publication_order(entries: &[Entry]) -> impl Iterator<Item = &Entry> {
    let mut by_day: Vec<_> = entries.iter().collect();
    by_day.sort_by_key(|entry| (entry.published, entry.thread));
    by_day.into_iter().rev()
}

/// A term's name as the alphabet orders it: in lowercase, without a
/// transliteration's marks and without a leading "The", so that "The Braid"
/// stands under B.
fn alphabetical(name: &str) -> String {
    let lower = text::unmarked(name);
    lower.strip_prefix("the ").unwrap_or(&lower).to_owned()
}

/// A song's player, by what a reader who cannot see it is told it plays.
fn audio(site: &Site, song: &Song, label: &str) -> String {
    format!(
        r#"<audio controls preload="none" src="{}" aria-label="{}"></audio>"#,
        escape(&entry::song_path(&site.settings, song)),
        escape(label),
    )
}

fn day(value: &toml::value::Datetime) -> String {
    text::date(value).unwrap_or_default()
}

/// A day, as the page marks it.
fn time(value: &toml::value::Datetime) -> String {
    let day = day(value);
    format!("<time datetime=\"{day}\">{day}</time>")
}

fn date(value: &toml::value::Datetime) -> Piece {
    Piece {
        html: time(value),
        md: day(value),
    }
}

/// The most the published site may weigh: WeForge Pages refuses a site
/// above 128 MiB, and this meets that at home, with a message.
pub const CEILING: u64 = 112 * 1024 * 1024;

/// Refuses a rendering at `out` above `ceiling` bytes, naming its five
/// heaviest files.
///
/// # Errors
///
/// The weight and the five heaviest files, by size and then by path, when
/// the files of `out` come to more than `ceiling` bytes; or why `out` could
/// not be read.
pub fn weigh(out: &Path, ceiling: u64) -> Result<(), String> {
    let mut files = Vec::new();
    for name in crate::assets::files(out)? {
        let meta = fs::metadata(out.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        files.push((meta.len(), name));
    }
    let total: u64 = files.iter().map(|(bytes, _)| bytes).sum();
    if total <= ceiling {
        return Ok(());
    }
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let heaviest: Vec<String> = files
        .iter()
        .take(5)
        .map(|(bytes, name)| format!("{name} ({bytes})"))
        .collect();
    Err(format!(
        "the site comes to {total} bytes, above its ceiling of {ceiling}; its heaviest files: {}",
        heaviest.join(", ")
    ))
}
