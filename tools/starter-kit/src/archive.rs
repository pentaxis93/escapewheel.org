//! One checked set of files supplies both the ZIP writer and its readback.

use crate::album;
use std::{
    io::{Read, Seek, Write},
    path::Path,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

pub const MAX_GUIDE: u64 = 64 * 1024;
pub const MAX_GUIDE_PDF: u64 = 8 * 1024 * 1024;

struct Member {
    name: String,
    bytes: Vec<u8>,
}

/// The guide, relative playlist, and recordings in release order.
pub struct Kit(Vec<Member>);

impl Kit {
    /// Read a plain-text guide and the recordings before creating a release candidate.
    ///
    /// # Errors
    ///
    /// Refuses a bad guide, selection, or recording.
    pub fn load(root: &Path, audio: &Path, guide: Vec<u8>) -> Result<Self, String> {
        Self::load_with_pdf(root, audio, guide, None)
    }

    /// Read the text guide, its printable companion, and the recordings.
    ///
    /// # Errors
    ///
    /// Refuses a bad guide, selection, or recording.
    pub fn load_with_pdf(
        root: &Path,
        audio: &Path,
        guide: Vec<u8>,
        pdf: Option<Vec<u8>>,
    ) -> Result<Self, String> {
        let text = std::str::from_utf8(&guide).map_err(|_| "expected a UTF-8 guide")?;
        if guide.len() as u64 > MAX_GUIDE
            || text.trim().is_empty()
            || text
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
        {
            return Err("expected a short plain-text guide".into());
        }
        let mut members = Vec::new();
        if let Some(pdf) = pdf {
            if pdf.len() as u64 > MAX_GUIDE_PDF
                || !matches!(
                    pdf.strip_prefix(b"%PDF-"),
                    Some([b'1' | b'2', b'.', b'0'..=b'9', b'\r' | b'\n', ..])
                )
                || !pdf.trim_ascii_end().ends_with(b"%%EOF")
            {
                return Err(
                    "expected a PDF guide within its size limit with a header and end marker"
                        .into(),
                );
            }
            members.push(Member {
                name: "Guide.pdf".into(),
                bytes: pdf,
            });
        }
        members.push(Member {
            name: "Guide.txt".into(),
            bytes: guide,
        });
        let tracks = album::load(root, audio)?;
        let songs: Vec<_> = tracks
            .into_iter()
            .enumerate()
            .map(|(i, track)| Member {
                name: format!("{:02} {}.mp3", i + 1, track.title),
                bytes: track.bytes,
            })
            .collect();
        let mut playlist = String::new();
        for song in &songs {
            playlist.push_str(&song.name);
            playlist.push('\n');
        }
        members.push(Member {
            name: "Album.m3u8".into(),
            bytes: playlist.into_bytes(),
        });
        members.extend(songs);
        Ok(Self(members))
    }

    /// Write to a new empty file using fixed metadata.
    ///
    /// # Errors
    ///
    /// Returns an error on any failed write, seek, or final flush.
    pub fn write(&self, out: impl Write + Seek) -> Result<(), String> {
        let opts = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .last_modified_time(zip::DateTime::DEFAULT)
            .unix_permissions(0o644);
        let mut zip = ZipWriter::new(out);
        for member in &self.0 {
            zip.start_file(&member.name, opts)
                .map_err(|_| "cannot start ZIP member")?;
            zip.write_all(&member.bytes)
                .map_err(|_| "cannot write ZIP member")?;
        }
        zip.finish()
            .map_err(|_| "cannot finish ZIP")?
            .flush()
            .map_err(|_| "cannot flush ZIP".into())
    }

    /// Read every member back before releasing the file.
    ///
    /// # Errors
    ///
    /// Rejects inconsistent headers, extra members, changed order or bytes.
    pub fn verify(&self, input: impl Read + Seek) -> Result<(), String> {
        let mut zip = zip::ZipArchive::new(input).map_err(|_| "cannot reopen ZIP")?;
        zip.validate_header_consistency()
            .map_err(|_| "inconsistent ZIP headers")?;
        if zip.len() != self.0.len() {
            return Err("unexpected number of ZIP members".into());
        }
        let mut data = Vec::new();
        for (i, expected) in self.0.iter().enumerate() {
            let file = zip.by_index(i).map_err(|_| "cannot open ZIP member")?;
            if !file.is_file()
                || file.name_raw() != expected.name.as_bytes()
                || file.compression() != CompressionMethod::Stored
                || file.size() != expected.bytes.len() as u64
            {
                return Err(format!("expected {} at position {}", expected.name, i + 1));
            }
            data.clear();
            file.take(expected.bytes.len() as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|_| "cannot read ZIP member")?;
            if data != expected.bytes {
                return Err(format!("{} differs from the checked input", expected.name));
            }
        }
        Ok(())
    }
}
