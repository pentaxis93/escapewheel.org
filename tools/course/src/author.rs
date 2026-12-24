use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::num::NonZeroU32;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd, html};
use serde::Deserialize;
use site::check::{self, Checked};
use site::git::Git;
use site::html::{escape, fill};
use site::song::{self, Served};
use site::source::{self, Entry, Settings, Station, sha256};
use tempfile::{Builder, TempDir};

use crate::edition::{Casting, EditionError, Lesson, LessonNo, Source, validate_edition};
use crate::inventory::{Inventory, VERSION};

const TEMPLATE: &str = include_str!("../templates/station.md");
const ORIGIN: &str = "https://escapewheel.org";
const RID: &str = "rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6";
const TEACHING: [(&str, &str, &str); 4] = [
    ("/", "The door", "site/copy/door.md"),
    ("/method/", "The method", "site/copy/method.md"),
    ("/philosophy/", "Philosophy", "site/copy/philosophy.md"),
    ("/wheel/", "The Wheel", "site/wheel/0-hub.md"),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Workspace,
    Site,
    Source,
    Layout,
    Header,
    Sections,
    Markup,
    Casting,
    Readiness,
    Sequence,
    Teaching,
    Publication,
    Page,
    Audio,
    Media,
    Review,
    Inventory,
    Pack,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Workspace => "Use a protected private root outside Git and the site checkout.",
            Self::Site => "The checked site sources are invalid.",
            Self::Source => "The site must be a clean checkout at a recorded revision.",
            Self::Layout => "The private root has missing, unexpected, or unsafe files.",
            Self::Header => "The lesson header is invalid.",
            Self::Sections => {
                "Each lesson needs Activity, Journal, and Teaching sections in order."
            }
            Self::Markup => "A lesson contains unsafe markup or an unapproved link.",
            Self::Casting => "The entry does not match the selected station and casting.",
            Self::Readiness => "The casting needs a kept face and a song with lyrics.",
            Self::Sequence => {
                "The edition changes the released prefix or skips a lesson or station."
            }
            Self::Teaching => "An approved teaching source is missing or invalid.",
            Self::Publication => "The source checkout does not match the Pages publication.",
            Self::Page => "A live page or practice section differs from the checked publication.",
            Self::Audio => "A live song did not match its checked size and digest.",
            Self::Media => {
                "A demonstration is missing, incomplete, or differs from its declared digest."
            }
            Self::Review => "Review the current preview and place its digest in approved.sha256.",
            Self::Inventory => "A previous edition inventory or file is invalid.",
            Self::Pack => "A complete new edition could not be installed.",
        })
    }
}

impl std::error::Error for Error {}

/// Expected public HTML from a Pages publication of one source revision.
pub trait Publication {
    fn revision(&self) -> &str;
    fn page(&self, path: &str) -> Option<Vec<u8>>;
}

pub struct LivePublication {
    repository: TempDir,
    revision: String,
}

impl LivePublication {
    pub fn fetch() -> Result<Self, Error> {
        let repository = tempfile::tempdir().map_err(|_| Error::Publication)?;
        let env = [("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned())];
        let git = Git::new(repository.path(), &env);
        let seed = site::publish::seed_url(RID);
        git.run(&["init", "--quiet"])
            .map_err(|_| Error::Publication)?;
        git.run(&[
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=30",
            "fetch",
            "--quiet",
            "--depth=1",
            "--no-tags",
            &seed,
            "refs/heads/pages",
        ])
        .map_err(|_| Error::Publication)?;
        let message = git
            .run(&["show", "-s", "--format=%s", "FETCH_HEAD"])
            .map_err(|_| Error::Publication)?;
        let revision = message
            .strip_prefix("Publish main at ")
            .filter(|value| git_hash(value))
            .ok_or(Error::Publication)?
            .to_owned();
        Ok(Self {
            repository,
            revision,
        })
    }
}

impl Publication for LivePublication {
    fn revision(&self) -> &str {
        &self.revision
    }

    fn page(&self, path: &str) -> Option<Vec<u8>> {
        let path = path.strip_prefix('/')?;
        if !path.ends_with('/') && !path.is_empty() {
            return None;
        }
        let git = Git::new(self.repository.path(), &[]);
        git.bytes(&["show", &format!("FETCH_HEAD:{path}index.html")])
            .ok()
    }
}

pub struct Author {
    root: PathBuf,
    site: PathBuf,
    settings: Settings,
    checked: Checked,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    number: LessonNo,
    kind: Kind,
    seq: u32,
    slug: String,
    position: usize,
    sources: Vec<String>,
    #[serde(default)]
    starts_new_pass: bool,
    video: Option<Video>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Station,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Video {
    bytes: u64,
    sha256: String,
    text: String,
}

struct Selection<'a> {
    entry: &'a Entry,
    face: String,
    page: String,
    sources: Vec<&'static str>,
}

struct Candidate<'a> {
    inventory: Inventory,
    files: BTreeMap<String, Vec<u8>>,
    selections: Vec<Selection<'a>>,
    previous: Option<Previous>,
}

struct Previous {
    generation: u32,
    inventory: Inventory,
    files: BTreeMap<String, Vec<u8>>,
}

impl Author {
    pub fn open(root: &Path, site: &Path) -> Result<Self, Error> {
        let root = private_root(root)?;
        let site = fs::canonicalize(site).map_err(|_| Error::Source)?;
        if root.starts_with(&site) || site.starts_with(&root) {
            return Err(Error::Workspace);
        }
        let revision = clean_revision(&site)?;
        let settings = source::settings(&site).map_err(|_| Error::Site)?;
        if settings.origin != ORIGIN {
            return Err(Error::Site);
        }
        let checked = check::check(&site).map_err(|_| Error::Site)?;
        Ok(Self {
            root,
            site,
            settings,
            checked,
            revision,
        })
    }

    /// The next lesson and the currently ready castings, for local display.
    pub fn suggest(&self) -> Result<String, Error> {
        let candidate = self.candidate()?;
        let number = u32::try_from(candidate.inventory.lessons.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or(Error::Sequence)?;
        let seq = match candidate.inventory.lessons.last().map(|l| &l.source) {
            None => 0,
            Some(Source::Station(casting)) => casting.seq.checked_add(1).ok_or(Error::Sequence)?,
        };
        let stations = self.stations();
        let Some(station) = stations.get(&seq) else {
            return Ok(format!(
                "Lesson {number}. A new pass requires an explicit editorial decision.\n"
            ));
        };
        let mut lines = format!(
            "Lesson {number} · {} · seq {seq} of the course\n",
            station.name
        );
        let first_pass = !candidate
            .inventory
            .lessons
            .iter()
            .any(|l| l.starts_new_pass);
        let mut first_ready = None;
        for (index, face) in station.faces.iter().enumerate() {
            let position = index + 1;
            if first_pass && seq < 7 && position != 2 {
                continue;
            }
            let casting = Casting {
                seq,
                slug: face.clone(),
                position,
            };
            if let Ok(entry) = self.resolve(&casting) {
                lines.push_str(&format!(
                    "{position}: {} ({})\n",
                    entry.facts.name, entry.slug
                ));
                first_ready.get_or_insert(casting);
            }
        }
        if let Some(casting) = first_ready {
            let slug = casting.slug;
            let position = casting.position;
            lines.push_str(&format!(
                "\nCopy the Markdown inside the fence into lessons/{number}.md.\n\n\
                 ```markdown\n+++\nnumber = {number}\nkind = \"station\"\n\
                 seq = {seq}\nslug = \"{slug}\"\nposition = {position}\nsources = []\n+++\n\n\
                 ## Activity\n\n## Journal\n\n## Teaching\n```\n"
            ));
        } else {
            lines.push_str("No casting is ready for this lesson.\n");
        }
        Ok(lines)
    }

    /// Prints changed rendered lessons and the digest the operator can approve.
    pub fn preview(&self) -> Result<String, Error> {
        let candidate = self.candidate()?;
        if candidate.inventory.lessons.is_empty() {
            return Err(Error::Sequence);
        }
        let mut result = String::new();
        for (path, bytes) in &candidate.files {
            let before = candidate
                .previous
                .as_ref()
                .and_then(|old| old.files.get(path));
            if before == Some(bytes) {
                continue;
            }
            result.push_str(&format!("Changes to {path}\n"));
            if path.ends_with(".html") {
                if let Some(before) = before {
                    let number = path
                        .split('/')
                        .next()
                        .and_then(parse_number)
                        .ok_or(Error::Inventory)?;
                    let number =
                        crate::edition::LessonNo(number.try_into().map_err(|_| Error::Inventory)?);
                    let page =
                        crate::reader::lesson_document(number, &String::from_utf8_lossy(before));
                    for line in page.lines() {
                        result.push_str(&format!("-{line}\n"));
                    }
                }
                let number = path
                    .split('/')
                    .next()
                    .and_then(parse_number)
                    .ok_or(Error::Inventory)?;
                let number =
                    crate::edition::LessonNo(number.try_into().map_err(|_| Error::Inventory)?);
                let page = crate::reader::lesson_document(number, &String::from_utf8_lossy(bytes));
                for line in page.lines() {
                    result.push_str(&format!("+{line}\n"));
                }
            } else {
                result.push_str(&format!("SHA-256 {}\n", sha256(bytes)));
            }
        }
        if let Some(previous) = &candidate.previous {
            for path in previous
                .files
                .keys()
                .filter(|path| !candidate.files.contains_key(*path))
            {
                result.push_str(&format!("Removed {path}\n"));
            }
        }
        result.push_str(&format!(
            "Review digest {}\n",
            candidate.inventory.review_digest
        ));
        Ok(result)
    }

    pub fn verify(&self, publication: &dyn Publication, served: &dyn Served) -> Result<(), Error> {
        self.verify_candidate(&self.candidate()?, publication, served)
    }

    pub fn pack(&self, publication: &dyn Publication, served: &dyn Served) -> Result<u32, Error> {
        let candidate = self.candidate()?;
        self.verify_candidate(&candidate, publication, served)?;
        let approval = read(&self.root.join("approved.sha256"), Error::Review)?;
        if std::str::from_utf8(&approval)
            .map_err(|_| Error::Review)?
            .trim()
            != candidate.inventory.review_digest
        {
            return Err(Error::Review);
        }
        if let Some(previous) = &candidate.previous
            && previous.inventory == candidate.inventory
        {
            return Ok(previous.generation);
        }
        let generation = candidate
            .previous
            .as_ref()
            .map_or(0, |previous| previous.generation)
            .checked_add(1)
            .ok_or(Error::Pack)?;
        install(&self.root.join("editions"), generation, candidate)
    }

    /// The course's stations, by the numbers its lessons give them: the ones
    /// the Wheel's stations had when the course began, which the site keeps in
    /// its list of old addresses. The Map numbers its stations afresh as they
    /// are added, and the course's order stays as it was released.
    fn stations(&self) -> BTreeMap<u32, &Station> {
        self.checked
            .redirects
            .stations
            .iter()
            .filter_map(|moved| {
                let station = self
                    .checked
                    .parts
                    .iter()
                    .flat_map(source::Part::stations)
                    .find(|station| station.slug() == moved.station)?;
                Some((moved.from, station))
            })
            .collect()
    }

    /// The entry a lesson names. A lesson written since the entries took their
    /// faces' names gives the face; a released one keeps the address the entry
    /// had, which holds its station's number.
    fn resolve(&self, casting: &Casting) -> Result<&Entry, Error> {
        let old = self
            .checked
            .redirects
            .entries
            .iter()
            .find(|moved| moved.from == casting.slug);
        if old.is_some_and(|moved| moved.legacy_seq != casting.seq) {
            return Err(Error::Casting);
        }
        let slug = old.map_or(casting.slug.as_str(), |moved| moved.entry.as_str());
        let (entry, face) = self
            .checked
            .entries
            .iter()
            .find(|(entry, _)| entry.slug == slug)
            .ok_or(Error::Casting)?;
        let index = casting.position.checked_sub(1).ok_or(Error::Casting)?;
        let stations = self.stations();
        let station = stations.get(&casting.seq).ok_or(Error::Casting)?;
        let cast = station.faces.get(index).ok_or(Error::Casting)?;
        if entry.face() != Some(cast.as_str()) {
            return Err(Error::Casting);
        }
        if face.is_none()
            || entry
                .lyrics
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
            || entry.facts.song.is_none()
        {
            return Err(Error::Readiness);
        }
        Ok(entry)
    }

    fn teaching_sources(
        &self,
        paths: &[String],
    ) -> Result<Vec<(&'static str, &'static str)>, Error> {
        if paths.is_empty() {
            return Err(Error::Teaching);
        }
        let mut seen = BTreeSet::new();
        paths
            .iter()
            .map(|path| {
                let (route, title, source) = TEACHING
                    .iter()
                    .copied()
                    .find(|(route, _, _)| *route == path)
                    .ok_or(Error::Teaching)?;
                if !seen.insert(route)
                    || fs::read_to_string(self.site.join(source))
                        .map_err(|_| Error::Teaching)?
                        .trim()
                        .is_empty()
                {
                    return Err(Error::Teaching);
                }
                Ok((route, title))
            })
            .collect()
    }

    fn candidate(&self) -> Result<Candidate<'_>, Error> {
        let previous = previous(&self.root.join("editions"))?;
        let stations = self.stations();
        let lessons_dir = self.root.join("lessons");
        let inputs = listed(&lessons_dir, Error::Layout)?;
        let mut lessons = Vec::new();
        let mut files = BTreeMap::new();
        let mut reviewed_inputs = BTreeMap::new();
        let mut selections = Vec::new();
        let mut claimed = BTreeSet::new();
        let mut numbered = BTreeMap::new();
        for name in &inputs {
            if let Some(stem) = name.strip_suffix(".md") {
                numbered.insert(parse_number(stem).ok_or(Error::Layout)?, name);
            }
        }
        for (number, name) in numbered {
            claimed.insert(name.clone());
            let bytes = read(&lessons_dir.join(name), Error::Layout)?;
            let text = std::str::from_utf8(&bytes).map_err(|_| Error::Header)?;
            let (header, sections) = lesson_text(text)?;
            if header.number.0.get() != number {
                return Err(Error::Sequence);
            }
            let source = match header.kind {
                Kind::Station => Source::Station(Casting {
                    seq: header.seq,
                    slug: header.slug,
                    position: header.position,
                }),
            };
            let Source::Station(casting) = &source;
            let entry = self.resolve(casting)?;
            let station = stations.get(&casting.seq).ok_or(Error::Casting)?;
            let face = format!("/faces/{}/", entry.pictured());
            let page = format!("/entries/{}/", entry.slug);
            // The lesson's link is the address it names, so that a released
            // lesson's page stays as it was; an old address leads on to `page`.
            let song_page = format!("/entries/{}/#song", casting.slug);
            let approved = self.teaching_sources(&header.sources)?;
            let mut allowed: Vec<String> = approved
                .iter()
                .map(|(route, _)| (*route).to_owned())
                .collect();
            allowed.extend([face.clone(), song_page.clone()]);
            let render = |text: &str| markdown(text, &self.settings.origin, &allowed);
            let mut video_html = String::new();
            if let Some(video) = header.video {
                let name = format!("{number}.mp4");
                let bytes = read(&lessons_dir.join(&name), Error::Media)?;
                if bytes.len() as u64 != video.bytes
                    || sha256(&bytes) != video.sha256
                    || !complete_mp4(&bytes)
                {
                    return Err(Error::Media);
                }
                video_html = format!(
                    "<h3>Demonstration</h3>\n<video controls preload=\"none\" src=\"video.mp4\"></video>\n{}",
                    render(&video.text)?
                );
                reviewed_inputs.insert(format!("lessons/{name}"), video.sha256);
                files.insert(format!("{number}/video.mp4"), bytes);
                claimed.insert(name);
            }
            let song = &entry.facts.song.as_ref().ok_or(Error::Readiness)?.title;
            let link = |path, text| public_link(&self.settings.origin, path, text);
            let sources = approved
                .iter()
                .map(|(path, title)| format!("<li>{}</li>", link(path, title)))
                .collect::<Vec<_>>()
                .join("\n");
            let rendered = fill(
                TEMPLATE,
                &[
                    ("number", &number.to_string()),
                    ("station", &escape(&station.name)),
                    ("casting", &escape(&entry.facts.name)),
                    ("face_link", &link(&face, "Live face")),
                    ("song_link", &link(&song_page, song)),
                    ("activity", &render(sections[0])?),
                    ("journal", &render(sections[1])?),
                    ("teaching", &render(sections[2])?),
                    ("video", &video_html),
                    ("sources", &format!("<ul>{sources}</ul>")),
                ],
            )
            .map_err(|_| Error::Markup)?;
            files.insert(format!("{number}/index.html"), rendered.into_bytes());
            reviewed_inputs.insert(format!("lessons/{name}"), sha256(&bytes));
            lessons.push(Lesson {
                number: header.number,
                source,
                starts_new_pass: header.starts_new_pass,
            });
            selections.push(Selection {
                entry,
                face,
                page,
                sources: approved.into_iter().map(|(route, _)| route).collect(),
            });
        }
        if inputs != claimed {
            return Err(Error::Layout);
        }
        let prior = previous
            .as_ref()
            .map_or(&[][..], |old| old.inventory.lessons.as_slice());
        validate_edition(
            prior,
            &lessons,
            stations.last_key_value().map_or(0, |(seq, _)| *seq),
            |_| true,
        )
        .map_err(|error| match error {
            EditionError::CastingPosition(_) => Error::Casting,
            _ => Error::Sequence,
        })?;
        let mut inventory = Inventory {
            version: VERSION,
            source_revision: self.revision.clone(),
            review_digest: String::new(),
            lessons,
            reviewed_inputs,
            files: files
                .iter()
                .map(|(path, bytes)| (path.clone(), sha256(bytes)))
                .collect(),
        };
        inventory.review_digest = inventory.digest().map_err(|_| Error::Inventory)?;
        Ok(Candidate {
            inventory,
            files,
            selections,
            previous,
        })
    }

    fn verify_candidate(
        &self,
        candidate: &Candidate<'_>,
        publication: &dyn Publication,
        served: &dyn Served,
    ) -> Result<(), Error> {
        if candidate.selections.is_empty() {
            return Err(Error::Sequence);
        }
        if clean_revision(&self.site)? != self.revision || publication.revision() != self.revision {
            return Err(Error::Publication);
        }
        let mut verified = BTreeSet::new();
        let mut page = |path: &str, canonical_path: &str| {
            let expected = publication.page(path).ok_or(Error::Page)?;
            let url = format!("{}{path}", self.settings.origin);
            let expected = String::from_utf8(expected).map_err(|_| Error::Page)?;
            let canonical = format!(
                "<link rel=\"canonical\" href=\"{}\">",
                escape(&format!("{}{canonical_path}", self.settings.origin))
            );
            if !expected.contains(&canonical) {
                return Err(Error::Page);
            }
            if verified.insert(path.to_owned()) {
                let response = served.get(&url).map_err(|_| Error::Page)?;
                if response != expected.as_bytes() {
                    return Err(Error::Page);
                }
            }
            Ok(expected)
        };
        for selected in &candidate.selections {
            // A standalone face's canonical URL is its entry.
            page(&selected.face, &selected.page)?;
            let entry_page = page(&selected.page, &selected.page)?;
            let song = selected.entry.facts.song.as_ref().ok_or(Error::Readiness)?;
            let anchor = format!("id=\"song\">{} ", escape(&song.title));
            let media = escape(&format!("{}/{}.mp3", self.settings.audio, song.sha256));
            if !entry_page.contains(&anchor) || !entry_page.contains(&format!("src=\"{media}\"")) {
                return Err(Error::Page);
            }
            for source in &selected.sources {
                page(source, source)?;
            }
            song::served(selected.entry, &self.settings, served).map_err(|_| Error::Audio)?;
        }
        if clean_revision(&self.site)? != self.revision {
            return Err(Error::Publication);
        }
        Ok(())
    }
}

fn git_hash(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn clean_revision(site: &Path) -> Result<String, Error> {
    let git = Git::new(site, &[]);
    let top = git
        .run(&["rev-parse", "--show-toplevel"])
        .map_err(|_| Error::Source)?;
    if Path::new(&top) != site {
        return Err(Error::Source);
    }
    let status = git
        .run(&[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
        ])
        .map_err(|_| Error::Source)?;
    if !status.is_empty() {
        return Err(Error::Source);
    }
    let revision = git
        .run(&["rev-parse", "--verify", "HEAD"])
        .map_err(|_| Error::Source)?;
    if !git_hash(&revision) {
        return Err(Error::Source);
    }
    Ok(revision)
}

fn private_root(root: &Path) -> Result<PathBuf, Error> {
    let absolute = std::path::absolute(root).map_err(|_| Error::Workspace)?;
    let mut path = PathBuf::new();
    for component in absolute.components() {
        if matches!(component, Component::ParentDir) {
            return Err(Error::Workspace);
        }
        path.push(component);
        if !fs::symlink_metadata(&path)
            .map_err(|_| Error::Workspace)?
            .is_dir()
        {
            return Err(Error::Workspace);
        }
    }
    let root = fs::canonicalize(path).map_err(|_| Error::Workspace)?;
    if fs::metadata(&root)
        .map_err(|_| Error::Workspace)?
        .permissions()
        .mode()
        & 0o077
        != 0
        || Git::new(&root, &[])
            .run(&["rev-parse", "--git-dir"])
            .is_ok()
    {
        return Err(Error::Workspace);
    }
    let entries = listed(&root, Error::Layout)?;
    for item in entries {
        let kind = fs::symlink_metadata(root.join(&item)).map_err(|_| Error::Layout)?;
        match item.as_str() {
            "lessons" | "editions" if kind.is_dir() => {}
            "approved.sha256" if kind.is_file() => {}
            _ => return Err(Error::Layout),
        }
    }
    Ok(root)
}

fn listed(dir: &Path, error: Error) -> Result<BTreeSet<String>, Error> {
    match fs::symlink_metadata(dir) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Ok(metadata) if metadata.is_dir() => {}
        _ => return Err(error),
    }
    fs::read_dir(dir)
        .map_err(|_| error)?
        .map(|item| {
            let item = item.map_err(|_| error)?;
            let kind = item.file_type().map_err(|_| error)?;
            if !kind.is_file() && !kind.is_dir() {
                return Err(error);
            }
            item.file_name().into_string().map_err(|_| error)
        })
        .collect()
}

fn read(path: &Path, error: Error) -> Result<Vec<u8>, Error> {
    use rustix::fs::OFlags;
    use std::io::Read;
    let flags = (OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32;
    let mut file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(flags)
        .open(path)
        .map_err(|_| error)?;
    if !file.metadata().map_err(|_| error)?.is_file() {
        return Err(error);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|_| error)?;
    Ok(bytes)
}

fn parse_number(value: &str) -> Option<u32> {
    let n: NonZeroU32 = value.parse().ok()?;
    (n.to_string() == value).then_some(n.get())
}

fn lesson_text(text: &str) -> Result<(Header, [&str; 3]), Error> {
    let mut lines = text.split_inclusive('\n');
    let opening = lines.next().ok_or(Error::Header)?;
    if opening.trim_end_matches(['\r', '\n']) != "+++" {
        return Err(Error::Header);
    }
    let mut end = opening.len();
    let closing = lines
        .find(|line| {
            if line.trim_end_matches(['\r', '\n']) == "+++" {
                true
            } else {
                end += line.len();
                false
            }
        })
        .ok_or(Error::Header)?;
    let header = toml::from_str(&text[opening.len()..end]).map_err(|_| Error::Header)?;
    let body = &text[end + closing.len()..];
    let mut headings = Vec::new();
    let mut events = Parser::new(body).into_offset_iter();
    while let Some((event, range)) = events.next() {
        let Event::Start(Tag::Heading { level, .. }) = event else {
            continue;
        };
        if level != HeadingLevel::H2 {
            return Err(Error::Sections);
        }
        match (events.next(), events.next()) {
            (Some((Event::Text(label), _)), Some((Event::End(TagEnd::Heading(_)), _))) => {
                headings.push((label, range));
            }
            _ => return Err(Error::Sections),
        }
    }
    if headings
        .iter()
        .map(|(label, _)| label.as_ref())
        .ne(["Activity", "Journal", "Teaching"])
        || !body[..headings[0].1.start].trim().is_empty()
    {
        return Err(Error::Sections);
    }
    let sections = std::array::from_fn(|i| {
        let end = headings
            .get(i + 1)
            .map_or(body.len(), |(_, span)| span.start);
        body[headings[i].1.end..end].trim()
    });
    if sections.iter().any(|text| text.is_empty()) {
        return Err(Error::Sections);
    }
    Ok((header, sections))
}

fn markdown(text: &str, origin: &str, allowed: &[String]) -> Result<String, Error> {
    if text
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    {
        return Err(Error::Markup);
    }
    let mut meaningful = false;
    let events = Parser::new(text).map(|event| match event {
        Event::Html(_) | Event::InlineHtml(_) | Event::Start(Tag::Image { .. }) => Err(Error::Markup),
        Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
            let path = dest_url.strip_prefix(origin).unwrap_or(&dest_url);
            if !allowed.iter().any(|allowed| allowed == path) {
                return Err(Error::Markup);
            }
            let dest_url = format!("{origin}{path}").into();
            Ok(Event::Start(Tag::Link { link_type, dest_url, title, id }))
        }
        event => {
            if matches!(&event, Event::Text(text) | Event::Code(text) if !text.trim().is_empty()) {
                meaningful = true;
            }
            Ok(event)
        }
    }).collect::<Result<Vec<_>, _>>()?;
    if !meaningful {
        return Err(Error::Sections);
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    Ok(out)
}

fn public_link(origin: &str, path: &str, text: &str) -> String {
    format!(
        "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{} (opens in a new tab)</a>",
        escape(&format!("{origin}{path}")),
        escape(text),
    )
}

fn complete_mp4(mut bytes: &[u8]) -> bool {
    let mut movie = false;
    let mut media = false;
    if bytes.get(4..8) != Some(b"ftyp") {
        return false;
    }
    while !bytes.is_empty() {
        let Some(header) = bytes.get(..8) else {
            return false;
        };
        let size = u32::from_be_bytes(header[..4].try_into().expect("four bytes"));
        let kind = &header[4..];
        let (size, header_len) = if size == 1 {
            let Some(extended) = bytes.get(8..16) else {
                return false;
            };
            (
                u64::from_be_bytes(extended.try_into().expect("eight bytes")),
                16,
            )
        } else {
            (u64::from(size), 8)
        };
        let Ok(size) = usize::try_from(size) else {
            return false;
        };
        if size < header_len || size > bytes.len() {
            return false;
        }
        match kind {
            b"moov" if !movie && !media && size > header_len => movie = true,
            b"mdat" if movie && !media && size > header_len => media = true,
            b"moov" | b"mdat" => return false,
            _ => {}
        }
        bytes = &bytes[size..];
    }
    movie && media
}

fn previous(editions: &Path) -> Result<Option<Previous>, Error> {
    let mut generations = BTreeSet::new();
    for name in listed(editions, Error::Inventory)? {
        let dir = editions.join(&name);
        if !fs::symlink_metadata(&dir)
            .map_err(|_| Error::Inventory)?
            .is_dir()
        {
            return Err(Error::Inventory);
        }
        if name
            .strip_prefix(".staging-")
            .is_some_and(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        {
            continue;
        }
        generations.insert(parse_number(&name).ok_or(Error::Inventory)?);
    }
    let Some(&generation) = generations.last() else {
        return Ok(None);
    };
    if usize::try_from(generation).ok() != Some(generations.len()) {
        return Err(Error::Inventory);
    }
    let path = editions.join(generation.to_string());
    let json = read(&path.join("inventory.json"), Error::Inventory)?;
    let mut inventory: Inventory = serde_json::from_slice(&json).map_err(|_| Error::Inventory)?;
    let reviewed = std::mem::take(&mut inventory.review_digest);
    if inventory.version != VERSION
        || inventory.lessons.is_empty()
        || !git_hash(&inventory.source_revision)
        || sha256(&serde_json::to_vec(&inventory).map_err(|_| Error::Inventory)?) != reviewed
    {
        return Err(Error::Inventory);
    }
    inventory.review_digest = reviewed;
    let mut files = BTreeMap::new();
    let mut top = BTreeSet::from(["inventory.json".to_owned()]);
    for lesson in &inventory.lessons {
        let number = lesson.number.0.to_string();
        top.insert(number.clone());
        let names = listed(&path.join(&number), Error::Inventory)?;
        if !names.contains("index.html") {
            return Err(Error::Inventory);
        }
        for name in names {
            if !matches!(name.as_str(), "index.html" | "video.mp4") {
                return Err(Error::Inventory);
            }
            let relative = format!("{number}/{name}");
            let bytes = read(&path.join(&relative), Error::Inventory)?;
            if inventory.files.get(&relative) != Some(&sha256(&bytes)) {
                return Err(Error::Inventory);
            }
            files.insert(relative, bytes);
        }
    }
    if top != listed(&path, Error::Inventory)? || files.len() != inventory.files.len() {
        return Err(Error::Inventory);
    }
    Ok(Some(Previous {
        generation,
        inventory,
        files,
    }))
}

fn install(editions: &Path, generation: u32, candidate: Candidate<'_>) -> Result<u32, Error> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    match fs::DirBuilder::new().create(editions) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(Error::Pack),
    }
    if !fs::symlink_metadata(editions)
        .map_err(|_| Error::Pack)?
        .is_dir()
    {
        return Err(Error::Pack);
    }
    let stage = Builder::new()
        .prefix(".staging-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(editions)
        .map_err(|_| Error::Pack)?;
    let mut dirs = BTreeSet::new();
    for (name, bytes) in candidate.files {
        let path = stage.path().join(name);
        let parent = path.parent().ok_or(Error::Pack)?;
        if dirs.insert(parent.to_owned()) {
            fs::create_dir(parent).map_err(|_| Error::Pack)?;
        }
        write_private(&path, &bytes)?;
    }
    let inventory =
        serde_json::to_vec_pretty(&candidate.inventory).map_err(|_| Error::Inventory)?;
    write_private(&stage.path().join("inventory.json"), &inventory)?;
    let destination = editions.join(generation.to_string());
    dirs.insert(stage.path().to_owned());
    let result = (|| {
        for dir in &dirs {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).map_err(|_| Error::Pack)?;
            fs::File::open(dir)
                .and_then(|file| file.sync_all())
                .map_err(|_| Error::Pack)?;
        }
        renameat_with(CWD, stage.path(), CWD, &destination, RenameFlags::NOREPLACE)
            .map_err(|_| Error::Pack)
    })();
    if result.is_err() {
        for dir in &dirs {
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
        }
    }
    result?;
    fs::File::open(editions)
        .and_then(|file| file.sync_all())
        .map_err(|_| Error::Pack)?;
    Ok(generation)
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o400)
        .open(path)
        .map_err(|_| Error::Pack)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Error::Pack)
}
