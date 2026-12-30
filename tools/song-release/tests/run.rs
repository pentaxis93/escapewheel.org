#[allow(dead_code)]
mod common;
use common::fakes::*;
use song_release::{
    ledger::{Attempt, Ledger, Lock, Outcome, Song, State},
    ports::Google,
    run::{self, Ended, Outside},
};
use std::{fs, path::PathBuf};
fn run(rig: &mut Rig) -> Ended {
    let mut outside = Outside {
        site: &mut rig.site,
        take: &mut rig.take,
        channel: &mut rig.channel,
        framer: &mut rig.framer,
        mail: &mut rig.mail,
        lines: &mut rig.lines,
    };
    let ended = run::run(&mut outside, &rig.settings, NOW);
    rig.inspect_privacy();
    ended
}
fn parked(video: Option<&str>) -> Song {
    Song {
        state: Some(State::Parked),
        title: Some("Kept title".into()),
        video: video.map(str::to_owned),
        parked: Some("made-up reason".into()),
        ..Song::default()
    }
}
#[test]
fn an_idle_run_reads_the_feed_and_calls_nothing_else() {
    let mut r = Rig::new(1);
    let mut l = Ledger::default();
    l.job.renewed = Some(song_release::time::Moment(NOW.0 - 3600));
    l.songs.insert(
        address(1),
        Song {
            state: Some(State::Uploaded),
            place: 42,
            liaison: Some(NOW),
            ..Song::default()
        },
    );
    r.save(&l);
    r.take.fail = true;
    r.channel
        .failures
        .insert(("renew", 1), Google::Refused("not due".into()));
    assert!(matches!(run(&mut r), Ended::Ran));
    assert!(r.mail.sent.borrow().is_empty());
    assert!(r.channel.calls.is_empty());
    assert_eq!(r.ledger().songs[&address(1)].place, 0);
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Uploaded));
    assert!(!r.settings.places.take().exists());
}
#[test]
fn a_live_song_goes_up_once_and_the_liaison_hears_once() {
    let mut r = Rig::new(1);
    assert!(matches!(run(&mut r), Ended::Ran));
    assert!(matches!(run(&mut r), Ended::Ran));
    assert_eq!(r.channel.videos.len(), 1);
    assert_eq!(
        r.channel.videos[0].description,
        format!(
            "Made-up lyrics 1.\n\nThe working this song belongs to: {}",
            address(1)
        )
    );
    assert_eq!(r.mail.sent.borrow().len(), 1);
    let l = r.ledger();
    let s = &l.songs[&address(1)];
    assert_eq!(s.state, Some(State::Uploaded));
    assert_eq!(s.liaison, Some(NOW));
    assert_eq!(r.mail.sent.borrow()[0].0, r.settings.liaison);
    assert!(!r.mail.sent.borrow()[0].1);
    let lines = String::from_utf8_lossy(&r.lines);
    assert!(lines.contains("Renewed the grant."));
    assert!(lines.contains(&format!("Opened the upload for {}.", address(1))));
    assert!(lines.contains(&format!("Sent the video for {}.", address(1))));
}
#[test]
fn a_kept_package_with_the_old_closing_sends_the_current_line() {
    let entry = address(1);
    let old = video(1, Some("public")).description;
    for (credit, lyrics, prefix) in [
        (
            "Made-up credit.\n\n",
            "## Lyrics\n\nMade-up lyrics.\n",
            "Made-up credit.\n\nMade-up lyrics.\n\n",
        ),
        ("", "", ""),
    ] {
        let mut r = Rig::new(1);
        r.site.twins.insert(
            format!("{entry}index.md"),
            format!("## Song\n\nSong 1\n\n{credit}[The audio, as MP3](song.mp3)\n\n{lyrics}"),
        );
        r.package(1, |package| {
            if lyrics.is_empty() {
                package["snippet"]
                    .as_object_mut()
                    .unwrap()
                    .remove("defaultAudioLanguage");
            }
            package["snippet"]["description"] = format!("{prefix}{old}").into();
        });
        let path = PathBuf::from("workings/1/release/youtube.json");
        let mut expected: serde_json::Value = serde_json::from_slice(&r.take.files[&path]).unwrap();
        expected["snippet"]["description"] =
            format!("{prefix}The working this song belongs to: {entry}").into();
        run(&mut r);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&r.channel.opened[0]).unwrap(),
            expected
        );
    }
}
#[test]
fn the_ledger_says_in_doubt_before_the_session_is_opened() {
    let mut r = Rig::new(1);
    run(&mut r);
    assert_eq!(r.channel.opened.len(), 1);
    assert_eq!(
        r.ledger().songs[&address(1)].attempts[0].outcome,
        Outcome::Uploaded
    );
}
#[test]
fn a_backlog_goes_up_in_publications_order() {
    let mut r = Rig::new(3);
    run(&mut r);
    assert_eq!(
        r.channel
            .videos
            .iter()
            .map(|v| v.title.as_str())
            .collect::<Vec<_>>(),
        ["Song 1", "Song 2", "Song 3"]
    );
    assert_eq!(r.channel.renewals, 1);
}
#[test]
fn a_moved_entrys_song_and_a_new_entrys_song_each_go_up_once() {
    let moved = format!("{ORIGIN}entries/moved/");
    let fresh = format!("{ORIGIN}entries/fresh/");
    let mut r = Rig::new(2);
    // The first entry has moved and keeps its feed ID. The second was first
    // published at the address that is its ID.
    r.site.feed = r
        .site
        .feed
        .replace(
            &format!("{}index.md", address(1)),
            &format!("{moved}index.md"),
        )
        .replace(&address(2), &fresh);
    for (before, after) in [(address(1), &moved), (address(2), &fresh)] {
        let twin = r.site.twins.remove(&format!("{before}index.md")).unwrap();
        r.site.twins.insert(format!("{after}index.md"), twin);
    }
    r.take.entries[1] = fresh.clone();
    r.package(2, |package| {
        package["snippet"]["description"] =
            format!("Made-up lyrics 2.\n\nThe working this song belongs to: {fresh}").into();
    });
    run(&mut r);
    run(&mut r);
    assert_eq!(
        r.channel
            .videos
            .iter()
            .map(|video| video.description.lines().last().unwrap().to_owned())
            .collect::<Vec<_>>(),
        [address(1), fresh.clone()]
            .map(|entry| format!("The working this song belongs to: {entry}"))
    );
    let ledger = r.ledger();
    assert_eq!(ledger.songs.len(), 2);
    for entry in [address(1), fresh] {
        assert_eq!(ledger.songs[&entry].state, Some(State::Uploaded));
    }
}
#[test]
fn a_song_whose_alternate_is_unsafe_is_not_sent() {
    let mut r = Rig::new(1);
    r.site.feed = r.site.feed.replace(
        &format!("{}index.md", address(1)),
        "https://elsewhere.test/entries/1-song/index.md",
    );
    run(&mut r);
    assert!(r.channel.opened.is_empty());
    assert!(r.ledger().job.failing.contains_key("site"));
}
#[test]
fn a_song_with_no_working_or_with_two_waits_and_the_mayor_is_told_once() {
    for two in [false, true] {
        let mut r = Rig::new(1);
        if two {
            let x = r.take.files[&PathBuf::from("workings/1/working.toml")].clone();
            r.take.files.insert("workings/other/working.toml".into(), x);
        } else {
            r.take.files.clear();
        }
        run(&mut r);
        run(&mut r);
        assert_eq!(r.mail.sent.borrow().len(), 1);
        assert_eq!(r.mail.sent.borrow()[0].0, r.settings.mayor);
        assert!(r.mail.sent.borrow()[0].1);
        assert!(r.ledger().songs[&address(1)].told.contains_key("working"));
    }
}
#[test]
fn each_check_of_step_four_is_named_to_the_mayor() {
    for (case, check) in [
        (0, "package"),
        (1, "limits"),
        (2, "entry"),
        (3, "entry"),
        (4, "kept"),
        (5, "kept"),
    ] {
        let mut r = Rig::new(1);
        match case {
            0 => {
                r.take
                    .files
                    .remove(&PathBuf::from("workings/1/release/youtube.json"));
            }
            1 => r.package(1, |p| p["snippet"]["title"] = "x".repeat(101).into()),
            2 => r.package(1, |p| p["snippet"]["description"] = "another entry".into()),
            3 => {
                r.site.twins.insert(
                    format!("{}index.md", address(1)),
                    "## Song\n\nSong 1\n\n[The audio, as MP3](song.mp3)\n".into(),
                );
                r.package(1, |p| {
                    p["snippet"]["description"] = video(1, Some("public")).description.into()
                });
            }
            4 => {
                fs::remove_file(
                    r.settings
                        .places
                        .store
                        .join(format!("{}.jpeg", cover_hash(1))),
                )
                .unwrap();
            }
            _ => {
                fs::write(
                    r.settings
                        .places
                        .store
                        .join(format!("{}.wav", master_hash(1))),
                    b"wrong",
                )
                .unwrap();
            }
        }
        run(&mut r);
        assert!(
            r.ledger().songs[&address(1)].told.contains_key(check),
            "case {case}"
        );
        assert!(r.mail.sent.borrow()[0].2.contains(check));
        assert!(r.channel.videos.is_empty());
    }
}
#[test]
fn a_song_that_waits_does_not_hold_the_songs_after_it() {
    let mut r = Rig::new(2);
    r.take
        .files
        .remove(&PathBuf::from("workings/1/release/youtube.json"));
    run(&mut r);
    assert_eq!(r.channel.videos.len(), 1);
    assert_eq!(r.channel.videos[0].title, "Song 2");
}
#[test]
fn a_song_that_waited_and_passed_is_told_anew_when_it_waits_again() {
    let mut r = Rig::new(1);
    let path = PathBuf::from("workings/1/release/youtube.json");
    let package = r.take.files.remove(&path).unwrap();
    run(&mut r);
    r.take.files.insert(path.clone(), package);
    r.channel
        .failures
        .insert(("renew", 1), Google::Unreachable("made-up failure".into()));
    run(&mut r);
    assert!(r.ledger().songs[&address(1)].told.is_empty());
    r.take.files.remove(&path);
    run(&mut r);
    assert_eq!(r.mail.sent.borrow().len(), 2);
}
#[test]
fn a_song_the_channel_holds_is_settled_and_not_uploaded_and_the_liaison_hears_in_that_run_once() {
    for closing in [
        video(1, Some("public")).description,
        format!("The working this song belongs to: {}", address(1)),
    ] {
        let mut r = Rig::new(1);
        let mut published = video(1, Some("public"));
        published.description = closing;
        r.channel.videos.push(published);
        run(&mut r);
        run(&mut r);
        assert!(r.channel.opened.is_empty());
        assert_eq!(r.mail.sent.borrow().len(), 1);
        assert_eq!(
            r.ledger().songs[&address(1)].video.as_deref(),
            Some("madeup-1")
        );
    }
}
#[test]
fn a_song_the_channel_holds_other_than_public_is_parked() {
    for privacy in [Some("private"), Some("unlisted"), None] {
        let mut r = Rig::new(1);
        r.channel.videos.push(video(1, privacy));
        run(&mut r);
        assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Parked));
        assert_eq!(r.mail.sent.borrow()[0].0, r.settings.mayor);
        assert!(r.channel.opened.is_empty());
    }
}
#[test]
fn a_closing_line_is_matched_whole() {
    use song_release::decide::held;
    for closing in [
        video(1, Some("public")).description,
        format!("The working this song belongs to: {}", address(1)),
    ] {
        let mut v = video(1, Some("public"));
        v.description = format!("Credit\n\n{closing}");
        assert!(held(&[v], &address(1)).is_some());
        for text in [
            format!("prefix {closing}"),
            format!("{closing}suffix"),
            format!("{closing}\nmore"),
            closing.replace("1-song/", "1-song-2/"),
        ] {
            let mut v = video(1, Some("public"));
            v.description = text;
            assert!(held(&[video(2, Some("public")), v], &address(1)).is_none());
        }
    }
}
#[test]
fn ffmpeg_failing_leaves_the_song_waiting_and_the_others_going_on() {
    let mut r = Rig::new(2);
    r.framer.fail.borrow_mut().push(cover_hash(1));
    assert!(matches!(run(&mut r), Ended::Ran));
    assert!(matches!(run(&mut r), Ended::Ran));
    assert!(r.ledger().songs[&address(1)].told.contains_key("frame"));
    assert_eq!(r.channel.videos.len(), 1);
    assert_eq!(r.channel.videos[0].title, "Song 2");
    let mails = r.mail.sent.borrow();
    let mayor: Vec<_> = mails
        .iter()
        .filter(|mail| mail.0 == r.settings.mayor)
        .collect();
    assert_eq!(mayor.len(), 1);
    assert!(mayor[0].1);
    assert_eq!(mayor[0].2, "song-release: a song waits (frame)");
}
#[test]
fn a_successful_frame_clears_its_wait_mail_before_opening_the_upload() {
    let mut r = Rig::new(1);
    r.framer.fail.borrow_mut().push(cover_hash(1));
    assert!(matches!(run(&mut r), Ended::Ran));
    assert!(r.ledger().songs[&address(1)].told.contains_key("frame"));
    r.framer.fail.borrow_mut().clear();
    r.channel
        .failures
        .insert(("open", 1), Google::Unreachable("made-up failure".into()));
    assert!(matches!(run(&mut r), Ended::Stopped(_)));
    assert!(!r.ledger().songs[&address(1)].told.contains_key("frame"));
}
#[test]
fn a_song_that_goes_up_private_is_parked_and_the_mayor_told_and_not_the_liaison() {
    let mut r = Rig::new(1);
    r.channel.privacy = Some("private".into());
    run(&mut r);
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Parked));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(r.mail.sent.borrow()[0].0, r.settings.mayor);
    assert!(r.mail.sent.borrow()[0].3.contains("song-release unpark"));
}
#[test]
fn a_parked_song_is_left_alone_until_it_is_unparked() {
    let mut r = Rig::new(1);
    let mut l = Ledger::default();
    l.job.renewed = Some(NOW);
    let mut s = parked(Some("made-up"));
    s.told.insert("parked".into(), NOW);
    l.songs.insert(address(1), s);
    r.save(&l);
    run(&mut r);
    assert_eq!(r.ledger(), l);
    assert!(r.channel.calls.is_empty());
    assert!(r.mail.sent.borrow().is_empty());
}
#[test]
fn unpark_of_a_song_with_a_video_has_the_liaison_hear_at_the_next_run_by_the_ledgers_title() {
    let mut r = Rig::new(0);
    let mut l = Ledger::default();
    l.job.renewed = Some(NOW);
    l.songs.insert(address(1), parked(Some("made-up")));
    r.save(&l);
    run::unpark(&r.settings.places, &address(1)).unwrap();
    let ended = run(&mut r);
    assert!(matches!(ended, Ended::Ran), "{ended:?}");
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert!(r.mail.sent.borrow()[0].3.contains("Kept title"));
    assert!(r.mail.sent.borrow()[0].3.contains("watch?v=made-up"));
    assert!(r.channel.calls.is_empty());
}
#[test]
fn unpark_of_a_song_without_one_takes_it_afresh() {
    let mut r = Rig::new(1);
    let mut s = parked(None);
    s.attempts.push(Attempt {
        at: NOW,
        session: None,
        size: None,
        outcome: Outcome::Unresolved,
    });
    let mut l = Ledger::default();
    l.songs.insert(address(1), s);
    r.save(&l);
    run::unpark(&r.settings.places, &address(1)).unwrap();
    assert!(r.ledger().songs[&address(1)].attempts.is_empty());
    run(&mut r);
    assert_eq!(r.channel.videos.len(), 1);
}
#[test]
fn unpark_of_a_song_that_is_not_parked_is_refused() {
    let r = Rig::new(0);
    assert!(run::unpark(&r.settings.places, &address(1)).is_err());
}
#[test]
fn the_video_is_kept_until_its_song_is_settled_and_then_removed() {
    let mut r = Rig::new(1);
    let path = r.settings.places.videos().join(format!("{}.mp4", hash(1)));
    r.channel.expected_video = Some(path.clone());
    run(&mut r);
    assert_eq!(r.channel.videos.len(), 1);
    assert!(!path.exists());
    let mut r = Rig::new(1);
    r.channel.failures.insert(
        ("send", 1),
        Google::Unanswered("made-up interruption".into()),
    );
    run(&mut r);
    assert!(
        r.settings
            .places
            .videos()
            .join(format!("{}.mp4", hash(1)))
            .exists()
    );
}
#[test]
fn what_was_taken_is_removed_when_the_run_ends_and_when_it_fails() {
    for failing in [false, true] {
        let mut r = Rig::new(1);
        fs::create_dir_all(r.settings.places.take()).unwrap();
        fs::write(r.settings.places.take().join("stale"), b"stale").unwrap();
        if failing {
            r.channel.failures.insert(
                ("renew", 1),
                Google::Unreachable("made-up interruption".into()),
            );
        }
        run(&mut r);
        assert!(!r.settings.places.take().exists());
    }
}
#[test]
fn nothing_of_a_working_that_is_not_due_is_in_a_mail_a_line_or_the_ledger() {
    let mut r = Rig::new(1);
    r.take.files.insert(
        format!("workings/{HIDDEN}/working.toml").into(),
        format!("[song]\nsha256=\"{HIDDEN}\"\n[song.master]\nsha256=\"{SECRET}\"\nbytes=0\n")
            .into_bytes(),
    );
    run(&mut r);
    assert_eq!(r.ledger().songs.len(), 1);
    r.inspect_privacy();
}
#[test]
fn a_mail_that_cannot_be_sent_is_sent_by_the_next_run() {
    let mut r = Rig::new(1);
    r.mail.refuse.set(true);
    run(&mut r);
    assert_eq!(r.ledger().songs[&address(1)].liaison, None);
    r.mail.refuse.set(false);
    run(&mut r);
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(r.channel.videos.len(), 1);
}
#[test]
fn a_second_run_ends_quietly_while_the_first_holds_the_lock() {
    let mut r = Rig::new(1);
    r.save(&Ledger::default());
    let _lock = Lock::take(&r.settings.places.lock()).unwrap();
    assert!(matches!(run(&mut r), Ended::Held));
    assert!(r.lines.is_empty());
    assert!(r.channel.calls.is_empty());
    assert!(r.mail.sent.borrow().is_empty());
}
#[test]
fn channel_prints_what_the_channel_holds_and_writes_nothing() {
    let mut r = Rig::new(2);
    r.save(&Ledger::default());
    let before = fs::read(r.settings.places.ledger()).unwrap();
    r.channel.videos.push(video(1, Some("public")));
    let mut out = Outside {
        site: &mut r.site,
        take: &mut r.take,
        channel: &mut r.channel,
        framer: &mut r.framer,
        mail: &mut r.mail,
        lines: &mut r.lines,
    };
    run::channel(&mut out, &r.settings.places).unwrap();
    assert_eq!(fs::read(r.settings.places.ledger()).unwrap(), before);
    let lines = String::from_utf8_lossy(&r.lines);
    assert!(lines.contains(&format!("{} madeup-1", address(1))));
    assert!(lines.contains(&format!("{} none", address(2))));
    assert!(r.channel.opened.is_empty());
    r.inspect_privacy();
}
#[test]
fn the_cover_s_size_is_printed_when_a_song_is_framed() {
    let mut r = Rig::new(1);
    run(&mut r);
    assert!(String::from_utf8_lossy(&r.lines).contains("320 by 240"));
}
#[test]
fn due_and_untold_follow_state_and_the_one_hour_boundary() {
    use song_release::{decide, feed::Live, time::Moment};
    let live = vec![
        Live {
            entry: address(1),
            twin: String::new(),
            mp3: hash(1),
            place: 0,
        },
        Live {
            entry: address(2),
            twin: String::new(),
            mp3: hash(2),
            place: 1,
        },
    ];
    let mut l = Ledger::default();
    l.songs.insert(
        address(1),
        Song {
            state: Some(State::InDoubt),
            asked: Some(NOW),
            attempts: vec![Attempt {
                at: Moment(NOW.0 - 4000),
                session: None,
                size: None,
                outcome: Outcome::Open,
            }],
            ..Song::default()
        },
    );
    let due = decide::due(&l, &live, NOW);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].live.entry, address(2));
    let due = decide::due(&l, &live, NOW.plus(3600));
    assert_eq!(due.len(), 2);
    assert!(due[0].doubt);
    l.songs.get_mut(&address(1)).unwrap().state = Some(State::Uploaded);
    assert_eq!(decide::untold(&l), [address(1)]);
    assert!(decide::tell_wait(&l, &address(2), "package"));
    assert!(decide::public(&video(1, Some("public"))));
    assert!(!decide::public(&video(1, None)));
}
#[test]
fn a_parked_mail_that_failed_is_retried_without_reopening_the_song() {
    let mut r = Rig::new(1);
    r.mail.refuse.set(true);
    r.channel.privacy = Some("private".into());
    run(&mut r);
    assert!(r.ledger().songs[&address(1)].told.is_empty());
    r.mail.refuse.set(false);
    run(&mut r);
    assert_eq!(r.channel.videos.len(), 1);
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert!(r.ledger().songs[&address(1)].told.contains_key("parked"));
}
#[test]
fn a_drill_names_itself_and_asks_nothing_and_a_failed_mail_is_reported() {
    let r = Rig::new(0);
    run::drill(&r.mail, &r.settings).unwrap();
    let sent = r.mail.sent.borrow();
    assert_eq!(sent[0].0, r.settings.mayor);
    assert_eq!(sent[0].2, "song-release: a drill of the job's mail");
    assert!(sent[0].3.contains("drill"));
    assert!(sent[0].3.contains("Nothing is asked"));
    drop(sent);
    r.mail.refuse.set(true);
    assert!(run::drill(&r.mail, &r.settings).is_err());
}
#[test]
fn the_real_site_reads_bounded_answers_and_reports_no_response_body() {
    use common::standin::{Answer, Standin};
    use song_release::ports::Site;
    let server = Standin::start();
    let mut r = Rig::new(0);
    r.settings.places.feed = format!("{}/feed", server.address());
    server.answer("GET", "/feed", Answer::json(200, "made-up feed"));
    let site = song_release::site::Web::new(&r.settings.places);
    assert_eq!(
        site.feed().unwrap_or_else(|_| panic!("feed")),
        "made-up feed"
    );
    server.answer("GET", "/twin", Answer::json(200, "made-up twin"));
    assert_eq!(
        site.twin(&format!("{}/twin", server.address()))
            .unwrap_or_else(|_| panic!("twin")),
        "made-up twin"
    );
    server.answer("GET", "/feed", Answer::json(503, SECRET));
    assert!(!site.feed().err().unwrap().0.contains(SECRET));
    server.answer(
        "GET",
        "/feed",
        Answer::json(200, &"a".repeat(2 * 1024 * 1024 + 1)),
    );
    assert!(site.feed().is_err());
    server.finish();
}
#[test]
fn the_real_take_and_mail_keep_each_argument_whole_and_hide_subprocess_errors() {
    use song_release::ports::{Mail, Take};
    use std::os::unix::fs::PermissionsExt;
    let r = Rig::new(0);
    let tool = r.home.path().join("made-up take.sh");
    fs::write(&tool, "printf '%s' \"$2\" > \"$1/argument\"\n").unwrap();
    let take = song_release::take::TakeCommand {
        tool: Some(tool),
        workings: "file:///made-up/with spaces; untouched".into(),
    };
    let into = r.home.path().join("taken files");
    fs::create_dir(&into).unwrap();
    assert!(take.take(&into).is_ok());
    assert_eq!(
        fs::read_to_string(into.join("argument")).unwrap(),
        take.workings
    );
    let program = r.home.path().join("made-up gc");
    fs::write(
        &program,
        format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$GC_CITY\"\necho '{SECRET}' >&2\nexit 0\n"),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    let capture = r.home.path().join("mail args");
    let mail = song_release::mail::MailCommand {
        program: program.clone(),
        city: capture.to_str().unwrap().into(),
        from: "made-up sender".into(),
    };
    mail.send(
        "made-up recipient",
        true,
        "whole subject",
        "whole body; untouched",
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(&capture).unwrap(),
        "mail\nsend\n--from\nmade-up sender\nmade-up recipient\n-s\nwhole subject\n-m\nwhole body; untouched\n--notify\n"
    );
    fs::write(
        &program,
        format!("#!/bin/sh\necho '{SECRET}' >&2\nexit 1\n"),
    )
    .unwrap();
    assert!(
        !mail
            .send("any", false, "s", "m")
            .unwrap_err()
            .contains(SECRET)
    );
}
