#[allow(dead_code)]
mod common;
use common::fakes::*;
use song_release::{
    ledger::{Attempt, Ledger, Outcome, Song, State},
    ports::Google,
    run::{self, Ended, Outside},
    time::Moment,
};
use std::fs;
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
    // Unreadable ledgers need their bytes inspected without deserialization.
    r.inspect_privacy();
    end
}
fn passing(r: &mut Rig, step: &str) {
    run_at(r, NOW);
    assert_eq!(r.ledger().job.failing[step].since, NOW);
    assert!(r.mail.sent.borrow().is_empty());
    run_at(r, NOW.plus(86399));
    assert!(r.mail.sent.borrow().is_empty());
    run_at(r, NOW.plus(86400));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(
        r.mail.sent.borrow()[0].2,
        format!("song-release: {step} has failed for a day")
    );
    assert!(r.mail.sent.borrow()[0].3.contains(&NOW.to_string()));
    run_at(r, NOW.plus(172800));
    assert_eq!(r.mail.sent.borrow().len(), 1);
}
#[test]
fn the_feed_failing_ends_the_run_and_is_told_once_after_a_day() {
    for invalid in [false, true] {
        let mut r = Rig::new(1);
        if invalid {
            r.site.feed = "not a feed".into();
        } else {
            r.site.fail.set(true);
        }
        passing(&mut r, "site");
        assert!(r.channel.videos.is_empty());
    }
}
#[test]
fn a_twin_that_cannot_be_fetched_is_the_site_failing() {
    let mut r = Rig::new(1);
    r.site.twins.clear();
    passing(&mut r, "site");
    assert!(r.channel.videos.is_empty());
}
#[test]
fn a_twin_that_cannot_be_read_makes_its_song_wait_on_the_entry() {
    let mut r = Rig::new(1);
    r.site
        .twins
        .insert(format!("{}index.md", address(1)), "not an entry".into());
    run_at(&mut r, NOW);
    assert!(r.ledger().songs[&address(1)].state.is_none());
    assert_eq!(
        r.mail.sent.borrow()[0].2,
        "song-release: a song waits (entry)"
    );
    assert!(!r.ledger().job.failing.contains_key("site"));
}
#[test]
fn the_take_failing_ends_the_run_and_is_told_once_after_a_day() {
    let mut r = Rig::new(1);
    r.take.fail = true;
    passing(&mut r, "take");
    assert!(r.channel.videos.is_empty());
}
#[test]
fn the_listing_failing_ends_the_run_and_is_told_once_after_a_day() {
    let mut r = Rig::new(1);
    for n in 1..=4 {
        r.channel
            .failures
            .insert(("uploads", n), Google::Unanswered("no listing".into()));
    }
    passing(&mut r, "listing");
    assert!(r.channel.videos.is_empty());
}
#[test]
fn the_token_endpoint_failing_ends_the_run_and_is_told_once_after_a_day() {
    let mut r = Rig::new(1);
    for n in 1..=4 {
        r.channel.failures.insert(
            ("renew", n),
            Google::Unreachable("token unavailable".into()),
        );
    }
    passing(&mut r, "token");
    assert!(r.channel.videos.is_empty());
}
#[test]
fn a_passing_failure_that_passes_is_forgotten() {
    for step in ["site", "take", "listing", "token"] {
        let mut r = Rig::new(1);
        match step {
            "site" => r.site.fail.set(true),
            "take" => r.take.fail = true,
            "listing" => {
                r.channel
                    .failures
                    .insert(("uploads", 1), Google::Unanswered("gone".into()));
            }
            _ => {
                r.channel
                    .failures
                    .insert(("renew", 1), Google::Unreachable("gone".into()));
            }
        }
        run_at(&mut r, NOW);
        assert!(r.ledger().job.failing.contains_key(step));
        r.site.fail.set(false);
        r.take.fail = false;
        run_at(&mut r, NOW.plus(1));
        assert!(!r.ledger().job.failing.contains_key(step));
        assert_eq!(r.channel.videos.len(), 1);
    }
}
fn daily(method: &'static str, forbidden: bool, reason: &str) {
    let mut r = Rig::new(3);
    for n in 1..=4 {
        r.channel.failures.insert(
            (method, n),
            if forbidden {
                Google::Forbidden(reason.into())
            } else {
                Google::Refused(reason.into())
            },
        );
    }
    for offset in [0, 3601, 86400] {
        run_at(&mut r, NOW.plus(offset));
    }
    let sent = r.mail.sent.borrow();
    let notices: Vec<_> = sent
        .iter()
        .filter(|m| {
            if forbidden {
                m.2.starts_with("song-release: YouTube refuses")
            } else {
                m.2 == "song-release: the grant is refused"
            }
        })
        .collect();
    assert_eq!(notices.len(), 2);
    let l = r.ledger();
    assert_eq!(
        if forbidden {
            l.job.forbidden_told
        } else {
            l.job.grant_told
        },
        Some(NOW.plus(86400))
    );
    for mail in notices {
        assert!(mail.3.contains(reason));
        assert_eq!(mail.3.contains("only the operator"), !forbidden);
        if !forbidden {
            assert!(mail.3.contains("docs/song-release.md"));
        }
    }
}
#[test]
fn a_refused_grant_ends_the_run_and_is_told_once_a_day() {
    for method in ["renew", "open", "send", "uploads", "ask"] {
        if method == "ask" {
            continue;
        }
        daily(method, false, "invalid_grant");
    }
}
#[test]
fn no_grant_is_a_refused_grant() {
    daily("renew", false, "no grant");
}
#[test]
fn a_refusal_at_the_opening_or_at_a_send_parks_the_song_and_removes_its_video() {
    for method in ["open", "send"] {
        let mut r = Rig::new(1);
        r.channel
            .failures
            .insert((method, 1), Google::Rejected("invalidVideoMetadata".into()));
        run_at(&mut r, NOW);
        let l = r.ledger();
        let s = &l.songs[&address(1)];
        assert_eq!(s.state, Some(State::Parked));
        assert!(
            s.parked
                .as_deref()
                .unwrap()
                .contains("invalidVideoMetadata")
        );
        assert_eq!(r.mail.sent.borrow()[0].2, "song-release: a song is parked");
        assert!(
            !r.settings
                .places
                .videos()
                .join(format!("{}.mp4", hash(1)))
                .exists()
        );
    }
}
fn seed_ask(r: &mut Rig) {
    let mut l = Ledger::default();
    l.job.renewed = Some(Moment(NOW.0 - 1));
    l.songs.insert(
        address(1),
        Song {
            state: Some(State::InDoubt),
            attempts: vec![Attempt {
                at: Moment(NOW.0 - 3601),
                outcome: Outcome::Unresolved,
                session: Some(SESSION.into()),
                size: Some(64),
            }],
            ..Song::default()
        },
    );
    r.save(&l);
}
#[test]
fn quota_exceeded_at_any_call_closes_youtube_until_eight_utc_and_mails_no_one() {
    for method in ["open", "send", "uploads", "ask"] {
        let mut r = Rig::new(1);
        if method == "ask" {
            seed_ask(&mut r);
        }
        r.channel.failures.insert((method, 1), Google::Quota);
        run_at(&mut r, NOW);
        assert_eq!(r.ledger().job.quota_until, Some(NOW.next_eight_utc()));
        assert!(r.mail.sent.borrow().is_empty());
        let calls = r.channel.kill.calls.get();
        run_at(&mut r, Moment(NOW.next_eight_utc().0 - 1));
        assert_eq!(r.channel.kill.calls.get(), calls);
        run_at(&mut r, NOW.next_eight_utc());
        assert_eq!(r.channel.videos.len(), 1);
    }
}
#[test]
fn the_upload_limit_stops_uploads_for_a_day_and_is_told_at_the_second_in_a_row_alone() {
    let mut r = Rig::new(1);
    for n in 1..=3 {
        r.channel.failures.insert(("open", n), Google::UploadLimit);
    }
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().job.upload_limit_first, Some(NOW));
    assert!(r.mail.sent.borrow().is_empty());
    run_at(&mut r, NOW.plus(86399));
    assert_eq!(r.ledger().job.upload_limits, 1);
    run_at(&mut r, NOW.plus(86400));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(
        r.mail.sent.borrow()[0].2,
        "song-release: the channel's upload limit, twice"
    );
    assert!(r.mail.sent.borrow()[0].3.contains(&NOW.to_string()));
    assert!(
        r.mail.sent.borrow()[0]
            .3
            .contains(&NOW.plus(86400).to_string())
    );
    run_at(&mut r, NOW.plus(172800));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    run_at(&mut r, NOW.plus(259200));
    assert_eq!(r.ledger().job.upload_limits, 0);
    assert_eq!(r.ledger().job.upload_limit_first, None);
    assert_eq!(r.channel.videos.len(), 1);
}
#[test]
fn a_reason_the_table_does_not_name_is_told_once_a_day_apart_from_the_grant() {
    for method in ["open", "uploads"] {
        daily(method, true, "projectDisabled");
    }
    let mut r = Rig::new(1);
    r.channel
        .failures
        .insert(("uploads", 1), Google::Rejected("invalidRequest".into()));
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().job.forbidden_told, Some(NOW));
    assert!(r.ledger().job.grant_told.is_none());
}
#[test]
fn an_error_at_a_send_leaves_the_song_in_doubt_whatever_the_error() {
    let errors = [
        Google::Quota,
        Google::UploadLimit,
        Google::Unanswered("no answer".into()),
        Google::Refused("invalid_grant".into()),
        Google::Forbidden("projectDisabled".into()),
        Google::Unreachable("unavailable".into()),
    ];
    for e in errors {
        let mut r = Rig::new(1);
        r.channel.failures.insert(("send", 1), e);
        run_at(&mut r, NOW);
        let l = r.ledger();
        let s = &l.songs[&address(1)];
        assert_eq!(s.state, Some(State::InDoubt));
        assert_eq!(s.attempts.last().unwrap().outcome, Outcome::Unresolved);
        assert!(
            r.settings
                .places
                .videos()
                .join(format!("{}.mp4", hash(1)))
                .exists()
        );
    }
}
#[test]
fn the_grant_is_renewed_at_six_days_on_an_idle_run_and_on_a_first_run_and_not_before() {
    let mut r = Rig::new(0);
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().job.renewed, Some(NOW));
    assert_eq!(r.channel.renewals, 1);
    run_at(&mut r, NOW.plus(6 * 86400 - 1));
    assert_eq!(r.channel.renewals, 1);
    run_at(&mut r, NOW.plus(6 * 86400));
    assert_eq!(r.channel.renewals, 2);
    assert_eq!(r.ledger().job.renewed, Some(NOW.plus(6 * 86400)));
}
#[test]
fn a_ledger_that_cannot_be_read_ends_the_run_is_left_and_is_told_once_a_day() {
    for bytes in ["{not json}", "{\"version\":44,\"songs\":{},\"job\":{}}"] {
        let mut r = Rig::new(1);
        song_release::ledger::state_folder(&r.settings.places.state).unwrap();
        fs::write(r.settings.places.ledger(), bytes).unwrap();
        run_at(&mut r, NOW);
        run_at(&mut r, NOW.plus(86399));
        assert_eq!(r.mail.sent.borrow().len(), 1);
        run_at(&mut r, NOW.plus(86400));
        assert_eq!(r.mail.sent.borrow().len(), 2);
        assert_eq!(
            fs::read_to_string(r.settings.places.ledger()).unwrap(),
            bytes
        );
        assert_eq!(
            r.mail.sent.borrow()[0].2,
            "song-release: the ledger cannot be read"
        );
        assert_eq!(
            fs::read_to_string(r.settings.places.state.join("unreadable-told"))
                .unwrap()
                .trim(),
            NOW.plus(86400).to_string()
        );
        assert!(r.channel.videos.is_empty());
    }
}
#[test]
fn no_secret_is_in_any_mail_line_or_ledger_and_no_session_in_a_mail_or_a_line() {
    for method in ["renew", "uploads", "open", "send", "ask"] {
        for variant in 0..5 {
            let mut r = Rig::new(1);
            if method == "ask" {
                seed_ask(&mut r);
            }
            // Even injected unsafe adapter errors must not become diagnostics.
            let reason = format!(
                "{SECRET} {SESSION} ya29.MADE-UP-ACCESS 1//MADE-UP-REFRESH GOCSPX-MADE-UP-SECRET"
            );
            let e = match variant {
                0 => Google::Refused(reason),
                1 => Google::Forbidden(reason),
                2 => Google::Rejected(reason),
                3 => Google::Unanswered(reason),
                _ => Google::Unreachable(reason),
            };
            r.channel.failures.insert((method, 1), e);
            run_at(&mut r, NOW);
            let text = format!(
                "{}{:?}{}",
                String::from_utf8_lossy(&r.lines),
                r.mail.sent.borrow(),
                fs::read_to_string(r.settings.places.ledger()).unwrap()
            );
            for private in [
                "ya29.MADE-UP-ACCESS",
                "1//MADE-UP-REFRESH",
                "GOCSPX-MADE-UP-SECRET",
            ] {
                assert!(!text.contains(private));
            }
        }
    }
}

#[test]
fn every_google_failure_obeys_its_call_position() {
    for method in ["open", "send", "uploads", "ask"] {
        for variant in 0..7 {
            if variant == 2 && matches!(method, "uploads" | "ask") {
                continue;
            }
            let mut r = Rig::new(1);
            if method == "ask" {
                seed_ask(&mut r);
            }
            let error = match variant {
                0 => Google::Rejected("badRequest".into()),
                1 => Google::Quota,
                2 => Google::UploadLimit,
                3 => Google::Unanswered("no answer".into()),
                4 => Google::Refused("invalid_grant".into()),
                5 => Google::Forbidden("projectDisabled".into()),
                _ => Google::Unreachable("unavailable".into()),
            };
            r.channel.failures.insert((method, 1), error);
            let ended = run_at(&mut r, NOW);
            let l = r.ledger();
            let s = &l.songs[&address(1)];
            if method == "open" || method == "send" {
                let unresolved = method == "send" || variant == 3;
                assert_eq!(
                    s.attempts.last().unwrap().outcome,
                    if unresolved {
                        Outcome::Unresolved
                    } else {
                        Outcome::Refused
                    },
                    "{method} {variant}"
                );
                assert_eq!(
                    s.state,
                    if variant == 0 {
                        Some(State::Parked)
                    } else if unresolved {
                        Some(State::InDoubt)
                    } else {
                        None
                    },
                    "{method} {variant}"
                );
            } else if method == "ask" {
                assert_eq!(s.attempts.len(), 1);
                if variant == 3 {
                    assert_eq!(s.asked, Some(NOW));
                }
            }
            let continues = variant == 3 && method != "uploads"
                || variant == 0 && matches!(method, "open" | "send");
            assert_eq!(matches!(ended, Ended::Ran), continues, "{method} {variant}");
            match variant {
                1 => assert_eq!(l.job.quota_until, Some(NOW.next_eight_utc())),
                2 => assert_eq!(l.job.upload_limit_until, Some(NOW.plus(86400))),
                4 => assert_eq!(l.job.grant_told, Some(NOW)),
                5 => assert_eq!(l.job.forbidden_told, Some(NOW)),
                6 => assert_eq!(l.job.failing["token"].since, NOW),
                _ => (),
            }
        }
    }
}
#[test]
fn a_failed_upload_limit_notice_is_retried_on_the_next_run() {
    let mut r = Rig::new(1);
    r.channel.failures.insert(("open", 1), Google::UploadLimit);
    r.channel.failures.insert(("open", 2), Google::UploadLimit);
    run_at(&mut r, NOW);
    r.mail.refuse.set(true);
    run_at(&mut r, NOW.plus(86400));
    assert!(r.mail.sent.borrow().is_empty());
    r.mail.refuse.set(false);
    run_at(&mut r, NOW.plus(86401));
    assert_eq!(r.mail.sent.borrow().len(), 1);
    assert_eq!(
        r.mail.sent.borrow()[0].2,
        "song-release: the channel's upload limit, twice"
    );
    run_at(&mut r, NOW.plus(86402));
    assert_eq!(r.mail.sent.borrow().len(), 1);
}

#[test]
fn a_successful_site_step_is_forgotten_even_when_listing_then_fails() {
    let mut r = Rig::new(1);
    r.site.twins.clear();
    run_at(&mut r, NOW);
    assert!(r.ledger().job.failing.contains_key("site"));
    r.site.twins = Rig::new(1).site.twins;
    r.channel
        .failures
        .insert(("uploads", 1), Google::Unanswered("no listing".into()));
    run_at(&mut r, NOW.plus(1));
    assert!(!r.ledger().job.failing.contains_key("site"));
    assert_eq!(r.ledger().job.failing["listing"].since, NOW.plus(1));
}

#[test]
fn a_successful_feed_is_forgotten_even_when_the_take_fails() {
    let mut r = Rig::new(1);
    r.site.fail.set(true);
    run_at(&mut r, NOW);
    assert_eq!(r.ledger().job.failing["site"].since, NOW);

    r.site.fail.set(false);
    r.take.fail = true;
    for hour in 1..=25 {
        run_at(&mut r, NOW.plus(hour * 3600));
        assert!(!r.ledger().job.failing.contains_key("site"));
    }
    assert_eq!(r.ledger().job.failing["take"].since, NOW.plus(3600));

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
fn a_successful_feed_is_forgotten_even_while_youtube_is_closed() {
    for quota in [false, true] {
        let mut r = Rig::new(1);
        let mut ledger = Ledger::default();
        let until = Some(NOW.plus(26 * 3600));
        if quota {
            ledger.job.quota_until = until;
        } else {
            ledger.job.upload_limit_until = until;
        }
        r.save(&ledger);
        r.site.fail.set(true);
        run_at(&mut r, NOW);
        assert_eq!(r.ledger().job.failing["site"].since, NOW);
        let calls = r.channel.kill.calls.get();

        r.site.fail.set(false);
        for hour in 1..=25 {
            run_at(&mut r, NOW.plus(hour * 3600));
            assert!(!r.ledger().job.failing.contains_key("site"));
        }
        assert_eq!(r.channel.kill.calls.get(), calls);

        r.site.fail.set(true);
        let outage = NOW.plus(25 * 3600 + 60);
        run_at(&mut r, outage);
        assert_eq!(r.ledger().job.failing["site"].since, outage);
        assert!(r.mail.sent.borrow().is_empty());
        assert!(r.channel.videos.is_empty());
    }
}

#[test]
fn a_completed_lock_is_released_even_while_a_child_is_waiting_to_exec() {
    use song_release::ledger::Lock;
    use std::{
        io::{Read, Write},
        os::unix::{net::UnixStream, process::CommandExt},
        process::Command,
    };
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("lock");
    let lock = Lock::take(&path).unwrap();
    let (mut parent, mut child) = UnixStream::pair().unwrap();
    parent
        .set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .unwrap();
    let mut command = Command::new("sh");
    command.args(["-c", "exit 0"]);
    // Only read/write syscalls run after fork and before exec. The child
    // deliberately keeps the inherited lock description open until released.
    unsafe {
        command.pre_exec(move || {
            child.write_all(b"r")?;
            child.read_exact(&mut [0])?;
            Ok(())
        });
    }
    let thread = std::thread::spawn(move || command.status());
    parent.read_exact(&mut [0]).unwrap();
    drop(lock);
    let reacquired = Lock::take(&path);
    parent.write_all(b"g").unwrap();
    assert!(thread.join().unwrap().unwrap().success());
    assert!(
        reacquired.is_ok(),
        "the child inherited a completed operation's lock"
    );
}
