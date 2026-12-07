#[allow(dead_code)]
mod common;

use common::fakes::*;
use song_release::{
    ledger::{Attempt, Ledger, Outcome, Song, State},
    ports::Asked,
    run::{self, Ended, Outside},
    time::Moment,
};
use std::fs;

#[test]
fn a_song_in_doubt_is_settled_where_its_session_is_whole() {
    let mut rig = Rig::new(1);
    let mut ledger = Ledger::default();
    ledger.job.renewed = Some(Moment(NOW.0 - 3600));
    ledger.songs.insert(
        address(1),
        Song {
            title: Some("Song 1".into()),
            state: Some(State::InDoubt),
            attempts: vec![Attempt {
                at: Moment(NOW.0 - 3601),
                session: Some("https://example.test/session/MADE-UP-SESSION".into()),
                size: Some(64),
                outcome: Outcome::Unresolved,
            }],
            ..Song::default()
        },
    );
    rig.save(&ledger);
    fs::create_dir_all(rig.settings.places.videos()).unwrap();
    let kept = rig
        .settings
        .places
        .videos()
        .join(format!("{}.mp4", hash(1)));
    fs::write(&kept, [42; 64]).unwrap();

    // The old upload must be resolved even after the live entry is corrected.
    rig.site.twins.insert(
        format!("{}index.md", address(1)),
        "## Song\n\nCorrected title\n".into(),
    );
    rig.channel.videos.push(video(1, Some("public")));
    rig.channel.answer = Some(Asked::Whole(video(1, Some("public"))));
    let ended = run::run(
        &mut Outside {
            site: &mut rig.site,
            take: &mut rig.take,
            channel: &mut rig.channel,
            framer: &mut rig.framer,
            mail: &mut rig.mail,
            lines: &mut rig.lines,
        },
        &rig.settings,
        NOW,
    );
    rig.inspect_privacy();

    assert!(matches!(ended, Ended::Ran));
    let ledger = rig.ledger();
    let song = &ledger.songs[&address(1)];
    assert_eq!(song.state, Some(State::Uploaded));
    assert_eq!(song.video.as_deref(), Some("madeup-1"));
    assert_eq!(song.title.as_deref(), Some("Song 1"));
    assert_eq!(song.liaison, Some(NOW));
    assert_eq!(rig.channel.videos.len(), 1);
    assert!(!kept.exists());
    let sent = rig.mail.sent.borrow();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, rig.settings.liaison);
    assert!(!sent[0].1);
    assert_eq!(sent[0].2, "song-release: Song 1 is on YouTube");
    assert_eq!(
        sent[0].3,
        format!(
            "Song 1 {} https://www.youtube.com/watch?v=madeup-1",
            address(1)
        )
    );
}

fn run_at(r: &mut Rig, now: Moment) -> Ended {
    let end = run::run(
        &mut Outside {
            site: &mut r.site,
            take: &mut r.take,
            channel: &mut r.channel,
            framer: &mut r.framer,
            mail: &mut r.mail,
            lines: &mut r.lines,
        },
        &r.settings,
        now,
    );
    r.inspect_privacy();
    end
}
fn doubtful(r: &mut Rig, session: bool) {
    let mut l = Ledger::default();
    l.job.renewed = Some(Moment(NOW.0 - 3600));
    l.songs.insert(
        address(1),
        Song {
            title: Some("Song 1".into()),
            state: Some(State::InDoubt),
            attempts: vec![Attempt {
                at: Moment(NOW.0 - 3601),
                session: session.then(|| SESSION.into()),
                size: session.then_some(64),
                outcome: Outcome::Unresolved,
            }],
            ..Song::default()
        },
    );
    r.save(&l);
    fs::create_dir_all(r.settings.places.videos()).unwrap();
    fs::write(
        r.settings.places.videos().join(format!("{}.mp4", hash(1))),
        [42; 64],
    )
    .unwrap();
    if session {
        let bytes = &r.take.files[&std::path::PathBuf::from("workings/1/release/youtube.json")];
        r.channel
            .sessions
            .insert(SESSION.into(), String::from_utf8(bytes.clone()).unwrap());
    }
}
use song_release::ports::Google;

fn a_recovered_feed_is_forgotten_when_doubt_resolution_fails(method: &'static str) {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.site.fail.set(true);
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().job.failing["site"].since, NOW);

    r.site.fail.set(false);
    for hour in 1..=25 {
        r.channel.failures.insert(
            (method, hour as usize),
            Google::Unreachable("no token endpoint".into()),
        );
        assert!(matches!(
            run_at(&mut r, NOW.plus(hour * 3600)),
            Ended::Stopped(_)
        ));
        assert_eq!(r.channel.calls[method], hour as usize);
        assert!(!r.ledger().job.failing.contains_key("site"));
    }
    if method == "renew" {
        assert_eq!(r.ledger().job.failing["token"].since, NOW.plus(3600));
    }

    r.site.fail.set(true);
    let outage = NOW.plus(25 * 3600 + 60);
    run_at(&mut r, outage);
    assert_eq!(r.ledger().job.failing["site"].since, outage);
    assert!(
        r.mail
            .sent
            .borrow()
            .iter()
            .all(|mail| { mail.2 != "song-release: site has failed for a day" })
    );
    assert!(r.channel.videos.is_empty());
}

#[test]
fn a_successful_feed_is_forgotten_even_when_doubt_renewal_fails() {
    a_recovered_feed_is_forgotten_when_doubt_resolution_fails("renew");
}

#[test]
fn a_successful_feed_is_forgotten_even_when_the_session_ask_fails() {
    a_recovered_feed_is_forgotten_when_doubt_resolution_fails("ask");
}

#[test]
fn a_send_that_gets_no_answer_leaves_the_song_in_doubt_for_an_hour() {
    let mut r = Rig::new(1);
    r.channel
        .failures
        .insert(("send", 1), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW);
    let l = r.ledger();
    let s = &l.songs[&address(1)];
    assert_eq!(s.state, Some(State::InDoubt));
    assert_eq!(s.attempts[0].outcome, Outcome::Unresolved);
    run_at(&mut r, NOW.plus(3599));
    assert_eq!(r.ledger(), l);
    assert!(r.channel.videos.is_empty());
    run_at(&mut r, NOW.plus(3600));
    assert_eq!(r.channel.videos.len(), 1);
}
#[test]
fn an_opening_that_gets_no_answer_leaves_the_song_in_doubt() {
    let mut r = Rig::new(1);
    r.channel
        .failures
        .insert(("open", 1), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW);
    let l = r.ledger();
    let s = &l.songs[&address(1)];
    assert_eq!(s.state, Some(State::InDoubt));
    assert_eq!(s.attempts[0].outcome, Outcome::Unresolved);
    assert!(s.attempts[0].session.is_none());
}
#[test]
fn a_song_in_doubt_whose_whole_video_is_not_public_is_parked() {
    for privacy in [Some("private"), None] {
        let mut r = Rig::new(1);
        doubtful(&mut r, true);
        r.channel.answer = Some(Asked::Whole(video(1, privacy)));
        run_at(&mut r, NOW);
        assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Parked));
        assert_eq!(r.mail.sent.borrow()[0].0, r.settings.mayor);
        assert!(
            !r.settings
                .places
                .videos()
                .join(format!("{}.mp4", hash(1)))
                .exists()
        );
    }
}
#[test]
fn a_song_in_doubt_is_resumed_from_where_its_session_holds_it() {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.channel.answer = Some(Asked::Holds(23));
    run_at(&mut r, NOW);
    assert_eq!(r.channel.sent_from, vec![23]);
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Uploaded));
    assert!(r.channel.opened.is_empty());
}
#[test]
fn the_resumed_attempt_is_in_the_ledger_before_its_first_byte() {
    // FakeChannel::send reads and asserts the durable open attempt and its size.
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.channel.answer = Some(Asked::Holds(1));
    run_at(&mut r, NOW);
    let l = r.ledger();
    let a = &l.songs[&address(1)].attempts;
    assert_eq!(a.len(), 2);
    assert_eq!(a[1].at, NOW);
    assert_eq!(a[1].outcome, Outcome::Uploaded);
    assert_eq!(a[1].session.as_deref(), Some(SESSION));
}
#[test]
fn a_song_in_doubt_whose_session_is_gone_is_found_on_the_channel() {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.channel.answer = Some(Asked::Gone);
    r.channel.videos.push(video(1, Some("public")));
    run_at(&mut r, NOW);
    assert_eq!(
        r.ledger().songs[&address(1)].video.as_deref(),
        Some("madeup-1")
    );
    assert_eq!(r.channel.videos.len(), 1);
    assert!(r.channel.opened.is_empty());
}
#[test]
fn a_song_in_doubt_whose_session_is_gone_and_is_not_on_the_channel_goes_up_anew() {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.channel.answer = Some(Asked::Gone);
    run_at(&mut r, NOW);
    assert_eq!(r.channel.videos.len(), 1);
    assert_eq!(r.ledger().songs[&address(1)].attempts.len(), 2);
}
#[test]
fn a_song_in_doubt_with_no_session_is_asked_of_the_channel() {
    let mut r = Rig::new(1);
    doubtful(&mut r, false);
    r.channel.videos.push(video(1, Some("public")));
    run_at(&mut r, NOW);
    assert_eq!(
        r.ledger().songs[&address(1)].video.as_deref(),
        Some("madeup-1")
    );
    assert!(r.channel.opened.is_empty());
}
#[test]
fn a_song_in_doubt_whose_entry_was_corrected_since_is_still_found_on_the_channel() {
    let mut r = Rig::new(1);
    doubtful(&mut r, false);
    r.site.twins.clear();
    r.take.files.clear();
    r.channel.videos.push(video(1, Some("public")));
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Uploaded));
    assert_eq!(r.mail.sent.borrow()[0].0, r.settings.liaison);
}
#[test]
fn a_resolution_that_gets_no_answer_is_no_attempt() {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    r.channel
        .failures
        .insert(("ask", 1), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW);
    let l = r.ledger();
    let s = &l.songs[&address(1)];
    assert_eq!(s.attempts.len(), 1);
    assert_eq!(s.asked, Some(NOW));
    assert_eq!(s.state, Some(State::InDoubt));
    run_at(&mut r, NOW.plus(3599));
    assert_eq!(r.ledger(), l);
}
#[test]
fn a_kept_video_of_another_size_is_not_resumed() {
    for size in [0, 63, 65] {
        let mut r = Rig::new(1);
        doubtful(&mut r, true);
        fs::write(
            r.settings.places.videos().join(format!("{}.mp4", hash(1))),
            vec![42; size],
        )
        .unwrap();
        r.channel.answer = Some(Asked::Holds(23));
        run_at(&mut r, NOW);
        assert_eq!(r.channel.sent_from, vec![0]);
        assert_eq!(r.channel.opened.len(), 1);
    }
}
#[test]
fn two_unresolved_attempts_park_a_song_and_the_mayor_is_told() {
    let mut r = Rig::new(1);
    r.channel
        .failures
        .insert(("send", 1), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW);
    r.channel
        .failures
        .insert(("send", 2), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW.plus(3601));
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::Parked));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(r.mail.sent.borrow()[0].2, "song-release: a song is parked");
    assert!(
        !r.settings
            .places
            .videos()
            .join(format!("{}.mp4", hash(1)))
            .exists()
    );
}
#[test]
fn a_refused_attempt_counts_for_nothing_toward_parking() {
    let mut r = Rig::new(1);
    doubtful(&mut r, true);
    let mut l = r.ledger();
    l.songs.get_mut(&address(1)).unwrap().attempts[0].outcome = Outcome::Refused;
    r.save(&l);
    r.channel
        .failures
        .insert(("send", 1), Google::Unanswered("no answer".into()));
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().songs[&address(1)].state, Some(State::InDoubt));
    assert!(r.mail.sent.borrow().is_empty());
}
#[test]
fn the_liaison_hears_in_the_run_that_settles_a_song_by_each_of_the_three_ways() {
    for way in 0..3 {
        let mut r = Rig::new(1);
        if way > 0 {
            doubtful(&mut r, way == 1);
            r.channel.videos.push(video(1, Some("public")));
            if way == 1 {
                r.channel.answer = Some(Asked::Whole(video(1, Some("public"))));
            }
        }
        run_at(&mut r, NOW);
        run_at(&mut r, NOW.plus(3601));
        assert_eq!(r.mail.sent.borrow().len(), 1);
        assert_eq!(r.ledger().songs[&address(1)].liaison, Some(NOW));
    }
}
#[test]
fn a_run_killed_at_any_call_loses_no_song_and_uploads_none_twice() {
    let mut accepted_sends = 0;
    // Mail has no transactional acknowledgment: its kill stays before delivery.
    for (port, after) in [
        ("channel", false),
        ("channel", true),
        ("framer", false),
        ("framer", true),
        ("mail", false),
    ] {
        let mut normal = Rig::new(2);
        run_at(&mut normal, NOW);
        let calls = match port {
            "channel" => normal.channel.kill.calls.get(),
            "framer" => normal.framer.kill.calls.get(),
            _ => normal.mail.kill.calls.get(),
        };
        for at in 1..=calls {
            let case = format!("{port} call {at}, after effect: {after}");
            let mut r = Rig::new(2);
            let kill = match port {
                "channel" => &r.channel.kill,
                "framer" => &r.framer.kill,
                _ => &r.mail.kill,
            };
            kill.at.set(Some(at));
            kill.after.set(after);
            let killed =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_at(&mut r, NOW)))
                    .expect_err(&case);
            assert_eq!(
                killed.downcast_ref::<&str>(),
                Some(&"made-up process kill"),
                "{case}"
            );
            r.inspect_privacy();
            let interrupted = r.ledger();
            let accepted: Vec<_> = (1..=2)
                .filter_map(|n| {
                    let song = interrupted.songs.get(&address(n))?;
                    r.channel
                        .videos
                        .iter()
                        .find(|v| {
                            v.title == format!("Song {n}") && song.state == Some(State::InDoubt)
                        })
                        .map(|v| (n, v.id.clone(), song.attempts.len()))
                })
                .collect();
            if !accepted.is_empty() {
                assert_eq!(port, "channel", "{case}");
                assert!(after, "{case}");
                for (n, _, _) in &accepted {
                    let attempt = interrupted.songs[&address(*n)].attempts.last().unwrap();
                    assert_eq!(attempt.outcome, Outcome::Open, "{case}");
                    assert!(attempt.session.is_some(), "{case}");
                }
                accepted_sends += accepted.len();
            }
            r.channel.kill.at.set(None);
            r.framer.kill.at.set(None);
            r.mail.kill.at.set(None);
            assert!(
                matches!(run_at(&mut r, NOW.plus(3661)), Ended::Ran),
                "{case}"
            );
            let l = r.ledger();
            assert_eq!(r.channel.videos.len(), 2, "{case}");
            assert_eq!(r.mail.sent.borrow().len(), 2, "{case}");
            for n in 1..=2 {
                let song = &l.songs[&address(n)];
                assert_eq!(song.state, Some(State::Uploaded), "{case}");
                assert!(song.liaison.is_some(), "{case}");
                assert_eq!(
                    r.channel
                        .videos
                        .iter()
                        .filter(|v| v.title == format!("Song {n}"))
                        .count(),
                    1,
                    "{case}"
                );
                assert_eq!(
                    r.mail
                        .sent
                        .borrow()
                        .iter()
                        .filter(|m| {
                            m.0 == r.settings.liaison
                                && m.2 == format!("song-release: Song {n} is on YouTube")
                        })
                        .count(),
                    1,
                    "{case}"
                );
            }
            for (n, id, attempts) in accepted {
                let song = &l.songs[&address(n)];
                assert_eq!(song.video.as_deref(), Some(id.as_str()), "{case}");
                assert_eq!(song.attempts.len(), attempts, "{case}");
                assert_eq!(r.channel.calls.get("ask"), Some(&1), "{case}");
                assert_eq!(r.channel.opened.len(), 2, "{case}");
            }
        }
    }
    // Both songs must reach the accepted-send / unrecorded-answer window.
    assert_eq!(accepted_sends, 2);
}
