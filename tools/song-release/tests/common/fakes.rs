use sha2::{Digest, Sha256};
use song_release::{
    ledger::{Ledger, Outcome, State},
    ports::*,
    settings::{Places, Settings},
    time::Moment,
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const NOW: Moment = Moment(1_800_000_000);
pub const SESSION: &str = "https://example.test/session/MADE-UP-SESSION";
pub const SECRET: &str = "MADE-UP-SECRET-NOT-FOR-OUTPUT";
pub const HIDDEN: &str = "MADE-UP-NOT-DUE-WORKING";
pub const ORIGIN: &str = "https://example.test/";
pub fn address(n: usize) -> String {
    format!("{ORIGIN}entries/{n}-song/")
}
pub fn hash(n: usize) -> String {
    format!("{n:064x}")
}
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn cover_hash(n: usize) -> String {
    digest(&[b'j', b'p', n as u8])
}
pub fn master_hash(n: usize) -> String {
    digest(&[b'w', b'a', b'v', n as u8])
}
pub fn video(n: usize, privacy: Option<&str>) -> Video {
    Video {
        id: format!("madeup-{n}"),
        title: format!("Song {n}"),
        description: format!(
            "How this song was made, and the working it belongs to: {}",
            address(n)
        ),
        privacy: privacy.map(str::to_owned),
    }
}
#[derive(Default)]
pub struct FakeSite {
    pub feed: String,
    pub twins: BTreeMap<String, String>,
    pub fail: Cell<bool>,
}
impl Site for FakeSite {
    fn feed(&self) -> Result<String, Passing> {
        if self.fail.get() {
            Err(Passing("The site is unavailable.".into()))
        } else {
            Ok(self.feed.clone())
        }
    }
    fn twin(&self, address: &str) -> Result<String, Passing> {
        self.twins
            .get(address)
            .cloned()
            .ok_or(Passing("The twin is unavailable.".into()))
    }
}
pub struct FakeTake {
    pub ledger: PathBuf,
    pub entries: Vec<String>,
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    pub fail: bool,
}
impl Take for FakeTake {
    fn take(&self, into: &Path) -> Result<(), Passing> {
        if self.fail {
            return Err(Passing("The take failed.".into()));
        }
        let ledger = Ledger::read(&self.ledger).unwrap();
        for entry in &self.entries {
            assert!(
                ledger.songs.contains_key(entry),
                "live place not durable before take: {entry}"
            );
        }
        for (name, bytes) in &self.files {
            let path = into.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Kill {
    pub at: Cell<Option<usize>>,
    pub after: Cell<bool>,
    pub calls: Cell<usize>,
}
impl Kill {
    pub fn hit(&self) {
        let n = self.calls.get() + 1;
        self.calls.set(n);
        if !self.after.get() && self.at.get() == Some(n) {
            panic!("made-up process kill");
        }
    }
    pub fn finished(&self) {
        if self.after.get() && self.at.get() == Some(self.calls.get()) {
            panic!("made-up process kill");
        }
    }
}
#[derive(Default)]
pub struct FakeMail {
    pub kill: Kill,
    pub sent: RefCell<Vec<(String, bool, String, String)>>,
    pub refuse: Cell<bool>,
}
impl Mail for FakeMail {
    fn send(&self, to: &str, notify: bool, subject: &str, body: &str) -> Result<(), String> {
        self.kill.hit();
        if self.refuse.get() {
            return Err("The mail could not be sent.".into());
        }
        self.sent
            .borrow_mut()
            .push((to.into(), notify, subject.into(), body.into()));
        Ok(())
    }
}
pub struct FakeFramer {
    pub kill: Kill,
    pub fail: RefCell<Vec<String>>,
    pub bytes: usize,
}
impl Framer for FakeFramer {
    fn frame(&self, cover: &Path, _master: &Path, out: &Path) -> Result<(u32, u32), String> {
        self.kill.hit();
        if self
            .fail
            .borrow()
            .iter()
            .any(|name| cover.to_string_lossy().contains(name))
        {
            return Err("The frame failed.".into());
        }
        fs::write(out, vec![42; self.bytes]).unwrap();
        self.kill.finished();
        Ok((320, 240))
    }
}
pub struct FakeChannel {
    pub kill: Kill,
    pub sessions: BTreeMap<String, String>,
    pub sent_from: Vec<u64>,
    pub videos: Vec<Video>,
    pub answer: Option<Asked>,
    pub renewals: usize,
    pub privacy: Option<String>,
    pub calls: BTreeMap<&'static str, usize>,
    pub failures: BTreeMap<(&'static str, usize), Google>,
    pub ledger: PathBuf,
    pub opened: Vec<String>,
    pub expected_video: Option<PathBuf>,
}
impl FakeChannel {
    fn call(&mut self, method: &'static str) -> Result<(), Google> {
        self.kill.hit();
        let count = self.calls.entry(method).or_default();
        *count += 1;
        match self.failures.remove(&(method, *count)) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
impl Channel for FakeChannel {
    fn renew(&mut self) -> Result<(), Google> {
        self.call("renew")?;
        self.renewals += 1;
        self.kill.finished();
        Ok(())
    }
    fn uploads(&mut self) -> Result<Vec<Video>, Google> {
        self.call("uploads")?;
        self.kill.finished();
        Ok(self
            .videos
            .iter()
            .map(|v| Video {
                id: v.id.clone(),
                title: v.title.clone(),
                description: v.description.clone(),
                privacy: v.privacy.clone(),
            })
            .collect())
    }
    fn open(&mut self, package: &str, size: u64) -> Result<String, Google> {
        self.call("open")?;
        let parsed: serde_json::Value = serde_json::from_str(package).unwrap();
        let title = parsed["snippet"]["title"].as_str().unwrap();
        let ledger = Ledger::read(&self.ledger).unwrap();
        let song = ledger
            .songs
            .values()
            .find(|song| song.title.as_deref() == Some(title))
            .unwrap();
        assert_eq!(song.state, Some(State::InDoubt));
        assert_eq!(song.attempts.last().unwrap().outcome, Outcome::Open);
        assert!(size > 0);
        if let Some(path) = &self.expected_video {
            assert!(path.exists());
        }
        self.opened.push(package.into());
        let session = format!("{SESSION}/{}", self.opened.len());
        self.sessions.insert(session.clone(), package.into());
        self.kill.finished();
        Ok(session)
    }
    fn send(&mut self, session: &str, path: &Path, from: u64, size: u64) -> Result<Video, Google> {
        self.call("send")?;
        assert!(from < size);
        self.sent_from.push(from);
        assert_eq!(fs::metadata(path).unwrap().len(), size);
        let ledger = Ledger::read(&self.ledger).unwrap();
        assert!(ledger.songs.values().any(|s| {
            s.attempts.last().is_some_and(|a| {
                a.session.as_deref() == Some(session)
                    && a.size == Some(size)
                    && a.outcome == Outcome::Open
            })
        }));
        let parsed: serde_json::Value =
            serde_json::from_str(self.sessions.get(session).unwrap()).unwrap();
        let v = Video {
            id: format!("uploaded-{}", self.videos.len()),
            title: parsed["snippet"]["title"].as_str().unwrap().into(),
            description: parsed["snippet"]["description"].as_str().unwrap().into(),
            privacy: self.privacy.clone(),
        };
        self.videos.push(Video {
            id: v.id.clone(),
            title: v.title.clone(),
            description: v.description.clone(),
            privacy: v.privacy.clone(),
        });
        self.kill.finished();
        Ok(v)
    }
    fn ask(&mut self, session: &str, _size: u64) -> Result<Asked, Google> {
        self.call("ask")?;
        if let Some(answer) = self.answer.take() {
            self.kill.finished();
            return Ok(answer);
        }
        if let Some(package) = self.sessions.get(session) {
            let parsed: serde_json::Value = serde_json::from_str(package).unwrap();
            if let Some(v) = self
                .videos
                .iter()
                .find(|v| v.description == parsed["snippet"]["description"].as_str().unwrap())
            {
                self.kill.finished();
                return Ok(Asked::Whole(Video {
                    id: v.id.clone(),
                    title: v.title.clone(),
                    description: v.description.clone(),
                    privacy: v.privacy.clone(),
                }));
            }
            self.kill.finished();
            return Ok(Asked::Holds(0));
        }
        self.kill.finished();
        Ok(Asked::Gone)
    }
}
pub struct Rig {
    pub home: tempfile::TempDir,
    pub settings: Settings,
    pub site: FakeSite,
    pub take: FakeTake,
    pub channel: FakeChannel,
    pub framer: FakeFramer,
    pub mail: FakeMail,
    pub lines: Vec<u8>,
}
impl Rig {
    pub fn new(count: usize) -> Self {
        let home = tempfile::tempdir().unwrap();
        let mut places = Places::read(home.path()).unwrap();
        places.origin = ORIGIN.into();
        places.store = home.path().join("store");
        fs::create_dir_all(&places.store).unwrap();
        let settings = Settings {
            places,
            fill: "black".into(),
            liaison: "made-up-liaison".into(),
            mayor: "made-up-mayor".into(),
            city: home.path().join("city").to_string_lossy().into(),
            from: "song-release".into(),
        };
        let channel = FakeChannel {
            kill: Kill::default(),
            sessions: BTreeMap::new(),
            sent_from: vec![],
            videos: vec![],
            answer: None,
            renewals: 0,
            privacy: Some("public".into()),
            calls: BTreeMap::new(),
            failures: BTreeMap::new(),
            ledger: settings.places.ledger(),
            opened: vec![],
            expected_video: None,
        };
        let take_ledger = settings.places.ledger();
        let mut rig = Self {
            home,
            settings,
            site: FakeSite::default(),
            take: FakeTake {
                ledger: take_ledger,
                entries: (1..=count).map(address).collect(),
                files: BTreeMap::new(),
                fail: false,
            },
            channel,
            framer: FakeFramer {
                kill: Kill::default(),
                fail: RefCell::new(vec![]),
                bytes: 64,
            },
            mail: FakeMail::default(),
            lines: vec![],
        };
        let mut items = vec![];
        for n in 1..=count {
            items.push(format!("<entry><id>{0}</id><link rel=\"alternate\" type=\"text/markdown\" href=\"{0}index.md\"/><link rel=\"enclosure\" type=\"audio/mpeg\" href=\"{ORIGIN}songs/{1}.mp3\"/></entry>",address(n),hash(n)));
            let twin = format!(
                "## Song\n\nSong {n}\n\n[The audio, as MP3](song.mp3)\n\n## Lyrics\n\nMade-up lyrics {n}.\n"
            );
            rig.site
                .twins
                .insert(format!("{}index.md", address(n)), twin);
            let song = song_release::entry::Song {
                title: format!("Song {n}"),
                credit: None,
                lyrics: Some(format!("Made-up lyrics {n}.")),
            };
            let package = serde_json::json!({"snippet":{"title":song.title,"description":song_release::package::description(&song,&address(n)),"tags":["music","made up","song"],"categoryId":"10","defaultLanguage":"en","defaultAudioLanguage":"en"},"status":{"privacyStatus":"public","selfDeclaredMadeForKids":false,"containsSyntheticMedia":true,"license":"youtube","embeddable":true}});
            rig.take.files.insert(
                PathBuf::from(format!("workings/{n}/release/youtube.json")),
                serde_json::to_vec_pretty(&package).unwrap(),
            );
            rig.take.files.insert(PathBuf::from(format!("workings/{n}/working.toml")),format!("[song]\nsha256 = \"{}\"\n[song.master]\nsha256 = \"{}\"\nbytes = 4\n[song.cover]\nsha256 = \"{}\"\nbytes = 3\n",hash(n),master_hash(n),cover_hash(n)).into_bytes());
            fs::write(
                rig.settings
                    .places
                    .store
                    .join(format!("{}.jpeg", cover_hash(n))),
                [b'j', b'p', n as u8],
            )
            .unwrap();
            fs::write(
                rig.settings
                    .places
                    .store
                    .join(format!("{}.wav", master_hash(n))),
                [b'w', b'a', b'v', n as u8],
            )
            .unwrap();
        }
        items.reverse();
        rig.site.feed = format!(
            "<feed xmlns=\"http://www.w3.org/2005/Atom\">{}</feed>",
            items.join("")
        );
        rig
    }
    pub fn ledger(&self) -> Ledger {
        Ledger::read(&self.settings.places.ledger()).unwrap()
    }
    pub fn save(&self, ledger: &Ledger) {
        song_release::ledger::state_folder(&self.settings.places.state).unwrap();
        ledger.write(&self.settings.places.ledger()).unwrap();
    }
    pub fn package(&mut self, n: usize, edit: impl FnOnce(&mut serde_json::Value)) {
        let path = PathBuf::from(format!("workings/{n}/release/youtube.json"));
        let mut value = serde_json::from_slice(self.take.files.get(&path).unwrap()).unwrap();
        edit(&mut value);
        self.take
            .files
            .insert(path, serde_json::to_vec(&value).unwrap());
    }
    pub fn inspect_privacy(&self) {
        let mut text = String::from_utf8_lossy(&self.lines).into_owned();
        text.push_str(&format!("{:?}", self.mail.sent.borrow()));
        if self.settings.places.ledger().exists() {
            text.push_str(&fs::read_to_string(self.settings.places.ledger()).unwrap());
        }
        for secret in [SECRET, HIDDEN] {
            assert!(!text.contains(secret), "leaked {secret}");
        }
        let public = format!(
            "{}{:?}",
            String::from_utf8_lossy(&self.lines),
            self.mail.sent.borrow()
        );
        assert!(!public.contains("MADE-UP-SESSION"));
    }
}
