#[allow(dead_code)]
mod common;
use common::fakes::*;
use song_release::ledger::State;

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
        rig.channel.fail_listing = fail_listing;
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
        "job": {},
        "songs": {
            address(1): {"place":0,"state":"uploaded","video":"madeup-1","title":"Old title","liaison":"2026-12-24T00:00:00Z"},
            address(2): {"place":1,"state":"in-doubt","title":"Approved before correction","attempts":[{"outcome":"open","session":SESSION}]},
            address(3): {"place":2,"state":"parked","parked":"The channel's video is not public.","video":"madeup-3","told":{"parked":"2026-12-24T00:00:00Z"}},
            address(4): {"place":3,"state":"in-doubt","title":"Missing from channel"}
        }
    }));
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
    assert_eq!(rig.mail.sent.borrow().len(), 2);
    assert!(
        rig.mail
            .sent
            .borrow()
            .iter()
            .any(|mail| mail.2.contains("Approved before correction"))
    );
    rig.inspect_privacy();
}
