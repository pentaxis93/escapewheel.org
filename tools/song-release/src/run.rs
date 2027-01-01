use crate::{
    Wait, entry,
    feed::{self, Live},
    ledger::{self, Ledger, Lock, Song, State},
    package,
    ports::{Channel, Framer, Google, Mail, Site, Take, Video},
    settings::{Places, Settings},
    time::Moment,
    working,
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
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
    Stopped(&'static str),
    CouldNotStart(&'static str),
}

type Failure = &'static str;

fn lock(places: &Places) -> Result<Option<Lock>, Failure> {
    ledger::state_folder(&places.state).map_err(|_| "The state folder could not be prepared.")?;
    Lock::take(&places.lock()).map_err(|_| "The lock could not be opened.")
}

fn clean(path: &Path) -> Result<(), Failure> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("The take folder could not be removed."),
    }
}

pub fn run(outside: &mut Outside, settings: &Settings, now: Moment) -> Ended {
    let _lock = match lock(&settings.places) {
        Ok(Some(lock)) => lock,
        Ok(None) => return Ended::Held,
        Err(why) => return Ended::CouldNotStart(why),
    };
    let places = &settings.places;
    let Ok(ledger) = Ledger::read(&places.ledger()) else {
        let why = "The ledger could not be read and was left in place.";
        let marker = places.state.join("unreadable-told");
        if !marker.exists()
            && outside
                .mail
                .send(
                    &settings.mayor,
                    true,
                    "ledger",
                    "song-release: a run stopped",
                    why,
                )
                .is_ok()
        {
            let _ = ledger::write_whole(&marker, b"sent\n");
        }
        let _ = writeln!(outside.lines, "{why}");
        return Ended::Stopped(why);
    };
    let _ = fs::remove_file(places.state.join("unreadable-told"));
    let take = places.take();
    let mut run = Run {
        outside,
        settings,
        ledger,
        now,
        renewed: false,
        uploads: None,
    };
    let result = clean(&take).and_then(|()| run.release());
    let cleanup = clean(&take);
    match result.and(cleanup) {
        Ok(()) => {
            if run
                .ledger
                .job
                .blocked_until
                .is_none_or(|until| now >= until)
                && run.ledger.job.notified.take().is_some()
                && run.save().is_err()
            {
                return Ended::Stopped("The ledger could not be saved.");
            }
            Ended::Ran
        }
        Err(why) => {
            run.problem(why);
            Ended::Stopped(why)
        }
    }
}

struct Run<'a, 'b> {
    outside: &'a mut Outside<'b>,
    settings: &'a Settings,
    ledger: Ledger,
    now: Moment,
    renewed: bool,
    uploads: Option<Vec<Video>>,
}

impl Run<'_, '_> {
    fn save(&self) -> Result<(), Failure> {
        self.ledger
            .write(&self.settings.places.ledger())
            .map_err(|_| "The ledger could not be saved.")
    }

    fn problem(&mut self, reason: Failure) {
        let _ = writeln!(self.outside.lines, "{reason}");
        if self.ledger.job.notified.as_deref() == Some(reason) {
            return;
        }
        let result = self.outside.mail.send(
            &self.settings.mayor,
            true,
            reason,
            "song-release: a run stopped",
            reason,
        );
        if result.is_ok() {
            self.ledger.job.notified = Some(reason.into());
            let _ = self.save();
        } else {
            let _ = writeln!(self.outside.lines, "The Mayor's mail could not be sent.");
        }
    }

    fn notice(&mut self, entry: &str) -> Result<(), Failure> {
        let song = &self.ledger.songs[entry];
        if song.notified {
            return Ok(());
        }
        let (kind, subject, body) = match song.state {
            State::Uploaded => {
                let title = song.title.as_deref().unwrap_or(entry);
                let video = song
                    .video
                    .as_deref()
                    .ok_or("An uploaded song has no video ID.")?;
                (
                    "uploaded",
                    format!("song-release: {title} is on YouTube"),
                    format!("{entry} https://www.youtube.com/watch?v={video}"),
                )
            }
            State::Parked => {
                let reason = song
                    .reason
                    .as_deref()
                    .unwrap_or("The previous job parked the song.");
                (
                    "parked",
                    "song-release: a song is parked".into(),
                    format!(
                        "{entry} {reason} Inspect the channel before running song-release unpark."
                    ),
                )
            }
            State::Waiting => {
                let Some(reason) = song.reason.as_deref() else {
                    return Ok(());
                };
                (
                    "waiting",
                    "song-release: a song waits".into(),
                    format!("{entry} {reason}"),
                )
            }
            State::Pending => return Ok(()),
        };
        let notify = kind != "uploaded";
        let result = self.outside.mail.send(
            &self.settings.liaison,
            notify,
            &format!("{kind} {} {entry}", song.notice_revision),
            &subject,
            &body,
        );
        if result.is_ok() {
            self.ledger.songs.get_mut(entry).unwrap().notified = true;
            self.save()?;
        } else {
            let _ = writeln!(self.outside.lines, "The liaison's mail could not be sent.");
        }
        Ok(())
    }

    fn renew(&mut self) -> Result<(), Failure> {
        if !self.renewed {
            self.outside
                .channel
                .renew()
                .map_err(|error| self.channel_failure(error))?;
            self.renewed = true;
            self.ledger.job.renewed = Some(self.now);
            self.save()?;
        }
        Ok(())
    }

    fn channel_failure(&mut self, error: Google) -> Failure {
        let (until, why) = match error {
            Google::Quota => (
                Some(self.now.next_eight_utc()),
                "YouTube's quota is exhausted.",
            ),
            Google::UploadLimit => (
                Some(self.now.plus(86400)),
                "The channel reached its upload limit.",
            ),
            Google::Refused => (
                None,
                "YouTube refused the grant. See the authorize command.",
            ),
            _ => (None, "The YouTube request failed."),
        };
        if let Some(until) = until {
            self.ledger.job.blocked_until = Some(until);
            if let Err(why) = self.save() {
                return why;
            }
        }
        why
    }

    fn check_channel(&mut self) -> Result<(), Google> {
        if self.uploads.is_none() {
            self.uploads = Some(self.outside.channel.uploads()?);
        }
        Ok(())
    }

    fn record(&mut self, entry: &str, mut song: Song) -> Result<(), Failure> {
        let state = song.state;
        if state == State::Uploaded && song.title.is_none() {
            song.title = Some(entry.into());
        }
        if let Some(previous) = self.ledger.songs.get(entry) {
            song.notice_revision = previous.notice_revision.saturating_add(1);
        }
        self.ledger.songs.insert(entry.into(), song);
        self.save()?;
        match state {
            State::Uploaded => {
                let _ = writeln!(self.outside.lines, "Settled {entry}.");
            }
            State::Parked => {
                let _ = writeln!(self.outside.lines, "Parked {entry}.");
            }
            _ => {}
        }
        self.notice(entry)
    }

    fn wait(&mut self, entry: &str, why: Wait) -> Result<(), Failure> {
        let song = self.ledger.songs.entry(entry.into()).or_default();
        let previous = song
            .reason
            .as_deref()
            .and_then(|reason| reason.split_once(": "));
        if previous.is_none_or(|(check, _)| check != why.check) {
            song.notified = false;
            song.notice_revision = song.notice_revision.saturating_add(1);
        }
        song.reason = Some(format!("{}: {}", why.check, why.why));
        self.save()?;
        self.notice(entry)
    }

    fn pending(&mut self) -> Result<bool, Failure> {
        let pending: Vec<_> = self
            .ledger
            .songs
            .iter()
            .filter(|(_, song)| song.state == State::Pending)
            .map(|(entry, song)| (entry.clone(), song.video.clone()))
            .collect();
        if pending.is_empty() {
            return Ok(true);
        }
        self.renew()?;
        let listed = match self.check_channel() {
            Ok(()) => true,
            Err(Google::Rejected | Google::Unanswered) => {
                let _ = writeln!(
                    self.outside.lines,
                    "The pending uploads' channel lookup failed."
                );
                false
            }
            Err(error) => return Err(self.channel_failure(error)),
        };
        for (entry, id) in pending {
            let title = self.ledger.songs[&entry].title.clone();
            let found = self
                .uploads
                .as_ref()
                .map(|videos| matching(videos, &entry, id.as_deref()));
            let song = match found {
                Some(Ok(Some(video))) => settled(video, title),
                Some(Ok(None)) => parked(
                    title,
                    id,
                    "The channel has no matching video for the pending upload.",
                ),
                Some(Err(why)) => parked(title, id, why),
                None => parked(
                    title,
                    id,
                    "The channel could not be checked for the pending upload.",
                ),
            };
            self.record(&entry, song)?;
        }
        Ok(listed)
    }

    fn release(&mut self) -> Result<(), Failure> {
        self.save()?; // Complete any version 1 migration before making a call.
        let untold: Vec<_> = self
            .ledger
            .songs
            .iter()
            .filter(|(_, song)| {
                matches!(song.state, State::Uploaded | State::Parked) && !song.notified
            })
            .map(|(entry, _)| entry.clone())
            .collect();
        for entry in untold {
            self.notice(&entry)?;
        }

        if self
            .ledger
            .job
            .blocked_until
            .is_some_and(|until| self.now < until)
        {
            return Ok(());
        }
        if !self.pending()? {
            return Ok(());
        }
        if self
            .ledger
            .job
            .renewed
            .is_none_or(|at| self.now.since(at) >= 6 * 86400)
        {
            self.renew()?;
        }
        let feed = self
            .outside
            .site
            .feed()
            .map_err(|_| "The live feed could not be fetched.")?;
        let live = feed::songs(&feed, &self.settings.places.origin)
            .map_err(|_| "The live feed could not be read.")?;
        let due: Vec<_> = live
            .iter()
            .filter(|live| self.waiting(&live.entry))
            .collect();
        if due.is_empty() {
            return Ok(());
        }
        let take = self.settings.places.take();
        fs::create_dir(&take).map_err(|_| "The take folder could not be prepared.")?;
        self.outside
            .take
            .take(&take)
            .map_err(|_| "The release files could not be taken.")?;
        let workings = working::workings(&take)?;
        for live in due {
            if self.waiting(&live.entry) {
                self.upload(live, &workings, &take.join("video.mp4"))?;
            }
        }
        Ok(())
    }

    fn waiting(&self, entry: &str) -> bool {
        self.ledger
            .songs
            .get(entry)
            .is_none_or(|song| song.state == State::Waiting)
    }

    fn upload(
        &mut self,
        live: &Live,
        workings: &[working::Working],
        path: &Path,
    ) -> Result<(), Failure> {
        let checked = (|| {
            let working = working::matching(workings, &live.mp3)?;
            if working.film.is_some() {
                return Err(Wait {
                    check: "film",
                    why: "The film waits for release.".into(),
                });
            }
            let bytes = working.package.as_deref().unwrap();
            let package = package::read(bytes)?;
            package::limits(&package)?;
            Ok((working, bytes, package))
        })();
        let (working, bytes, package) = match checked {
            Ok(value) => value,
            Err(why) => return self.wait(&live.entry, why),
        };
        let twin = self
            .outside
            .site
            .twin(&live.twin)
            .map_err(|_| "A live entry could not be fetched.")?;
        let checked = (|| {
            let song = entry::song(&twin).map_err(|why| Wait {
                check: "entry",
                why,
            })?;
            let description = package::level(&package, &song, &live.entry)?;
            let (cover, master) = working::kept(&self.settings.places.store, working)?;
            Ok((
                cover,
                master,
                package::for_upload(bytes, &package, description)?,
            ))
        })();
        let (cover, master, payload) = match checked {
            Ok(value) => value,
            Err(why) => return self.wait(&live.entry, why),
        };
        let title = Some(package.title);
        self.renew()?;
        self.check_channel()
            .map_err(|error| self.channel_failure(error))?;
        let existing = match matching(self.uploads.as_deref().unwrap(), &live.entry, None) {
            Ok(Some(video)) => Some(settled(video, title.clone())),
            Ok(None) => None,
            Err(why) => Some(parked(title.clone(), None, why)),
        };
        if let Some(song) = existing {
            return self.record(&live.entry, song);
        }
        let Ok((width, height)) = self.outside.framer.frame(&cover, &master, path) else {
            return self.wait(
                &live.entry,
                Wait {
                    check: "frame",
                    why: "The frame could not be made.".into(),
                },
            );
        };
        let _ = writeln!(
            self.outside.lines,
            "Framed {}: {width} by {height}.",
            live.entry
        );
        let size = fs::metadata(path)
            .map_err(|_| "The framed video's size could not be read.")?
            .len();
        let session = match self.outside.channel.open(&payload, size) {
            Ok(session) => session,
            Err(Google::Rejected) => {
                return self.record(
                    &live.entry,
                    parked(title, None, "YouTube rejected the publishing package."),
                );
            }
            Err(error) => return Err(self.channel_failure(error)),
        };
        self.record(
            &live.entry,
            Song {
                state: State::Pending,
                title: title.clone(),
                ..Song::default()
            },
        )?;
        match self.outside.channel.send(&session, path, size) {
            Ok(video) if matching(std::slice::from_ref(&video), &live.entry, None)?.is_some() => {
                self.record(&live.entry, settled(&video, title))
            }
            Err(
                error @ (Google::Quota | Google::UploadLimit | Google::Refused | Google::Forbidden),
            ) => Err(self.channel_failure(error)),

            Ok(_) | Err(_) => {
                let _ = writeln!(
                    self.outside.lines,
                    "{} is pending a channel lookup.",
                    live.entry
                );
                Ok(())
            }
        }
    }
}

fn matching<'a>(
    videos: &'a [Video],
    entry: &str,
    id: Option<&str>,
) -> Result<Option<&'a Video>, Failure> {
    let closing = package::closing_line(entry);
    let legacy = package::legacy_closing_line(entry);
    let mut matches = videos.iter().filter(|video| {
        let last = video.description.rsplit('\n').next().unwrap_or_default();
        Some(video.id.as_str()) == id || last == closing || last == legacy
    });
    let video = matches.next();
    if matches.next().is_some() {
        return Err("The channel has more than one matching video.");
    }
    Ok(video)
}

fn settled(video: &Video, title: Option<String>) -> Song {
    let id = Some(video.id.clone());
    if video.privacy.as_deref() == Some("public") {
        Song {
            state: State::Uploaded,
            title,
            video: id,
            ..Song::default()
        }
    } else {
        parked(title, id, "The matching video is not public.")
    }
}

fn parked(title: Option<String>, video: Option<String>, reason: &str) -> Song {
    Song {
        state: State::Parked,
        title,
        video,
        reason: Some(reason.into()),
        ..Song::default()
    }
}

pub fn unpark(places: &Places, entry: &str) -> Result<(), String> {
    let _lock = lock(places)?.ok_or("The lock is held.")?;
    let mut ledger = Ledger::read(&places.ledger()).map_err(|_| "The ledger could not be read.")?;
    let song = ledger
        .songs
        .get_mut(entry)
        .filter(|song| song.state == State::Parked)
        .ok_or("The song is not parked.")?;
    song.state = if song.video.is_some() {
        State::Pending
    } else {
        State::Waiting
    };
    song.notified = false;
    song.reason = None;
    ledger
        .write(&places.ledger())
        .map_err(|_| "The ledger could not be saved.".into())
}

pub fn channel(
    site: &dyn Site,
    channel: &mut dyn Channel,
    places: &Places,
    lines: &mut dyn Write,
) -> Result<(), String> {
    channel.renew().map_err(|why| why.to_string())?;
    let feed = site.feed().map_err(|why| why.0)?;
    let uploads = channel.uploads().map_err(|why| why.to_string())?;
    for live in feed::songs(&feed, &places.origin)? {
        let id = matching(&uploads, &live.entry, None)?.map_or("none", |video| video.id.as_str());
        writeln!(lines, "{} {id}", live.entry)
            .map_err(|_| "The channel list could not be printed.")?;
    }
    Ok(())
}
