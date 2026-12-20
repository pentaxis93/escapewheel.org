//! Made-up packages for the tests: a writer for zip files, string pools, the
//! resource table and binary XML, following the formats the unpacker reads.
//! No test uses a real face.

#![allow(dead_code)]

use face_unpack::zip::crc32;

fn u16le(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn u32le(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn pad4(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

/// A zip file; each entry stored or deflated.
pub fn zip(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data, deflate) in entries {
        let body = if *deflate {
            miniz_oxide::deflate::compress_to_vec(data, 6)
        } else {
            data.to_vec()
        };
        let method: u16 = if *deflate { 8 } else { 0 };
        let local = out.len() as u32;
        u32le(&mut out, 0x0403_4b50);
        u16le(&mut out, 20);
        u16le(&mut out, 0);
        u16le(&mut out, method);
        u32le(&mut out, 0);
        u32le(&mut out, crc32(data));
        u32le(&mut out, body.len() as u32);
        u32le(&mut out, data.len() as u32);
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&body);
        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 20);
        u16le(&mut central, 20);
        u16le(&mut central, 0);
        u16le(&mut central, method);
        u32le(&mut central, 0);
        u32le(&mut central, crc32(data));
        u32le(&mut central, body.len() as u32);
        u32le(&mut central, data.len() as u32);
        u16le(&mut central, name.len() as u16);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u32le(&mut central, 0);
        u32le(&mut central, local);
        central.extend_from_slice(name.as_bytes());
    }
    let dir_at = out.len() as u32;
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, entries.len() as u16);
    u16le(&mut out, entries.len() as u16);
    u32le(&mut out, central.len() as u32);
    u32le(&mut out, dir_at);
    u16le(&mut out, 0);
    out
}

/// Strings gathered in the order first asked for.
#[derive(Default)]
pub struct Pool {
    pub strings: Vec<String>,
}

impl Pool {
    pub fn index(&mut self, s: &str) -> u32 {
        if let Some(i) = self.strings.iter().position(|x| x == s) {
            return i as u32;
        }
        self.strings.push(s.to_string());
        (self.strings.len() - 1) as u32
    }

    pub fn bytes(&self, utf8: bool) -> Vec<u8> {
        let mut data = Vec::new();
        let mut offsets = Vec::new();
        for s in &self.strings {
            offsets.push(data.len() as u32);
            if utf8 {
                let units = s.encode_utf16().count();
                for n in [units, s.len()] {
                    if n > 0x7f {
                        data.push(0x80 | (n >> 8) as u8);
                        data.push(n as u8);
                    } else {
                        data.push(n as u8);
                    }
                }
                data.extend_from_slice(s.as_bytes());
                data.push(0);
            } else {
                let units: Vec<u16> = s.encode_utf16().collect();
                u16le(&mut data, units.len() as u16);
                for u in units {
                    u16le(&mut data, u);
                }
                u16le(&mut data, 0);
            }
        }
        pad4(&mut data);
        let mut out = Vec::new();
        let start = 28 + 4 * self.strings.len() as u32;
        u16le(&mut out, 0x0001);
        u16le(&mut out, 28);
        u32le(&mut out, start + data.len() as u32);
        u32le(&mut out, self.strings.len() as u32);
        u32le(&mut out, 0);
        u32le(&mut out, if utf8 { 0x100 } else { 0 });
        u32le(&mut out, start);
        u32le(&mut out, 0);
        for o in offsets {
            u32le(&mut out, o);
        }
        out.extend_from_slice(&data);
        out
    }
}

/// A 64-byte ResTable_config.
#[derive(Clone, Copy, Default)]
pub struct Cfg {
    pub language: [u8; 2],
    pub density: u16,
    pub sdk: u16,
    pub round: u8,
    pub night: u8,
}

impl Cfg {
    pub fn bytes(&self) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(&64u32.to_le_bytes());
        b[8..10].copy_from_slice(&self.language);
        b[14..16].copy_from_slice(&self.density.to_le_bytes());
        b[24..26].copy_from_slice(&self.sdk.to_le_bytes());
        b[29] = self.night;
        b[48] = self.round;
        b
    }
}

/// A resource's value in the made-up table.
#[derive(Clone)]
pub enum Val {
    Str(String),
    Int(u32),
    Color(u32),
}

/// One resource: its type, name, configuration and value.
#[derive(Clone)]
pub struct Res {
    pub kind: &'static str,
    pub name: &'static str,
    pub cfg: Cfg,
    pub value: Val,
}

pub fn res(kind: &'static str, name: &'static str, cfg: Cfg, value: Val) -> Res {
    Res {
        kind,
        name,
        cfg,
        value,
    }
}

pub fn file(path: &str) -> Val {
    Val::Str(path.to_string())
}

fn chunk(kind: u16, header: &[u8], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    u16le(&mut out, kind);
    u16le(&mut out, (8 + header.len()) as u16);
    u32le(&mut out, (8 + header.len() + body.len()) as u32);
    out.extend_from_slice(header);
    out.extend_from_slice(body);
    out
}

/// A resource table for package id 0x7f.
pub fn arsc(package: &str, resources: &[Res]) -> Vec<u8> {
    let mut global = Pool::default();
    let mut types = Pool::default();
    let mut keys = Pool::default();
    for r in resources {
        types.index(r.kind);
    }
    for r in resources {
        keys.index(r.name);
    }
    let mut body = Vec::new();
    for (ti, kind) in types.strings.clone().iter().enumerate() {
        let type_id = (ti + 1) as u8;
        let mine: Vec<&Res> = resources.iter().filter(|r| r.kind == kind).collect();
        let mut names: Vec<&str> = Vec::new();
        for r in &mine {
            if !names.contains(&r.name) {
                names.push(r.name);
            }
        }
        // The type spec.
        let mut header = vec![type_id, 0, 0, 0];
        u32le(&mut header, names.len() as u32);
        let mut spec_body = Vec::new();
        for _ in &names {
            u32le(&mut spec_body, 0);
        }
        body.extend(chunk(0x0202, &header, &spec_body));
        // One type chunk for each configuration.
        let mut cfgs: Vec<Vec<u8>> = Vec::new();
        for r in &mine {
            let b = r.cfg.bytes();
            if !cfgs.contains(&b) {
                cfgs.push(b);
            }
        }
        for cfg in cfgs {
            let mut offsets = Vec::new();
            let mut entries = Vec::new();
            for name in &names {
                match mine
                    .iter()
                    .find(|r| r.name == *name && r.cfg.bytes() == cfg)
                {
                    None => u32le(&mut offsets, 0xffff_ffff),
                    Some(r) => {
                        u32le(&mut offsets, entries.len() as u32);
                        u16le(&mut entries, 8);
                        u16le(&mut entries, 0);
                        u32le(&mut entries, keys.index(r.name));
                        let (dtype, data) = match &r.value {
                            Val::Str(s) => (0x03, global.index(s)),
                            Val::Int(i) => (0x10, *i),
                            Val::Color(c) => (0x1c, *c),
                        };
                        u16le(&mut entries, 8);
                        entries.push(0);
                        entries.push(dtype);
                        u32le(&mut entries, data);
                    }
                }
            }
            let header_len = 8 + 12 + cfg.len();
            let mut header = vec![type_id, 0, 0, 0];
            u32le(&mut header, names.len() as u32);
            u32le(&mut header, (header_len + offsets.len()) as u32);
            header.extend_from_slice(&cfg);
            let mut type_body = offsets;
            type_body.extend_from_slice(&entries);
            body.extend(chunk(0x0201, &header, &type_body));
        }
    }
    let type_pool = types.bytes(false);
    let key_pool = keys.bytes(true);
    let mut pkg_header = Vec::new();
    u32le(&mut pkg_header, 0x7f);
    let mut name = [0u8; 256];
    for (i, u) in package.encode_utf16().enumerate() {
        name[i * 2..i * 2 + 2].copy_from_slice(&u.to_le_bytes());
    }
    pkg_header.extend_from_slice(&name);
    u32le(&mut pkg_header, 288);
    u32le(&mut pkg_header, types.strings.len() as u32);
    u32le(&mut pkg_header, (288 + type_pool.len()) as u32);
    u32le(&mut pkg_header, keys.strings.len() as u32);
    u32le(&mut pkg_header, 0);
    let mut pkg_body = type_pool;
    pkg_body.extend(key_pool);
    pkg_body.extend(body);
    let package_chunk = chunk(0x0200, &pkg_header, &pkg_body);
    let mut table_body = global.bytes(true);
    table_body.extend(package_chunk);
    let mut header = Vec::new();
    u32le(&mut header, 1);
    chunk(0x0002, &header, &table_body)
}

/// An element for binary XML: name, attributes as (namespace uri or "",
/// name, value) and children. A value of the form `int:N` is written typed.
pub struct El {
    pub name: &'static str,
    pub attrs: Vec<(&'static str, &'static str, &'static str)>,
    pub children: Vec<El>,
}

pub fn el(
    name: &'static str,
    attrs: &[(&'static str, &'static str, &'static str)],
    children: Vec<El>,
) -> El {
    El {
        name,
        attrs: attrs.to_vec(),
        children,
    }
}

pub const ANDROID: &str = "http://schemas.android.com/apk/res/android";

/// Binary XML for a document whose root declares the android namespace.
pub fn axml(root: &El) -> Vec<u8> {
    let mut pool = Pool::default();
    let prefix = pool.index("android");
    let uri = pool.index(ANDROID);
    let mut body = Vec::new();
    let line = |b: &mut Vec<u8>| {
        u32le(b, 1);
        u32le(b, 0xffff_ffff);
    };
    let mut ns = Vec::new();
    line(&mut ns);
    let mut ns_body = Vec::new();
    u32le(&mut ns_body, prefix);
    u32le(&mut ns_body, uri);
    body.extend(chunk(0x0100, &ns, &ns_body));
    fn write(e: &El, pool: &mut Pool, out: &mut Vec<u8>) {
        let mut header = Vec::new();
        u32le(&mut header, 1);
        u32le(&mut header, 0xffff_ffff);
        let mut b = Vec::new();
        u32le(&mut b, 0xffff_ffff);
        u32le(&mut b, pool.index(e.name));
        u16le(&mut b, 20);
        u16le(&mut b, 20);
        u16le(&mut b, e.attrs.len() as u16);
        u16le(&mut b, 0);
        u16le(&mut b, 0);
        u16le(&mut b, 0);
        for (ns, name, value) in &e.attrs {
            u32le(
                &mut b,
                if ns.is_empty() {
                    0xffff_ffff
                } else {
                    pool.index(ns)
                },
            );
            u32le(&mut b, pool.index(name));
            if let Some(n) = value.strip_prefix("int:") {
                u32le(&mut b, 0xffff_ffff);
                u16le(&mut b, 8);
                b.push(0);
                b.push(0x10);
                u32le(&mut b, n.parse().unwrap());
            } else {
                let i = pool.index(value);
                u32le(&mut b, i);
                u16le(&mut b, 8);
                b.push(0);
                b.push(0x03);
                u32le(&mut b, i);
            }
        }
        out.extend(chunk(0x0102, &header, &b));
        for c in &e.children {
            write(c, pool, out);
        }
        let mut end = Vec::new();
        u32le(&mut end, 0xffff_ffff);
        u32le(&mut end, pool.index(e.name));
        out.extend(chunk(0x0103, &header, &end));
    }
    write(root, &mut pool, &mut body);
    body.extend(chunk(0x0101, &ns, &ns_body));
    let mut doc_body = pool.bytes(false);
    doc_body.extend(body);
    chunk(0x0003, &[], &doc_body)
}

/// A certificate's naming attribute as DER: the common name `name`.
pub fn common_name(name: &str) -> Vec<u8> {
    let mut der = vec![
        0x06,
        0x03,
        0x55,
        0x04,
        0x03,
        0x0c,
        u8::try_from(name.len()).expect("a short name"),
    ];
    der.extend_from_slice(name.as_bytes());
    der
}

/// A made-up Watch Face Push package, as Pujie signs one: it requires API
/// level 36, holds no code, and its certificate names Pujie. Its face XML
/// is `xml`; `extra` adds files and resources.
pub fn package(xml: &str, extra_files: &[(&'static str, Vec<u8>)], extra_res: &[Res]) -> Vec<u8> {
    let manifest = axml(&el(
        "manifest",
        &[
            ("", "package", "com.example.watchfacepush.madeup"),
            (ANDROID, "versionCode", "int:7"),
        ],
        vec![
            el("uses-sdk", &[(ANDROID, "minSdkVersion", "int:36")], vec![]),
            el(
                "application",
                &[(ANDROID, "hasCode", "false")],
                vec![el(
                    "property",
                    &[
                        (ANDROID, "name", "com.google.wear.watchface.format.version"),
                        (ANDROID, "value", "4"),
                    ],
                    vec![],
                )],
            ),
        ],
    ));
    let mut resources = vec![res(
        "raw",
        "watchface",
        Cfg::default(),
        file("res/raw/watchface.xml"),
    )];
    resources.extend_from_slice(extra_res);
    let table = arsc("com.example.watchfacepush.madeup", &resources);
    let mut entries: Vec<(&str, Vec<u8>, bool)> = vec![
        ("AndroidManifest.xml", manifest, true),
        ("resources.arsc", table, false),
        ("res/raw/watchface.xml", xml.as_bytes().to_vec(), true),
        ("META-INF/MADEUP.RSA", common_name("Pujie"), false),
    ];
    for (name, data) in extra_files {
        entries.push((name, data.clone(), true));
    }
    let refs: Vec<(&str, &[u8], bool)> = entries
        .iter()
        .map(|(n, d, z)| (*n, d.as_slice(), *z))
        .collect();
    zip(&refs)
}
