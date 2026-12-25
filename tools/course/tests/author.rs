#![cfg(feature = "author")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use course::author::{Author, Error, Publication};
use site::{redirects, render, song::Served, source};
use tempfile::TempDir;

#[path = "../../site/tests/common/mod.rs"]
mod common;

#[test]
fn no_arguments_prints_usage_and_exits_two() {
    let root = private();
    let output = Command::new(env!("CARGO_BIN_EXE_course-author"))
        .current_dir(root.path())
        .output()
        .expect("course-author should run");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .to_ascii_lowercase()
            .contains("usage")
    );
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn private() -> TempDir {
    tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap()
}

const LESSON: &str = include_str!("fixtures/author/lesson.md");
const AUDIO: &[u8] = include_bytes!("../../test/song/silence.mp3");

/// Gives the made-up site the stations' old numbers, as the repository lists
/// them, and these entries' old addresses, each a number and a face. An old
/// address leads to a page, so each station has an account, but for those
/// that are a name alone, whose page is still to come.
fn old_addresses(root: &Path, entries: &[(u32, &str)]) {
    for (name, path) in source::listing(&root.join("site/wheel")).unwrap() {
        if name.ends_with(".toml") {
            let text = fs::read_to_string(&path).unwrap();
            let head = "[[pass.station]]\n";
            let mut told = String::new();
            for (i, part) in text.split(head).enumerate() {
                if i > 0 {
                    told.push_str(head);
                    let mut own = part.lines().take_while(|l| !l.starts_with('['));
                    if own.any(|l| l.starts_with("line = ")) {
                        told.push_str("text = \"A made-up account.\"\n");
                    }
                }
                told.push_str(part);
            }
            fs::write(&path, told).unwrap();
        }
    }
    let kept = redirects::load(&common::repo()).unwrap().stations;
    let mut list: String = entries
        .iter()
        .map(|(seq, face)| {
            format!(
                "[[entry]]\nfrom = \"{seq}-{face}\"\nentry = \"{face}\"\nlegacy_seq = {seq}\n\n"
            )
        })
        .collect();
    for moved in kept {
        list.push_str(&format!(
            "[[station]]\nfrom = {}\nstation = \"{}\"\n\n",
            moved.from, moved.station
        ));
    }
    common::write(root, "site/redirects.toml", &list);
}

fn commit_fixture(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Course Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "Make a fixture site",
        ],
    );
}

fn sources() -> TempDir {
    let site = common::site();
    let root = site.path();
    common::entry(root, 0, "salt-and-void", "Salt & Void");
    common::entry(root, 0, "panthera", "Panthera");
    common::song(root, "panthera", Some("A made-up song line.\n"));
    old_addresses(root, &[(0, "salt-and-void"), (0, "panthera")]);
    commit_fixture(root);
    site
}

struct Published {
    root: TempDir,
    revision: String,
    altered_audio: bool,
}

impl Published {
    fn new(site: &Path) -> Self {
        let root = tempfile::tempdir().unwrap();
        render::render(
            site,
            root.path(),
            &render::Mode {
                preview: false,
                cards: &common::FakeCards,
            },
        )
        .unwrap();
        Self {
            root,
            revision: git(site, &["rev-parse", "HEAD"]),
            altered_audio: false,
        }
    }
}

impl Publication for Published {
    fn revision(&self) -> &str {
        &self.revision
    }

    fn page(&self, path: &str) -> Option<Vec<u8>> {
        fs::read(
            self.root
                .path()
                .join(path.trim_start_matches('/'))
                .join("index.html"),
        )
        .ok()
    }
}

impl Served for Published {
    fn head(&self, url: &str) -> Result<(u16, Option<u64>), String> {
        self.get(url).map(|body| (200, Some(body.len() as u64)))
    }

    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        let path = url
            .strip_prefix("https://escapewheel.org")
            .ok_or("unexpected URL")?;
        if path.starts_with("/audio/") {
            let mut audio = AUDIO.to_vec();
            if self.altered_audio {
                audio[0] ^= 1;
            }
            return Ok(audio);
        }
        self.page(path)
            .ok_or_else(|| "untrusted response text".to_owned())
    }
}

#[test]
fn a_working_that_answers_in_the_tree_leaves_the_castings_resolved() {
    let site = sources();
    common::answering_entry(site.path(), "salt-and-void", "Low Water");
    commit_fixture(site.path());
    let private = private();
    common::write(private.path(), "lessons/1.md", LESSON);
    let author = Author::open(private.path(), site.path()).unwrap();
    author.preview().unwrap();
}

#[test]
fn the_sibling_at_the_right_station_is_refused() {
    let site = sources();
    let private = private();
    let bad = LESSON.replace("0-panthera", "0-salt-and-void");
    common::write(private.path(), "lessons/1.md", &bad);
    let author = Author::open(private.path(), site.path()).unwrap();
    assert_eq!(author.preview().unwrap_err(), Error::Casting);
}

#[test]
fn an_unready_casting_at_the_right_position_is_refused() {
    #[derive(Debug)]
    enum Missing {
        Face,
        Lyrics,
        Song,
    }

    let private = private();
    let lesson = LESSON.replace("Watch a mark", "Watch SECRET_FIXTURE");
    common::write(private.path(), "lessons/1.md", &lesson);

    for missing in [Missing::Face, Missing::Lyrics, Missing::Song] {
        let site = common::site();
        let root = site.path();
        common::entry(root, 0, "salt-and-void", "Salt & Void");
        if matches!(missing, Missing::Face) {
            fs::remove_dir_all(root.join("faces/panthera")).unwrap();
            common::unkept_entry(root, 0, "panthera", "Panthera");
        } else {
            common::entry(root, 0, "panthera", "Panthera");
        }
        // The site check requires song metadata whenever lyrics are present.
        if !matches!(missing, Missing::Song) {
            let lyrics = (!matches!(missing, Missing::Lyrics)).then_some("A made-up song line.\n");
            common::song(root, "panthera", lyrics);
        }
        old_addresses(root, &[(0, "salt-and-void"), (0, "panthera")]);
        commit_fixture(root);

        let author = Author::open(private.path(), root)
            .unwrap_or_else(|error| panic!("missing {missing:?}: {error}"));
        let error = match author.preview() {
            Ok(_) => panic!("missing {missing:?}: casting should be refused"),
            Err(error) => error,
        };
        assert_eq!(error, Error::Readiness, "missing {missing:?}");
        let message = error.to_string();
        assert!(!message.contains("SECRET_FIXTURE"));
        assert!(!message.contains("panthera"));
    }
}

#[test]
fn a_same_length_recording_does_not_verify() {
    let site = sources();
    let private = private();
    common::write(private.path(), "lessons/1.md", LESSON);
    let author = Author::open(private.path(), site.path()).unwrap();
    let mut published = Published::new(site.path());
    author.verify(&published, &published).unwrap();
    published.altered_audio = true;
    assert_eq!(
        author.verify(&published, &published).unwrap_err(),
        Error::Audio
    );
}

#[test]
fn review_binds_the_preview_and_a_correction_gets_a_new_edition() {
    let site = sources();
    let private = private();
    common::write(private.path(), "lessons/1.md", LESSON);
    let published = Published::new(site.path());
    let author = Author::open(private.path(), site.path()).unwrap();
    assert_eq!(
        author.pack(&published, &published).unwrap_err(),
        Error::Review
    );
    let preview = author.preview().unwrap();
    let digest = preview
        .lines()
        .last()
        .unwrap()
        .strip_prefix("Review digest ")
        .unwrap();
    common::write(private.path(), "approved.sha256", digest);
    assert_eq!(author.pack(&published, &published).unwrap(), 1);
    assert_eq!(author.pack(&published, &published).unwrap(), 1);
    assert!(!private.path().join("editions/2").exists());
    let first = private.path().join("editions/1/inventory.json");
    let bytes = fs::read(&first).unwrap();
    let corrected = LESSON.replace("direction.", "direction and speed.");
    common::write(private.path(), "lessons/1.md", &corrected);
    assert_eq!(
        author.pack(&published, &published).unwrap_err(),
        Error::Review
    );
    assert_eq!(fs::read(&first).unwrap(), bytes);
    assert!(!private.path().join("editions/2").exists());
    let preview = author.preview().unwrap();
    assert!(preview.contains("-<p>Watch"));
    assert!(preview.contains("direction and speed."));
    let digest = preview
        .lines()
        .last()
        .unwrap()
        .strip_prefix("Review digest ")
        .unwrap();
    assert_ne!(digest, source::sha256(LESSON.as_bytes()));
    common::write(private.path(), "approved.sha256", digest);
    assert_eq!(author.pack(&published, &published).unwrap(), 2);
    assert_eq!(fs::read(&first).unwrap(), bytes);
    for edition in ["1", "2"] {
        let path = private.path().join("editions").join(edition);
        for directory in [&path, &path.join("1")] {
            fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
}

/// The first seven castings of the released lessons, by the numbers the
/// stations had, and an eighth published since at its face's address.
const SELECTIONS: [[(&str, &str); 2]; 8] = [
    [("salt-and-void", "Salt & Void"), ("isobar", "Isobar")],
    [("panthera", "Panthera"), ("marrow", "Marrow")],
    [("datum-zero", "Datum Zero"), ("calx", "Calx")],
    [("tide-basin", "Tide Basin"), ("diastole", "Diastole")],
    [("meniscus", "Meniscus"), ("lamina", "Lamina")],
    [("nadir", "Nadir"), ("efflux", "Efflux")],
    [("cupel", "Cupel"), ("interval", "Interval")],
    [("athanor", "Athanor"), ("athanor", "Athanor")],
];

/// A site with those castings, each at the station its lesson's number names,
/// and the lessons: seven as they were released, naming the entries' old
/// addresses, and the eighth naming its face.
fn eight_lessons() -> (TempDir, TempDir) {
    let site = common::site();
    let private = private();
    let map: Vec<String> = source::parts(site.path())
        .0
        .iter()
        .flat_map(source::Part::stations)
        .map(source::Station::slug)
        .collect();
    let old = redirects::load(&common::repo()).unwrap().stations;
    // The Map's number of each of the course's first eight stations.
    let numbers: Vec<usize> = (0..8)
        .map(|seq| {
            let moved = old.iter().find(|moved| moved.from == seq).unwrap();
            map.iter().position(|slug| *slug == moved.station).unwrap()
        })
        .collect();
    assert_eq!(numbers, [0, 1, 7, 2, 8, 3, 9, 4]);
    let mut moved = Vec::new();
    for (seq, pair) in SELECTIONS.iter().enumerate() {
        let faces = if seq == 7 { &pair[..1] } else { &pair[..] };
        for &(face, name) in faces {
            if !site.path().join("faces").join(face).exists() {
                common::keep(site.path(), face);
            }
            common::entry(site.path(), numbers[seq] as u32, face, name);
            if seq < 7 {
                moved.push((seq as u32, face));
            }
        }
        let face = faces.last().unwrap().0;
        common::song(site.path(), face, Some("A made-up song line.\n"));
        let token = if seq < 7 {
            format!("{seq}-{face}")
        } else {
            face.to_owned()
        };
        let lesson = LESSON
            .replace("number = 1", &format!("number = {}", seq + 1))
            .replace("seq = 0", &format!("seq = {seq}"))
            .replace("0-panthera", &token)
            .replace("position = 2", &format!("position = {}", faces.len()));
        common::write(private.path(), &format!("lessons/{}.md", seq + 1), &lesson);
    }
    old_addresses(site.path(), &moved);
    // The Wheel's manifest follows the Map, and the entries were cast here in
    // the course's order.
    let checked = source::entries(site.path()).0;
    let parts = source::parts(site.path()).0;
    let order = source::wheel_order(&parts, None);
    let mut faces: Vec<_> = checked
        .iter()
        .map(|e| (e.face().unwrap(), &e.facts.name))
        .collect();
    faces.sort_by_key(|(face, _)| order[*face]);
    let faces: Vec<(&str, &str)> = faces
        .iter()
        .map(|(face, name)| (*face, name.as_str()))
        .collect();
    common::manifest(site.path(), &faces);
    if let Err(errors) = site::check::check(site.path()) {
        panic!("{errors:?}");
    }
    commit_fixture(site.path());
    (site, private)
}

#[test]
fn the_released_seven_and_one_since_follow_the_courses_own_sequence() {
    let (site, private) = eight_lessons();
    let author = Author::open(private.path(), site.path()).unwrap();
    let preview = author.preview().unwrap();
    let pages: Vec<_> = preview
        .split("Changes to ")
        .filter_map(|change| {
            let (path, html) = change.split_once('\n')?;
            path.ends_with("/index.html").then_some((path, html))
        })
        .collect();
    assert_eq!(pages.len(), SELECTIONS.len());
    for (index, ((path, html), pair)) in pages.iter().zip(SELECTIONS).enumerate() {
        let face = pair[1].0;
        assert_eq!(*path, format!("{}/index.html", index + 1));
        assert!(html.contains(&format!("href=\"https://escapewheel.org/faces/{face}/\"")));
        // A released lesson's page keeps the address it was released with.
        let token = if index < 7 {
            format!("{index}-{face}")
        } else {
            face.to_owned()
        };
        assert!(html.contains(&format!(
            "href=\"https://escapewheel.org/entries/{token}/#song\""
        )));
        for heading in ["Activity", "Journal", "Teaching"] {
            assert!(html.contains(&format!("<h2>{heading}</h2>")));
        }
    }
    // Every lesson is verified at the page its entry has now.
    let published = Published::new(site.path());
    author.verify(&published, &published).unwrap();
}

#[test]
fn the_next_lesson_names_its_casting_by_its_face() {
    let (site, private) = eight_lessons();
    fs::remove_file(private.path().join("lessons/8.md")).unwrap();
    let author = Author::open(private.path(), site.path()).unwrap();
    let suggestion = author.suggest().unwrap();
    assert!(
        suggestion.starts_with("Lesson 8 · Samāna · seq 7 of the course\n1: Athanor (athanor)\n"),
        "{suggestion}"
    );
    assert!(
        suggestion.contains("seq = 7\nslug = \"athanor\"\nposition = 1\n"),
        "{suggestion}"
    );
}

#[test]
fn a_casting_is_refused_at_any_station_but_its_own() {
    let (site, private) = eight_lessons();
    let released = LESSON.replace("0-panthera", "0-isobar");
    let author = Author::open(private.path(), site.path()).unwrap();
    for (from, to) in [
        // The first casting where the lesson names the second.
        ("0-isobar", "0-salt-and-void"),
        // An old address with another station's number in it.
        ("0-isobar", "1-marrow"),
        // A face of another station.
        ("0-isobar", "marrow"),
        // An old address the site never had.
        ("0-isobar", "7-athanor"),
        ("0-isobar", "0-marrow"),
        // The right casting at a position another holds.
        ("position = 2", "position = 1"),
        ("position = 2", "position = 3"),
    ] {
        common::write(private.path(), "lessons/1.md", &released.replace(from, to));
        assert_eq!(author.preview().unwrap_err(), Error::Casting, "{to}");
    }
    // The face's own name is the same casting as its old address.
    common::write(
        private.path(),
        "lessons/1.md",
        &released.replace("0-isobar", "isobar"),
    );
    author.preview().unwrap();
}

#[test]
fn a_released_lessons_source_cannot_take_its_new_name() {
    let site = sources();
    let private = private();
    common::write(private.path(), "lessons/1.md", LESSON);
    let published = Published::new(site.path());
    let author = Author::open(private.path(), site.path()).unwrap();
    let digest = author
        .preview()
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .strip_prefix("Review digest ")
        .unwrap()
        .to_owned();
    common::write(private.path(), "approved.sha256", &digest);
    assert_eq!(author.pack(&published, &published).unwrap(), 1);
    common::write(
        private.path(),
        "lessons/1.md",
        &LESSON.replace("0-panthera", "panthera"),
    );
    assert_eq!(author.preview().unwrap_err(), Error::Sequence);
    let edition = private.path().join("editions/1");
    for directory in [&edition, &edition.join("1")] {
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn refusers_do_not_echo_the_input() {
    let site = sources();
    let private = private();
    let author = Author::open(private.path(), site.path()).unwrap();
    let lesson = private.path().join("lessons/1.md");
    for (input, expected) in [
        (
            LESSON.replace("kind = \"station\"", "kind = \"SECRET_FIXTURE\""),
            Error::Header,
        ),
        (LESSON.replace("## Journal", "## Teaching"), Error::Sections),
        (
            LESSON.replace("Where did the mark first come into view?", " "),
            Error::Sections,
        ),
        (
            LESSON.replace(
                "Watch a mark",
                "<script>SECRET_FIXTURE</script> Watch a mark",
            ),
            Error::Markup,
        ),
        (
            LESSON.replace("Watch a mark", "[SECRET_FIXTURE](javascript:alert%281%29)"),
            Error::Markup,
        ),
        (
            LESSON.replace(
                "Watch a mark",
                "![SECRET_FIXTURE](https://elsewhere.invalid/a.png)",
            ),
            Error::Markup,
        ),
        (
            LESSON.replace("Watch a mark", "[SECRET_FIXTURE](/absent/)"),
            Error::Markup,
        ),
        (
            LESSON.replace("/method/", "/../SECRET_FIXTURE/"),
            Error::Teaching,
        ),
        (
            LESSON.replace("position = 2", "position = 0"),
            Error::Casting,
        ),
        (LESSON.replace("number = 1", "number = 2"), Error::Sequence),
        (
            LESSON.replace("sources = [\"/method/\"]", "sources = []"),
            Error::Teaching,
        ),
    ] {
        common::write(private.path(), "lessons/1.md", &input);
        let error = author.preview().unwrap_err();
        assert_eq!(error, expected, "{input}");
        assert!(!error.to_string().contains("SECRET_FIXTURE"));
    }
    fs::write(&lesson, LESSON).unwrap();
    common::write(private.path(), "lessons/SECRET_FIXTURE", "an unlisted file");
    assert_eq!(author.preview().unwrap_err(), Error::Layout);
    fs::remove_file(private.path().join("lessons/SECRET_FIXTURE")).unwrap();
    fs::remove_file(&lesson).unwrap();
    std::os::unix::fs::symlink(site.path().join("site/copy/method.md"), &lesson).unwrap();
    assert_eq!(author.preview().unwrap_err(), Error::Layout);
    assert_eq!(
        Author::open(&site.path().join("site"), site.path()).err(),
        Some(Error::Workspace)
    );
}

#[test]
fn live_pages_and_source_revision_must_match() {
    let site = sources();
    let private = private();
    common::write(private.path(), "lessons/1.md", LESSON);
    let author = Author::open(private.path(), site.path()).unwrap();
    let mut served = Published::new(site.path());
    let expected = Published::new(site.path());
    let entry = served.root.path().join("entries/panthera/index.html");
    let original = fs::read_to_string(&entry).unwrap();
    fs::write(&entry, original.replace("id=\"song\"", "id=\"gone\"")).unwrap();
    assert_eq!(author.verify(&expected, &served).unwrap_err(), Error::Page);
    assert_eq!(author.verify(&served, &served).unwrap_err(), Error::Page);
    served.revision = "0".repeat(40);
    assert_eq!(
        author.verify(&served, &served).unwrap_err(),
        Error::Publication
    );
    common::write(site.path(), "dirty", "invented");
    assert_eq!(
        Author::open(private.path(), site.path()).err(),
        Some(Error::Source)
    );
}

#[test]
fn incomplete_demo_cannot_be_previewed() {
    let site = sources();
    let private = private();
    let partial = b"\0\0\0\x10ftyp";
    let header = format!(
        "sources = [\"/method/\"]\n[video]\nbytes = {}\nsha256 = \"{}\"\ntext = \"A mark moves left.\"",
        partial.len(),
        source::sha256(partial)
    );
    let lesson = LESSON.replace("sources = [\"/method/\"]", &header);
    common::write(private.path(), "lessons/1.md", &lesson);
    let author = Author::open(private.path(), site.path()).unwrap();
    assert_eq!(author.preview().unwrap_err(), Error::Media);
    fs::write(private.path().join("lessons/1.mp4"), partial).unwrap();
    assert_eq!(author.preview().unwrap_err(), Error::Media);
}

#[test]
fn new_and_preview_use_the_actual_local_command() {
    let site = sources();
    let private = private();
    let binary = env!("CARGO_BIN_EXE_course-author");
    let run = |operation: &str| {
        Command::new(binary)
            .current_dir(site.path())
            .arg(operation)
            .arg("--root")
            .arg(private.path())
            .output()
            .unwrap()
    };
    let new = run("new");
    assert!(new.status.success());
    let suggestion = String::from_utf8(new.stdout).unwrap();
    assert!(suggestion.contains("2: Panthera"));
    let (_, template) = suggestion.split_once("```markdown\n").unwrap();
    assert!(template.starts_with(
        "+++\nnumber = 1\nkind = \"station\"\nseq = 0\nslug = \"panthera\"\nposition = 2\n"
    ));
    for heading in ["## Activity", "## Journal", "## Teaching"] {
        assert!(template.contains(heading));
    }
    assert_eq!(fs::read_dir(private.path()).unwrap().count(), 0);
    common::write(private.path(), "lessons/1.md", LESSON);
    let preview = run("preview");
    assert!(preview.status.success());
    let preview = String::from_utf8(preview.stdout).unwrap();
    assert!(preview.contains("href=\"https://escapewheel.org/faces/panthera/\""));
    assert!(preview.contains("href=\"https://escapewheel.org/entries/0-panthera/#song\""));
    for heading in ["Activity", "Journal", "Teaching"] {
        assert!(preview.contains(&format!("<h2>{heading}</h2>")));
    }
    assert!(preview.contains("Review digest "));
    assert_eq!(
        fs::read_to_string(private.path().join("lessons/1.md")).unwrap(),
        LESSON
    );
    for command in ["verify", "pack"] {
        let output = run(command);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage"));
    }
}

#[test]
fn an_interrupted_promotion_preserves_the_previous_edition() {
    struct Interrupt<'a> {
        published: &'a Published,
        destination: &'a Path,
    }

    impl Publication for Interrupt<'_> {
        fn revision(&self) -> &str {
            self.published.revision()
        }

        fn page(&self, path: &str) -> Option<Vec<u8>> {
            // Reserve the destination after the pack has snapshotted generation 1.
            fs::create_dir_all(self.destination).unwrap();
            self.published.page(path)
        }
    }

    let site = sources();
    let private = private();
    let published = Published::new(site.path());
    let author = Author::open(private.path(), site.path()).unwrap();
    let approve = || {
        let preview = author.preview().unwrap();
        let digest = preview
            .lines()
            .last()
            .unwrap()
            .strip_prefix("Review digest ")
            .unwrap();
        common::write(private.path(), "approved.sha256", digest);
    };
    common::write(private.path(), "lessons/1.md", LESSON);
    approve();
    assert_eq!(author.pack(&published, &published).unwrap(), 1);
    let first = private.path().join("editions/1/inventory.json");
    let bytes = fs::read(&first).unwrap();

    common::write(
        private.path(),
        "lessons/1.md",
        &LESSON.replace("direction.", "direction and speed."),
    );
    approve();
    let destination = private.path().join("editions/2");
    let interrupt = Interrupt {
        published: &published,
        destination: &destination,
    };
    assert_eq!(
        author.pack(&interrupt, &published).unwrap_err(),
        Error::Pack
    );
    assert_eq!(fs::read(&first).unwrap(), bytes);
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
    assert_eq!(
        fs::read_dir(private.path().join("editions"))
            .unwrap()
            .count(),
        2
    );

    fs::remove_dir(&destination).unwrap();
    assert_eq!(author.pack(&published, &published).unwrap(), 2);
    assert_eq!(fs::read(&first).unwrap(), bytes);
    for edition in ["1", "2"] {
        let path = private.path().join("editions").join(edition);
        for directory in [&path, &path.join("1")] {
            fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
}
