use sha2::{Digest, Sha256};
use song_release::{
    ledger::{Ledger, State},
    ports::*,
    run::{self, Ended, Outside},
    settings::{Places, Settings},
    time::Moment,
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const ORIGIN: &str = "https://example.test/";
pub const SECRET: &str = "MADE-UP-PRIVATE-TOKEN";
pub const SESSION: &str = "https://example.test/upload?session=MADE-UP-SESSION";
const NOW: Moment = Moment(1_800_000_000);

pub fn address(n: usize) -> String {
    format!("{ORIGIN}entries/song-{n}/")
}

pub fn video(n: usize, privacy: &str) -> Video {
    Video {
        id: format!("madeup-{n}"),
        title: format!("Song {n}"),
        description: format!(
            "How this song was made, and the working it belongs to: {}",
            address(n)
        ),
        privacy: Some(privacy.into()),
    }
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Default)]
pub struct FakeSite {
    pub feed: String,
    pub twins: BTreeMap<String, String>,
}
impl Site for FakeSite {
    fn feed(&self) -> Result<String, Passing> {
        Ok(self.feed.clone())
    }
    fn twin(&self, address: &str) -> Result<String, Passing> {
        self.twins
            .get(address)
            .cloned()
            .ok_or(Passing(SECRET.into()))
    }
}

#[derive(Default)]
pub struct FakeTake {
    pub files: BTreeMap<PathBuf, String>,
}
impl Take for FakeTake {
    fn take(&self, into: &Path) -> Result<(), Passing> {
        for (path, text) in &self.files {
            let path = into.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Ok(())
    }
}

pub struct FakeChannel {
    ledger: PathBuf,
    pub videos: Vec<Video>,
    pub opened: Vec<serde_json::Value>,
    pub lists: usize,
    pub sends: usize,
    pub sent_files: Vec<(PathBuf, u64)>,
    pub listing_error: Option<Google>,
    pub lose_reply: bool,
    pub die_after_accepting: bool,
    pub has_no_channel_match: bool,
}
impl Channel for FakeChannel {
    fn renew(&mut self) -> Result<(), Google> {
        Ok(())
    }
    fn uploads(&mut self) -> Result<Vec<Video>, Google> {
        self.lists += 1;
        if let Some(error) = self.listing_error {
            return Err(error);
        }
        Ok(self
            .videos
            .iter()
            .map(|video| Video {
                id: video.id.clone(),
                title: video.title.clone(),
                description: video.description.clone(),
                privacy: video.privacy.clone(),
            })
            .collect())
    }

    fn open(&mut self, package: &str, size: u64) -> Result<String, Google> {
        assert!(size > 0);
        self.opened.push(serde_json::from_str(package).unwrap());
        Ok(SESSION.into())
    }

    fn send(&mut self, session: &str, path: &Path, size: u64) -> Result<Video, Google> {
        assert_eq!(session, SESSION);
        assert_eq!(fs::read(path).unwrap().len() as u64, size);
        self.sends += 1;
        self.sent_files.push((path.to_owned(), size));
        let payload = self.opened.last().unwrap();
        let title = payload["snippet"]["title"].as_str().unwrap();
        let description = payload["snippet"]["description"].as_str().unwrap();
        let entry = description
            .lines()
            .last()
            .unwrap()
            .strip_prefix("The working this song belongs to: ")
            .unwrap();
        let state = Ledger::read(&self.ledger).unwrap();
        assert_eq!(state.songs[entry].state, State::Pending);
        assert_eq!(state.songs[entry].title.as_deref(), Some(title));
        assert!(!fs::read_to_string(&self.ledger).unwrap().contains(SESSION));
        let video = || Video {
            id: format!("madeup-upload-{}", self.sends),
            title: title.into(),
            description: description.into(),
            privacy: Some("public".into()),
        };
        if !self.has_no_channel_match {
            self.videos.push(video());
        }
        assert!(
            !self.die_after_accepting,
            "interrupted after accepting the media"
        );
        if self.lose_reply {
            return Err(Google::Unanswered);
        }
        Ok(video())
    }
}

#[derive(Default)]
pub struct FakeFramer {
    pub inputs: RefCell<Vec<(Vec<u8>, Vec<u8>)>>,
    pub fail: Cell<bool>,
}
impl Framer for FakeFramer {
    fn frame(&self, cover: &Path, master: &Path, out: &Path) -> Result<(u32, u32), String> {
        if self.fail.get() {
            return Err(SECRET.into());
        }
        let cover = fs::read(cover).unwrap();
        let master = fs::read(master).unwrap();
        fs::write(out, [&cover[..], &master[..]].concat()).unwrap();
        self.inputs.borrow_mut().push((cover, master));
        Ok((100, 100))
    }
}

type DeliveredMail = (String, bool, String, String, String);

#[derive(Default)]
pub struct FakeMail {
    pub sent: RefCell<Vec<DeliveredMail>>,
    pub fail: Cell<bool>,
}
impl Mail for FakeMail {
    fn send(
        &self,
        to: &str,
        notify: bool,
        key: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String> {
        if self.fail.get() {
            return Err(SECRET.into());
        }
        self.sent
            .borrow_mut()
            .push((to.into(), notify, subject.into(), body.into(), key.into()));
        Ok(())
    }
}

pub struct Rig {
    _home: tempfile::TempDir,
    pub settings: Settings,
    pub site: FakeSite,
    pub take: FakeTake,
    pub channel: FakeChannel,
    pub framer: FakeFramer,
    pub probe: Ffprobe,
    pub mail: FakeMail,
    pub lines: Vec<u8>,
}
impl Rig {
    pub fn new(count: usize) -> Self {
        let home = tempfile::tempdir().unwrap();
        let mut places = Places::read(home.path()).unwrap();
        places.origin = ORIGIN.into();
        let store = places.store.clone();
        let ledger = places.ledger();
        fs::create_dir_all(&store).unwrap();
        let mut rig = Self {
            _home: home,
            settings: Settings {
                places,
                liaison: "made-up-liaison".into(),
                mayor: "made-up-mayor".into(),
                city: "made-up-city".into(),
                from: "made-up-sender".into(),
            },
            site: FakeSite::default(),
            take: FakeTake::default(),
            channel: FakeChannel {
                ledger,
                videos: vec![],
                opened: vec![],
                lists: 0,
                sends: 0,
                sent_files: vec![],
                listing_error: None,
                lose_reply: false,
                die_after_accepting: false,
                has_no_channel_match: false,
            },
            framer: FakeFramer::default(),
            probe: Ffprobe("ffprobe".into()),
            mail: FakeMail::default(),
            lines: vec![],
        };

        let mut items = Vec::new();
        for n in 1..=count {
            let address = address(n);
            let mp3 = hash(format!("synthetic audio {n}").as_bytes());
            let cover = format!("synthetic cover {n}");
            let master = format!("synthetic master {n}");
            let cover_hash = hash(cover.as_bytes());
            let master_hash = hash(master.as_bytes());
            fs::write(store.join(format!("{cover_hash}.jpeg")), &cover).unwrap();
            fs::write(store.join(format!("{master_hash}.wav")), &master).unwrap();
            rig.take.files.insert(
                format!("workings/{n}/working.toml").into(),
                format!("[song]\nsha256 = '{mp3}'\n[song.master]\nsha256 = '{master_hash}'\nbytes = {}\n[song.cover]\nsha256 = '{cover_hash}'\nbytes = {}\n", master.len(), cover.len()),
            );
            let title = format!("Song {n}");
            let lyrics = format!("Made-up lyrics {n}.");
            rig.site.twins.insert(
                format!("{address}index.md"),
                format!(
                    "## Song\n\n{title}\n\n[The audio, as MP3](song.mp3)\n\n## Lyrics\n\n{lyrics}\n"
                ),
            );
            let description = format!(
                "{lyrics}\n\nHow this song was made, and the working it belongs to: {address}"
            );
            rig.take.files.insert(
                format!("workings/{n}/release/youtube.json").into(),
                serde_json::json!({
                    "snippet": {"title":title,"description":description,"tags":["music","made up","song"],
                        "categoryId":"10","defaultLanguage":"en","defaultAudioLanguage":"en"},
                    "status":{"privacyStatus":"public","selfDeclaredMadeForKids":false,
                        "containsSyntheticMedia":true,"license":"youtube","embeddable":true}
                }).to_string(),
            );
            items.push(format!("<entry><id>{address}</id><link rel=\"alternate\" type=\"text/markdown\" href=\"{address}index.md\"/><link rel=\"enclosure\" type=\"audio/mpeg\" href=\"{ORIGIN}songs/{mp3}.mp3\"/></entry>"));
        }
        items.reverse();
        rig.site.feed = format!(
            "<feed xmlns=\"http://www.w3.org/2005/Atom\">{}</feed>",
            items.join("")
        );
        rig
    }
    pub fn run(&mut self) -> Ended {
        let mut outside = Outside {
            site: &mut self.site,
            take: &mut self.take,
            channel: &mut self.channel,
            framer: &mut self.framer,
            probe: &self.probe,
            mail: &mut self.mail,
            lines: &mut self.lines,
        };
        run::run(&mut outside, &self.settings, NOW)
    }
    pub fn ledger(&self) -> Ledger {
        Ledger::read(&self.settings.places.ledger()).unwrap()
    }
    pub fn legacy(&self, value: serde_json::Value) {
        ledger_dir(&self.settings.places);
        fs::write(self.settings.places.ledger(), value.to_string()).unwrap();
    }
    pub fn inspect_privacy(&self) {
        let combined = format!(
            "{} {:?} {}",
            String::from_utf8_lossy(&self.lines),
            self.mail.sent.borrow(),
            fs::read_to_string(self.settings.places.ledger()).unwrap()
        );
        for hidden in [SECRET, SESSION, "MADE-UP-SESSION"] {
            assert!(!combined.contains(hidden), "a private value escaped");
        }
    }
}

pub fn ledger_dir(places: &Places) {
    song_release::ledger::state_folder(&places.state).unwrap();
}
