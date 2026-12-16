use crate::{
    feed::Live,
    ledger::{Ledger, State},
    package::{closing_line, legacy_closing_line},
    ports::Video,
    time::Moment,
};

pub struct Due<'a> {
    pub live: &'a Live,
    pub doubt: bool,
}

/// Live songs whose state allows work, in Publication's order.
pub fn due<'a>(ledger: &Ledger, live: &'a [Live], now: Moment) -> Vec<Due<'a>> {
    let mut due: Vec<_> = live
        .iter()
        .filter_map(|live| {
            let song = ledger.songs.get(&live.entry);
            let doubt = match song.and_then(|song| song.state.as_ref()) {
                None => false,
                Some(State::InDoubt) => {
                    let song = song.unwrap();
                    let last = song.attempts.iter().map(|a| a.at).chain(song.asked).max();
                    if last.is_some_and(|last| now.since(last) < 3600) {
                        return None;
                    }
                    true
                }
                _ => return None,
            };
            Some(Due { live, doubt })
        })
        .collect();
    due.sort_by_key(|due| due.live.place);
    due
}
pub fn untold(ledger: &Ledger) -> Vec<String> {
    let mut songs: Vec<_> = ledger
        .songs
        .iter()
        .filter(|(_, song)| song.state == Some(State::Uploaded) && song.liaison.is_none())
        .collect();
    songs.sort_by_key(|(_, song)| song.place);
    songs.into_iter().map(|(entry, _)| entry.clone()).collect()
}
pub fn held<'a>(uploads: &'a [Video], entry: &str) -> Option<&'a Video> {
    let closing = closing_line(entry);
    let legacy = legacy_closing_line(entry);
    uploads.iter().find(|video| {
        let last = video.description.rsplit('\n').next();
        last == Some(closing.as_str()) || last == Some(legacy.as_str())
    })
}
pub fn tell_wait(ledger: &Ledger, entry: &str, check: &str) -> bool {
    !ledger
        .songs
        .get(entry)
        .is_some_and(|song| song.told.contains_key(check))
}
pub fn public(video: &Video) -> bool {
    video.privacy.as_deref() == Some("public")
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolve {
    AskSession { session: String, size: u64 },
    ListChannel,
}
/// Ask the most recent attempt's session when its address and size are known.
pub fn resolve(song: &crate::ledger::Song) -> Resolve {
    match song.attempts.last() {
        Some(attempt) if attempt.session.is_some() && attempt.size.is_some() => {
            Resolve::AskSession {
                session: attempt.session.clone().unwrap(),
                size: attempt.size.unwrap(),
            }
        }
        _ => Resolve::ListChannel,
    }
}
/// Called after recording the current unresolved attempt.
pub fn parks(song: &crate::ledger::Song) -> bool {
    song.attempts
        .iter()
        .filter(|a| {
            matches!(
                a.outcome,
                crate::ledger::Outcome::Unresolved | crate::ledger::Outcome::Open
            )
        })
        .count()
        >= 2
}
/// Tell a continuous failure once, beginning at its one-day boundary.
pub fn tell_passing(job: &crate::ledger::Job, step: &str, now: Moment) -> bool {
    job.failing
        .get(step)
        .is_some_and(|f| f.told.is_none() && now.since(f.since) >= 86400)
}
/// Permit a notice when none was sent or a whole day has elapsed.
pub fn tell_daily(told: Option<Moment>, now: Moment) -> bool {
    told.is_none_or(|t| now.since(t) >= 86400)
}
/// Both the quota and upload-limit holds must have expired.
pub fn youtube_open(job: &crate::ledger::Job, now: Moment) -> bool {
    [job.quota_until, job.upload_limit_until]
        .into_iter()
        .flatten()
        .all(|until| now >= until)
}
/// Renew on the first run and at the six-day boundary, including idle runs.
pub fn renews(job: &crate::ledger::Job, now: Moment) -> bool {
    job.renewed.is_none_or(|at| now.since(at) >= 6 * 86400)
}
