//! Little-endian reads at offsets, each checked against the buffer's end.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub fn err<T>(message: impl Into<String>) -> Result<T> {
    Err(Error(message.into()))
}

pub fn slice(data: &[u8], at: usize, len: usize) -> Result<&[u8]> {
    match at.checked_add(len) {
        Some(end) if end <= data.len() => Ok(&data[at..end]),
        _ => err(format!(
            "read of {len} bytes at {at} passes the end ({})",
            data.len()
        )),
    }
}

pub fn u8_at(data: &[u8], at: usize) -> Result<u8> {
    Ok(slice(data, at, 1)?[0])
}

pub fn u16_at(data: &[u8], at: usize) -> Result<u16> {
    let b = slice(data, at, 2)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

pub fn u32_at(data: &[u8], at: usize) -> Result<u32> {
    let b = slice(data, at, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A chunk's header, common to the resource table and binary XML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    pub kind: u16,
    pub header_size: usize,
    pub size: usize,
    pub at: usize,
}

pub fn chunk_at(data: &[u8], at: usize) -> Result<Chunk> {
    let kind = u16_at(data, at)?;
    let header_size = u16_at(data, at + 2)? as usize;
    let size = u32_at(data, at + 4)? as usize;
    if header_size < 8 || size < header_size {
        return err(format!("chunk 0x{kind:04x} at {at} has a bad size"));
    }
    slice(data, at, size)?;
    Ok(Chunk {
        kind,
        header_size,
        size,
        at,
    })
}

impl Chunk {
    pub fn body(&self) -> usize {
        self.at + self.header_size
    }

    pub fn end(&self) -> usize {
        self.at + self.size
    }
}
