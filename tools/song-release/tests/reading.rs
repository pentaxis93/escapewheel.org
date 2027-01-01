use song_release::feed;

const ORIGIN: &str = "https://songs.example";
const FEED: &str = include_str!("fixtures/site/feed.xml");

#[test]
fn the_feeds_order_reversed_is_publications_order_whatever_the_dates_say() {
    let songs = feed::songs(FEED, ORIGIN).unwrap();
    let actual: Vec<_> = songs
        .iter()
        .map(|song| (song.entry.as_str(), song.twin.as_str(), song.mp3.as_str()))
        .collect();
    assert_eq!(
        actual,
        vec![
            (
                "https://songs.example/entries/2-old-song/",
                "https://songs.example/entries/2-old-song/index.md",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ),
            (
                "https://songs.example/entries/4-new-song/",
                "https://songs.example/entries/4-new-song/index.md",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ]
    );
}

#[test]
fn an_item_without_audio_is_no_song() {
    let songs = feed::songs(&FEED.replace("audio/mpeg", "image/jpeg"), ORIGIN).unwrap();
    assert!(songs.is_empty());
}

#[test]
fn an_item_whose_id_is_not_under_the_origin_is_no_song() {
    let songs = feed::songs(FEED, "https://elsewhere.example").unwrap();
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].mp3, "c".repeat(64));
}

#[test]
fn an_enclosure_that_is_not_a_hash_is_refused() {
    for hash in [
        "no-hash".into(),
        "a".repeat(63),
        "a".repeat(65),
        "g".repeat(64),
    ] {
        let changed = FEED.replace(&"a".repeat(64), &hash);
        assert!(feed::songs(&changed, ORIGIN).is_err());
    }
    assert!(feed::songs(&FEED.replace(".mp3", ".wav"), ORIGIN).is_err());
}

#[test]
fn a_moved_entry_keeps_its_name_and_is_read_where_its_alternate_says() {
    let moved = FEED.replace(
        "https://songs.example/entries/2-old-song/index.md",
        "https://songs.example/entries/old-song/index.md",
    );
    let songs = feed::songs(&moved, ORIGIN).unwrap();
    assert_eq!(songs[0].entry, "https://songs.example/entries/2-old-song/");
    assert_eq!(
        songs[0].twin,
        "https://songs.example/entries/old-song/index.md"
    );
    assert_eq!(songs[1].entry, "https://songs.example/entries/4-new-song/");
    assert_eq!(
        songs[1].twin,
        "https://songs.example/entries/4-new-song/index.md"
    );
}

#[test]
fn a_song_without_one_safe_markdown_alternate_is_refused() {
    let link = "<link rel=\"alternate\" type=\"text/markdown\" href=\"https://songs.example/entries/4-new-song/index.md\"/>";
    assert_eq!(FEED.matches(link).count(), 1);
    for changed in [String::new(), format!("{link}{link}")] {
        assert!(feed::songs(&FEED.replace(link, &changed), ORIGIN).is_err());
    }
    for address in [
        "http://songs.example/entries/new-song/index.md",
        "https://elsewhere.example/entries/new-song/index.md",
        "https://songs.example.elsewhere.example/entries/new-song/index.md",
        "https://songs.example/entries/../new-song/index.md",
        "https://songs.example/entries/%2e%2e/index.md",
        "https://songs.example/entries/a/new-song/index.md",
        "https://songs.example/entries//index.md",
        "https://songs.example/entries/new-song/",
        "https://songs.example/entries/new-song/index.md?of=another",
        "https://songs.example/entries/new-song/index.md#song",
        "https://songs.example/stations/new-song/index.md",
        "/entries/new-song/index.md",
    ] {
        let changed = link.replace("https://songs.example/entries/4-new-song/index.md", address);
        assert!(
            feed::songs(&FEED.replace(link, &changed), ORIGIN).is_err(),
            "{address}"
        );
    }
}

#[test]
fn a_feed_that_is_not_a_feed_is_an_error() {
    for text in [
        "not xml",
        "<other/>",
        "<feed/>",
        "<feed xmlns=\"http://www.w3.org/2005/Atom\">",
    ] {
        assert!(feed::songs(text, ORIGIN).is_err());
    }
}

use song_release::{Wait, entry, package, working};
use std::fs;
use std::path::Path;

const TWIN: &str = include_str!("fixtures/site/twin.md");
const WORDLESS: &str = include_str!("fixtures/site/twin-wordless.md");
const JSON: &str = include_str!("fixtures/working/workings/made-up-one/release/youtube.json");
const OLD_ENTRY: &str = "https://songs.example/entries/2-old-song/";

fn taken() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/working")
}

fn wait<T>(result: Result<T, Wait>, check: &str) -> String {
    match result {
        Ok(_) => panic!("expected a wait on {check}"),
        Err(wait) => {
            assert_eq!(wait.check, check);
            assert!(!wait.why.is_empty());
            assert!(!wait.why.contains('\n'));
            wait.why
        }
    }
}

#[test]
fn a_working_is_read_with_its_master_its_cover_and_its_package() {
    let ws = working::workings(&taken()).unwrap();
    assert_eq!(ws.len(), 2);
    let w = working::matching(&ws, &"b".repeat(64)).unwrap();
    assert_eq!(w.mp3, "b".repeat(64));
    assert_eq!(w.master.as_ref().unwrap().sha256, "d".repeat(64));
    assert_eq!(w.master.as_ref().unwrap().bytes, 20);
    assert_eq!(w.cover.as_ref().unwrap().sha256, "e".repeat(64));
    assert_eq!(w.cover.as_ref().unwrap().bytes, 10);
    assert_eq!(w.package.as_deref(), Some(JSON));
}

#[test]
fn a_working_without_a_song_is_passed_over_but_unreadable_metadata_stops() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("workings/made-up-no-song");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("working.toml"), "[face]\nname = 'made-up'\n").unwrap();
    assert!(working::workings(tmp.path()).unwrap().is_empty());

    fs::write(folder.join("working.toml"), "[not toml").unwrap();
    assert!(working::workings(tmp.path()).is_err());
    assert!(working::workings(&tmp.path().join("absent")).is_err());
}

#[test]
fn no_working_and_two_workings_both_wait_on_the_working() {
    let mut ws = working::workings(&taken()).unwrap();
    wait(working::matching(&ws, &"9".repeat(64)), "working");
    ws[1].mp3 = ws[0].mp3.clone();
    wait(working::matching(&ws, &ws[0].mp3), "working");
}

#[test]
fn a_package_is_read_whole() {
    let p = package::read(JSON).unwrap();
    assert_eq!(p.title, "Old song");
    assert_eq!(p.sung.as_deref(), Some("en"));
    assert_eq!(p.tags, ["made-up music", "quiet song", "warm piano"]);
    assert!(p.description.ends_with(OLD_ENTRY));
    let raw: serde_json::Value = serde_json::from_str(JSON).unwrap();
    let mut variants = Vec::new();
    for path in [vec![], vec!["snippet"], vec!["status"]] {
        let mut v = raw.clone();
        let mut obj = &mut v;
        for part in path {
            obj = &mut obj[part];
        }
        obj.as_object_mut()
            .unwrap()
            .insert("extra".into(), true.into());
        variants.push(v);
    }
    for field in [
        "title",
        "description",
        "tags",
        "categoryId",
        "defaultLanguage",
    ] {
        let mut v = raw.clone();
        v["snippet"].as_object_mut().unwrap().remove(field);
        variants.push(v);
    }
    for field in ["snippet", "status"] {
        let mut v = raw.clone();
        v.as_object_mut().unwrap().remove(field);
        variants.push(v);
    }
    for (field, bad) in [
        ("categoryId", serde_json::json!("11")),
        ("defaultLanguage", serde_json::json!("is")),
        ("defaultAudioLanguage", serde_json::json!("")),
        ("defaultAudioLanguage", serde_json::Value::Null),
        ("tags", serde_json::json!(["one", "two"])),
        (
            "tags",
            serde_json::json!(["a", "b", "c", "d", "e", "f", "g", "h", "i"]),
        ),
    ] {
        let mut v = raw.clone();
        v["snippet"][field] = bad;
        variants.push(v);
    }
    for (field, bad) in [
        ("privacyStatus", serde_json::json!("private")),
        ("selfDeclaredMadeForKids", serde_json::json!(true)),
        ("containsSyntheticMedia", serde_json::json!(false)),
        ("license", serde_json::json!("creativeCommon")),
        ("embeddable", serde_json::json!(false)),
    ] {
        let mut v = raw.clone();
        v["status"][field] = bad;
        variants.push(v);
        let mut v = raw.clone();
        v["status"].as_object_mut().unwrap().remove(field);
        variants.push(v);
    }
    for v in variants {
        wait(package::read(&v.to_string()), "package");
    }
    wait(package::read("not json"), "package");
    let mut v = raw;
    v["snippet"]
        .as_object_mut()
        .unwrap()
        .remove("defaultAudioLanguage");
    assert!(package::read(&v.to_string()).unwrap().sung.is_none());
}

#[test]
fn the_limits_are_youtubes() {
    let mut p = package::read(JSON).unwrap();
    p.title = "é".repeat(100);
    assert!(package::limits(&p).is_ok());
    p.title.push('é');
    wait(package::limits(&p), "limits");
    p.title = "Old song".into();
    p.description = "é".repeat(2500);
    assert!(package::limits(&p).is_ok());
    p.description.push('x');
    wait(package::limits(&p), "limits");
    p.description = "Made-up description".into();
    p.tags = vec![
        "a".repeat(100),
        "b".repeat(100),
        "c".repeat(100),
        "d".repeat(100),
        "e".repeat(96),
    ];
    assert!(package::limits(&p).is_ok());
    p.tags[4].push('e');
    wait(package::limits(&p), "limits");
    p.tags[4] = "e".repeat(93) + " "; // 498 plus two quotation marks.
    assert!(package::limits(&p).is_ok());
    p.tags[4].push('e');
    wait(package::limits(&p), "limits");
    for tags in [
        vec!["x".into()],
        vec!["x".repeat(101)],
        vec!["same".into(), "same".into()],
    ] {
        p.tags = tags;
        wait(package::limits(&p), "limits");
    }
    p.tags = vec!["valid tag".into()];
    for forbidden in ["<", ">"] {
        p.title = forbidden.into();
        wait(package::limits(&p), "limits");
        p.title = "Old song".into();
        p.description = forbidden.into();
        wait(package::limits(&p), "limits");
        p.description = "Made-up description".into();
        p.tags = vec![format!("bad{forbidden}")];
        wait(package::limits(&p), "limits");
        p.tags = vec!["valid tag".into()];
    }
}

#[test]
fn the_song_is_read_from_the_twin() {
    let s = entry::song(TWIN).unwrap();
    assert_eq!(s.title, "Old song");
    assert_eq!(s.credit.as_deref(), Some("A made-up credit."));
    assert_eq!(
        s.lyrics.as_deref(),
        Some("First made-up line.\nSecond made-up line.\n\nAnother made-up stanza.")
    );
    let no_credit = entry::song(&TWIN.replace("A made-up credit.\n\n", "")).unwrap();
    assert!(no_credit.credit.is_none());
    assert!(no_credit.lyrics.is_some());
    let wordless = entry::song(WORDLESS).unwrap();
    assert_eq!(wordless.title, "New song");
    assert!(wordless.credit.is_none());
    assert!(wordless.lyrics.is_none());
    for broken in [
        "not a twin".to_owned(),
        TWIN.replace("## Song", "## Other"),
        TWIN.replace("[The audio, as MP3]", "[Other link]"),
    ] {
        assert!(entry::song(&broken).is_err());
    }
}

#[test]
fn only_the_way_to_the_next_song_may_follow_the_audio_link() {
    let line = "Next song: [Another song](/entries/4-new-song/index.md#song)";
    let followed = |lines: &str| {
        entry::song(&TWIN.replace("\n\n## Lyrics", &format!("\n\n{lines}\n\n## Lyrics")))
    };
    assert!(followed(line).is_ok());
    for lines in [
        "Another paragraph.".to_owned(),
        format!("{line}\n\n{line}"),
        format!("{line}\nAnother line."),
    ] {
        assert!(followed(&lines).is_err(), "{lines}");
    }
}

#[test]
fn the_description_is_in_its_normal_form() {
    let song = entry::song(TWIN).unwrap();
    let p = package::read(JSON).unwrap();
    let expected = p.description.replace(
        "How this song was made, and the working it belongs to:",
        "The working this song belongs to:",
    );
    assert_eq!(package::description(&song, OLD_ENTRY), expected);
    let messy = TWIN
        .replace("First made-up line.\n", "First made-up line.  \n")
        .replace("\n\nAnother", "\n  \n\n\nAnother");
    assert_eq!(
        package::description(&entry::song(&messy).unwrap(), OLD_ENTRY),
        expected
    );
    let mut no_credit = song;
    no_credit.credit = None;
    assert_eq!(
        package::description(&no_credit, OLD_ENTRY),
        expected.strip_prefix("A made-up credit.\n\n").unwrap()
    );
    let wordless = entry::song(WORDLESS).unwrap();
    assert_eq!(
        package::description(&wordless, OLD_ENTRY),
        format!("The working this song belongs to: {OLD_ENTRY}")
    );
}

#[test]
fn a_package_level_with_its_entry_passes() {
    for (json, twin, entry) in [
        (JSON, TWIN, OLD_ENTRY),
        (
            include_str!("fixtures/working/workings/made-up-two/release/youtube.json"),
            WORDLESS,
            "https://songs.example/entries/4-new-song/",
        ),
    ] {
        let song = entry::song(twin).unwrap();
        let mut package = package::read(json).unwrap();
        let expected = package.description.replace(
            "How this song was made, and the working it belongs to:",
            "The working this song belongs to:",
        );
        assert_eq!(package::level(&package, &song, entry).unwrap(), expected);
        package.description = expected.clone();
        assert_eq!(package::level(&package, &song, entry).unwrap(), expected);
        package.description = expected.replace(
            "The working this song belongs to:",
            "The working it belongs to:",
        );
        assert!(wait(package::level(&package, &song, entry), "entry").contains("description"));
    }
}

#[test]
fn a_twins_heading_anchor_stays_out_of_the_description() {
    let twin = TWIN.replace(
        "## Reflection",
        "<a id=\"function\"></a>\n\n## Function and role",
    );
    let p = package::read(JSON).unwrap();
    let song = entry::song(&twin).unwrap();
    assert!(package::level(&p, &song, OLD_ENTRY).is_ok());
}

#[test]
fn a_title_or_a_description_that_differs_waits_on_the_entry() {
    let p = package::read(JSON).unwrap();
    for (from, to, field) in [
        ("Old song", "Mended title", "title"),
        ("made-up credit", "mended credit", "description"),
        ("First made-up line", "Mended lyric line", "description"),
    ] {
        let s = entry::song(&TWIN.replace(from, to)).unwrap();
        let why = wait(package::level(&p, &s, OLD_ENTRY), "entry");
        assert!(why.contains(field));
        assert!(!why.contains(to));
    }
    let why = wait(
        package::level(
            &p,
            &entry::song(TWIN).unwrap(),
            "https://songs.example/entries/99-other/",
        ),
        "entry",
    );
    assert!(why.contains("description"));
    assert!(!why.contains(OLD_ENTRY));
}

#[test]
fn a_sung_language_on_a_wordless_song_or_none_on_a_song_with_lyrics_waits_on_the_entry() {
    let mut p = package::read(JSON).unwrap();
    let s = entry::song(TWIN).unwrap();
    p.sung = None;
    assert!(wait(package::level(&p, &s, OLD_ENTRY), "entry").contains("language"));
    let s = entry::song(WORDLESS).unwrap();
    p.title = s.title.clone();
    p.description = package::description(&s, OLD_ENTRY);
    p.sung = Some("en".into());
    assert!(wait(package::level(&p, &s, OLD_ENTRY), "entry").contains("language"));
}

#[test]
fn the_cover_and_master_must_match_their_recorded_bytes() {
    let mut ws = working::workings(&taken()).unwrap();
    let w = ws.iter_mut().find(|w| w.mp3 == "b".repeat(64)).unwrap();
    w.cover.as_mut().unwrap().sha256 =
        "01d448afd928065458cf670b60f5a594d735af0172c8d67f22a81680132681ca".into();
    w.master.as_mut().unwrap().sha256 =
        "de47c9b27eb8d300dbb5f2c353e632c393262cf06340c4fa7f1b40c4cbd36f90".into();
    let tmp = tempfile::tempdir().unwrap();
    let cover = tmp
        .path()
        .join(format!("{}.jpeg", w.cover.as_ref().unwrap().sha256));
    let master = tmp
        .path()
        .join(format!("{}.wav", w.master.as_mut().unwrap().sha256));
    fs::write(&cover, vec![0; 10]).unwrap();
    fs::write(&master, vec![0; 20]).unwrap();
    assert_eq!(
        working::kept(tmp.path(), w).unwrap(),
        (cover.clone(), master.clone())
    );
    for (path, size) in [(&cover, 10), (&master, 20)] {
        fs::remove_file(path).unwrap();
        wait(working::kept(tmp.path(), w), "kept");
        fs::write(path, vec![0; size + 1]).unwrap();
        wait(working::kept(tmp.path(), w), "kept");
        fs::write(path, vec![1; size]).unwrap();
        wait(working::kept(tmp.path(), w), "kept");
        fs::write(path, vec![0; size]).unwrap();
    }
    let mut ws = working::workings(&taken()).unwrap();
    ws[0].cover = None;
    wait(working::kept(tmp.path(), &ws[0]), "kept");
}

#[test]
fn a_missing_package_and_cover_are_kept_as_absent() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("workings/made-up-missing");
    fs::create_dir_all(&folder).unwrap();
    let text = include_str!("fixtures/working/workings/made-up-one/working.toml");
    let before_cover = text.split("[song.cover]").next().unwrap();
    fs::write(folder.join("working.toml"), before_cover).unwrap();
    let ws = working::workings(tmp.path()).unwrap();
    assert_eq!(ws.len(), 1);
    assert!(ws[0].cover.is_none());
    assert!(ws[0].package.is_none());
    wait(working::matching(&ws, &"b".repeat(64)), "package");
    wait(working::kept(tmp.path(), &ws[0]), "kept");
}

#[test]
fn film_package_names_and_declarations_hold_the_matching_entry() {
    use std::os::unix::fs::symlink;
    for case in [
        "empty",
        "absent",
        "nonregular",
        "symlink",
        "unreadable",
        "orphan",
        "ordinary-double",
        "ordinary-dangling",
        "double",
        "wrong-type",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("workings/one");
        let release = folder.join("release");
        fs::create_dir_all(&release).unwrap();
        let mut text =
            include_str!("fixtures/working/workings/made-up-one/working.toml").to_owned();
        match case {
            "orphan" | "ordinary-double" | "ordinary-dangling" => (),
            "wrong-type" => text = format!("film = 3\n{text}"),
            "empty" => text.push_str("\n[film]\n"),
            _ => text.push_str(&format!(
                "\n[film]\nsha256 = '{}'\nbytes = 1\nmaster_sha256 = '{}'\nmap_sha256 = '{}'\n",
                "a".repeat(64),
                "d".repeat(64),
                "c".repeat(64)
            )),
        }
        fs::write(folder.join("working.toml"), text).unwrap();
        match case {
            "absent" => (),
            "nonregular" => fs::create_dir(release.join("film.json")).unwrap(),
            "symlink" => {
                fs::write(release.join("target.json"), "{}").unwrap();
                symlink("target.json", release.join("film.json")).unwrap();
            }
            "unreadable" => fs::write(release.join("film.json"), [0xff]).unwrap(),
            "ordinary-dangling" => symlink("missing", release.join("film.json")).unwrap(),
            _ => fs::write(release.join("film.json"), "{}").unwrap(),
        }
        if case == "double" {
            symlink("missing", release.join("youtube.json")).unwrap();
        }
        if matches!(case, "ordinary-double" | "ordinary-dangling") {
            fs::write(release.join("youtube.json"), JSON).unwrap();
        }
        let ws = working::workings(tmp.path()).unwrap();
        let reason = working::matching(&ws, &"b".repeat(64)).unwrap_err();
        let (check, why) = match case {
            "orphan" | "ordinary-double" | "ordinary-dangling" => {
                ("package", "no readable unconflicted package")
            }
            "empty" | "wrong-type" => ("film", "unfinished or invalid"),
            _ => ("film", "missing, unreadable, or conflicts"),
        };
        assert_eq!(reason.check, check, "{case}");
        assert!(reason.why.contains(why), "{case}: {}", reason.why);
    }
}

#[test]
fn unrelated_bad_film_does_not_hide_a_unique_match() {
    let tmp = tempfile::tempdir().unwrap();
    let original = include_str!("fixtures/working/workings/made-up-one/working.toml");
    for (name, text) in [
        ("one", original.to_owned()),
        (
            "other",
            format!(
                "film = 7\n{}",
                original.replace(&"b".repeat(64), &"c".repeat(64))
            ),
        ),
    ] {
        let folder = tmp.path().join("workings").join(name);
        fs::create_dir_all(folder.join("release")).unwrap();
        fs::write(folder.join("working.toml"), text).unwrap();
        fs::write(folder.join("release/youtube.json"), JSON).unwrap();
    }
    let ws = working::workings(tmp.path()).unwrap();
    assert!(working::matching(&ws, &"b".repeat(64)).is_ok());
}

#[test]
fn a_complete_film_package_is_selected_for_release_checks() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("workings/one");
    fs::create_dir_all(folder.join("release")).unwrap();
    let text = format!(
        "{}\n[film]\nsha256 = '{}'\nbytes = 1\nmaster_sha256 = '{}'\nmap_sha256 = '{}'\n",
        include_str!("fixtures/working/workings/made-up-one/working.toml"),
        "a".repeat(64),
        "d".repeat(64),
        "c".repeat(64),
    );
    fs::write(folder.join("working.toml"), text).unwrap();
    fs::write(folder.join("release/film.json"), JSON).unwrap();
    let workings = working::workings(tmp.path()).unwrap();
    let selected = working::matching(&workings, &"b".repeat(64)).unwrap();
    assert_eq!(selected.package.as_deref(), Some(JSON));
}
