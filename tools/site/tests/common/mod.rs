//! A site to test on: the repository's own templates, copy, design system and
//! renderer, the kept faces Salt & Void and Panthera, an empty wheel, no
//! entries and no table of the tags' words, in a temporary directory.
#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use site::render::{Card, Cards};

/// The repository's root.
pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for item in fs::read_dir(from).unwrap() {
            let item = item.unwrap();
            copy(&item.path(), &to.join(item.file_name()));
        }
    } else {
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(from, to).unwrap();
    }
}

/// `text` without its claim tables, which name terms and lenses of the
/// repository's glossary, which a made-up one lacks.
fn without_claims(text: &str) -> String {
    let mut in_claim = false;
    text.lines()
        .filter(|line| {
            if line.starts_with('[') {
                let table = line.trim_start_matches('[');
                in_claim = table.starts_with("claim") || table.starts_with("pass.station.claim");
            }
            !in_claim
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The site with no entries, in `dir`.
pub fn site_in(dir: &Path) {
    let repo = repo();
    for rel in [
        "site",
        "design",
        "vendor/wff_web/COMMIT",
        "vendor/wff_web/dist/index.js",
        "faces/salt-and-void/manifest.toml",
        "faces/salt-and-void/face",
        "faces/panthera/manifest.toml",
        "faces/panthera/face",
    ] {
        copy(&repo.join(rel), &dir.join(rel));
    }
    // The repository's studies are its own words, which no test holds; a
    // test that wants studies supplies them.
    let _ = fs::remove_dir_all(dir.join("site/studies"));
    // The repository's insights name its own castings and stations; a test
    // that wants insights writes them.
    let _ = fs::remove_dir_all(dir.join("site/insights"));
    // The repository's table of the tags' words names words its own tags
    // hold; a site with no entries has none.
    fs::remove_file(dir.join("site/tags.toml")).unwrap();
    // Each test supplies the gaps for the destinations in its fixture.
    let _ = fs::remove_file(dir.join("site/concept-gaps.toml"));
    // The old addresses lead to the repository's own entries and stations.
    let _ = fs::remove_file(dir.join("site/redirects.toml"));
    // The repository's door is the operator's welcome, which a made-up site
    // sets as each test needs. A site with no door's copy has no door.
    let _ = fs::remove_file(dir.join("site/copy/door.md"));
    // The repository's shelves are its own library's; a test that wants a
    // library supplies one, and the colophon's way to it goes with it.
    let _ = fs::remove_file(dir.join("site/copy/library.md"));
    let colophon = dir.join("site/copy/colophon.md");
    let text = fs::read_to_string(&colophon).unwrap();
    fs::write(colophon, text.replace("[library](/library/)", "library")).unwrap();
    // The Method page links essays this fixture omits: they lead to a
    // domain reserved for examples instead. The site's own would be checked.
    let method = dir.join("site/copy/method.md");
    let text = fs::read_to_string(&method).unwrap();
    let text = text.replace("](/philosophy/", "](https://example.org/philosophy/");
    fs::write(method, text).unwrap();
    // The starter kit invitation links to Calx, a face this fixture omits.
    let approaches = dir.join("site/copy/approaches.md");
    let text = fs::read_to_string(&approaches).unwrap();
    let copy: String = text
        .split_inclusive("\n\n")
        .filter(|paragraph| !paragraph.starts_with("**As a listener.**"))
        .collect();
    fs::write(approaches, format!("{}\n", copy.trim_end())).unwrap();
    // Keep the opening figure, before the essay links the first two songs.
    let philosophy = dir.join("site/copy/philosophy.md");
    let text = fs::read_to_string(&philosophy).unwrap();
    let manuscript = site::source::philosophy(&text).unwrap();
    let opening = manuscript.essays[0].body.split("\n## ").next().unwrap();
    fs::write(&philosophy, format!("{opening}\n")).unwrap();
    fs::write(philosophy.with_extension("toml"), "").unwrap();
    // A made-up site may substitute its own glossary.
    for telling in ["1-east.md", "2-south.md", "3-west.md", "4-north.md"] {
        let _ = fs::remove_file(dir.join("site/wheel").join(telling));
    }
    // The repository's file of the faces with no station names a face a
    // made-up site lacks.
    let _ = fs::remove_file(dir.join("site/wheel/apart.toml"));
    // The repository's voice reference holds the site's own rules; a
    // made-up site keeps a made-up one, so that a test shows the machinery.
    voice_in(dir);
    fs::create_dir_all(dir.join("wheel")).unwrap();
    fs::write(dir.join("wheel/manifest"), "").unwrap();
    fs::write(dir.join("wheel/.gitattributes"), "* -text\n").unwrap();
    // Keep the Wheel's layout in the fixture, and let each test supply
    // its station accounts and faces. A pass's operations are terms of the
    // repository's glossary, which a made-up one lacks.
    for (name, path) in site::source::listing(&dir.join("site/wheel")).unwrap() {
        if name.ends_with(".toml") {
            let text = without_claims(&fs::read_to_string(&path).unwrap());
            let mut in_account = false;
            let kept: String = text
                .lines()
                .filter(|line| {
                    if *line == "text = '''" {
                        in_account = true;
                        false
                    } else if in_account {
                        in_account = *line != "'''";
                        false
                    } else {
                        !line.starts_with("faces = ") && !line.starts_with("operations = ")
                    }
                })
                .map(|l| format!("{l}\n"))
                .collect();
            fs::write(&path, kept).unwrap();
        }
    }
}

/// Lists `face` at the end of the list of the station whose number in the Map
/// is `seq`, where the wheel holds such a station and no station lists the face yet:
/// what the change that publishes an entry does.
pub fn cast(root: &Path, seq: u32, face: &str) {
    let quoted = format!("\"{face}\"");
    // A face that `apart.toml` names has no station to be listed at.
    if fs::read_to_string(root.join("site/wheel/apart.toml"))
        .is_ok_and(|t| t.lines().any(|l| l == format!("face = {quoted}")))
    {
        return;
    }
    let Ok(files) = site::source::listing(&root.join("site/wheel")) else {
        return;
    };
    let tomls: Vec<_> = files
        .into_iter()
        .filter(|(name, _)| name.ends_with(".toml"))
        .map(|(_, path)| (fs::read_to_string(&path).unwrap(), path))
        .collect();
    if tomls.iter().any(|(text, _)| {
        text.lines()
            .any(|l| l.starts_with("faces = ") && l.contains(&quoted))
    }) {
        return;
    }
    // The Map counts the stations through the files in order, from 0.
    let mut left = seq as usize;
    for (text, path) in tomls {
        let lines: Vec<&str> = text.lines().collect();
        let headers: Vec<usize> = (0..lines.len())
            .filter(|&i| lines[i] == "[[pass.station]]")
            .collect();
        let Some(&i) = headers.get(left) else {
            left -= headers.len();
            continue;
        };
        // The station's table runs from its header to the next header.
        let end = (i + 1..lines.len())
            .find(|&j| lines[j].starts_with('['))
            .unwrap_or(lines.len());
        let mut out: Vec<String> = lines.iter().map(|l| (*l).to_owned()).collect();
        match (i + 1..end).find(|&j| lines[j].starts_with("faces = [")) {
            Some(j) => {
                let list = lines[j].trim_end_matches(']');
                out[j] = if list.ends_with('[') {
                    format!("{list}{quoted}]")
                } else {
                    format!("{list}, {quoted}]")
                };
            }
            None => out.insert(i + 1, format!("faces = [{quoted}]")),
        }
        fs::write(&path, format!("{}\n", out.join("\n"))).unwrap();
        return;
    }
}

/// Keeps one more of the repository's faces in a made-up site, as
/// `site_in` keeps Salt & Void and Panthera.
pub fn keep(root: &Path, face: &str) {
    let repo = repo();
    for rel in ["manifest.toml", "face"] {
        let rel = format!("faces/{face}/{rel}");
        copy(&repo.join(&rel), &root.join(&rel));
    }
}

pub fn site() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    site_in(dir.path());
    dir
}

pub fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// The SHA-256 of a kept face's XML, its prayer's hash.
pub fn hash(root: &Path, face: &str) -> String {
    site::source::sha256(
        &fs::read(root.join("faces").join(face).join("face/watchface.xml")).unwrap(),
    )
}

/// The Thread's next free number: one more than the last taken, from 1.
fn next(root: &Path) -> u32 {
    let (entries, _) = site::source::entries(root);
    1 + entries.iter().map(|e| e.facts.thread).max().unwrap_or(0)
}

/// Sets an entry's number in the Thread, which `entry` takes in turn.
pub fn threaded(root: &Path, face: &str, k: u32) {
    let p = root.join(format!("entries/{face}/entry.toml"));
    let facts: String = fs::read_to_string(&p)
        .unwrap()
        .lines()
        .map(|l| {
            if l.starts_with("thread = ") {
                format!("thread = {k}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    fs::write(&p, facts).unwrap();
}

/// Publishes an entry for `face` under `name`, next in the Thread, with a
/// formulation, lists the face at station № `n` unless a station lists it
/// already, and adds its prayer to the wheel's manifest's end.
pub fn entry(root: &Path, n: u32, face: &str, name: &str) {
    cast(root, n, face);
    let k = next(root);
    let dir = format!("entries/{face}");
    write(
        root,
        &format!("{dir}/entry.toml"),
        &format!(
            "thread = {k}\nname = \"{name}\"\nface = \"{face}\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n"
        ),
    );
    write(
        root,
        &format!("{dir}/formulation.md"),
        "Made up for the tests.\n\n> A statement\n",
    );
    let h = hash(root, face);
    fs::copy(
        root.join("faces").join(face).join("face/watchface.xml"),
        root.join(format!("wheel/{h}.xml")),
    )
    .unwrap();
    let mut manifest = fs::read_to_string(root.join("wheel/manifest")).unwrap();
    manifest.push_str(&format!("{h}  {name}\n"));
    fs::write(root.join("wheel/manifest"), manifest).unwrap();
}

/// Cards drawn as small made-up files, so tests need no browser.
pub struct FakeCards;

impl Cards for FakeCards {
    fn draw(&self, out: &Path, cards: &[Card]) -> Result<(), String> {
        for card in cards {
            fs::write(out.join(card.path()), format!("{card:?}")).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// Replaces the parts of `site/wheel/` with these, each a file stem, its
/// `.toml` and its `.md`; a part with an empty `.md` has none. The layers'
/// file goes with the rest. Each entry already written is then listed at the
/// station that listed its face before, by that station's number, unless a
/// station lists the face already.
pub fn parts(root: &Path, parts: &[(&str, &str, &str)]) {
    let dir = root.join("site/wheel");
    let (before, _) = site::source::parts(root);
    let cast_before: Vec<(u32, String)> = (0..)
        .zip(before.iter().flat_map(site::source::Part::stations))
        .flat_map(|(n, station)| station.faces.iter().map(move |f| (n, f.clone())))
        .collect();
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    for (stem, toml, md) in parts {
        write(root, &format!("site/wheel/{stem}.toml"), toml);
        if !md.is_empty() {
            write(root, &format!("site/wheel/{stem}.md"), md);
        }
    }
    for (n, face) in cast_before {
        cast(root, n, &face);
    }
}

/// Writes `site/wheel/apart.toml`. Call it after `parts`, which
/// replaces the whole of `site/wheel/`, and before the `entry` of a
/// face it names, which `cast` then leaves at no station.
pub fn apart(root: &Path, toml: &str) {
    write(root, "site/wheel/apart.toml", toml);
}

/// Two made-up parts: a hub whose apex is Clearing (№ 0) and Strength
/// (№ 1), and a far part with Water (№ 2). They list no face: each
/// test's entries list their own.
pub fn two_parts(root: &Path) {
    parts(
        root,
        &[
            (
                "0-hub",
                "label = \"The Hub\"\nname = \"The vessel\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"The apex\"\napex = true\n\n[[pass.station]]\nname = \"Clearing\"\nline = \"A made-up line.\"\n\n[[pass.station]]\nname = \"Strength\"\n",
                "The hub's telling.\n",
            ),
            (
                "1-far",
                "label = \"Quarter I\"\nname = \"Far currents\"\ntheme = \"Made up\"\n\n[[pass]]\nname = \"Pass 1\"\n\n[[pass.station]]\nname = \"Water\"\n",
                "The far part's telling.\n",
            ),
        ],
    );
}

/// Replaces `site/glossary.toml` with `toml`, and removes the repository's
/// readings' file and lenses, which a made-up glossary does not answer: a
/// lens stands only on a sealed term's claim. A test that wants a readings'
/// file writes one after; lenses a test has written are left as they are.
pub fn glossary(root: &Path, toml: &str) {
    write(root, "site/glossary.toml", toml);
    let _ = fs::remove_file(root.join("site/glossary-readings.md"));
    let lenses = root.join("site/lenses.toml");
    if fs::read(&lenses).ok() == fs::read(repo().join("site/lenses.toml")).ok() {
        let _ = fs::remove_file(lenses);
    }
}

/// Writes `site/glossary-readings.md`.
pub fn readings(root: &Path, text: &str) {
    write(root, "site/glossary-readings.md", text);
}

/// A readings' file that answers `TONOS` as it stands.
pub const TONOS_READING: &str = "# Readings\n\n## Tonos (92e4626f94fa)\n\nRead.\n";

/// A made-up glossary of two terms.
pub const TWO_TERMS: &str = "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\", \"zero-point\"]\ndefinition = \"Where the Hub begins, and the Wheel returns.\"\nown = true\n\n[[term]]\nname = \"Hub\"\nforms = [\"Hub\"]\ndefinition = \"The first part, the Hub, and its zero point.\"\nown = true\n";

/// The two terms of `TWO_TERMS` with no shape, which the check refuses.
pub const SHAPELESS: &str = "[[term]]\nname = \"Zero point\"\nforms = [\"zero point\", \"zero-point\"]\ndefinition = \"Where the Hub begins, and the Wheel returns.\"\n\n[[term]]\nname = \"Hub\"\nforms = [\"Hub\"]\ndefinition = \"The first part, the Hub, and its zero point.\"\n";

/// The spec's example term, the seal's fixed vector: it seals as
/// `92e4626f94fa`.
pub const TONOS: &str = "[[term]]\nname = \"Tonos\"\nforms = [\"tonos\"]\ndefinition = \"Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"](https://iep.utm.edu/stoicmind/)).\"\nlineage = \"stoicism\"\nsealed = \"92e4626f94fa\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"2. The Stoic Theory of the Soul\"\nrung = 2\n";

/// `TONOS` with a claim on two lenses, listed out of their ids' order: the
/// seal's second fixed vector, `14c7fd22cc18`.
pub fn claimed_tonos() -> String {
    let tonos = TONOS.replace("92e4626f94fa", "14c7fd22cc18");
    format!("{tonos}\n[[term.claim]]\ntext = \"Claim text.\"\nlenses = [\"tension\", \"cord\"]\n")
}

/// The two lenses of `claimed_tonos`.
pub const LENSES: &str = "[[lens]]\nid = \"cord\"\nkind = \"motif\"\nline = \"A cord.\"\nown = true\n\n[[lens]]\nid = \"tension\"\nkind = \"operation\"\nline = \"The pull on a cord.\"\nown = true\n";

/// A readings' file that answers `claimed_tonos` as it stands.
pub const CLAIMED_READING: &str = "# Readings\n\n## Tonos (14c7fd22cc18)\n\nRead.\n";

/// Writes `site/lenses.toml`.
pub fn lenses(root: &Path, toml: &str) {
    write(root, "site/lenses.toml", toml);
}

/// A term of the site's own.
pub const CARRIER_SEAL: &str = "[[term]]\nname = \"Carrier seal\"\nforms = [\"carrier seal\", \"Carrier Seal\"]\ndefinition = \"The seal at the center of a dial that carries the working's compressed statement.\"\nown = true\n";

/// An entry for a face whose code is not kept yet: its facts and one
/// section, and no prayer. Its face is listed as `entry` lists one.
pub fn unkept_entry(root: &Path, n: u32, face: &str, name: &str) {
    cast(root, n, face);
    let k = next(root);
    let dir = format!("entries/{face}");
    write(
        root,
        &format!("{dir}/entry.toml"),
        &format!(
            "thread = {k}\nname = \"{name}\"\nface = \"{face}\"\nline = \"A quiet moment.\"\npublished = 2026-11-26\n"
        ),
    );
    write(
        root,
        &format!("{dir}/crafting.md"),
        "Made up for the tests.\n",
    );
}

/// Adds a line to an entry's `entry.toml`, as `tags = ["made up"]`.
pub fn fact(root: &Path, entry: &str, line: &str) {
    let p = root.join(format!("entries/{entry}/entry.toml"));
    let facts = fs::read_to_string(&p).unwrap();
    fs::write(&p, format!("{facts}{line}\n")).unwrap();
}

/// Gives an entry the silent fixture as its song, with these lyrics
/// where given: its `[song]` table and its `song.md`.
/// It appends `[song]` to `entry.toml`, so call it after the entry's other
/// facts: a later `fact` would land inside the table.
pub fn song(root: &Path, entry: &str, lyrics: Option<&str>) {
    let audio = fs::read(repo().join("tools/test/song/silence.mp3")).unwrap();
    fact(
        root,
        entry,
        &format!(
            "[song]\ntitle = \"A made-up song\"\ncredit = \"Made up for the tests\"\nsha256 = \"{}\"\nbytes = {}",
            site::source::sha256(&audio),
            audio.len()
        ),
    );
    if let Some(lyrics) = lyrics {
        write(root, &format!("entries/{entry}/song.md"), lyrics);
    }
}

/// Replaces `site/tags.toml` with `toml`.
pub fn words(root: &Path, toml: &str) {
    write(root, "site/tags.toml", toml);
}

/// Sets an entry's published day, as `2026-11-28`.
pub fn published(root: &Path, entry: &str, day: &str) {
    let p = root.join(format!("entries/{entry}/entry.toml"));
    let facts: String = fs::read_to_string(&p)
        .unwrap()
        .lines()
        .map(|l| {
            if l.starts_with("published = ") {
                format!("published = {day}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    fs::write(&p, facts).unwrap();
}

/// Writes the Escape Wheel's manifest for these faces, each a face's
/// directory and its name, in this order, with each prayer's file.
pub fn manifest(root: &Path, faces: &[(&str, &str)]) {
    let mut text = String::new();
    for (face, name) in faces {
        let h = hash(root, face);
        fs::copy(
            root.join("faces").join(face).join("face/watchface.xml"),
            root.join(format!("wheel/{h}.xml")),
        )
        .unwrap();
        text.push_str(&format!("{h}  {name}\n"));
    }
    fs::write(root.join("wheel/manifest"), text).unwrap();
}

/// The made-up Wheel with chords, `tools/test/chord/`: its hub, its eight
/// entries with their days, their faces kept, its manifest in the Wheel's
/// order, and a door, whose copy leads to the Wheel's page.
pub fn chords(root: &Path) {
    let dir = repo().join("tools/test/chord");
    let hub = fs::read_to_string(dir.join("0-hub.toml")).unwrap();
    parts(root, &[("0-hub", &hub, "")]);
    // Athanor, cast for Calcination, is at no station.
    apart(root, &fs::read_to_string(dir.join("apart.toml")).unwrap());
    let tsv = fs::read_to_string(dir.join("entries.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = tsv.lines().map(|l| l.split('\t').collect()).collect();
    for row in &rows {
        let (k, face, name, day) = (row[0].parse().unwrap(), row[1], row[2], row[3]);
        if !root.join("faces").join(face).exists() {
            keep(root, face);
        }
        // The hub lists each face at its station, so the number says nothing.
        entry(root, 0, face, name);
        threaded(root, face, k);
        published(root, face, day);
    }
    let faces: Vec<(&str, &str)> = rows.iter().map(|r| (r[1], r[2])).collect();
    manifest(root, &faces);
    write(
        root,
        "site/copy/door.md",
        "The Wheel is a sequence of watch faces.\n\n[The Wheel](/wheel/)\n",
    );
}

/// The made-up library of the made-up Wheel with chords.
pub fn library(root: &Path) {
    let dir = repo().join("tools/test/chord");
    copy(&dir.join("library"), &root.join("library"));
    copy(&dir.join("library.md"), &root.join("site/copy/library.md"));
}

/// Three made-up studies, two about the pass of `chords` and one about none,
/// which `tools/test/chord-site.sh` copies too.
pub fn studies(root: &Path) {
    copy(
        &repo().join("tools/test/chord/studies"),
        &root.join("site/studies"),
    );
}

/// The repository's four Quarters, with their layers, beside the Hub that
/// `chords` or `parts` wrote: the Wheel's five domains, the Quarters unworked.
/// Call it after either, which replace the whole of `site/wheel/`.
pub fn quarters(root: &Path) {
    let from = repo().join("site/wheel");
    for name in [
        "1-east.toml",
        "2-south.toml",
        "3-west.toml",
        "4-north.toml",
        "layers.toml",
    ] {
        write(
            root,
            &format!("site/wheel/{name}"),
            &without_claims(&fs::read_to_string(from.join(name)).unwrap()),
        );
    }
}

/// The rendered address of a source asset, or an ordinary output path.
pub fn asset(out: &Path, rel: &str) -> PathBuf {
    let addresses: site::assets::Addresses =
        serde_json::from_slice(&fs::read(out.join(site::assets::MANIFEST)).unwrap()).unwrap();
    out.join(addresses.get(rel).map_or(rel, String::as_str))
}

/// An expected source spelling, with this rendering's asset addresses.
pub fn versioned(out: &Path, text: &str) -> String {
    let addresses: site::assets::Addresses =
        serde_json::from_slice(&fs::read(out.join(site::assets::MANIFEST)).unwrap()).unwrap();
    let mut text = text.to_owned();
    for (source, address) in addresses {
        // Only whole addresses: `assets/search.js` is a prefix of
        // `assets/search.json`, and a plain replace would corrupt the latter.
        let from = format!("/{source}");
        let mut next = String::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find(&from) {
            let end = at + from.len();
            next.push_str(&rest[..at]);
            let continues = rest[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'));
            if continues {
                next.push_str(&from);
            } else {
                next.push_str(&format!("/{address}"));
            }
            rest = &rest[end..];
        }
        next.push_str(rest);
        text = next;
    }
    text
}

/// A made-up voice reference, which holds no rule of the site's: its
/// rules refuse nonsense words, a capital that is no pronoun, and a mark
/// the site never writes, so that a test shows how the check reads.
pub const REFERENCE: &str = "# A made-up voice\n\n```rules\n1 | witness elsewhere | zorp zorps zorpself\n2 | door witness elsewhere | blick blicks\n3 | elsewhere | K quim\n12 | door witness elsewhere title | ¤\n```\n\n```cases\npass | The face turns.\nrefuse 1 | The face is zorps.\nrefuse 3 | K chose copper for the hands.\npass witness | K chose copper for the hands.\nrefuse 2 door | Blick keep it.\npass title | Blick under K, zorp.\n```\n";

/// A made-up companion, with one passage for each section the companion
/// models, beside a failing telling and a recording.
pub const COMPANION: &str = "# A made-up companion\n\n```fails\nIt steadies zorp.\n```\n\n```function\nThe dial is still.\n```\n\n```synthesis\nThe dial is still.\n```\n\n```formulation\nThe dial is still.\n```\n\n```recording\nK love it¤\n```\n\n```reflections\nThe dial is still.\n```\n\n```field-notes\nAt first sight on the wrist, the dial read as a fault.\n```\n";

/// Writes the made-up reference and companion into the site at `root`,
/// where a site keeps them.
pub fn voice_in(root: &Path) {
    write(root, site::check::REFERENCE, REFERENCE);
    write(root, site::check::COMPANION, COMPANION);
}

#[allow(dead_code)]
pub const PRACTICE_SALE: &str = "monthly = \"https://checkout.example.org/monthly\"\nannual = \"https://checkout.example.org/annual\"\nterms = \"https://help.example.org/membership\"\n";

#[allow(dead_code)]
pub fn practice(root: &Path, sale: &str) {
    let path = root.join("site/site.toml");
    let settings = fs::read_to_string(&path).unwrap();
    let base = settings.split("\n[course]\n").next().unwrap();
    fs::write(&path, format!("{base}\n[course]\norigin = \"https://course.example.org\"\nrows = 2\n\n[practice]\nsign_in = \"/course/sign-in/\"\nhelp = \"https://help.example.org/support\"\n{sale}")).unwrap();
    let path = root.join("site/copy/approaches.md");
    let copy = fs::read_to_string(&path).unwrap();
    if !copy.contains("](/practice/)") {
        fs::write(
            &path,
            format!("{copy}\n[Guided Practice](/practice/) follows the Wheel.\n"),
        )
        .unwrap();
    }
    write(
        root,
        "site/copy/practice.md",
        "The invented practice follows the open Wheel.\n",
    );
}

/// Replaces `old`, which the file at `rel` holds, with `new`.
pub fn change(root: &Path, rel: &str, old: &str, new: &str) {
    let path = root.join(rel);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(old), "{rel} does not hold {old:?}");
    fs::write(&path, text.replace(old, new)).unwrap();
}

/// The made-up checkout of the offer page at `/first-turn/`.
#[allow(dead_code)]
pub const FIRST_TURN_CHECKOUT: &str = "https://checkout.example.org/first-turn";

/// The made-up copy of the offer page: the checkout's symbolic link stands
/// between two paragraphs.
#[allow(dead_code)]
pub const FIRST_TURN_COPY: &str = "The invented kit is made up.\n\n[Buy the invented kit](/first-turn/checkout)\n\nThe invented songs stay free.\n";

/// Writes the settings of a made-up offer page over any already written:
/// `lines` are the table's own, one key to a line.
#[allow(dead_code)]
pub fn first_turn_settings(root: &Path, lines: &str) {
    let path = root.join("site/site.toml");
    let settings = fs::read_to_string(&path).unwrap();
    let base = settings.split("\n[first_turn]\n").next().unwrap();
    fs::write(&path, format!("{base}\n[first_turn]\n{lines}")).unwrap();
}

/// The made-up offer page's settings but for its checkout.
#[allow(dead_code)]
pub const FIRST_TURN_FACTS: &str =
    "title = \"The Invented Turn\"\ndescription = \"An invented kit for a made-up Wheel.\"\n";

/// Gives the site at `root` the made-up offer page, its checkout open or
/// paused: its settings, its copy, and its one link from Approaches.
#[allow(dead_code)]
pub fn first_turn(root: &Path, open: bool) {
    let checkout = if open {
        format!("checkout = \"{FIRST_TURN_CHECKOUT}\"\n")
    } else {
        String::new()
    };
    first_turn_settings(root, &format!("{FIRST_TURN_FACTS}{checkout}"));
    write(root, "site/copy/first-turn.md", FIRST_TURN_COPY);
    let path = root.join("site/copy/approaches.md");
    let copy = fs::read_to_string(&path).unwrap();
    if !copy.contains("](/first-turn/)") {
        fs::write(
            &path,
            format!("{copy}\n[The Invented Turn](/first-turn/) is a made-up kit.\n"),
        )
        .unwrap();
    }
}

/// A working that answers the face `face`, cast next in the Thread
/// as a song titled `title`: its facts, its lyrics, and nothing else, so no
/// face, no prayer, and no place of its own in the Wheel. Returns its
/// directory under `entries/`.
pub fn answering_entry(root: &Path, face: &str, title: &str) -> String {
    let slug = site::source::directory_name(title);
    let k = next(root);
    let sha = "a".repeat(64);
    write(
        root,
        &format!("entries/{slug}/entry.toml"),
        &format!(
            "thread = {k}\nname = \"{title}\"\nanswers = \"{face}\"\nline = \"A song heard after.\"\npublished = 2026-11-27\n\n[song]\ntitle = \"{title}\"\nsha256 = \"{sha}\"\nbytes = 1000\n"
        ),
    );
    write(
        root,
        &format!("entries/{slug}/song.md"),
        "A made-up line\nand another\n",
    );
    slug
}

/// Changes `entries/<slug>/entry.toml`, replacing `from` with `to`.
pub fn alter(root: &Path, slug: &str, from: &str, to: &str) {
    change(root, &format!("entries/{slug}/entry.toml"), from, to);
}
