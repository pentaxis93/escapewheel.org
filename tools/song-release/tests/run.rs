#[allow(dead_code)]
mod common;
use common::fakes::*;
use song_release::{
    ledger::{Lock, State},
    run::{self, Ended},
};
use std::fs;

#[test]
fn a_live_song_goes_up_once_and_the_liaison_hears_once() {
    let mut rig = Rig::new(1);
    assert!(matches!(rig.run(), Ended::Ran));
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.channel.lists, 1);
    assert_eq!(
        rig.framer.inputs.borrow().as_slice(),
        &[(
            b"synthetic cover 1".to_vec(),
            b"synthetic master 1".to_vec()
        )]
    );
    assert!(
        rig.channel.videos[0]
            .description
            .ends_with(&format!("The working this song belongs to: {}", address(1)))
    );
    let ledger = rig.ledger();
    assert_eq!(ledger.songs[&address(1)].state, State::Uploaded);
    assert!(ledger.songs[&address(1)].notified);
    let mails = rig.mail.sent.borrow();
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, rig.settings.liaison);
    assert!(!mails[0].1);
    assert!(mails[0].2.contains("Song 1"));
    assert!(mails[0].3.contains(&rig.channel.videos[0].id));
    assert!(!rig.settings.places.take().exists());
    rig.inspect_privacy();
}

#[test]
fn unreadable_working_metadata_stops_new_uploads() {
    let mut rig = Rig::new(1);
    rig.take
        .files
        .insert("workings/unknown/working.toml".into(), "[not toml".into());

    assert!(matches!(rig.run(), Ended::Stopped(_)));
    assert!(rig.framer.inputs.borrow().is_empty());
    assert_eq!(rig.channel.sends, 0);
}

#[test]
fn a_duplicate_with_a_malformed_master_still_blocks_the_match() {
    let mut rig = Rig::new(1);
    let original = rig.take.files[std::path::Path::new("workings/1/working.toml")].clone();
    let hash_line = original
        .lines()
        .find(|line| line.starts_with("sha256"))
        .unwrap();
    rig.take.files.insert(
        "workings/duplicate/working.toml".into(),
        format!("film = 'broken'\n[song]\n{hash_line}\nmaster = 'broken'\n"),
    );
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.channel.sends, 0);
    assert!(rig.framer.inputs.borrow().is_empty());
    assert!(
        rig.ledger().songs[&address(1)]
            .reason
            .as_deref()
            .unwrap()
            .contains("More than one")
    );
}

#[test]
fn a_film_waits_and_the_following_ordinary_song_is_sent() {
    let mut rig = Rig::new(2);
    rig.take
        .files
        .get_mut(std::path::Path::new("workings/1/working.toml"))
        .unwrap()
        .push_str(&format!(
            "\n[film]\nsha256 = '{}'\nbytes = 1\nmaster_sha256 = '{}'\nmap_sha256 = '{}'\n",
            "a".repeat(64),
            "b".repeat(64),
            "c".repeat(64)
        ));
    rig.take
        .files
        .remove(std::path::Path::new("workings/1/release/youtube.json"));
    rig.take
        .files
        .insert("workings/1/release/film.json".into(), "{}".into());
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.channel.videos[0].title, "Song 2");
    assert_eq!(rig.framer.inputs.borrow().len(), 1);
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Waiting);
}

#[test]
fn a_song_that_waits_does_not_hold_the_songs_after_it() {
    let mut rig = Rig::new(2);
    let twin = rig
        .site
        .twins
        .get_mut(&format!("{}index.md", address(1)))
        .unwrap();
    *twin = twin.replace("Song 1", "Other title");
    assert!(matches!(rig.run(), Ended::Ran));
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.channel.videos[0].title, "Song 2");
    let mails = rig.mail.sent.borrow();
    assert_eq!(mails.len(), 2);
    assert_eq!(mails[0].0, rig.settings.liaison);
    assert!(mails[0].3.contains("entry:"));
    assert!(mails[1].2.contains("Song 2"));
    assert!(!rig.settings.places.take().exists());
}

#[test]
fn a_mail_that_cannot_be_sent_is_sent_by_the_next_run() {
    let mut rig = Rig::new(1);
    rig.mail.fail.set(true);
    rig.run();
    assert!(!rig.ledger().songs[&address(1)].notified);
    rig.mail.fail.set(false);
    rig.run();
    rig.run();
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.mail.sent.borrow().len(), 1);
    rig.inspect_privacy();
}

#[test]
fn existing_public_and_nonpublic_videos_keep_their_ids_without_another_upload() {
    let mut rig = Rig::new(2);
    rig.channel
        .videos
        .extend([video(1, "public"), video(2, "private")]);
    rig.run();
    rig.run();
    assert_eq!(rig.channel.sends, 0);
    assert!(rig.channel.opened.is_empty());
    assert_eq!(
        rig.ledger().songs[&address(1)].video.as_deref(),
        Some("madeup-1")
    );
    assert_eq!(rig.ledger().songs[&address(2)].state, State::Parked);
    assert_eq!(rig.mail.sent.borrow().len(), 2);

    run::unpark(&rig.settings.places, &address(2)).unwrap();
    rig.channel.videos[1].description = "Edited in Studio".into();
    rig.channel.videos[1].privacy = Some("public".into());
    rig.run();
    assert_eq!(rig.ledger().songs[&address(2)].state, State::Uploaded);
    assert_eq!(rig.channel.sends, 0);
}

#[test]
fn a_held_lock_and_an_unreadable_ledger_both_prevent_uploads() {
    let mut rig = Rig::new(1);
    ledger_dir(&rig.settings.places);
    let held = Lock::take(&rig.settings.places.lock()).unwrap().unwrap();
    assert!(matches!(rig.run(), Ended::Held));
    drop(held);

    let ledger = rig.settings.places.ledger();
    fs::write(&ledger, SECRET).unwrap();
    for _ in 0..2 {
        assert!(matches!(rig.run(), Ended::Stopped(_)));
    }
    assert_eq!(fs::read_to_string(ledger).unwrap(), SECRET);
    assert_eq!(rig.channel.lists, 0);
    assert_eq!(rig.channel.sends, 0);
    assert_eq!(rig.mail.sent.borrow().len(), 1);
    assert!(!format!("{:?}", rig.mail.sent.borrow()).contains(SECRET));
}

#[test]
fn the_mail_command_passes_one_dedup_key_to_the_local_adapter() {
    use song_release::{mail::MailCommand, ports::Mail};
    use std::os::unix::fs::PermissionsExt;

    let folder = tempfile::tempdir().unwrap();
    let script = folder.path().join("fake-gc");
    fs::write(&script, "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$GC_CITY\"\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    let mailbox = folder.path().join("arguments");
    let adapter = MailCommand {
        program: script,
        city: mailbox.to_str().unwrap().into(),
        from: "controller".into(),
    };
    adapter
        .send(
            "liaison",
            true,
            "uploaded made-up song",
            "Song ready",
            "A synthetic track",
        )
        .unwrap();
    let arguments = fs::read_to_string(mailbox).unwrap();
    assert_eq!(
        arguments.lines().collect::<Vec<_>>(),
        [
            "mail",
            "send",
            "--from",
            "controller",
            "liaison",
            "-s",
            "Song ready",
            "-m",
            "A synthetic track",
            "--dedup",
            "song-release uploaded made-up song",
            "--notify"
        ]
    );
}

#[test]
fn a_song_blocked_by_a_new_check_gets_one_new_notice() {
    let mut rig = Rig::new(1);
    let twin = format!("{}index.md", address(1));
    let correct = rig.site.twins[&twin].clone();
    rig.site
        .twins
        .insert(twin.clone(), correct.replace("Song 1", "Other title"));
    rig.run();
    rig.run();
    rig.site.twins.insert(twin, correct);
    rig.framer.fail.set(true);
    rig.run();
    rig.run();
    let mails = rig.mail.sent.borrow();
    assert_eq!(mails.len(), 2);
    assert!(mails[0].3.contains("entry:"));
    assert!(mails[1].3.contains("frame:"));
    assert_ne!(mails[0].4, mails[1].4);
    assert_eq!(rig.channel.sends, 0);
}
