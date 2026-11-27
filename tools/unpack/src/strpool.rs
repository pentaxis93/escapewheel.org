//! The string pool, shared by the resource table and binary XML.

use crate::bytes::{Chunk, Result, err, slice, u8_at, u16_at, u32_at};

pub const STRING_POOL: u16 = 0x0001;
const UTF8: u32 = 0x0100;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StringPool {
    pub strings: Vec<String>,
}

impl StringPool {
    pub fn parse(data: &[u8], chunk: Chunk) -> Result<StringPool> {
        if chunk.kind != STRING_POOL {
            return err(format!("expected a string pool at {}", chunk.at));
        }
        let at = chunk.at;
        let count = u32_at(data, at + 8)? as usize;
        let flags = u32_at(data, at + 16)?;
        let strings_start = u32_at(data, at + 20)? as usize;
        // The count is the file's word, so nothing is allocated on it: a
        // count beyond the data ends in an error at the first read past it.
        let mut strings = Vec::new();
        for i in 0..count {
            let offset = u32_at(data, chunk.body() + i * 4)? as usize;
            let s = at + strings_start + offset;
            strings.push(if flags & UTF8 != 0 {
                utf8_at(data, s)?
            } else {
                utf16_at(data, s)?
            });
        }
        Ok(StringPool { strings })
    }

    pub fn get(&self, index: u32) -> Option<&str> {
        self.strings.get(index as usize).map(String::as_str)
    }
}

fn utf8_len(data: &[u8], at: usize) -> Result<(usize, usize)> {
    let first = u8_at(data, at)? as usize;
    if first & 0x80 != 0 {
        Ok((((first & 0x7f) << 8) | u8_at(data, at + 1)? as usize, 2))
    } else {
        Ok((first, 1))
    }
}

fn utf8_at(data: &[u8], at: usize) -> Result<String> {
    let (_, n1) = utf8_len(data, at)?;
    let (bytes, n2) = utf8_len(data, at + n1)?;
    let raw = slice(data, at + n1 + n2, bytes)?;
    String::from_utf8(raw.to_vec()).or_else(|_| err(format!("string at {at} is not UTF-8")))
}

fn utf16_at(data: &[u8], at: usize) -> Result<String> {
    let first = u16_at(data, at)? as usize;
    let (len, head) = if first & 0x8000 != 0 {
        (
            (((first & 0x7fff) << 16) | u16_at(data, at + 2)? as usize),
            4,
        )
    } else {
        (first, 2)
    };
    let mut units = Vec::new();
    for i in 0..len {
        units.push(u16_at(data, at + head + i * 2)?);
    }
    String::from_utf16(&units).or_else(|_| err(format!("string at {at} is not UTF-16")))
}

#[cfg(test)]
mod tests {
    use super::StringPool;
    use crate::bytes::chunk_at;

    #[test]
    fn a_count_beyond_the_data_is_an_error_not_an_abort() {
        // A string pool's header claiming 2^32 - 1 strings, with none there.
        let mut d = vec![0x01, 0x00, 28, 0x00, 28, 0, 0, 0];
        d.extend_from_slice(&u32::MAX.to_le_bytes());
        d.extend_from_slice(&[0; 16]);
        let chunk = chunk_at(&d, 0).unwrap();
        assert!(StringPool::parse(&d, chunk).is_err());
    }
}
