//! Binary XML (`AndroidManifest.xml`, `res/xml/*`), decoded to a tree and
//! written as plain XML.

use crate::arsc::{Table, Value};
use crate::bytes::{Result, chunk_at, err, u8_at, u16_at, u32_at};
use crate::strpool::{STRING_POOL, StringPool};

const XML: u16 = 0x0003;
const START_NAMESPACE: u16 = 0x0100;
const END_NAMESPACE: u16 = 0x0101;
const START_ELEMENT: u16 = 0x0102;
const END_ELEMENT: u16 = 0x0103;
const CDATA: u16 = 0x0104;
const RESOURCE_MAP: u16 = 0x0180;
const NONE: u32 = 0xffff_ffff;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    /// Namespace declarations made on this element, as (prefix, uri).
    pub namespaces: Vec<(String, String)>,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }
}

/// True when the bytes begin as binary XML does.
pub fn is_binary_xml(data: &[u8]) -> bool {
    data.len() >= 8 && u16_at(data, 0) == Ok(XML)
}

pub fn decode(data: &[u8], table: Option<&Table>) -> Result<Element> {
    let top = chunk_at(data, 0)?;
    if top.kind != XML {
        return err("not binary XML");
    }
    let mut strings = StringPool::default();
    let mut resource_ids: Vec<u32> = Vec::new();
    let mut prefixes: Vec<(String, String)> = Vec::new();
    let mut pending: Vec<(String, String)> = Vec::new();
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;
    let mut at = top.body();
    while at + 8 <= top.end() {
        let c = chunk_at(data, at)?;
        let body = c.body();
        match c.kind {
            STRING_POOL => strings = StringPool::parse(data, c)?,
            RESOURCE_MAP => {
                resource_ids = (0..(c.size - c.header_size) / 4)
                    .map(|i| u32_at(data, body + i * 4))
                    .collect::<Result<_>>()?;
            }
            START_NAMESPACE => {
                let prefix = string(&strings, u32_at(data, body)?)?;
                let uri = string(&strings, u32_at(data, body + 4)?)?;
                prefixes.push((uri.clone(), prefix.clone()));
                pending.push((prefix, uri));
            }
            END_NAMESPACE => {
                prefixes.pop();
            }
            START_ELEMENT => {
                let name = string(&strings, u32_at(data, body + 4)?)?;
                let attr_start = u16_at(data, body + 8)? as usize;
                let attr_size = u16_at(data, body + 10)? as usize;
                let attr_count = u16_at(data, body + 12)? as usize;
                let mut attrs = Vec::with_capacity(attr_count);
                for i in 0..attr_count {
                    let a = body + attr_start + i * attr_size;
                    let ns = u32_at(data, a)?;
                    let name_index = u32_at(data, a + 4)?;
                    let raw = u32_at(data, a + 8)?;
                    let kind = u8_at(data, a + 15)?;
                    let value_data = u32_at(data, a + 16)?;
                    let mut attr_name = string(&strings, name_index)?;
                    if attr_name.is_empty()
                        && let Some(id) = resource_ids.get(name_index as usize)
                    {
                        attr_name = format!("attr0x{id:08x}");
                    }
                    if ns != NONE {
                        let uri = string(&strings, ns)?;
                        let prefix = prefixes
                            .iter()
                            .rev()
                            .find(|(u, _)| *u == uri)
                            .map(|(_, p)| p.clone())
                            .unwrap_or(uri);
                        attr_name = format!("{prefix}:{attr_name}");
                    }
                    let value = if raw != NONE {
                        string(&strings, raw)?
                    } else {
                        Value::from_res(kind, value_data, &strings).display(table)
                    };
                    attrs.push((attr_name, value));
                }
                stack.push(Element {
                    name,
                    namespaces: std::mem::take(&mut pending),
                    attrs,
                    children: Vec::new(),
                });
            }
            END_ELEMENT => {
                let done = match stack.pop() {
                    Some(e) => e,
                    None => return err("an end element with no start"),
                };
                match stack.last_mut() {
                    Some(parent) => parent.children.push(Node::Element(done)),
                    None => root = Some(done),
                }
            }
            CDATA => {
                let text = string(&strings, u32_at(data, body)?)?;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(Node::Text(text));
                }
            }
            _ => {}
        }
        at = c.end();
    }
    match root {
        Some(r) if stack.is_empty() => Ok(r),
        _ => err("binary XML ends with an element open"),
    }
}

fn string(strings: &StringPool, index: u32) -> Result<String> {
    match strings.get(index) {
        Some(s) => Ok(s.to_string()),
        None => err(format!("no string {index} in the pool")),
    }
}

fn escape(s: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\n' if attribute => out.push_str("&#10;"),
            c => out.push(c),
        }
    }
    out
}

/// Plain XML, two spaces to a level, one attribute per line after the first
/// when an element has several.
pub fn to_xml(root: &Element) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    write_element(root, 0, &mut out);
    out
}

fn write_element(e: &Element, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    out.push_str(&pad);
    out.push('<');
    out.push_str(&e.name);
    let mut attrs: Vec<String> = e
        .namespaces
        .iter()
        .map(|(p, u)| format!("xmlns:{p}=\"{}\"", escape(u, true)))
        .collect();
    attrs.extend(
        e.attrs
            .iter()
            .map(|(n, v)| format!("{n}=\"{}\"", escape(v, true))),
    );
    for (i, a) in attrs.iter().enumerate() {
        if i == 0 {
            out.push(' ');
        } else {
            out.push('\n');
            out.push_str(&pad);
            out.push_str("    ");
        }
        out.push_str(a);
    }
    if e.children.is_empty() {
        out.push_str(" />\n");
        return;
    }
    out.push_str(">\n");
    for child in &e.children {
        match child {
            Node::Element(c) => write_element(c, depth + 1, out),
            Node::Text(t) => {
                let t = t.trim();
                if !t.is_empty() {
                    out.push_str(&"  ".repeat(depth + 1));
                    out.push_str(&escape(t, false));
                    out.push('\n');
                }
            }
        }
    }
    out.push_str(&pad);
    out.push_str("</");
    out.push_str(&e.name);
    out.push_str(">\n");
}
