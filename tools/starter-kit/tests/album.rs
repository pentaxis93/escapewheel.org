mod common;
use std::fs;

use common::{Fixture, clip, fixture};
use site::source::sha256;
use starter_kit::album;

#[test]
fn another_casting_cannot_take_the_place_of_calx() {
    let f = fixture();
    let tracks = album::load(&f.root, &f.audio).unwrap();
    let names = [
        "After the Squall",
        "Sun on the Hide",
        "White in the Kiln",
        "First Taste of Morning",
        "Where the Current Turns",
        "The Easy Drop",
        "Clear Across the Room",
    ];
    assert_eq!(tracks.len(), names.len());
    for (i, title) in names.into_iter().enumerate() {
        assert_eq!(tracks[i].title, title);
        assert!(tracks[i].bytes == clip(i + 1), "track {} recording", i + 1);
    }
    fs::remove_dir_all(f.root.join("entries/calx")).unwrap();
    refused(&f, "missing");
}

fn refused(f: &Fixture, cause: &str) {
    let Err(error) = album::load(&f.root, &f.audio) else {
        panic!("accepted {cause}")
    };
    assert!(error.contains("03 calx"), "{error}");
    assert!(error.contains(cause), "{error}");
    assert!(!error.contains(f.audio.to_str().unwrap()));
    assert!(!error.contains(f.root.to_str().unwrap()));
}

#[test]
fn the_entry_must_agree_with_the_selection() {
    let f = fixture();
    let at = f.root.join("entries/calx/entry.toml");
    let original = fs::read_to_string(&at).unwrap();
    for (from, to, cause) in [
        ("name = \"Calx\"", "name = \"Different\"", "casting"),
        ("White in the Kiln", "Different", "title"),
    ] {
        fs::write(&at, original.replace(from, to)).unwrap();
        refused(&f, cause);
    }
    fs::write(&at, &original).unwrap();
    // A face moved to another station, or listed at none.
    let hub = f.root.join("site/wheel/0-hub.toml");
    let map = fs::read_to_string(&hub).unwrap();
    for (from, to) in [
        ("\"other\", \"calx\"", "\"other\""),
        ("name = \"Calcination\"", "name = \"Fermentation\""),
    ] {
        let moved = map.replace(from, to);
        assert_ne!(moved, map);
        fs::write(&hub, moved).unwrap();
        refused(&f, "station");
    }
    fs::write(&hub, &map).unwrap();
    fs::write(&at, original.split("[song]").next().unwrap()).unwrap();
    refused(&f, "song");
    fs::write(&at, "a private invalid field").unwrap();
    let Err(error) = album::load(&f.root, &f.audio) else {
        panic!("accepted bad entry")
    };
    assert!(!error.contains("private"));
    assert!(error.contains("calx"), "{error}");
}

#[test]
fn check_the_hash_before_using_it_as_a_filename() {
    let f = fixture();
    let at = f.root.join("entries/calx/entry.toml");
    let original = fs::read_to_string(&at).unwrap();
    let hash = sha256(&clip(3));
    for bad in ["../bad".into(), "a".repeat(63), hash.to_uppercase()] {
        fs::write(&at, original.replace(&hash, &bad)).unwrap();
        refused(&f, "SHA-256");
    }
    f.recording(3, "Calx", "White in the Kiln", &clip(2));
    refused(&f, "duplicate");
}

#[test]
fn length_hash_and_mp3_frames_are_independent_checks() {
    let f = fixture();
    let mut bytes = clip(3);
    let at = f.audio.join(format!("{}.mp3", sha256(&bytes)));
    fs::remove_file(&at).unwrap();
    refused(&f, "missing");
    fs::create_dir(&at).unwrap();
    refused(&f, "regular");
    fs::remove_dir(&at).unwrap();
    fs::write(&at, &bytes[1..]).unwrap();
    refused(&f, "length");
    bytes[0] = 0;
    fs::write(&at, &bytes).unwrap();
    refused(&f, "SHA-256");
    f.recording(3, "Calx", "White in the Kiln", &bytes);
    refused(&f, "MP3");
    fs::File::create(f.audio.join(format!("{}.mp3", sha256(&bytes))))
        .unwrap()
        .set_len(site::song::CEILING + 1)
        .unwrap();
    refused(&f, "20 MiB");
}

#[cfg(unix)]
#[test]
fn a_link_to_good_bytes_is_still_refused() {
    let f = fixture();
    let at = f.audio.join(format!("{}.mp3", sha256(&clip(3))));
    let other = f.audio.join("elsewhere");
    fs::rename(&at, &other).unwrap();
    std::os::unix::fs::symlink(other, at).unwrap();
    refused(&f, "regular");
}

#[test]
fn even_an_unselected_entry_error_stops_assembly_without_quoting_the_source() {
    let f = fixture();
    fs::write(f.root.join("entries/other/entry.toml"), "invalid input").unwrap();
    let Err(error) = album::load(&f.root, &f.audio) else {
        panic!("ignored bad entry")
    };
    assert!(error.contains("site check"));
    assert!(!error.contains("invalid input"));
    assert!(!error.contains(f.root.to_str().unwrap()));
}

#[test]
fn a_working_that_answers_in_the_tree_leaves_the_seven_tracks() {
    let f = fixture();
    let entry = f.root.join("entries/0-low-water");
    std::fs::create_dir_all(&entry).unwrap();
    std::fs::write(
        entry.join("entry.toml"),
        "number = 0\nname = \"Low Water\"\nanswers = \"Isobar\"\nline = \"A song heard after.\"\npublished = 2026-12-26\n",
    )
    .unwrap();
    assert_eq!(album::load(&f.root, &f.audio).unwrap().len(), 7);
}
