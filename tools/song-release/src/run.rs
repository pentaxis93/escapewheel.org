use crate::{
    Wait, decide, entry,
    feed::{self, Live},
    ledger::{self, Attempt, Ledger, Lock, Outcome, State},
    package,
    ports::{Channel, Framer, Mail, Site, Take, Video},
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
        Err(_) => return Ended::CouldNotStart("The ledger could not be read.".into()),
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
        .filter(|(_, song)| song.state == Some(State::Parked) && !song.told.contains_key("parked"))
        .map(|(entry, _)| entry.clone())
        .collect();
    for entry in pending {
        tell_parked(outside, settings, ledger, &entry, now)?;
    }
    let feed = outside.site.feed().map_err(|why| why.0)?;
    let live = feed::songs(&feed, &settings.places.origin)?;
    line(outside, "Read the live feed.")?;
    for live in &live {
        if ledger
            .songs
            .get(&live.entry)
            .is_none_or(|song| song.place != live.place)
        {
            ledger.songs.entry(live.entry.clone()).or_default().place = live.place;
            save(ledger, &settings.places)?;
        }
    }
    let due = decide::due(ledger, &live, now);
    // Only waiting songs enter the validation and upload path.
    let due: Vec<_> = due.into_iter().filter(|due| !due.doubt).collect();
    if due.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(settings.places.take())
        .map_err(|_| "The take folder could not be prepared.")?;
    outside
        .take
        .take(&settings.places.take())
        .map_err(|why| why.0)?;
    line(outside, "Took the release files.")?;
    let workings = working::workings(&settings.places.take());
    let mut ready = Vec::new();
    for due in due {
        let live = due.live;
        // Network errors are run failures; a fetched but invalid twin waits.
        let checked = (|| {
            let working = working::matching(&workings, &live.mp3)?;
            let bytes = working.package.as_ref().unwrap();
            let package = package::read(bytes)?;
            package::limits(&package)?;
            Ok((working, bytes, package))
        })();
        let (working, bytes, package) = match checked {
            Ok(checked) => checked,
            Err(why) => {
                wait(outside, settings, ledger, &live.entry, why, now)?;
                continue;
            }
        };
        let twin = outside.site.twin(&live.twin).map_err(|why| why.0)?;
        let checked = (|| {
            let song = entry::song(&twin).map_err(|why| Wait {
                check: "entry",
                why,
            })?;
            package::level(&package, &song, &live.entry)?;
            working::kept(&settings.places.store, working)
        })();
        let (cover, master) = match checked {
            Ok(kept) => kept,
            Err(why) => {
                wait(outside, settings, ledger, &live.entry, why, now)?;
                continue;
            }
        };
        let record = ledger.songs.get_mut(&live.entry).unwrap();
        record.told.retain(|check, _| check == "frame");
        record.title = Some(package.title);
        save(ledger, &settings.places)?;
        ready.push(Ready {
            live,
            package: bytes.clone(),
            cover,
            master,
        });
    }
    if ready.is_empty() {
        return Ok(());
    }
    outside.channel.renew().map_err(|why| why.to_string())?;
    ledger.job.renewed = Some(now);
    save(ledger, &settings.places)?;
    line(outside, "Renewed the grant.")?;
    let uploads = outside.channel.uploads().map_err(|why| why.to_string())?;
    line(outside, "Read the channel's uploads.")?;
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
                if ledger
                    .songs
                    .get_mut(&live.entry)
                    .unwrap()
                    .told
                    .remove("frame")
                    .is_some()
                {
                    save(ledger, &settings.places)?;
                }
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
        let record = ledger.songs.get_mut(&live.entry).unwrap();
        record.state = Some(State::InDoubt);
        record.attempts.push(Attempt {
            at: now,
            session: None,
            size: None,
            outcome: Outcome::Open,
        });
        save(ledger, &settings.places)?;
        let session = outside
            .channel
            .open(&ready.package, size)
            .map_err(|why| why.to_string())?;
        let attempt = ledger
            .songs
            .get_mut(&live.entry)
            .unwrap()
            .attempts
            .last_mut()
            .unwrap();
        attempt.session = Some(session.clone());
        attempt.size = Some(size);
        save(ledger, &settings.places)?;
        line(outside, &format!("Opened the upload for {}.", live.entry))?;
        let video = outside
            .channel
            .send(&session, &path, 0, size)
            .map_err(|why| why.to_string())?;
        ledger
            .songs
            .get_mut(&live.entry)
            .unwrap()
            .attempts
            .last_mut()
            .unwrap()
            .outcome = Outcome::Uploaded;
        save(ledger, &settings.places)?;
        line(outside, &format!("Sent the video for {}.", live.entry))?;
        settle(outside, settings, ledger, live, &video, now)?;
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
