use crate::{
    feed::Live,
    ledger::{Ledger, State},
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
    let closing = format!("How this song was made, and the working it belongs to: {entry}");
    uploads
        .iter()
        .find(|video| video.description.split('\n').next_back() == Some(closing.as_str()))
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
