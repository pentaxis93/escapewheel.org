//! A small zip reader for packages: the central directory, stored and
//! deflated entries, each checked against its CRC-32.

use crate::bytes::{Result, err, slice, u16_at, u32_at};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    method: u16,
    crc: u32,
    compressed: usize,
    size: usize,
    local: usize,
}

pub struct Zip<'a> {
    data: &'a [u8],
    pub entries: Vec<Entry>,
}

const EOCD: u32 = 0x0605_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const LOCAL: u32 = 0x0403_4b50;

impl<'a> Zip<'a> {
    pub fn open(data: &'a [u8]) -> Result<Zip<'a>> {
        if data.len() < 22 {
            return err("not a zip file: too short");
        }
        let lowest = data.len().saturating_sub(22 + 65_535);
        let mut at = data.len() - 22;
        let eocd = loop {
            if u32_at(data, at)? == EOCD {
                break at;
            }
            if at == lowest {
                return err("not a zip file: no end of central directory");
            }
            at -= 1;
        };
        let count = u16_at(data, eocd + 10)? as usize;
        let dir_size = u32_at(data, eocd + 12)? as usize;
        let dir_at = u32_at(data, eocd + 16)? as usize;
        if count == 0xffff || dir_at == 0xffff_ffff || dir_size == 0xffff_ffff {
            return err("zip64 packages are not supported");
        }
        let mut entries = Vec::with_capacity(count);
        let mut at = dir_at;
        for _ in 0..count {
            if u32_at(data, at)? != CENTRAL {
                return err(format!("bad central directory entry at {at}"));
            }
            let flags = u16_at(data, at + 8)?;
            let method = u16_at(data, at + 10)?;
            let crc = u32_at(data, at + 16)?;
            let compressed = u32_at(data, at + 20)? as usize;
            let size = u32_at(data, at + 24)? as usize;
            let name_len = u16_at(data, at + 28)? as usize;
            let extra_len = u16_at(data, at + 30)? as usize;
            let comment_len = u16_at(data, at + 32)? as usize;
            let local = u32_at(data, at + 42)? as usize;
            if flags & 0x0001 != 0 {
                return err("encrypted zip entries are not supported");
            }
            let name = String::from_utf8(slice(data, at + 46, name_len)?.to_vec())
                .or_else(|_| err("a zip entry's name is not UTF-8"))?;
            entries.push(Entry {
                name,
                method,
                crc,
                compressed,
                size,
                local,
            });
            at += 46 + name_len + extra_len + comment_len;
        }
        Ok(Zip { data, entries })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.name.as_str())
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>> {
        let data = self.data;
        if u32_at(data, entry.local)? != LOCAL {
            return err(format!("bad local header for {}", entry.name));
        }
        let name_len = u16_at(data, entry.local + 26)? as usize;
        let extra_len = u16_at(data, entry.local + 28)? as usize;
        let raw = slice(
            data,
            entry.local + 30 + name_len + extra_len,
            entry.compressed,
        )?;
        let bytes = match entry.method {
            0 => raw.to_vec(),
            // Inflated no further than the size the directory gives it.
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, entry.size)
                .or_else(|e| err(format!("{} does not inflate: {e:?}", entry.name)))?,
            m => return err(format!("{} uses compression method {m}", entry.name)),
        };
        if bytes.len() != entry.size {
            return err(format!("{} has the wrong size", entry.name));
        }
        if crc32(&bytes) != entry.crc {
            return err(format!("{} fails its CRC-32", entry.name));
        }
        Ok(bytes)
    }

    pub fn read_name(&self, name: &str) -> Result<Vec<u8>> {
        match self.find(name) {
            Some(e) => self.read(e),
            None => err(format!("the package holds no {name}")),
        }
    }
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::crc32;

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
}
