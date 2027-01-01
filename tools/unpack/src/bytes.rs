//! What the package's two binary formats, the resource table and binary XML,
//! share: little-endian reads checked against the data's end, chunks, and the
//! string pool. Only what the packages hold is read, and anything else of the
//! formats is an error that names it.

pub fn slice(data: &[u8], at: usize, len: usize) -> Result<&[u8], String> {
    at.checked_add(len)
        .and_then(|end| data.get(at..end))
        .ok_or_else(|| format!("{len} bytes at {at} pass the data's end"))
}

pub fn u16_at(data: &[u8], at: usize) -> Result<u16, String> {
    let b = slice(data, at, 2)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

pub fn u32_at(data: &[u8], at: usize) -> Result<u32, String> {
    let b = slice(data, at, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub const STRING_POOL: u16 = 0x0001;

/// A chunk: its kind, all its bytes, and where its body starts in them.
#[derive(Clone, Copy)]
pub struct Chunk<'a> {
    pub kind: u16,
    pub data: &'a [u8],
    body: usize,
}

impl<'a> Chunk<'a> {
    pub fn body(self) -> &'a [u8] {
        &self.data[self.body..]
    }

    /// The chunks inside this one.
    pub fn children(self) -> Result<Vec<Chunk<'a>>, String> {
        chunks(self.body())
    }

    /// A string pool's strings.
    pub fn strings(self) -> Result<Vec<String>, String> {
        const UTF8: u32 = 0x0100;
        if u32_at(self.data, 16)? & UTF8 == 0 {
            return Err("a string pool that is not in UTF-8".into());
        }
        let start = u32_at(self.data, 20)? as usize;
        // Each length is one byte, or two where the first has its high bit.
        let length = |at: usize| -> Result<(usize, usize), String> {
            let b = slice(self.data, at, 2)?;
            Ok(match b[0] {
                0..=0x7f => (b[0] as usize, at + 1),
                high => (((high & 0x7f) as usize) << 8 | b[1] as usize, at + 2),
            })
        };
        (0..u32_at(self.data, 8)? as usize)
            .map(|i| {
                let at = start + u32_at(self.body(), i * 4)? as usize;
                // The length in UTF-16 comes first, then the length in bytes.
                let (_, at) = length(at)?;
                let (len, at) = length(at)?;
                String::from_utf8(slice(self.data, at, len)?.to_vec())
                    .map_err(|_| "a string that is not UTF-8".to_owned())
            })
            .collect()
    }
}

/// The chunks that fill `data`, one after another.
pub fn chunks(mut data: &[u8]) -> Result<Vec<Chunk<'_>>, String> {
    let mut out = Vec::new();
    while !data.is_empty() {
        let kind = u16_at(data, 0)?;
        let body = u16_at(data, 2)? as usize;
        let size = u32_at(data, 4)? as usize;
        if body < 8 || size < body || size > data.len() {
            return Err(format!("a chunk of kind 0x{kind:04x} with a bad size"));
        }
        let (chunk, rest) = data.split_at(size);
        out.push(Chunk {
            kind,
            data: chunk,
            body,
        });
        data = rest;
    }
    Ok(out)
}

/// The string a pool holds at `index`.
pub fn string(strings: &[String], index: u32) -> Result<String, String> {
    strings
        .get(index as usize)
        .cloned()
        .ok_or_else(|| format!("no string {index} in the pool"))
}
