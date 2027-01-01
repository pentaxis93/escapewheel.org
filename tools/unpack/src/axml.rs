//! Binary XML (`AndroidManifest.xml`, `res/xml/*`), decoded to a tree and
//! written as plain XML.

use crate::arsc::Resource;
use crate::bytes::{STRING_POOL, chunks, slice, string, u16_at, u32_at};

const XML: u16 = 0x0003;
const START_NAMESPACE: u16 = 0x0100;
const END_NAMESPACE: u16 = 0x0101;
const START_ELEMENT: u16 = 0x0102;
const END_ELEMENT: u16 = 0x0103;
const RESOURCE_MAP: u16 = 0x0180;
const NONE: u32 = 0xffff_ffff;
const ANDROID: &str = "http://schemas.android.com/apk/res/android";

/// An element. A name in Android's namespace, the one a manifest uses, is
/// written `android:<name>`.
#[derive(Debug, Default)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Element>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// True when the bytes begin as binary XML does.
pub fn is_binary_xml(data: &[u8]) -> bool {
    u16_at(data, 0) == Ok(XML)
}

/// The document's root. A reference to one of `resources` is written by its
/// type and name, as `@drawable/preview`.
pub fn decode(data: &[u8], resources: &[Resource]) -> Result<Element, String> {
    let [document] = chunks(data)?[..] else {
        return Err("it is not one XML document".into());
    };
    if document.kind != XML {
        return Err("it is not binary XML".into());
    }
    let mut strings = Vec::new();
    // The elements still open, under one that gathers the root.
    let mut open = vec![Element::default()];
    for c in document.children()? {
        match c.kind {
            STRING_POOL => strings = c.strings()?,
            RESOURCE_MAP | START_NAMESPACE | END_NAMESPACE => {}
            START_ELEMENT => open.push(element(c.body(), &strings, resources)?),
            END_ELEMENT => {
                let done = open.pop();
                match (open.last_mut(), done) {
                    (Some(parent), Some(done)) => parent.children.push(done),
                    _ => return Err("an end with no start".into()),
                }
            }
            kind => return Err(format!("a chunk of kind 0x{kind:04x}")),
        }
    }
    match (open.pop(), open.is_empty()) {
        (Some(mut document), true) if document.children.len() == 1 => {
            Ok(document.children.remove(0))
        }
        _ => Err("it does not end as one element".into()),
    }
}

fn element(body: &[u8], strings: &[String], resources: &[Resource]) -> Result<Element, String> {
    let start = u16_at(body, 8)? as usize;
    let size = u16_at(body, 10)? as usize;
    let attrs = (0..u16_at(body, 12)? as usize).map(|i| {
        let a = slice(body, start + i * size, 20)?;
        let mut name = string(strings, u32_at(a, 4)?)?;
        let namespace = u32_at(a, 0)?;
        if namespace != NONE {
            if string(strings, namespace)? != ANDROID {
                return Err(format!("{name} is in a namespace that is not Android's"));
            }
            name.insert_str(0, "android:");
        }
        let (raw, data) = (u32_at(a, 8)?, u32_at(a, 16)?);
        let value = match (raw, a[15]) {
            (NONE, 0x01) => resources.iter().find(|r| r.id == data).map_or_else(
                || format!("@0x{data:08x}"),
                |r| format!("@{}/{}", r.kind, r.name),
            ),
            (NONE, 0x10) => data.cast_signed().to_string(),
            (NONE, 0x12) => (data != 0).to_string(),
            (NONE, kind) => return Err(format!("{name} holds a value of type 0x{kind:02x}")),
            _ => string(strings, raw)?,
        };
        Ok((name, value))
    });
    Ok(Element {
        name: string(strings, u32_at(body, 4)?)?,
        attrs: attrs.collect::<Result<_, String>>()?,
        children: Vec::new(),
    })
}

/// `text` as XML holds it, in an element or between double quotes.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\n', "&#10;")
}

/// The document as plain XML, two spaces to a level, with each attribute
/// after an element's first on its own line.
pub fn to_xml(root: &Element) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    write(root, "", &mut out);
    out
}

fn write(e: &Element, pad: &str, out: &mut String) {
    let attrs: Vec<String> = e
        .attrs
        .iter()
        .map(|(n, v)| format!(" {n}=\"{}\"", escape(v)))
        .collect();
    let attrs = attrs.join(&format!("\n{pad}   "));
    if e.children.is_empty() {
        out.push_str(&format!("{pad}<{}{attrs} />\n", e.name));
        return;
    }
    out.push_str(&format!("{pad}<{}{attrs}>\n", e.name));
    for child in &e.children {
        write(child, &format!("{pad}  "), out);
    }
    out.push_str(&format!("{pad}</{}>\n", e.name));
}
