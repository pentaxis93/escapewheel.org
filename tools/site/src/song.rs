//! A song's audio, as the site names and proves it: what `site song`
//! examines, and the live site asked for a song's address.

use std::process::Command;

use crate::source::{Entry, Settings, sha256};

/// The largest a song's file may be, 20 MiB, 20,971,520 bytes: eight
/// minutes at an MP3's highest rate, 320 kbit/s, is about 18.3 MiB.
pub const CEILING: u64 = 20 * 1024 * 1024;

/// How to strip a tag from a file, as the contract's refusal gives it.
const STRIP: &str =
    "ffmpeg -i <in> -map_metadata -1 -id3v2_version 0 -write_id3v1 0 -c:a copy <out>";

/// Layer III's bitrates by index 1 to 14, in kbit/s, for MPEG 1.
const BITRATES_V1: [u64; 14] = [
    32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
];

/// Layer III's bitrates by index 1 to 14, in kbit/s, for MPEG 2 and 2.5.
const BITRATES_V2: [u64; 14] = [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];

/// Whether a file of `len` bytes is within the host's ceiling, so that a
/// caller may refuse an oversize file by its size before reading any of it.
///
/// # Errors
///
/// Why the file is refused: it is larger than 20 MiB.
pub fn within_ceiling(len: u64) -> Result<(), String> {
    if len > CEILING {
        return Err(format!(
            "the file is larger than 20 MiB ({CEILING} bytes): eight minutes at an MP3's highest rate, 320 kbit/s, is about 18.3 MiB"
        ));
    }
    Ok(())
}

/// Whether `bytes` are an MP3 the site may serve, by clause 3 of
/// song-hosting's contract as the host holds it: within the ceiling,
/// with no ID3 or APE tag, and MPEG audio Layer III frames from its first
/// byte to its last, each frame's length leading to the next.
///
/// # Errors
///
/// Why the file is refused, with how to strip a tag.
pub fn examine(bytes: &[u8]) -> Result<(), String> {
    within_ceiling(bytes.len() as u64)?;
    if let Some(tag) = tag(bytes) {
        return Err(format!("the file carries {tag}; strip it with `{STRIP}`"));
    }
    walk(bytes)
}

/// The tag whose mark `bytes` carry, if any: an ID3v2 header at the start,
/// an ID3v1 tag at the start of the last 128 bytes, an ID3v2 footer at the
/// start of the last 10, or an APE tag anywhere. A mark that would not fit
/// its tag in the file is no mark.
fn tag(bytes: &[u8]) -> Option<&'static str> {
    let len = bytes.len();
    if len >= 10 && bytes.starts_with(b"ID3") {
        Some("an ID3v2 tag (a header at its start)")
    } else if len >= 128 && bytes[len - 128..].starts_with(b"TAG") {
        Some("an ID3v1 tag (at its end)")
    } else if len >= 10 && bytes[len - 10..].starts_with(b"3DI") {
        Some("an ID3v2 tag (a footer at its end)")
    } else if bytes.windows(8).any(|w| w == b"APETAGEX") {
        Some("an APE tag")
    } else {
        None
    }
}

/// Walks the frames from byte 0 to the last byte.
fn walk(bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() {
        return Err(not_an_mp3("the file is empty"));
    }
    let mut at = 0;
    while at < bytes.len() {
        let Some(len) = frame_len(&bytes[at..]) else {
            return Err(not_an_mp3(&format!(
                "no valid MPEG audio Layer III frame begins at byte {at}"
            )));
        };
        if at + len > bytes.len() {
            return Err(not_an_mp3(&format!(
                "the frame at byte {at} is cut short, {len} bytes long with {} left",
                bytes.len() - at
            )));
        }
        at += len;
    }
    Ok(())
}

/// The refusal of a file that is not a bare MP3.
fn not_an_mp3(why: &str) -> String {
    format!(
        "not an MP3: {why}; a bare MP3 is MPEG audio Layer III frames from its first byte to its last"
    )
}

/// The length of the frame whose header begins `bytes`, or `None` where the
/// header is not a valid one. The header's other bits are not examined.
fn frame_len(bytes: &[u8]) -> Option<usize> {
    let [b0, b1, b2, _, ..] = *bytes else {
        return None;
    };
    if b0 != 0xff || b1 & 0xe0 != 0xe0 || (b1 >> 1) & 0b11 != 0b01 {
        return None;
    }
    let version = (b1 >> 3) & 0b11;
    let bitrate = usize::from(b2 >> 4);
    let rate = usize::from((b2 >> 2) & 0b11);
    if !(1..=14).contains(&bitrate) || rate > 2 {
        return None;
    }
    let (kbits, hertz, coefficient) = match version {
        0b11 => (
            BITRATES_V1[bitrate - 1],
            [44_100, 48_000, 32_000][rate],
            144,
        ),
        0b10 => (BITRATES_V2[bitrate - 1], [22_050, 24_000, 16_000][rate], 72),
        0b00 => (BITRATES_V2[bitrate - 1], [11_025, 12_000, 8_000][rate], 72),
        _ => return None,
    };
    let padding = u64::from((b2 >> 1) & 1);
    let len = coefficient * kbits * 1000 / hertz + padding;
    usize::try_from(len).ok()
}

/// The lines `site song` prints for an accepted file: its hash and size
/// for `entry.toml`, and where to place it.
#[must_use]
pub fn lines(bytes: &[u8], audio: &str) -> Vec<String> {
    let hash = sha256(bytes);
    vec![
        format!("sha256 = \"{hash}\""),
        format!("bytes = {}", bytes.len()),
        format!("place it at {audio}/{hash}.mp3, under the site's origin"),
    ]
}

/// The live site, asked for a song's address.
pub trait Served {
    /// A `HEAD` of `url`: its status and its `Content-Length`.
    ///
    /// # Errors
    ///
    /// Why the live site could not be asked.
    fn head(&self, url: &str) -> Result<(u16, Option<u64>), String>;

    /// A `GET` of `url`: its body.
    ///
    /// # Errors
    ///
    /// Why the live site could not be asked, or answered other than 200.
    fn get(&self, url: &str) -> Result<Vec<u8>, String>;
}

/// The live site, by `curl`.
pub struct Curl;

impl Curl {
    /// Runs `curl` with `args` and the address, its standard output.
    fn run(args: &[&str], url: &str) -> Result<Vec<u8>, String> {
        let out = Command::new("curl")
            .args(args)
            .arg(url)
            .output()
            .map_err(|err| format!("cannot run curl: {err}"))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            let said = String::from_utf8_lossy(&out.stderr);
            Err(format!("curl failed: {}", crate::source::one_line(&said)))
        }
    }
}

impl Served for Curl {
    fn head(&self, url: &str) -> Result<(u16, Option<u64>), String> {
        let out = Self::run(
            &[
                "--silent",
                "--show-error",
                "--head",
                "--max-time",
                "30",
                "--output",
                "/dev/null",
                "--write-out",
                "%{http_code} %header{content-length}",
            ],
            url,
        )?;
        head_line(&String::from_utf8_lossy(&out))
    }

    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        Self::run(
            &["--silent", "--show-error", "--fail", "--max-time", "300"],
            url,
        )
    }
}

/// The status and the `Content-Length` of what `curl --write-out
/// '%{http_code} %header{content-length}'` printed: the length is absent
/// where the answer had none.
fn head_line(line: &str) -> Result<(u16, Option<u64>), String> {
    let mut words = line.split_whitespace();
    let status = words
        .next()
        .and_then(|word| word.parse().ok())
        .ok_or_else(|| format!("curl printed no status: {line:?}"))?;
    let length = match words.next() {
        None => None,
        Some(word) => Some(
            word.parse()
                .map_err(|_| format!("curl printed no length: {line:?}"))?,
        ),
    };
    Ok((status, length))
}

/// The address under the origin at which `entry`'s song is served, and the
/// song, where it has one.
fn address<'a>(entry: &'a Entry, settings: &Settings) -> Option<(String, &'a crate::source::Song)> {
    let song = entry.facts.song.as_ref()?;
    let url = format!("{}{}/{}.mp3", settings.origin, settings.audio, song.sha256);
    Some((url, song))
}

/// Every song of `entries` served as its entry says, by one `HEAD` each:
/// answering 200 with a `Content-Length` of the entry's `bytes`. None is
/// asked where no entry has a song.
///
/// # Errors
///
/// One line for each song not so served.
pub fn proven(
    entries: &[Entry],
    settings: &Settings,
    served: &dyn Served,
) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for entry in entries {
        let Some((url, song)) = address(entry, settings) else {
            continue;
        };
        let answered = match served.head(&url) {
            Ok((200, Some(length))) if length == song.bytes => continue,
            Ok((200, Some(length))) => format!("answered 200 with {length} bytes"),
            Ok((200, None)) => "answered 200 with no Content-Length".to_owned(),
            Ok((status, _)) => format!("answered {status}"),
            Err(why) => why,
        };
        problems.push(format!(
            "entries/{}: its song is not served at {url} as {} bytes ({answered}); \
             place it, then publish",
            entry.slug, song.bytes
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// One entry's song fetched whole from the live site and compared with its
/// entry: a line saying both match.
///
/// # Errors
///
/// That the entry has no song, that it could not be fetched, or which of
/// its hash and size differs.
pub fn served(entry: &Entry, settings: &Settings, served: &dyn Served) -> Result<String, String> {
    let (url, song) = address(entry, settings)
        .ok_or_else(|| format!("entries/{}: this entry has no song", entry.slug))?;
    let bytes = served
        .get(&url)
        .map_err(|why| format!("entries/{}: {url} could not be fetched: {why}", entry.slug))?;
    let mut differs = Vec::new();
    if bytes.len() as u64 != song.bytes {
        differs.push(format!(
            "size differs: the entry says {} bytes, the site serves {}",
            song.bytes,
            bytes.len()
        ));
    }
    let hash = sha256(&bytes);
    if hash != song.sha256 {
        differs.push(format!(
            "sha256 differs: the entry says {}, the site serves {hash}",
            song.sha256
        ));
    }
    if differs.is_empty() {
        Ok(format!(
            "entries/{}: {url} serves the entry's song, its sha256 and size match",
            entry.slug
        ))
    } else {
        Err(format!(
            "entries/{}: {url}: {}",
            entry.slug,
            differs.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::sha256;

    /// The committed silent fixture: two seconds of MPEG 1 Layer III, mono,
    /// 44,100 Hz, 32 kbit/s, with no tag.
    fn silence() -> Vec<u8> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../test/song/silence.mp3");
        std::fs::read(path).expect("the committed fixture tools/test/song/silence.mp3")
    }

    /// One frame: the three header bytes after the sync byte, then zero
    /// bytes to `len`, the frame's whole length.
    fn frame(b1: u8, b2: u8, b3: u8, len: usize) -> Vec<u8> {
        let mut f = vec![0xff, b1, b2, b3];
        f.resize(len, 0);
        f
    }

    /// The second header byte for a version (`0b11` MPEG 1, `0b10` MPEG 2,
    /// `0b00` MPEG 2.5, `0b01` reserved) and a layer (`0b01` is III), with
    /// no CRC.
    fn b1(version: u8, layer: u8) -> u8 {
        0xe0 | (version << 3) | (layer << 1) | 1
    }

    /// The third header byte for a bitrate index, a sample-rate index and
    /// the padding bit.
    fn b2(bitrate: u8, rate: u8, pad: u8) -> u8 {
        (bitrate << 4) | (rate << 2) | (pad << 1)
    }

    /// Three frames in a row, as one file.
    fn three(f: &[u8]) -> Vec<u8> {
        f.repeat(3)
    }

    fn refused(bytes: &[u8]) -> String {
        examine(bytes).expect_err("the file should be refused")
    }

    fn is_not_an_mp3(bytes: &[u8]) {
        let why = refused(bytes);
        assert!(why.contains("not an MP3"), "{why}");
        assert!(!why.contains("-map_metadata"), "no tag is named: {why}");
    }

    fn names_tag(bytes: &[u8], tag: &str) {
        let why = refused(bytes);
        assert!(why.contains(tag), "{why}");
        assert!(why.contains("-map_metadata -1"), "{why}");
    }

    #[test]
    fn the_fixture_is_a_bare_mp3_of_about_8_kb() {
        let silence = silence();
        assert!(silence.starts_with(&[0xff, 0xfb]) || silence.starts_with(&[0xff, 0xf3]));
        assert!((7_000..9_000).contains(&silence.len()), "{}", silence.len());
    }

    #[test]
    fn the_ceiling_is_20_mib() {
        assert_eq!(CEILING, 20_971_520);
    }

    #[test]
    fn the_silent_fixture_is_accepted() {
        assert_eq!(examine(&silence()), Ok(()));
    }

    #[test]
    fn each_tag_is_refused_by_name_with_how_to_strip_it() {
        let silence = silence();

        let mut id3v2 = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        id3v2.extend(&silence);
        names_tag(&id3v2, "ID3");

        let mut id3v1 = silence.clone();
        id3v1.extend(b"TAG");
        id3v1.extend([0; 125]);
        names_tag(&id3v1, "ID3");

        let mut footer = silence.clone();
        footer.extend(b"3DI");
        footer.extend([0; 7]);
        names_tag(&footer, "ID3");

        let mut ape = silence;
        ape.extend(b"APETAGEX");
        ape.extend([0; 24]);
        names_tag(&ape, "APE");
    }

    #[test]
    fn a_file_that_is_not_audio_is_not_an_mp3() {
        is_not_an_mp3(b"RIFF\x24\x00\x00\x00WAVEfmt ");
        is_not_an_mp3(b"A song's words, not its sound.\n");
    }

    #[test]
    fn bytes_after_the_last_frame_are_refused() {
        let mut bytes = silence();
        bytes.extend(b"and then some other bytes");
        is_not_an_mp3(&bytes);
    }

    #[test]
    fn frames_of_each_version_are_accepted_by_their_own_length() {
        // MPEG 1, 44,100 Hz, 128 kbit/s: floor(144 x 128000 / 44100) = 417.
        let mpeg1 = frame(b1(0b11, 0b01), b2(9, 0, 0), 0, 417);
        assert_eq!(examine(&three(&mpeg1)), Ok(()));

        // Padded, one byte longer.
        let padded = frame(b1(0b11, 0b01), b2(9, 0, 1), 0, 418);
        assert_eq!(examine(&three(&padded)), Ok(()));

        // MPEG 2, 22,050 Hz, 64 kbit/s: floor(72 x 64000 / 22050) = 208.
        let mpeg2 = frame(b1(0b10, 0b01), b2(8, 0, 0), 0, 208);
        assert_eq!(examine(&three(&mpeg2)), Ok(()));

        // MPEG 2.5, 8,000 Hz, 8 kbit/s: floor(72 x 8000 / 8000) = 72.
        let mpeg25 = frame(b1(0b00, 0b01), b2(1, 2, 0), 0, 72);
        assert_eq!(examine(&three(&mpeg25)), Ok(()));
    }

    #[test]
    fn mpeg_2_frames_as_long_as_mpeg_1s_formula_would_make_them_are_refused() {
        let wrong = frame(b1(0b10, 0b01), b2(8, 0, 0), 0, 417);
        is_not_an_mp3(&three(&wrong));
    }

    #[test]
    fn a_second_frame_with_an_invalid_header_is_refused() {
        let first = frame(b1(0b11, 0b01), b2(9, 0, 0), 0, 417);
        let headers = [
            ("reserved version", b1(0b01, 0b01), b2(9, 0, 0)),
            ("layer II", b1(0b11, 0b10), b2(9, 0, 0)),
            ("layer I", b1(0b11, 0b11), b2(9, 0, 0)),
            ("reserved layer", b1(0b11, 0b00), b2(9, 0, 0)),
            ("bitrate index 0", b1(0b11, 0b01), b2(0, 0, 0)),
            ("bitrate index 15", b1(0b11, 0b01), b2(15, 0, 0)),
            ("sample-rate index 3", b1(0b11, 0b01), b2(9, 3, 0)),
        ];
        for (what, h1, h2) in headers {
            let mut bytes = first.clone();
            bytes.extend(frame(h1, h2, 0, 417));
            let why = refused(&bytes);
            assert!(why.contains("not an MP3"), "{what}: {why}");
        }
    }

    #[test]
    fn a_cut_last_byte_and_an_empty_file_are_refused() {
        let silence = silence();
        is_not_an_mp3(&silence[..silence.len() - 1]);
        is_not_an_mp3(&[]);
    }

    #[test]
    fn the_site_is_no_stricter_than_the_host() {
        // One valid frame alone.
        assert_eq!(examine(&frame(b1(0b11, 0b01), b2(9, 0, 0), 0, 417)), Ok(()));

        // The protection bit clear means a CRC follows; it is not checked.
        let crc = frame(b1(0b11, 0b01) & !1, b2(9, 0, 0), 0, 417);
        assert_eq!(examine(&three(&crc)), Ok(()));

        // The reserved emphasis, 0b10, is not examined.
        let emphasis = frame(b1(0b11, 0b01), b2(9, 0, 0), 0b10, 417);
        assert_eq!(examine(&three(&emphasis)), Ok(()));
    }

    #[test]
    fn an_input_shorter_than_the_tag_it_would_mark_names_no_tag() {
        is_not_an_mp3(b"I");
        is_not_an_mp3(b"ID");
        is_not_an_mp3(b"ID3");

        let mut id3v1 = b"TAG".to_vec();
        id3v1.extend([0; 124]);
        is_not_an_mp3(&id3v1);

        let mut footer = b"3DI".to_vec();
        footer.extend([0; 6]);
        is_not_an_mp3(&footer);
    }

    #[test]
    fn a_file_over_the_ceiling_is_refused_before_anything_else_is_read() {
        let over = vec![0; usize::try_from(CEILING).unwrap() + 1];
        let why = refused(&over);
        assert!(why.contains("larger than 20 MiB"), "{why}");
    }

    #[test]
    fn a_length_alone_is_held_to_the_ceiling() {
        assert_eq!(within_ceiling(CEILING), Ok(()));
        let why = within_ceiling(CEILING + 1).unwrap_err();
        assert!(why.contains("larger than 20 MiB"), "{why}");
        assert_eq!(
            refused(&vec![0; usize::try_from(CEILING).unwrap() + 1]),
            why
        );
    }

    #[test]
    fn the_lines_are_the_hash_the_size_and_where_to_place_it() {
        let silence = silence();
        let hash = sha256(&silence);
        assert_eq!(
            lines(&silence, "/audio"),
            [
                format!("sha256 = \"{hash}\""),
                format!("bytes = {}", silence.len()),
                format!("place it at /audio/{hash}.mp3, under the site's origin"),
            ]
        );
    }

    use crate::source::{Entry, Facts, Settings};
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// The live site, made up: each address answers from a map, and each
    /// address asked is kept, in the order asked.
    #[derive(Default)]
    struct StandIn {
        heads: HashMap<String, Result<(u16, Option<u64>), String>>,
        bodies: HashMap<String, Result<Vec<u8>, String>>,
        asked: RefCell<Vec<String>>,
    }

    impl Served for StandIn {
        fn head(&self, url: &str) -> Result<(u16, Option<u64>), String> {
            self.asked.borrow_mut().push(format!("HEAD {url}"));
            self.heads.get(url).cloned().unwrap_or(Ok((404, None)))
        }

        fn get(&self, url: &str) -> Result<Vec<u8>, String> {
            self.asked.borrow_mut().push(format!("GET {url}"));
            self.bodies
                .get(url)
                .cloned()
                .unwrap_or_else(|| Err("answered 404".to_owned()))
        }
    }

    fn settings() -> Settings {
        toml::from_str(
            "origin = \"https://x.example\"\nrepository = \"https://r.example\"\n\
             raw = \"https://raw.example\"\ndescription = \"d\"\nsummary = \"s\"\n\
             founded = 2026-11-25\naudio = \"/audio\"\ncounts = \"/counts\"\n",
        )
        .expect("made-up settings")
    }

    /// An entry whose song is `bytes`, as `site song` would name it.
    fn entry_with(bytes: &[u8]) -> Entry {
        let facts: Facts = toml::from_str(&format!(
            "number = 0\nname = \"Salt\"\nface = \"salt\"\nline = \"A quiet moment.\"\npublished = 2026-11-25\n\
             [song]\ntitle = \"Silence\"\nsha256 = \"{}\"\nbytes = {}\n",
            sha256(bytes),
            bytes.len()
        ))
        .expect("made-up facts");
        Entry {
            slug: "0-salt".to_owned(),
            facts,
            sections: Vec::new(),
            lyrics: None,
            instructions: None,
            apart: None,
        }
    }

    fn entry_without_a_song() -> Entry {
        let mut entry = entry_with(b"x");
        entry.facts.song = None;
        entry
    }

    fn address(bytes: &[u8]) -> String {
        format!("https://x.example/audio/{}.mp3", sha256(bytes))
    }

    #[test]
    fn a_song_served_whole_matches_its_entry() {
        let silence = silence();
        let mut live = StandIn::default();
        live.bodies.insert(address(&silence), Ok(silence.clone()));
        let said = served(&entry_with(&silence), &settings(), &live).expect("it matches");
        assert!(said.contains("match"), "{said}");
        assert_eq!(*live.asked.borrow(), [format!("GET {}", address(&silence))]);
    }

    #[test]
    fn a_song_served_with_other_bytes_says_which_differs() {
        let silence = silence();
        let url = address(&silence);

        // The same size, other bytes: the hash differs, the size does not.
        let mut same_size = silence.clone();
        same_size[100] ^= 0xff;
        let mut live = StandIn::default();
        live.bodies.insert(url.clone(), Ok(same_size));
        let why = served(&entry_with(&silence), &settings(), &live).expect_err("hash differs");
        assert!(why.contains("sha256 differs"), "{why}");
        assert!(!why.contains("size differs"), "{why}");

        // Fewer bytes: the size differs, and so does the hash.
        let mut live = StandIn::default();
        live.bodies
            .insert(url.clone(), Ok(silence[..silence.len() - 1].to_vec()));
        let why = served(&entry_with(&silence), &settings(), &live).expect_err("size differs");
        assert!(why.contains("size differs"), "{why}");

        // A request that fails is said as it failed.
        let mut live = StandIn::default();
        live.bodies
            .insert(url, Err("connection refused".to_owned()));
        let why = served(&entry_with(&silence), &settings(), &live).expect_err("refused");
        assert!(why.contains("connection refused"), "{why}");
    }

    #[test]
    fn an_entry_without_a_song_has_none_to_be_served() {
        let live = StandIn::default();
        let why = served(&entry_without_a_song(), &settings(), &live).expect_err("no song");
        assert!(why.contains("no song"), "{why}");
        assert!(live.asked.borrow().is_empty());
    }

    #[test]
    fn a_song_is_proven_by_one_head_answering_200_with_its_size() {
        let silence = silence();
        let mut live = StandIn::default();
        live.heads
            .insert(address(&silence), Ok((200, Some(silence.len() as u64))));
        proven(&[entry_with(&silence)], &settings(), &live).expect("proven");
        assert_eq!(
            *live.asked.borrow(),
            [format!("HEAD {}", address(&silence))]
        );
    }

    #[test]
    fn a_song_not_served_as_its_entry_says_stops_the_proof_with_the_reason() {
        let silence = silence();
        let url = address(&silence);
        let size = silence.len();
        let refusal = |answer: Result<(u16, Option<u64>), String>, said: &str| {
            let mut live = StandIn::default();
            live.heads.insert(url.clone(), answer);
            let problems = proven(&[entry_with(&silence)], &settings(), &live).expect_err(said);
            let want_start =
                format!("entries/0-salt: its song is not served at {url} as {size} bytes (");
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].starts_with(&want_start), "{problems:?}");
            assert!(
                problems[0].ends_with("); place it, then publish"),
                "{problems:?}"
            );
            assert!(problems[0].contains(said), "{problems:?}");
        };
        refusal(Ok((404, None)), "404");
        refusal(Ok((200, Some(size as u64 + 1))), &format!("{}", size + 1));
        refusal(Ok((200, None)), "no Content-Length");
        refusal(
            Err("could not resolve host".to_owned()),
            "could not resolve host",
        );
    }

    #[test]
    fn with_no_song_in_any_entry_nothing_is_asked() {
        let live = StandIn::default();
        proven(&[entry_without_a_song()], &settings(), &live).expect("nothing to prove");
        proven(&[], &settings(), &live).expect("no entries");
        assert!(live.asked.borrow().is_empty());
    }

    #[test]
    fn curls_head_line_is_a_status_and_where_given_a_length() {
        assert_eq!(head_line("200 8123"), Ok((200, Some(8123))));
        assert_eq!(head_line("404 "), Ok((404, None)));
        assert_eq!(head_line("200"), Ok((200, None)));
        assert!(head_line("").is_err());
        assert!(head_line("200 many").is_err());
    }
}
