//! The resource table (`resources.arsc`). Every resource of a face's package
//! is a string, either a text or the path of a file, and stands in one
//! configuration, the default. A table that holds anything else is refused.

use crate::bytes::{Chunk, STRING_POOL, chunks, slice, string, u16_at, u32_at};

const TABLE: u16 = 0x0002;
const PACKAGE: u16 = 0x0200;
const TYPE: u16 = 0x0201;
const TYPE_SPEC: u16 = 0x0202;
const NO_ENTRY: u32 = 0xffff_ffff;
const STRING: u8 = 0x03;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Resource {
    /// Its type, as `drawable`.
    pub kind: String,
    pub name: String,
    pub id: u32,
    /// A text, or the path of its file in the package.
    pub value: String,
}

/// The table's resources, by type and name.
pub fn resources(data: &[u8]) -> Result<Vec<Resource>, String> {
    let [table] = chunks(data)?[..] else {
        return Err("it is not one resource table".into());
    };
    if table.kind != TABLE {
        return Err("it is not a resource table".into());
    }
    let mut strings = Vec::new();
    let mut out = Vec::new();
    for c in table.children()? {
        match c.kind {
            STRING_POOL => strings = c.strings()?,
            PACKAGE => package(c, &strings, &mut out)?,
            kind => return Err(format!("a chunk of kind 0x{kind:04x}")),
        }
    }
    out.sort();
    Ok(out)
}

fn package(c: Chunk, strings: &[String], out: &mut Vec<Resource>) -> Result<(), String> {
    let id = u32_at(c.data, 8)?;
    // Two pools open a package: its types' names, then its resources'.
    let mut pools = Vec::new();
    for child in c.children()? {
        match child.kind {
            STRING_POOL => pools.push(child.strings()?),
            TYPE_SPEC => {}
            TYPE => {
                let [types, names] = &pools[..] else {
                    return Err("a type before its names".into());
                };
                of_type(child, id, types, names, strings, out)?;
            }
            kind => return Err(format!("a chunk of kind 0x{kind:04x}")),
        }
    }
    Ok(())
}

fn of_type(
    c: Chunk,
    package: u32,
    types: &[String],
    names: &[String],
    strings: &[String],
    out: &mut Vec<Resource>,
) -> Result<(), String> {
    let [type_id, flags] = u16_at(c.data, 8)?.to_le_bytes();
    let kind = string(types, u32::from(type_id).wrapping_sub(1))?;
    // The configuration: its size, then fields that are all zero in the
    // default one.
    let configured = slice(c.data, 24, (u32_at(c.data, 20)? as usize).saturating_sub(4))?
        .iter()
        .any(|&b| b != 0);
    if configured || flags != 0 {
        return Err(format!(
            "a {kind} for one configuration of watch alone, or in a compact form"
        ));
    }
    for index in 0..u32_at(c.data, 12)? {
        let offset = u32_at(c.body(), index as usize * 4)?;
        if offset == NO_ENTRY {
            continue;
        }
        let at = u32_at(c.data, 16)? as usize + offset as usize;
        let size = u16_at(c.data, at)? as usize;
        let flags = u16_at(c.data, at + 2)?;
        let name = string(names, u32_at(c.data, at + 4)?)?;
        if flags != 0 || slice(c.data, at + size + 3, 1)? != [STRING] {
            return Err(format!("{kind}/{name}, which is no string"));
        }
        out.push(Resource {
            kind: kind.clone(),
            name,
            id: package << 24 | u32::from(type_id) << 16 | index,
            value: string(strings, u32_at(c.data, at + size + 4)?)?,
        });
    }
    Ok(())
}
