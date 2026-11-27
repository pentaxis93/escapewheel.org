//! The resource table (`resources.arsc`): every resource by its type, name
//! and configuration, with its value.

use crate::bytes::{Chunk, Result, chunk_at, err, slice, u8_at, u16_at, u32_at};
use crate::config::Config;
use crate::strpool::{STRING_POOL, StringPool};

const TABLE: u16 = 0x0002;
const PACKAGE: u16 = 0x0200;
const TYPE: u16 = 0x0201;
const SPARSE: u8 = 0x01;
const OFFSET16: u8 = 0x02;
const COMPLEX: u16 = 0x0001;
const COMPACT: u16 = 0x0008;

/// A typed value, as Res_value holds it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    String(String),
    Reference(u32),
    Int(i32),
    Hex(u32),
    Bool(bool),
    /// A colour as 0xAARRGGBB.
    Color(u32),
    /// An f32, kept as its bits.
    Float(u32),
    Dimension(u32),
    Fraction(u32),
    /// A bag of values (a style, an array, plurals); kept by name only.
    Complex,
    Other(u8, u32),
}

impl Value {
    pub fn from_res(kind: u8, data: u32, strings: &StringPool) -> Value {
        match kind {
            0x01 | 0x07 => Value::Reference(data),
            0x03 => match strings.get(data) {
                Some(s) => Value::String(s.to_string()),
                None => Value::Other(kind, data),
            },
            0x04 => Value::Float(data),
            0x05 => Value::Dimension(data),
            0x06 => Value::Fraction(data),
            0x10 => Value::Int(data as i32),
            0x11 => Value::Hex(data),
            0x12 => Value::Bool(data != 0),
            0x1c..=0x1f => Value::Color(data),
            _ => Value::Other(kind, data),
        }
    }

    /// The value as it would be written in a resource's XML.
    pub fn display(&self, table: Option<&Table>) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Reference(0) => "@null".to_string(),
            Value::Reference(id) => match table.and_then(|t| t.name_of(*id)) {
                Some((kind, name)) => format!("@{kind}/{name}"),
                None => format!("@0x{id:08x}"),
            },
            Value::Int(i) => i.to_string(),
            Value::Hex(h) => format!("0x{h:08x}"),
            Value::Bool(b) => b.to_string(),
            Value::Color(c) => format!("#{c:08x}"),
            Value::Float(bits) => format!("{}", f32::from_bits(*bits)),
            Value::Dimension(d) => {
                let unit = ["px", "dp", "sp", "pt", "in", "mm"]
                    .get((d & 0xf) as usize)
                    .unwrap_or(&"");
                format!("{}{unit}", complex_to_float(*d))
            }
            Value::Fraction(f) => {
                let unit = if f & 0xf == 1 { "%p" } else { "%" };
                format!("{}{unit}", complex_to_float(*f) * 100.0)
            }
            Value::Complex => "(complex)".to_string(),
            Value::Other(kind, data) => format!("(type 0x{kind:02x}) 0x{data:08x}"),
        }
    }
}

fn complex_to_float(c: u32) -> f32 {
    const MULTS: [f32; 4] = [
        1.0 / 256.0,
        1.0 / 32_768.0,
        1.0 / 8_388_608.0,
        1.0 / 2_147_483_648.0,
    ];
    ((c & 0xffff_ff00) as i32) as f32 * MULTS[((c >> 4) & 3) as usize]
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Resource {
    pub kind: String,
    pub name: String,
    pub config: Config,
    pub id: u32,
    pub value: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    pub package: String,
    pub resources: Vec<Resource>,
}

fn children(data: &[u8], from: usize, end: usize) -> Result<Vec<Chunk>> {
    let mut out = Vec::new();
    let mut at = from;
    while at + 8 <= end {
        let c = chunk_at(data, at)?;
        if c.end() > end {
            return err(format!("chunk at {at} runs past its parent"));
        }
        out.push(c);
        at = c.end();
    }
    Ok(out)
}

impl Table {
    pub fn parse(data: &[u8]) -> Result<Table> {
        let top = chunk_at(data, 0)?;
        if top.kind != TABLE {
            return err("resources.arsc does not start with a resource table");
        }
        let mut strings = StringPool::default();
        let mut table = Table::default();
        for c in children(data, top.body(), top.end())? {
            match c.kind {
                STRING_POOL => strings = StringPool::parse(data, c)?,
                PACKAGE => table.parse_package(data, c, &strings)?,
                _ => {}
            }
        }
        table.resources.sort();
        Ok(table)
    }

    fn parse_package(&mut self, data: &[u8], c: Chunk, strings: &StringPool) -> Result<()> {
        let id = u32_at(data, c.at + 8)?;
        let raw_name = slice(data, c.at + 12, 256)?;
        let units: Vec<u16> = raw_name
            .chunks(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .take_while(|&u| u != 0)
            .collect();
        if self.package.is_empty() {
            self.package = String::from_utf16_lossy(&units);
        }
        let type_strings = StringPool::parse(
            data,
            chunk_at(data, c.at + u32_at(data, c.at + 268)? as usize)?,
        )?;
        let key_strings = StringPool::parse(
            data,
            chunk_at(data, c.at + u32_at(data, c.at + 276)? as usize)?,
        )?;
        let type_id_offset = if c.header_size >= 288 {
            u32_at(data, c.at + 284)?
        } else {
            0
        };
        for t in children(data, c.body(), c.end())? {
            if t.kind != TYPE {
                continue;
            }
            let type_id = u8_at(data, t.at + 8)? as u32;
            let flags = u8_at(data, t.at + 9)?;
            let count = u32_at(data, t.at + 12)? as usize;
            let entries_start = u32_at(data, t.at + 16)? as usize;
            let config = Config::parse(data, t.at + 20)?;
            let kind = match type_strings.get(type_id.wrapping_sub(1).wrapping_sub(type_id_offset))
            {
                Some(k) => k.to_string(),
                None => return err(format!("type {type_id} has no name")),
            };
            let mut offsets: Vec<(u32, usize)> = Vec::new();
            for i in 0..count {
                if flags & SPARSE != 0 {
                    let index = u16_at(data, t.body() + i * 4)? as u32;
                    let offset = u16_at(data, t.body() + i * 4 + 2)? as usize * 4;
                    offsets.push((index, offset));
                } else if flags & OFFSET16 != 0 {
                    let o = u16_at(data, t.body() + i * 2)?;
                    if o != 0xffff {
                        offsets.push((i as u32, o as usize * 4));
                    }
                } else {
                    let o = u32_at(data, t.body() + i * 4)?;
                    if o != 0xffff_ffff {
                        offsets.push((i as u32, o as usize));
                    }
                }
            }
            for (index, offset) in offsets {
                let e = t.at + entries_start + offset;
                let entry_flags = u16_at(data, e + 2)?;
                let (key, value) = if entry_flags & COMPACT != 0 {
                    let key = u16_at(data, e)? as u32;
                    let kind = (entry_flags >> 8) as u8;
                    (key, Value::from_res(kind, u32_at(data, e + 4)?, strings))
                } else {
                    let size = u16_at(data, e)? as usize;
                    let key = u32_at(data, e + 4)?;
                    if entry_flags & COMPLEX != 0 {
                        (key, Value::Complex)
                    } else {
                        let kind = u8_at(data, e + size + 3)?;
                        (
                            key,
                            Value::from_res(kind, u32_at(data, e + size + 4)?, strings),
                        )
                    }
                };
                let name = match key_strings.get(key) {
                    Some(n) => n.to_string(),
                    None => return err(format!("entry {index} of {kind} has no name")),
                };
                self.resources.push(Resource {
                    kind: kind.clone(),
                    name,
                    config: config.clone(),
                    id: (id << 24) | (type_id << 16) | index,
                    value,
                });
            }
        }
        Ok(())
    }

    /// A resource's type and name, by its id.
    pub fn name_of(&self, id: u32) -> Option<(&str, &str)> {
        self.resources
            .iter()
            .find(|r| r.id == id)
            .map(|r| (r.kind.as_str(), r.name.as_str()))
    }
}
