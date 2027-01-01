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

fn film_fixture(rig: &mut Rig, n: usize) -> String {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    // One stereo sample frame at 48 kHz.
    let wav: Vec<u8> = [
        b"RIFF".as_slice(),
        &40u32.to_le_bytes(),
        b"WAVEfmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &2u16.to_le_bytes(),
        &48000u32.to_le_bytes(),
        &192000u32.to_le_bytes(),
        &4u16.to_le_bytes(),
        &16u16.to_le_bytes(),
        b"data",
        &4u32.to_le_bytes(),
        &[0u8; 4],
    ]
    .concat();
    let master = hash(&wav);
    let film_bytes = format!("synthetic film {n}");
    let film = hash(film_bytes.as_bytes());
    fs::write(
        rig.settings.places.store.join(format!("{master}.wav")),
        &wav,
    )
    .unwrap();
    fs::write(
        rig.settings.places.store.join(format!("{film}.mp4")),
        &film_bytes,
    )
    .unwrap();
    let working = rig
        .take
        .files
        .get_mut(std::path::Path::new(&format!("workings/{n}/working.toml")))
        .unwrap();
    let old = working.clone();
    let old_hash = old
        .split("[song.master]\nsha256 = '")
        .nth(1)
        .unwrap()
        .split('\'')
        .next()
        .unwrap();
    *working = old.replace(old_hash, &master).replace(
        &format!("bytes = {}", format!("synthetic master {n}").len()),
        &format!("bytes = {}", wav.len()),
    );
    working.push_str(&format!(
        "\n[film]\nsha256 = '{film}'\nbytes = {}\nmaster_sha256 = '{master}'\nmap_sha256 = '{}'\n",
        film_bytes.len(),
        "c".repeat(64)
    ));
    let package = rig
        .take
        .files
        .remove(std::path::Path::new(&format!(
            "workings/{n}/release/youtube.json"
        )))
        .unwrap();
    rig.take
        .files
        .insert(format!("workings/{n}/release/film.json").into(), package);
    fs::create_dir_all(&rig.settings.places.config).unwrap();
    let permission = rig.settings.places.config.join("film-release.toml");
    fs::write(
        &permission,
        format!("entry = '{}'\nsha256 = '{film}'\n", address(n)),
    )
    .unwrap();
    fs::set_permissions(permission, fs::Permissions::from_mode(0o600)).unwrap();
    let probe = rig.settings.places.config.join("ffprobe");
    let report = serde_json::json!({"streams": [
        {"index":0,"codec_type":"video","codec_name":"h264","pix_fmt":"yuv420p","width":1920,"height":1080,"r_frame_rate":"24/1","avg_frame_rate":"24/1","start_time":"0","time_base":"1/24"},
        {"index":1,"codec_type":"audio","codec_name":"aac","profile":"LC","sample_rate":"48000","channels":2,"start_time":"0","duration":"0.0000208333"}],
        "format":{"duration":"0.0000208333"},
        "frames":[{"media_type":"video","stream_index":0,"best_effort_timestamp":0}]});
    fs::write(
        &probe,
        format!(
            "#!/bin/sh\ntouch '{}.called'\nprintf '%s' '{}'\n",
            probe.display(),
            report
        ),
    )
    .unwrap();
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o700)).unwrap();
    rig.probe = song_release::ports::Ffprobe(probe);
    film
}

#[test]
fn authorized_film_is_sent_without_framing() {
    let mut rig = Rig::new(2);
    let film = film_fixture(&mut rig, 1);
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.channel.sends, 2);
    assert_eq!(rig.framer.inputs.borrow().len(), 1);
    assert_eq!(
        rig.channel.sent_files[0],
        (
            rig.settings.places.store.join(format!("{film}.mp4")),
            "synthetic film 1".len() as u64
        )
    );
    assert!(String::from_utf8_lossy(&rig.lines).contains(&format!(
        "Film send attempt for {} sha256 {film}",
        address(1)
    )));
}

#[test]
fn invalid_permissions_hold_only_the_film_before_channel_lookup() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    for variant in [
        "missing",
        "malformed",
        "wrong-mode",
        "wrong-id",
        "wrong-digest",
        "symlink",
        "directory",
    ] {
        let mut rig = Rig::new(1);
        let film = film_fixture(&mut rig, 1);
        let permission = rig.settings.places.config.join("film-release.toml");
        match variant {
            "missing" => fs::remove_file(&permission).unwrap(),
            "malformed" => fs::write(&permission, "invalid = [").unwrap(),
            "wrong-mode" => {
                fs::set_permissions(&permission, fs::Permissions::from_mode(0o644)).unwrap()
            }
            "wrong-id" => fs::write(
                &permission,
                format!("entry = '{}'\nsha256 = '{film}'\n", address(2)),
            )
            .unwrap(),
            "wrong-digest" => fs::write(
                &permission,
                format!("entry = '{}'\nsha256 = '{}'\n", address(1), "a".repeat(64)),
            )
            .unwrap(),
            "symlink" => {
                let target = permission.with_extension("target");
                fs::rename(&permission, &target).unwrap();
                symlink(target, &permission).unwrap();
            }
            "directory" => {
                fs::remove_file(&permission).unwrap();
                fs::create_dir(&permission).unwrap();
            }
            _ => unreachable!(),
        }
        assert!(matches!(rig.run(), Ended::Ran), "{variant}");
        assert_eq!(rig.channel.sends, 0, "{variant}");
        assert_eq!(rig.channel.lists, 0, "{variant}");
        assert!(!rig.probe.0.with_extension("called").exists(), "{variant}");
        assert_eq!(
            rig.ledger().songs[&address(1)].state,
            State::Waiting,
            "{variant}"
        );
    }
}

#[test]
fn missing_film_permission_does_not_hold_a_following_song() {
    let mut rig = Rig::new(2);
    film_fixture(&mut rig, 1);
    fs::remove_file(rig.settings.places.config.join("film-release.toml")).unwrap();
    assert!(matches!(rig.run(), Ended::Ran));
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Waiting);
    assert!(!rig.probe.0.with_extension("called").exists());
    assert_eq!(rig.framer.inputs.borrow().len(), 1);
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.ledger().songs[&address(2)].state, State::Uploaded);
}

#[test]
fn permission_then_bad_film_sends_a_new_wait_notice() {
    use std::os::unix::fs::PermissionsExt;
    let mut rig = Rig::new(1);
    let film = film_fixture(&mut rig, 1);
    let permission = rig.settings.places.config.join("film-release.toml");
    let saved = fs::read(&permission).unwrap();
    fs::remove_file(&permission).unwrap();
    rig.run();
    assert_eq!(rig.mail.sent.borrow().len(), 1);
    fs::write(&permission, saved).unwrap();
    fs::set_permissions(&permission, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(
        rig.settings.places.store.join(format!("{film}.mp4")),
        b"broken",
    )
    .unwrap();
    rig.run();
    let mails = rig.mail.sent.borrow();
    assert_eq!(mails.len(), 2);
    assert!(mails[1].3.contains("kept:"));
}

#[test]
fn damaged_media_or_master_and_invalid_probe_hold_the_film() {
    use std::os::unix::fs::PermissionsExt;
    for variant in ["bytes", "digest", "master", "streams", "frames", "duration"] {
        let mut rig = Rig::new(1);
        let film = film_fixture(&mut rig, 1);
        match variant {
            "bytes" => fs::write(
                rig.settings.places.store.join(format!("{film}.mp4")),
                b"different bytes",
            )
            .unwrap(),
            "digest" => fs::write(
                rig.settings.places.store.join(format!("{film}.mp4")),
                b"different film!!",
            )
            .unwrap(),
            "master" => {
                let working = rig
                    .take
                    .files
                    .get_mut(std::path::Path::new("workings/1/working.toml"))
                    .unwrap();
                let old = working
                    .split("master_sha256 = '")
                    .nth(1)
                    .unwrap()
                    .split('\'')
                    .next()
                    .unwrap()
                    .to_string();
                *working = working.replace(
                    &format!("master_sha256 = '{old}'"),
                    &format!("master_sha256 = '{}'", "b".repeat(64)),
                );
            }

            "streams" | "frames" | "duration" => {
                let script = fs::read_to_string(&rig.probe.0).unwrap();
                let changed = match variant {
                    "streams" => script.replace("h264", "vp09"),
                    "frames" => {
                        script.replace("best_effort_timestamp\":0", "best_effort_timestamp\":1")
                    }
                    _ => script.replace("0.0000208333", "1.0"),
                };
                assert_ne!(changed, script);
                fs::write(&rig.probe.0, changed).unwrap();
                fs::set_permissions(&rig.probe.0, fs::Permissions::from_mode(0o700)).unwrap();
            }
            _ => unreachable!(),
        }
        assert!(matches!(rig.run(), Ended::Ran));
        assert_eq!(rig.channel.sends, 0, "{variant}");
        assert_eq!(rig.channel.lists, 0, "{variant}");
    }
}

#[test]
fn existing_video_is_distinct_from_a_film_send() {
    let mut rig = Rig::new(2);
    let film = film_fixture(&mut rig, 1);
    film_fixture(&mut rig, 2);
    let permission = rig.settings.places.config.join("film-release.toml");
    fs::write(
        &permission,
        format!("entry = '{}'\nsha256 = '{film}'\n", address(1)),
    )
    .unwrap();
    rig.channel.videos.push(video(1, "public"));
    rig.run();
    assert_eq!(rig.channel.sends, 0);
    let ledger = rig.ledger();
    assert_eq!(ledger.songs[&address(1)].state, State::Uploaded);
    assert_eq!(ledger.songs[&address(1)].video.as_deref(), Some("madeup-1"));
    assert_eq!(ledger.songs[&address(2)].state, State::Waiting);
    assert!(
        !fs::read_to_string(permission)
            .unwrap()
            .contains("fulfilled_video_id")
    );
    let lines = String::from_utf8_lossy(&rig.lines);
    assert!(lines.contains("Existing channel match"));
    assert!(!lines.contains("Film send attempt"));
}

#[test]
fn pending_film_is_reconciled_without_feed_or_permission() {
    let mut rig = Rig::new(1);
    let film = film_fixture(&mut rig, 1);
    rig.channel.lose_reply = true;
    rig.run();
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Pending);
    fs::remove_file(rig.settings.places.config.join("film-release.toml")).unwrap();
    rig.site.feed = "<feed xmlns='http://www.w3.org/2005/Atom'/>".into();
    rig.run();
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Uploaded);
    let lines = String::from_utf8_lossy(&rig.lines);
    assert!(lines.contains(&format!("film sha256 {film} video madeup-upload-1")));
}

#[test]
fn pending_film_without_channel_match_is_parked() {
    let mut rig = Rig::new(1);
    film_fixture(&mut rig, 1);
    let original_feed = rig.site.feed.clone();
    rig.channel.lose_reply = true;
    rig.channel.has_no_channel_match = true;
    rig.run();
    fs::remove_file(rig.settings.places.config.join("film-release.toml")).unwrap();
    rig.site.feed = "<feed xmlns='http://www.w3.org/2005/Atom'/>".into();
    rig.run();
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Parked);
    let lines = String::from_utf8_lossy(&rig.lines);
    assert!(lines.contains("Parked pending attempt"));
    assert!(!lines.contains("Reconciled pending attempt"));
    run::unpark(&rig.settings.places, &address(1)).unwrap();
    fs::remove_file(rig.probe.0.with_extension("called")).unwrap();
    rig.site.feed = original_feed;
    rig.run();
    assert_eq!(rig.channel.sends, 1);
    assert!(!rig.probe.0.with_extension("called").exists());
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Waiting);
}

#[test]
fn fulfillment_requires_the_approved_uploaded_row_and_video_id() {
    for (row_entry, state, video, fulfilled) in [
        (3, State::Uploaded, Some("confirmed"), "confirmed"),
        (2, State::Waiting, Some("confirmed"), "confirmed"),
        (2, State::Parked, Some("confirmed"), "confirmed"),
        (2, State::Uploaded, Some("wrong"), "confirmed"),
        (2, State::Uploaded, None, "confirmed"),
        (2, State::Uploaded, Some("confirmed"), ""),
    ] {
        let mut rig = Rig::new(1);
        let film = film_fixture(&mut rig, 1);
        let mut ledger = rig.ledger();
        ledger.songs.insert(
            address(row_entry),
            song_release::ledger::Song {
                state,
                video: video.map(str::to_owned),
                ..Default::default()
            },
        );
        ledger_dir(&rig.settings.places);
        ledger.write(&rig.settings.places.ledger()).unwrap();
        fs::write(
            rig.settings.places.config.join("film-release.toml"),
            format!(
                "entry = '{}'\nsha256 = '{film}'\nfulfilled_video_id = '{fulfilled}'\n",
                address(2)
            ),
        )
        .unwrap();
        rig.run();
        assert_eq!(
            rig.channel.sends, 0,
            "{row_entry} {state:?} {video:?} {fulfilled}"
        );
    }
}

#[test]
fn confirmed_fulfillment_allows_the_next_film() {
    let mut rig = Rig::new(2);
    let film = film_fixture(&mut rig, 1);
    film_fixture(&mut rig, 2);
    let permission = rig.settings.places.config.join("film-release.toml");
    fs::write(
        &permission,
        format!("entry = '{}'\nsha256 = '{film}'\n", address(1)),
    )
    .unwrap();
    rig.run();
    assert_eq!(rig.channel.sends, 1);
    fs::write(
        &permission,
        format!(
            "entry = '{}'\nsha256 = '{film}'\nfulfilled_video_id = 'madeup-upload-1'\n",
            address(1)
        ),
    )
    .unwrap();
    rig.run();
    assert_eq!(rig.channel.sends, 2);
    assert_eq!(rig.ledger().songs[&address(2)].state, State::Uploaded);
}
