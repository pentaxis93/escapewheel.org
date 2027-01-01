#[allow(dead_code)]
mod common;
use common::fakes::*;
use song_release::{ledger::State, ports::Google, run};

#[test]
fn a_song_in_doubt_whose_entry_was_corrected_since_is_still_found_on_the_channel() {
    for interrupted in [false, true] {
        let mut rig = Rig::new(1);
        rig.channel.lose_reply = true;
        rig.channel.die_after_accepting = interrupted;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rig.run()));
        assert_eq!(result.is_err(), interrupted);
        assert_eq!(rig.ledger().songs[&address(1)].state, State::Pending);
        assert!(rig.mail.sent.borrow().is_empty());
        // A corrected live entry and its approval need not be readable at all.
        rig.site.feed = "unavailable".into();
        rig.site.twins.clear();
        rig.take.files.clear();
        rig.run();
        rig.run();
        let record = rig.ledger();
        assert_eq!(record.songs[&address(1)].state, State::Uploaded);
        assert_eq!(
            record.songs[&address(1)].video.as_deref(),
            Some("madeup-upload-1")
        );
        assert_eq!(rig.channel.sends, 1);
        assert_eq!(rig.channel.videos.len(), 1);
        assert_eq!(rig.channel.lists, 2);
        let mails = rig.mail.sent.borrow();
        assert_eq!(
            mails
                .iter()
                .filter(|mail| mail.0 == rig.settings.liaison)
                .count(),
            1
        );
        assert!(mails[0].2.contains("Song 1"));
        rig.inspect_privacy();
    }
}

#[test]
fn an_unresolved_upload_is_parked_after_one_channel_look_and_told_once() {
    for fail_listing in [false, true] {
        let mut rig = Rig::new(1);
        rig.channel.lose_reply = true;
        rig.channel.has_no_channel_match = true;
        rig.run();
        rig.channel.listing_error = fail_listing.then_some(Google::Unanswered);
        rig.run();
        rig.run();
        assert!(rig.channel.videos.is_empty());
        assert_eq!(rig.channel.sends, 1);
        assert_eq!(rig.channel.opened.len(), 1);
        assert_eq!(rig.channel.lists, 2);
        assert_eq!(rig.ledger().songs[&address(1)].state, State::Parked);
        assert_eq!(rig.mail.sent.borrow().len(), 1);
        assert_eq!(rig.mail.sent.borrow()[0].0, rig.settings.liaison);
        rig.inspect_privacy();
    }
}

#[test]
fn a_legacy_ledger_retains_uploaded_parked_and_pending_songs() {
    let mut rig = Rig::new(4);
    rig.legacy(serde_json::json!({
        "version": 1,
        "job": {
            "renewed":"2026-12-24T00:00:00Z",
            "quota_until":"2026-12-25T08:00:00Z",
            "upload_limit_until":"2026-12-26T00:00:00Z"
        },
        "songs": {
            address(1): {"place":0,"state":"uploaded","video":"madeup-1","title":"Old title","liaison":"2026-12-24T00:00:00Z"},
            address(2): {"place":1,"state":"in-doubt","title":"Approved before correction","attempts":[{"outcome":"open","session":SESSION}]},
            address(3): {"place":2,"state":"parked","parked":"The channel's video is not public.","video":"madeup-3","told":{"parked":"2026-12-24T00:00:00Z"}},
            address(4): {"place":3,"state":"in-doubt","title":"Missing from channel"},
            address(5): {"place":4,"state":"uploaded","video":"madeup-5"},
            address(6): {"place":5,"told":{"working":"2026-12-24T00:00:00Z","frame":"2026-12-25T00:00:00Z"}}

        }
    }));
    let migrated_job = serde_json::to_value(rig.ledger().job).unwrap();
    assert_eq!(migrated_job["renewed"], "2026-12-24T00:00:00Z");
    assert_eq!(migrated_job["blocked_until"], "2026-12-26T00:00:00Z");
    rig.site.twins.clear();
    rig.channel.videos.push(video(2, "public"));
    rig.run();
    rig.run();
    let ledger = rig.ledger();
    assert_eq!(ledger.version, 2);
    for (n, state, id) in [
        (1, State::Uploaded, Some("madeup-1")),
        (2, State::Uploaded, Some("madeup-2")),
        (3, State::Parked, Some("madeup-3")),
        (4, State::Parked, None),
        (5, State::Uploaded, Some("madeup-5")),
        (6, State::Waiting, None),
    ] {
        let song = &ledger.songs[&address(n)];
        assert_eq!(song.state, state);
        assert_eq!(song.video.as_deref(), id);
        assert!(song.notified);
    }
    assert_eq!(
        ledger.songs[&address(1)].title.as_deref(),
        Some("Old title")
    );
    assert_eq!(rig.channel.sends, 0);
    assert_eq!(rig.channel.lists, 1);
    assert_eq!(
        ledger.songs[&address(5)].title.as_deref(),
        Some(address(5).as_str())
    );
    assert_eq!(ledger.songs[&address(6)].reason.as_deref(), Some("frame: "));
    assert_eq!(rig.mail.sent.borrow().len(), 3);
    assert!(
        rig.mail
            .sent
            .borrow()
            .iter()
            .any(|mail| mail.2.contains("Approved before correction"))
    );
    rig.inspect_privacy();
}

#[test]
fn a_quota_or_grant_failure_leaves_the_pending_upload_for_a_later_lookup() {
    for error in [Google::Quota, Google::UploadLimit, Google::Refused] {
        let mut rig = Rig::new(1);
        rig.channel.lose_reply = true;
        rig.run();
        rig.channel.listing_error = Some(error);
        assert!(matches!(rig.run(), run::Ended::Stopped(_)));
        assert_eq!(rig.ledger().songs[&address(1)].state, State::Pending);
        let mails = rig.mail.sent.borrow();
        assert_eq!(mails.len(), 1);
        assert_eq!(mails[0].0, rig.settings.mayor);
        drop(mails);
        rig.channel.listing_error = None;
        rig.run();
        assert_eq!(rig.channel.sends, 1);
        if error == Google::Refused {
            assert_eq!(rig.ledger().songs[&address(1)].state, State::Uploaded);
        } else {
            assert_eq!(rig.ledger().songs[&address(1)].state, State::Pending);
            assert_eq!(rig.channel.lists, 2);
            assert!(rig.ledger().job.blocked_until.is_some());
        }
    }
}

#[test]
fn a_later_park_after_unparking_is_a_distinct_notice() {
    let mut rig = Rig::new(1);
    rig.channel.lose_reply = true;
    rig.channel.has_no_channel_match = true;
    rig.run();
    rig.run();
    run::unpark(&rig.settings.places, &address(1)).unwrap();
    rig.run();
    rig.run();
    rig.run();
    let mails = rig.mail.sent.borrow();
    assert_eq!(rig.channel.sends, 2);
    assert_eq!(mails.len(), 2);
    assert_ne!(mails[0].4, mails[1].4);
}

#[test]
fn pending_reconciles_before_unreadable_fresh_intake_stops() {
    let mut rig = Rig::new(2);
    let full_feed = rig.site.feed.clone();
    rig.site.feed = Rig::new(1).site.feed;
    rig.channel.lose_reply = true;
    rig.run();
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Pending);
    rig.site.feed = full_feed;
    rig.take
        .files
        .insert("workings/unknown/working.toml".into(), "[broken".into());
    assert!(matches!(rig.run(), run::Ended::Stopped(_)));
    assert_eq!(rig.ledger().songs[&address(1)].state, State::Uploaded);
    assert_eq!(rig.channel.sends, 1);
    assert_eq!(rig.framer.inputs.borrow().len(), 1);
}
