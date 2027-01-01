use std::path::Path;

/// The live site.
pub trait Site {
    fn feed(&self) -> Result<String, Passing>;
    fn twin(&self, address: &str) -> Result<String, Passing>;
}
/// The workings, taken into an empty folder.
pub trait Take {
    fn take(&self, into: &Path) -> Result<(), Passing>;
}
/// Google and the channel. Only renew obtains a new access token, except
/// for a single renewal following a 401.
pub trait Channel {
    fn renew(&mut self) -> Result<(), Google>;
    fn uploads(&mut self) -> Result<Vec<Video>, Google>;
    fn open(&mut self, package: &str, size: u64) -> Result<String, Google>;
    fn send(&mut self, session: &str, video: &Path, size: u64) -> Result<Video, Google>;
}
/// The frame, by ffmpeg: the cover's width and height, as it was read.
pub trait Framer {
    fn frame(&self, cover: &Path, master: &Path, out: &Path) -> Result<(u32, u32), String>;
}
/// Validate a kept film with the configured probe.
pub trait Probe {
    fn check(&self, file: &Path, samples: u64, rate: u64) -> Result<(), String>;
}

pub struct Ffprobe(pub std::path::PathBuf);
impl Probe for Ffprobe {
    fn check(&self, file: &Path, samples: u64, rate: u64) -> Result<(), String> {
        song_map::film::check_media(&self.0, file, samples, rate, true)
    }
}
/// The city's mail.
pub trait Mail {
    fn send(
        &self,
        to: &str,
        notify: bool,
        key: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), String>;
}

pub struct Passing(pub String);
pub struct Video {
    pub id: String,
    pub title: String,
    pub description: String,
    pub privacy: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Google {
    Refused,
    Quota,
    UploadLimit,
    Rejected,
    Forbidden,
    Unanswered,
    Unreachable,
}
