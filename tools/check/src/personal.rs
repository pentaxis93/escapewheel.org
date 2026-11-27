//! The personal-data check: the sitting's log, the face's XML and strings,
//! and the package's signing certificates.

use std::collections::BTreeSet;

use crate::gap::sources_in;

/// Sources whose values are a person's own data, shown on a capture.
/// `NOT_SENSITIVE` names the exceptions.
const PERSONAL_SOURCES: [&str; 8] = [
    "HEART_RATE",
    "STEP_",
    "WEATHER",
    "COMPLICATION",
    "UNREAD_",
    "NOTIFICATION",
    "ACCELEROMETER_",
    "SENSOR_",
];

/// Sources whose readings the operator holds not to be sensitive, so a
/// capture may show whatever they read.
const NOT_SENSITIVE: [&str; 3] = ["HEART_RATE", "STEP_COUNT", "STEP_GOAL"];

fn is_personal(source: &str) -> bool {
    !NOT_SENSITIVE.contains(&source) && PERSONAL_SOURCES.iter().any(|p| source.starts_with(p))
}

/// The text of an attribute that could be prose: one holding a space and no
/// data source, which leaves out the face's expressions.
fn prose_attribute(value: &str) -> bool {
    value.chars().any(char::is_whitespace) && sources_in(value).is_empty()
}

fn is_ipv4_at(chars: &[char], at: usize) -> Option<usize> {
    let mut i = at;
    for part in 0..4 {
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() && i - start < 3 {
            i += 1;
        }
        if i == start {
            return None;
        }
        if part < 3 {
            if i >= chars.len() || chars[i] != '.' {
                return None;
            }
            i += 1;
        }
    }
    if i < chars.len()
        && (chars[i].is_ascii_digit()
            || (chars[i] == '.' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())))
    {
        return None;
    }
    if i < chars.len() && chars[i] == ':' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        i += 1;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
    }
    Some(i)
}

fn is_ipv6(token: &str) -> bool {
    let colons = token.matches(':').count();
    colons >= 2
        && token
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        && (token.contains("::") || colons >= 5)
}

/// The end of an IPv6 address that starts at `at`, with its zone
/// (`%wlan0`), or `None`. A dot that ends it ends the sentence.
fn ipv6_at(chars: &[char], at: usize) -> Option<usize> {
    let mut i = at;
    while i < chars.len() && (chars[i].is_ascii_hexdigit() || chars[i] == ':' || chars[i] == '.') {
        i += 1;
    }
    while i > at && chars[i - 1] == '.' {
        i -= 1;
    }
    if !is_ipv6(&chars[at..i].iter().collect::<String>()) {
        return None;
    }
    if chars.get(i) == Some(&'%') {
        i += 1;
        while i < chars.len()
            && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-')
        {
            i += 1;
        }
    }
    Some(i)
}

/// The end of a `:port` at `at`, or `at` when there is none.
fn port_at(chars: &[char], at: usize) -> usize {
    if chars.get(at) != Some(&':') || !chars.get(at + 1).is_some_and(|c| c.is_ascii_digit()) {
        return at;
    }
    let mut i = at + 1;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    i
}

/// The end of an mDNS service name (`adb-<serial>-<suffix>`) at `at`, or
/// `None`. adb names a watch's service after its serial number.
fn service_at(chars: &[char], at: usize) -> Option<usize> {
    if !chars[at..].starts_with(&['a', 'd', 'b', '-']) {
        return None;
    }
    let mut i = at + 4;
    while i < chars.len()
        && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '-' | '_' | '.'))
    {
        i += 1;
    }
    while chars[i - 1] == '.' {
        i -= 1;
    }
    Some(i)
}

/// The end of the network address, port or mDNS service name at `at`, or
/// `None`.
fn address_at(chars: &[char], at: usize) -> Option<usize> {
    let before = at.checked_sub(1).map(|b| chars[b]);
    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '.') {
        return None;
    }
    let c = chars[at];
    if c.is_ascii_digit()
        && let Some(end) = is_ipv4_at(chars, at)
    {
        return Some(end);
    }
    // Inside a word joined by these, an address or name is not one.
    if before.is_some_and(|c| matches!(c, ':' | '_' | '-')) {
        return None;
    }
    if c == '[' {
        let end = ipv6_at(chars, at + 1)?;
        return (chars.get(end) == Some(&']')).then(|| port_at(chars, end + 1));
    }
    if (c.is_ascii_hexdigit() || c == ':')
        && let Some(end) = ipv6_at(chars, at)
    {
        return Some(end);
    }
    service_at(chars, at)
}

/// The log with every network address, port and mDNS service name masked.
pub fn mask_log(log: &str) -> String {
    let chars: Vec<char> = log.chars().collect();
    let mut out = String::with_capacity(log.len());
    let mut i = 0;
    while i < chars.len() {
        if let Some(end) = address_at(&chars, i) {
            out.push_str("[address]");
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Every Watch Face Push package name in the log that is not a kept face's.
pub fn foreign_faces(log: &str, kept: &[String]) -> BTreeSet<String> {
    log.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
        .filter(|t| t.contains(".watchfacepush."))
        .map(|t| t.trim_end_matches('.').to_string())
        .filter(|t| !kept.contains(t))
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FaceReport {
    pub complication_slots: usize,
    pub personal_sources: BTreeSet<String>,
    /// Every piece of text the face holds, for a person to read.
    pub texts: BTreeSet<String>,
}

impl FaceReport {
    /// True when no capture of the face can show a person's own data.
    pub fn captures_clear(&self) -> bool {
        self.complication_slots == 0 && self.personal_sources.is_empty()
    }
}

/// True when `bytes` is Android's binary XML (a chunk of type 3 with a
/// header of 8 bytes), which a plain unzip leaves undecoded. Its strings are
/// read once the unpacker has decoded it.
pub fn is_binary_xml(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x03, 0x00, 0x08, 0x00])
}

/// What in the face's XML and the tree's other XML files (its string files,
/// its decoded binary XML and any other) could be personal. `texts` takes
/// every text node and comment, and every attribute that could be prose.
pub fn face(xml: &str, others: &[String]) -> Result<FaceReport, String> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| format!("the face's XML does not parse: {e}"))?;
    let mut r = FaceReport::default();
    for node in doc.descendants() {
        if node.is_element() {
            if node.tag_name().name() == "ComplicationSlot" {
                r.complication_slots += 1;
            }
            for a in node.attributes() {
                for s in sources_in(a.value()) {
                    if is_personal(&s) {
                        r.personal_sources.insert(s);
                    }
                }
                if prose_attribute(a.value()) {
                    r.texts.insert(a.value().to_string());
                }
            }
        } else if node.is_text() || node.is_comment() {
            let t = node.text().unwrap_or("").trim();
            if !t.is_empty() {
                for s in sources_in(t) {
                    if is_personal(&s) {
                        r.personal_sources.insert(s);
                    }
                }
                r.texts.insert(t.to_string());
            }
        }
    }
    for file in others {
        let doc = roxmltree::Document::parse(file)
            .map_err(|e| format!("an XML file of the tree does not parse: {e}"))?;
        for node in doc.descendants() {
            if node.is_text() || node.is_comment() {
                let t = node.text().unwrap_or("").trim();
                if !t.is_empty() {
                    r.texts.insert(t.to_string());
                }
            } else if node.is_element() {
                for a in node.attributes() {
                    if a.value().chars().any(char::is_whitespace) {
                        r.texts.insert(a.value().to_string());
                    }
                }
            }
        }
    }
    Ok(r)
}

const NAME_OIDS: [(&[u8], &str); 7] = [
    (&[0x55, 0x04, 0x03], "CN"),
    (&[0x55, 0x04, 0x0a], "O"),
    (&[0x55, 0x04, 0x0b], "OU"),
    (&[0x55, 0x04, 0x07], "L"),
    (&[0x55, 0x04, 0x08], "ST"),
    (&[0x55, 0x04, 0x06], "C"),
    (
        &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x01],
        "emailAddress",
    ),
];

/// Every name in a certificate's subject or issuer found in the bytes, by a
/// scan for the DER of each naming attribute.
pub fn certificate_names(bytes: &[u8]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (oid, label) in NAME_OIDS {
        let mut pattern = vec![0x06, oid.len() as u8];
        pattern.extend_from_slice(oid);
        let mut at = 0;
        while let Some(pos) = bytes[at..]
            .windows(pattern.len())
            .position(|w| w == pattern.as_slice())
        {
            let v = at + pos + pattern.len();
            at = at + pos + 1;
            let (Some(&tag), Some(&first)) = (bytes.get(v), bytes.get(v + 1)) else {
                continue;
            };
            // DER lengths: short form, or long form in one or two bytes.
            let (len, head) = match first {
                0x00..=0x7f => (first as usize, 2),
                0x81 => (bytes.get(v + 2).map_or(0, |&b| b as usize), 3),
                0x82 => (
                    bytes
                        .get(v + 2..v + 4)
                        .map_or(0, |b| ((b[0] as usize) << 8) | b[1] as usize),
                    4,
                ),
                _ => {
                    out.insert(format!("{label}=(not decoded: length 0x{first:02x})"));
                    continue;
                }
            };
            let Some(value) = bytes.get(v + head..v + head + len) else {
                out.insert(format!("{label}=(not decoded: runs past the data)"));
                continue;
            };
            let text = match tag {
                0x0c | 0x13 | 0x16 | 0x14 => String::from_utf8_lossy(value).into_owned(),
                0x1e => {
                    let units: Vec<u16> = value
                        .chunks(2)
                        .filter(|c| c.len() == 2)
                        .map(|c| u16::from_be_bytes([c[0], c[1]]))
                        .collect();
                    String::from_utf16_lossy(&units)
                }
                _ => format!("(not decoded: string type 0x{tag:02x})"),
            };
            out.insert(format!("{label}={text}"));
        }
    }
    out
}

/// The certificate names in a package: in its raw bytes (the APK signing
/// block) and in every META-INF entry, inflated.
pub fn package_certificates(package: &[u8]) -> Result<BTreeSet<String>, String> {
    let mut names = certificate_names(package);
    let zip = face_unpack::zip::Zip::open(package).map_err(|e| e.to_string())?;
    for entry in zip
        .entries
        .iter()
        .filter(|e| e.name.starts_with("META-INF/"))
    {
        let bytes = zip.read(entry).map_err(|e| e.to_string())?;
        names.extend(certificate_names(&bytes));
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_xml_is_told_from_text() {
        assert!(is_binary_xml(&[
            0x03, 0x00, 0x08, 0x00, 0x10, 0x02, 0x00, 0x00
        ]));
        assert!(!is_binary_xml(b"<?xml version=\"1.0\"?><WatchFace/>"));
        assert!(!is_binary_xml(b""));
    }

    #[test]
    fn addresses_ports_and_service_names_are_masked() {
        let log = "2026-11-25T01:00:00Z connected to 192.168.1.20:41234\n\
                   2026-11-25T01:00:01Z peer fe80::1c2b:3aff:fe4d:5e6f, service adb-ABC123-xyz\n\
                   2026-11-25T01:00:02Z build: CP3A.260905.002, Android 17\n";
        let m = mask_log(log);
        assert!(!m.contains("192.168"), "{m}");
        assert!(!m.contains("41234"));
        assert!(!m.contains("fe80"));
        assert!(!m.contains("adb-ABC123"));
        assert!(m.contains("2026-11-25T01:00:00Z connected to [address]\n"));
        assert!(
            m.contains("CP3A.260905.002"),
            "a build id is not an address: {m}"
        );
        assert!(m.contains("01:00:02Z"));
    }

    #[test]
    fn addresses_are_masked_wherever_they_stand() {
        for (line, kept) in [
            ("peer=fe80::1c2b:3aff:fe4d:5e6f\n", "peer=[address]\n"),
            ("at [fe80::1]:5555 now", "at [address] now"),
            ("at [2001:db8::1].", "at [address]."),
            ("via fe80::1%wlan0.", "via [address]."),
            ("serial=adb-R5CT123", "serial=[address]"),
            (
                "found adb-ABC123-xyz._adb-tls-connect._tcp.",
                "found [address].",
            ),
            ("type _adb-tls-connect._tcp", "type _adb-tls-connect._tcp"),
            (
                "2026-11-25T01:00:02Z screen: 426x426",
                "2026-11-25T01:00:02Z screen: 426x426",
            ),
            ("sha256 ffd9aaa0c74c402b5fc", "sha256 ffd9aaa0c74c402b5fc"),
            ("address:192.168.1.20:41234", "address:[address]"),
        ] {
            assert_eq!(mask_log(line), kept, "{line}");
        }
    }

    #[test]
    fn a_face_name_not_kept_is_flagged() {
        let log = "x first face: the Wheel working Panthera, package com.p.watchfacepush.panthera, sha256 1\n\
                   x step 5: Salt & Void, package com.p.watchfacepush.saltandvoid\n\
                   x stray com.p.watchfacepush.secret.\n";
        let kept = vec![
            "com.p.watchfacepush.saltandvoid".to_string(),
            "com.p.watchfacepush.panthera".to_string(),
        ];
        let foreign: Vec<String> = foreign_faces(log, &kept).into_iter().collect();
        assert_eq!(foreign, ["com.p.watchfacepush.secret"]);
    }

    #[test]
    fn complications_and_personal_sources_are_found() {
        let xml = r#"<WatchFace><Scene><ComplicationSlot slotId="1"/><PartText><Text>[UNREAD_NOTIFICATION_COUNT] new</Text></PartText><PartText><Text>Salt</Text></PartText></Scene></WatchFace>"#;
        let strings = vec![
            r#"<resources><string name="a">For R.</string></resources>"#.to_string(),
            r#"<WatchFaceInfo><Note value="typed by hand"/></WatchFaceInfo>"#.to_string(),
        ];
        let r = face(xml, &strings).unwrap();
        assert_eq!(r.complication_slots, 1);
        assert!(r.personal_sources.contains("UNREAD_NOTIFICATION_COUNT"));
        assert!(!r.captures_clear());
        assert!(r.texts.contains("Salt") && r.texts.contains("For R."));
        assert!(r.texts.contains("typed by hand"));
    }

    #[test]
    fn heart_rate_and_steps_leave_captures_clear() {
        let xml = r#"<WatchFace><Scene><PartText><Text>[HEART_RATE] [STEP_COUNT]/[STEP_GOAL]</Text></PartText><PartText><Text>[STEP_PERCENT]</Text></PartText></Scene></WatchFace>"#;
        let r = face(xml, &[]).unwrap();
        assert_eq!(
            r.personal_sources.into_iter().collect::<Vec<_>>(),
            ["STEP_PERCENT"]
        );
    }

    #[test]
    fn comments_and_prose_attributes_are_texts() {
        let xml = r#"<WatchFace><!-- made for R. Q. --><Scene><Metadata key="note" value="For Rosa Q"/><Group name="hands" x="0"><Transform target="angle" value="[SECOND] * 6"/></Group></Scene></WatchFace>"#;
        let strings = vec![r#"<resources><!-- a note --></resources>"#.to_string()];
        let r = face(xml, &strings).unwrap();
        assert!(r.texts.contains("made for R. Q."), "{:?}", r.texts);
        assert!(r.texts.contains("For Rosa Q"));
        assert!(r.texts.contains("a note"));
        assert!(
            !r.texts.contains("[SECOND] * 6"),
            "an expression is not prose"
        );
        assert!(r.captures_clear());
    }

    #[test]
    fn certificate_names_are_read_from_der() {
        let mut der = vec![0x30, 0x10];
        der.extend_from_slice(&[0x06, 0x03, 0x55, 0x04, 0x03, 0x0c, 0x05]);
        der.extend_from_slice(b"Pujie");
        der.extend_from_slice(&[
            0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x01, 0x16, 0x05,
        ]);
        der.extend_from_slice(b"a@b.c");
        let names: Vec<String> = certificate_names(&der).into_iter().collect();
        assert_eq!(names, ["CN=Pujie", "emailAddress=a@b.c"]);
        // A long-form length, a BMP string and a string type not decoded.
        let mut long = vec![0x06, 0x03, 0x55, 0x04, 0x0a, 0x0c, 0x81, 0x03];
        long.extend_from_slice(b"Org");
        long.extend_from_slice(&[
            0x06, 0x03, 0x55, 0x04, 0x0b, 0x1e, 0x04, 0x00, b'O', 0x00, b'U',
        ]);
        long.extend_from_slice(&[0x06, 0x03, 0x55, 0x04, 0x07, 0x1c, 0x01, b'x']);
        let names: Vec<String> = certificate_names(&long).into_iter().collect();
        assert_eq!(
            names,
            ["L=(not decoded: string type 0x1c)", "O=Org", "OU=OU"]
        );
    }
}
