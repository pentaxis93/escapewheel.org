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
    fn send(&mut self, session: &str, video: &Path, from: u64, size: u64) -> Result<Video, Google>;
    fn ask(&mut self, session: &str, size: u64) -> Result<Asked, Google>;
}
/// The frame, by ffmpeg: the cover's width and height, as it was read.
pub trait Framer {
    fn frame(&self, cover: &Path, master: &Path, out: &Path) -> Result<(u32, u32), String>;
}
/// The city's mail.
pub trait Mail {
    fn send(&self, to: &str, notify: bool, subject: &str, body: &str) -> Result<(), String>;
}

pub struct Passing(pub String);
pub struct Video {
    pub id: String,
    pub title: String,
    pub description: String,
    pub privacy: Option<String>,
}
/// Holds(n): the session holds the video's first n bytes.
pub enum Asked {
    Whole(Video),
    Holds(u64),
    Gone,
}
pub enum Google {
    Refused(String),
    Quota,
    UploadLimit,
    Rejected(String),
    Forbidden(String),
    Unanswered(String),
    Unreachable(String),
}
