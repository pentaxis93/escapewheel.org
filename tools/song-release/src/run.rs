use crate::{
    Wait, decide, entry,
    feed::{self, Live},
    ledger::{self, Attempt, Ledger, Lock, Outcome, State},
    package,
    ports::{Asked, Channel, Framer, Google, Mail, Site, Take, Video},
    settings::{Places, Settings},
    time::Moment,
    working,
};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

pub struct Outside<'a> {
    pub site: &'a mut dyn Site,
    pub take: &'a mut dyn Take,
    pub channel: &'a mut dyn Channel,
    pub framer: &'a mut dyn Framer,
    pub mail: &'a mut dyn Mail,
    pub lines: &'a mut dyn Write,
}
#[derive(Debug)]
pub enum Ended {
    Ran,
    Held,
    Stopped(String),
    CouldNotStart(String),
}

fn save(ledger: &Ledger, places: &Places) -> Result<(), String> {
    ledger
        .write(&places.ledger())
        .map_err(|_| "The ledger could not be saved.".into())
}
fn line(outside: &mut Outside, text: &str) -> Result<(), String> {
    writeln!(outside.lines, "{text}").map_err(|_| "The run's line could not be written.".into())
}
fn remove_take(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("The take folder could not be removed.".into()),
    }
}

/// Opening failures are startup errors; contention alone is a quiet held run.
fn lock(places: &Places) -> Result<Option<Lock>, String> {
    ledger::state_folder(&places.state).map_err(|_| "The state folder could not be prepared.")?;
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(places.lock())
        .map_err(|_| "The lock file could not be opened.")?;
    match Lock::take(&places.lock()) {
        Ok(lock) => Ok(Some(lock)),
        Err(_) => Ok(None),
    }
}

pub fn run(outside: &mut Outside, settings: &Settings, now: Moment) -> Ended {
    let _lock = match lock(&settings.places) {
        Ok(Some(lock)) => lock,
        Ok(None) => return Ended::Held,
        Err(why) => return Ended::CouldNotStart(why),
    };
    let mut ledger = match Ledger::read(&settings.places.ledger()) {
        Ok(ledger) => ledger,
        Err(_) => {
            let told_path = settings.places.state.join("unreadable-told");
            let told = fs::read_to_string(&told_path)
                .ok()
                .and_then(|s| s.trim().parse().ok());
            if decide::tell_daily(told, now) {
                let body = format!(
                    "{} cannot be read; the job has left it as it is.",
                    settings.places.ledger().display()
                );
                if outside
                    .mail
                    .send(
                        &settings.mayor,
                        true,
                        "song-release: the ledger cannot be read",
                        &body,
                    )
                    .is_ok()
                    && ledger::write_whole(&told_path, format!("{now}\n").as_bytes()).is_err()
                {
                    return Ended::Stopped(
                        "The unreadable-ledger mail marker could not be saved.".into(),
                    );
                }
            }
            return Ended::Stopped("The ledger could not be read.".into());
        }
    };
    let result = remove_take(&settings.places.take())
        .and_then(|()| run_locked(outside, settings, &mut ledger, now));
    let cleanup = remove_take(&settings.places.take());
    match result.and(cleanup) {
        Ok(()) => Ended::Ran,
        Err(why) => {
            let _ = line(outside, &why);
            Ended::Stopped(why)
        }
    }
}

fn tell_liaison(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    entry: &str,
    now: Moment,
) -> Result<(), String> {
    let song = &ledger.songs[entry];
    let (Some(title), Some(video)) = (&song.title, &song.video) else {
        return Err("An uploaded song has no title or video.".into());
    };
    let subject = format!("song-release: {title} is on YouTube");
    let body = format!("{title} {entry} https://www.youtube.com/watch?v={video}");
    if outside
        .mail
        .send(&settings.liaison, false, &subject, &body)
        .is_ok()
    {
        ledger.songs.get_mut(entry).unwrap().liaison = Some(now);
        save(ledger, &settings.places)?;
        line(outside, &format!("Told the liaison of {entry}."))?;
    } else {
        line(outside, "The liaison's mail could not be sent.")?;
    }
    Ok(())
}
fn tell_parked(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    entry: &str,
    now: Moment,
) -> Result<(), String> {
    if !decide::tell_wait(ledger, entry, "parked") {
        return Ok(());
    }
    let song = &ledger.songs[entry];
    let reason = song.parked.as_deref().unwrap_or("The video is not public.");
    let video = song
        .video
        .as_ref()
        .map(|id| format!(" https://www.youtube.com/watch?v={id}"))
        .unwrap_or_default();
    let body = format!(
        "{entry} {reason}{video} Run song-release unpark {entry} once someone has read why."
    );
    if outside
        .mail
        .send(
            &settings.mayor,
            true,
            "song-release: a song is parked",
            &body,
        )
        .is_ok()
    {
        ledger
            .songs
            .get_mut(entry)
            .unwrap()
            .told
            .insert("parked".into(), now);
        save(ledger, &settings.places)?;
    } else {
        line(outside, "The Mayor's mail could not be sent.")?;
    }
    Ok(())
}
fn wait(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    entry: &str,
    why: Wait,
    now: Moment,
) -> Result<(), String> {
    line(
        outside,
        &format!("{entry} waits on {}: {}", why.check, why.why),
    )?;
    if decide::tell_wait(ledger, entry, why.check) {
        let subject = format!("song-release: a song waits ({})", why.check);
        let body = format!("{entry} {}: {}", why.check, why.why);
        if outside
            .mail
            .send(&settings.mayor, true, &subject, &body)
            .is_ok()
        {
            ledger
                .songs
                .get_mut(entry)
                .unwrap()
                .told
                .insert(why.check.into(), now);
            save(ledger, &settings.places)?;
        } else {
            line(outside, "The Mayor's mail could not be sent.")?;
        }
    }
    Ok(())
}

/// Every way the channel answers with a video records it by this rule.
pub fn settle(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    live: &Live,
    video: &Video,
    now: Moment,
) -> Result<(), String> {
    let song = ledger
        .songs
        .get_mut(&live.entry)
        .ok_or("The song has no ledger record.")?;
    song.video = Some(video.id.clone());
    song.title = Some(video.title.clone());
    if decide::public(video) {
        song.state = Some(State::Uploaded);
        song.parked = None;
    } else {
        song.state = Some(State::Parked);
        song.parked = Some("The channel's video is not public.".into());
    }
    save(ledger, &settings.places)?;
    let path = settings.places.videos().join(format!("{}.mp4", live.mp3));
    match fs::remove_file(path) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(_) => return Err("The settled song's video could not be removed.".into()),
    }
    line(outside, &format!("Settled {}.", live.entry))?;
    if decide::public(video) {
        if ledger.songs[&live.entry].liaison.is_none() {
            tell_liaison(outside, settings, ledger, &live.entry, now)?;
        }
    } else {
        tell_parked(outside, settings, ledger, &live.entry, now)?;
    }
    Ok(())
}

struct Ready<'a> {
    live: &'a Live,
    package: String,
    cover: PathBuf,
    master: PathBuf,
}
fn check_song<'a>(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    live: &'a Live,
    workings: &[working::Working],
    now: Moment,
) -> Result<Option<Ready<'a>>, String> {
    // Network errors are run failures; a fetched but invalid twin waits.
    let checked = (|| {
        let working = working::matching(workings, &live.mp3)?;
        let bytes = working.package.as_ref().unwrap();
        let package = package::read(bytes)?;
        package::limits(&package)?;
        Ok((working, bytes, package))
    })();
    let (working, bytes, package) = match checked {
        Ok(checked) => checked,
        Err(why) => {
            wait(outside, settings, ledger, &live.entry, why, now)?;
            return Ok(None);
        }
    };
    let twin = match outside.site.twin(&live.twin) {
        Ok(twin) => twin,
        Err(why) => {
            return passing_failure(outside, settings, ledger, "site", &why.0, now).map(|()| None);
        }
    };
    let checked = (|| {
        let song = entry::song(&twin).map_err(|why| Wait {
            check: "entry",
            why,
        })?;
        let description = package::level(&package, &song, &live.entry)?;
        let kept = working::kept(&settings.places.store, working)?;
        Ok((kept, package::for_upload(bytes, &package, description)?))
    })();
    let ((cover, master), upload) = match checked {
        Ok(ready) => ready,
        Err(why) => {
            wait(outside, settings, ledger, &live.entry, why, now)?;
            return Ok(None);
        }
    };
    let record = ledger.songs.get_mut(&live.entry).unwrap();
    record.told.retain(|check, _| check == "frame");
    record.title = Some(package.title);
    save(ledger, &settings.places)?;
    Ok(Some(Ready {
        live,
        package: upload,
        cover,
        master,
    }))
}

// Adapter reasons are short identifiers or fixed diagnostics, never a request,
// credential, URL, or raw response body.
fn safe_reason(reason: &str) -> &str {
    if !reason.is_empty()
        && reason.len() <= 100
        && !["ya29.", "GOCSPX", "Authorization"]
            .iter()
            .any(|s| reason.contains(s))
        && reason
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'_' | b'-' | b'.'))
    {
        reason
    } else {
        "unspecified"
    }
}
fn passing_failure(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    step: &str,
    reason: &str,
    now: Moment,
) -> Result<(), String> {
    ledger
        .job
        .failing
        .entry(step.into())
        .or_insert(ledger::Failing {
            since: now,
            told: None,
        });
    save(ledger, &settings.places)?;
    if decide::tell_passing(&ledger.job, step, now) {
        let since = ledger.job.failing[step].since;
        let subject = format!("song-release: {step} has failed for a day");
        let body = format!("{step} has failed since {since}: {}", safe_reason(reason));
        if outside
            .mail
            .send(&settings.mayor, true, &subject, &body)
            .is_ok()
        {
            ledger.job.failing.get_mut(step).unwrap().told = Some(now);
            save(ledger, &settings.places)?;
        }
    }
    Err(format!("The {step} step failed: {}", safe_reason(reason)))
}
fn passed(ledger: &mut Ledger, settings: &Settings, step: &str) -> Result<(), String> {
    if ledger.job.failing.remove(step).is_some() {
        save(ledger, &settings.places)?;
    }
    Ok(())
}
fn park(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    live: &Live,
    reason: &str,
    now: Moment,
) -> Result<(), String> {
    let song = ledger.songs.get_mut(&live.entry).unwrap();
    song.state = Some(State::Parked);
    song.parked = Some(reason.into());
    save(ledger, &settings.places)?;
    remove_video(settings, live)?;
    tell_parked(outside, settings, ledger, &live.entry, now)
}
fn remove_video(settings: &Settings, live: &Live) -> Result<(), String> {
    match fs::remove_file(settings.places.videos().join(format!("{}.mp4", live.mp3))) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("The settled song's video could not be removed.".into()),
    }
}
#[derive(Clone, Copy)]
enum Call<'a> {
    Opening(&'a Live),
    Sending(&'a Live),
    Listing,
    Asking(&'a Live),
    Renewal,
}
impl Call<'_> {
    fn name(self) -> &'static str {
        match self {
            Self::Opening(_) => "opening",
            Self::Sending(_) => "send",
            Self::Listing => "listing",
            Self::Asking(_) => "ask",
            Self::Renewal => "renewal",
        }
    }
}
/// Ok means this song can be left while the other songs go on; Err ends the run.
fn google_failure(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    call: Call,
    error: Google,
    now: Moment,
) -> Result<(), String> {
    match call {
        Call::Opening(live) | Call::Sending(live) => {
            let unresolved =
                matches!(call, Call::Sending(_)) || matches!(error, Google::Unanswered(_));
            let song = ledger.songs.get_mut(&live.entry).unwrap();
            song.attempts.last_mut().unwrap().outcome = if unresolved {
                Outcome::Unresolved
            } else {
                Outcome::Refused
            };
            song.state = if unresolved {
                Some(State::InDoubt)
            } else {
                None
            };
            let should_park = unresolved && decide::parks(song);
            save(ledger, &settings.places)?;
            if let Google::Rejected(reason) = &error {
                park(outside, settings, ledger, live, safe_reason(reason), now)?;
            } else if should_park {
                park(
                    outside,
                    settings,
                    ledger,
                    live,
                    "Two upload attempts ended unresolved.",
                    now,
                )?;
            }
        }
        Call::Asking(live) if matches!(error, Google::Unanswered(_)) => {
            ledger.songs.get_mut(&live.entry).unwrap().asked = Some(now);
            save(ledger, &settings.places)?;
        }
        _ => (),
    }
    match error {
        Google::Rejected(_) if matches!(call, Call::Opening(_) | Call::Sending(_)) => Ok(()),
        Google::Unanswered(_)
            if matches!(call, Call::Opening(_) | Call::Sending(_) | Call::Asking(_)) =>
        {
            Ok(())
        }
        Google::Quota => {
            ledger.job.quota_until = Some(now.next_eight_utc());
            save(ledger, &settings.places)?;
            Err("YouTube is closed until the quota's day turns.".into())
        }
        Google::UploadLimit => {
            ledger.job.upload_limit_until = Some(now.plus(86400));
            // Count one remains pending until the second notice is sent.
            // The expiry minus one day preserves the second occurrence's
            // moment, so the very next run can retry without a YouTube call.
            let count = ledger.job.upload_limits.saturating_add(1);
            ledger.job.upload_limits = if count == 2 { 1 } else { count };
            ledger.job.upload_limit_first.get_or_insert(now);
            save(ledger, &settings.places)?;
            tell_upload_limit(outside, settings, ledger)?;
            Err("YouTube is closed for the channel's upload limit.".into())
        }
        Google::Unreachable(reason) => {
            passing_failure(outside, settings, ledger, "token", &reason, now)
        }
        Google::Unanswered(reason) => {
            passing_failure(outside, settings, ledger, "listing", &reason, now)
        }
        Google::Refused(reason) => {
            daily_failure(outside, settings, ledger, call, &reason, false, now)
        }
        Google::Forbidden(reason) | Google::Rejected(reason) => {
            daily_failure(outside, settings, ledger, call, &reason, true, now)
        }
    }
}
fn tell_upload_limit(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
) -> Result<(), String> {
    if ledger.job.upload_limits != 1 {
        return Ok(());
    }
    let (Some(first), Some(until)) = (ledger.job.upload_limit_first, ledger.job.upload_limit_until)
    else {
        return Ok(());
    };
    let second = Moment(until.0.saturating_sub(86400));
    if second <= first {
        return Ok(());
    }
    let body = format!("The channel's upload limit was reached at {first} and {second}.");
    if outside
        .mail
        .send(
            &settings.mayor,
            true,
            "song-release: the channel's upload limit, twice",
            &body,
        )
        .is_ok()
    {
        ledger.job.upload_limits = 2;
        save(ledger, &settings.places)?;
    }
    Ok(())
}
fn daily_failure(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    call: Call,
    reason: &str,
    forbidden: bool,
    now: Moment,
) -> Result<(), String> {
    let told = if forbidden {
        ledger.job.forbidden_told
    } else {
        ledger.job.grant_told
    };
    let reason = safe_reason(reason);
    if decide::tell_daily(told, now) {
        let subject = if forbidden {
            format!("song-release: YouTube refuses ({reason})")
        } else {
            "song-release: the grant is refused".into()
        };
        let mut body = format!("{}: {reason}.", call.name());
        if !forbidden {
            body.push_str(" The grant needs a hand: only the operator can grant it again. See docs/song-release.md for the authorize command.");
        }
        if outside
            .mail
            .send(&settings.mayor, true, &subject, &body)
            .is_ok()
        {
            if forbidden {
                ledger.job.forbidden_told = Some(now);
            } else {
                ledger.job.grant_told = Some(now);
            }
            save(ledger, &settings.places)?;
        }
    }
    Err(format!("{} failed: {reason}", call.name()))
}
fn renew(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    now: Moment,
) -> Result<(), String> {
    match outside.channel.renew() {
        Ok(()) => {
            ledger.job.renewed = Some(now);
            ledger.job.failing.remove("token");
            save(ledger, &settings.places)?;
            line(outside, "Renewed the grant.")
        }
        Err(e) => google_failure(outside, settings, ledger, Call::Renewal, e, now),
    }
}
fn begin(
    ledger: &mut Ledger,
    settings: &Settings,
    live: &Live,
    session: Option<String>,
    size: Option<u64>,
    now: Moment,
) -> Result<(), String> {
    let song = ledger.songs.get_mut(&live.entry).unwrap();
    song.state = Some(State::InDoubt);
    song.attempts.push(Attempt {
        at: now,
        session,
        size,
        outcome: Outcome::Open,
    });
    save(ledger, &settings.places)
}
fn send(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    live: &Live,
    from: u64,
    now: Moment,
) -> Result<(), String> {
    let a = ledger.songs[&live.entry].attempts.last().unwrap();
    let session = a.session.as_ref().unwrap().clone();
    let size = a.size.unwrap();
    let path = settings.places.videos().join(format!("{}.mp4", live.mp3));
    match outside.channel.send(&session, &path, from, size) {
        Ok(video) => {
            ledger
                .songs
                .get_mut(&live.entry)
                .unwrap()
                .attempts
                .last_mut()
                .unwrap()
                .outcome = Outcome::Uploaded;
            ledger.job.upload_limits = 0;
            ledger.job.upload_limit_first = None;
            save(ledger, &settings.places)?;
            line(outside, &format!("Sent the video for {}.", live.entry))?;
            settle(outside, settings, ledger, live, &video, now)
        }
        Err(error) => google_failure(outside, settings, ledger, Call::Sending(live), error, now),
    }
}

fn run_locked(
    outside: &mut Outside,
    settings: &Settings,
    ledger: &mut Ledger,
    now: Moment,
) -> Result<(), String> {
    for entry in decide::untold(ledger) {
        tell_liaison(outside, settings, ledger, &entry, now)?;
    }
    let pending: Vec<_> = ledger
        .songs
        .iter()
        .filter(|(_, s)| s.state == Some(State::Parked) && !s.told.contains_key("parked"))
        .map(|(e, _)| e.clone())
        .collect();
    for entry in pending {
        tell_parked(outside, settings, ledger, &entry, now)?;
    }
    tell_upload_limit(outside, settings, ledger)?;
    let mut renewed = false;
    if decide::renews(&ledger.job, now) {
        renew(outside, settings, ledger, now)?;
        renewed = true;
    }
    let feed = match outside.site.feed() {
        Ok(feed) => feed,
        Err(why) => return passing_failure(outside, settings, ledger, "site", &why.0, now),
    };
    let live = match feed::songs(&feed, &settings.places.origin) {
        Ok(live) => live,
        Err(_) => {
            return passing_failure(
                outside,
                settings,
                ledger,
                "site",
                "The answer is not a feed",
                now,
            );
        }
    };
    line(outside, "Read the live feed.")?;
    for live in &live {
        if ledger
            .songs
            .get(&live.entry)
            .is_none_or(|s| s.place != live.place)
        {
            ledger.songs.entry(live.entry.clone()).or_default().place = live.place;
            save(ledger, &settings.places)?;
        }
    }
    if !decide::youtube_open(&ledger.job, now) {
        passed(ledger, settings, "site")?;
        return Ok(());
    }
    let due = decide::due(ledger, &live, now);
    if due.is_empty() {
        passed(ledger, settings, "site")?;
        return Ok(());
    }
    fs::create_dir_all(settings.places.take())
        .map_err(|_| "The take folder could not be prepared.")?;
    if let Err(why) = outside.take.take(&settings.places.take()) {
        passed(ledger, settings, "site")?;
        return passing_failure(outside, settings, ledger, "take", &why.0, now);
    }
    passed(ledger, settings, "take")?;
    line(outside, "Took the release files.")?;
    let workings = working::workings(&settings.places.take());
    let mut listing = Vec::new();
    let resolved = (|| -> Result<(), String> {
        // Resolve the previous upload before a corrected entry can reject its package.
        for due in due.iter().filter(|d| d.doubt) {
            let live = due.live;
            let song = ledger.songs.get_mut(&live.entry).unwrap();
            for a in &mut song.attempts {
                if a.outcome == Outcome::Open {
                    a.outcome = Outcome::Unresolved;
                }
            }
            save(ledger, &settings.places)?;
            match decide::resolve(&ledger.songs[&live.entry]) {
                decide::Resolve::ListChannel => listing.push(live),
                decide::Resolve::AskSession { session, size } => {
                    if !renewed {
                        renew(outside, settings, ledger, now)?;
                        renewed = true;
                    }
                    match outside.channel.ask(&session, size) {
                        Ok(Asked::Whole(video)) => {
                            settle(outside, settings, ledger, live, &video, now)?
                        }
                        Ok(Asked::Holds(n))
                            if n < size
                                && fs::metadata(
                                    settings.places.videos().join(format!("{}.mp4", live.mp3)),
                                )
                                .is_ok_and(|m| m.len() == size) =>
                        {
                            begin(ledger, settings, live, Some(session), Some(size), now)?;
                            send(outside, settings, ledger, live, n, now)?;
                        }
                        Ok(_) => listing.push(live),
                        Err(error) => google_failure(
                            outside,
                            settings,
                            ledger,
                            Call::Asking(live),
                            error,
                            now,
                        )?,
                    }
                }
            }
        }
        Ok(())
    })();
    if let Err(why) = resolved {
        // No twin has been read; the successful feed is the whole site step.
        passed(ledger, settings, "site")?;
        return Err(why);
    }
    let mut ready = Vec::new();
    for due in due.iter().filter(|d| !d.doubt) {
        if let Some(song) = check_song(outside, settings, ledger, due.live, &workings, now)? {
            ready.push(song);
        }
    }
    if ready.is_empty() && listing.is_empty() {
        passed(ledger, settings, "site")?;
        return Ok(());
    }
    if listing.is_empty() {
        // All required site reads succeeded, even if a later call fails.
        passed(ledger, settings, "site")?;
    }
    if !renewed {
        renew(outside, settings, ledger, now)?;
    }
    let uploads = match outside.channel.uploads() {
        Ok(uploads) => uploads,
        Err(error) => return google_failure(outside, settings, ledger, Call::Listing, error, now),
    };
    passed(ledger, settings, "listing")?;
    line(outside, "Read the channel's uploads.")?;
    for live in listing {
        if let Some(video) = decide::held(&uploads, &live.entry) {
            settle(outside, settings, ledger, live, video, now)?;
        } else if let Some(song) = check_song(outside, settings, ledger, live, &workings, now)? {
            ready.push(song);
        }
    }
    passed(ledger, settings, "site")?;
    ready.sort_by_key(|r| r.live.place);
    for ready in ready {
        let live = ready.live;
        if let Some(video) = decide::held(&uploads, &live.entry) {
            settle(outside, settings, ledger, live, video, now)?;
            continue;
        }
        fs::create_dir_all(settings.places.videos())
            .map_err(|_| "The videos folder could not be prepared.")?;
        let path = settings.places.videos().join(format!("{}.mp4", live.mp3));
        match outside.framer.frame(&ready.cover, &ready.master, &path) {
            Ok((width, height)) => {
                ledger
                    .songs
                    .get_mut(&live.entry)
                    .unwrap()
                    .told
                    .remove("frame");
                save(ledger, &settings.places)?;
                line(
                    outside,
                    &format!("Framed {}: {width} by {height}.", live.entry),
                )?;
            }
            Err(_) => {
                wait(
                    outside,
                    settings,
                    ledger,
                    &live.entry,
                    Wait {
                        check: "frame",
                        why: "The frame could not be made.".into(),
                    },
                    now,
                )?;
                continue;
            }
        }
        let size = fs::metadata(&path)
            .map_err(|_| "The framed video's size could not be read.")?
            .len();
        begin(ledger, settings, live, None, None, now)?;
        let session = match outside.channel.open(&ready.package, size) {
            Ok(session) => session,
            Err(error) => {
                google_failure(outside, settings, ledger, Call::Opening(live), error, now)?;
                continue;
            }
        };
        let attempt = ledger
            .songs
            .get_mut(&live.entry)
            .unwrap()
            .attempts
            .last_mut()
            .unwrap();
        attempt.session = Some(session);
        attempt.size = Some(size);
        save(ledger, &settings.places)?;
        line(outside, &format!("Opened the upload for {}.", live.entry))?;
        send(outside, settings, ledger, live, 0, now)?;
    }
    Ok(())
}

pub fn unpark(places: &Places, entry: &str) -> Result<(), String> {
    let _lock = lock(places)?.ok_or("The lock is held.")?;
    let mut ledger = Ledger::read(&places.ledger()).map_err(|_| "The ledger could not be read.")?;
    let song = ledger
        .songs
        .get_mut(entry)
        .filter(|song| song.state == Some(State::Parked))
        .ok_or("The song is not parked.")?;
    song.state = if song.video.is_some() {
        Some(State::Uploaded)
    } else {
        song.attempts.clear();
        None
    };
    song.liaison = None;
    song.told.clear();
    song.parked = None;
    save(&ledger, places)
}
pub fn channel(outside: &mut Outside, places: &Places) -> Result<(), String> {
    outside.channel.renew().map_err(|why| why.to_string())?;
    let feed = outside.site.feed().map_err(|why| why.0)?;
    let live = feed::songs(&feed, &places.origin)?;
    let uploads = outside.channel.uploads().map_err(|why| why.to_string())?;
    for live in live {
        let id = decide::held(&uploads, &live.entry)
            .map(|video| video.id.as_str())
            .unwrap_or("none");
        line(outside, &format!("{} {id}", live.entry))?;
    }
    Ok(())
}
pub fn drill(mail: &dyn Mail, settings: &Settings) -> Result<(), String> {
    mail.send(
        &settings.mayor,
        true,
        "song-release: a drill of the job's mail",
        "This is a drill. Nothing is asked.",
    )
    .map_err(|_| "The drill's mail could not be sent.".into())
}
