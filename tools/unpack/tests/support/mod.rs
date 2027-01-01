//! Made-up packages for the tests, in the form of Pujie's. No test uses a
//! real face.

use std::io::{Cursor, Write as _};

use zip::write::SimpleFileOptions;

const NONE: u32 = 0xffff_ffff;

/// A package, each part of it open to a test's change.
#[derive(Clone)]
pub struct Package {
    /// `AndroidManifest.xml`, as plain XML.
    pub manifest: String,
    /// Each resource's type, name and value, of one package's table.
    pub resources: Vec<(&'static str, &'static str, String)>,
    /// The first byte of the configuration every resource stands in.
    pub configuration: u8,
    /// The type of every resource's value.
    pub value: u8,
    /// The flags of every string pool.
    pub pool: u32,
    pub files: Vec<(String, Vec<u8>)>,
}

/// A package of a face with one image, called `name` and holding `image`.
pub fn face(name: &'static str, image: &[u8]) -> Package {
    let names = [
        (3, "Pujie"),
        (10, "PujieWatchFaces"),
        (11, "PujieMain"),
        (7, "Amsterdam"),
        (8, "Noord-Holland"),
        (6, "Netherlands"),
    ];
    let certificate = names.map(|(attribute, text)| {
        let der = [0x06, 3, 0x55, 0x04, attribute, 0x0c, text.len() as u8];
        [&der, text.as_bytes()].concat()
    });
    let xml = format!("<WatchFace><Scene><PartImage resource=\"{name}\"/></Scene></WatchFace>\n");
    let mut package = Package {
        manifest: r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"
            package="com.example.watchfacepush.madeup" android:versionCode="7">
            <uses-feature android:name="android.hardware.type.watch"/>
            <uses-sdk android:minSdkVersion="36"/>
            <application android:hasCode="false">
            <property android:name="com.google.wear.watchface.format.version" android:value="4"/>
            </application></manifest>"#
            .to_owned(),
        resources: vec![],
        configuration: 0,
        value: 3,
        pool: 0x100,
        files: vec![("META-INF/MADEUP.RSA".to_owned(), certificate.concat())],
    };
    package.add("drawable", name, &format!("res/drawable/{name}.png"), image);
    package.add("raw", "watchface", "res/raw/watchface.xml", xml.as_bytes());
    package
}

impl Package {
    /// Adds a resource that is a file, and the file.
    pub fn add(&mut self, kind: &'static str, name: &'static str, path: &str, bytes: &[u8]) {
        self.resources.push((kind, name, path.to_owned()));
        self.files.push((path.to_owned(), bytes.to_vec()));
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let deflated = stored.compression_method(zip::CompressionMethod::Deflated);
        let mut add = |name: &str, bytes: &[u8], options| {
            zip.start_file(name, options).unwrap();
            zip.write_all(bytes).unwrap();
        };
        add("AndroidManifest.xml", &axml(&self.manifest), deflated);
        add("resources.arsc", &self.table(), stored);
        for (name, bytes) in &self.files {
            add(name, bytes, stored);
        }
        zip.finish().unwrap().into_inner()
    }

    fn table(&self) -> Vec<u8> {
        let mut values = vec![];
        let mut kinds = vec![];
        let mut names = vec![];
        for (kind, name, value) in &self.resources {
            index(&mut values, value);
            index(&mut kinds, kind);
            index(&mut names, name);
        }
        let mut package = [pool(&kinds, self.pool), pool(&names, self.pool)].concat();
        for (i, kind) in kinds.iter().enumerate() {
            let mine: Vec<_> = self.resources.iter().filter(|r| r.0 == kind).collect();
            let offsets: Vec<u32> = (0..mine.len() as u32).map(|n| n * 16).collect();
            let mut configuration = [0; 64];
            configuration[0] = 64;
            configuration[8] = self.configuration;
            let header = [
                &words(&[i as u32 + 1, mine.len() as u32, 84 + 4 * mine.len() as u32])[..],
                &configuration,
            ];
            let entries = mine.iter().flat_map(|(_, name, value)| {
                let value = index(&mut values, value);
                let name = index(&mut names, name);
                words(&[8, name, u32::from(self.value) << 24 | 8, value])
            });
            let body: Vec<u8> = words(&offsets).into_iter().chain(entries).collect();
            package.extend(chunk(0x0201, &header.concat(), &body));
        }
        let header = [&words(&[0x7f])[..], &[0; 276]].concat();
        let package = chunk(0x0200, &header, &package);
        chunk(
            2,
            &words(&[1]),
            &[pool(&values, self.pool), package].concat(),
        )
    }
}

/// Binary XML of a plain document. An attribute's value is held as a number
/// where it is one, as a reference where it is `@` and a resource's number,
/// and otherwise as a string.
pub fn axml(xml: &str) -> Vec<u8> {
    let document = roxmltree::Document::parse(xml).unwrap();
    let mut strings = vec![];
    let mut body = vec![];
    element(document.root_element(), &mut strings, &mut body);
    chunk(3, &[], &[pool(&strings, 0x100), body].concat())
}

fn element(e: roxmltree::Node, strings: &mut Vec<String>, out: &mut Vec<u8>) {
    let line = words(&[1, NONE]);
    let name = [NONE, index(strings, e.tag_name().name())];
    let mut start = words(&name);
    start.extend(words(&[20 << 16 | 20, e.attributes().len() as u32, 0]));
    for a in e.attributes() {
        let namespace = a.namespace().map_or(NONE, |n| index(strings, n));
        let held = a.value();
        let (raw, kind, data) = if let Ok(number) = held.parse() {
            (NONE, 0x10, number)
        } else if let Some(id) = held.strip_prefix("@0x") {
            (NONE, 0x01, u32::from_str_radix(id, 16).unwrap())
        } else {
            let at = index(strings, held);
            (at, 0x03, at)
        };
        let name = index(strings, a.name());
        start.extend(words(&[namespace, name, raw, kind << 24 | 8, data]));
    }
    out.extend(chunk(0x0102, &line, &start));
    for child in e.children().filter(|c| c.is_element()) {
        element(child, strings, out);
    }
    out.extend(chunk(0x0103, &line, &words(&name)));
}

fn words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn chunk(kind: u16, header: &[u8], body: &[u8]) -> Vec<u8> {
    let start = 8 + header.len() as u32;
    let sizes = words(&[start << 16 | u32::from(kind), start + body.len() as u32]);
    [&sizes, header, body].concat()
}

/// Where a string stands among `strings`, which gains it where it is new.
fn index(strings: &mut Vec<String>, text: &str) -> u32 {
    let at = strings.iter().position(|s| s == text).unwrap_or_else(|| {
        strings.push(text.to_owned());
        strings.len() - 1
    });
    at as u32
}

fn pool(strings: &[String], flags: u32) -> Vec<u8> {
    let (mut offsets, mut data) = (vec![], vec![]);
    for s in strings {
        offsets.push(data.len() as u32);
        data.extend([s.chars().count() as u8, s.len() as u8]);
        data.extend(s.as_bytes());
        data.push(0);
    }
    data.resize(data.len().next_multiple_of(4), 0);
    let start = 28 + 4 * strings.len() as u32;
    let header = words(&[strings.len() as u32, 0, flags, start, 0]);
    chunk(1, &header, &[words(&offsets), data].concat())
}
