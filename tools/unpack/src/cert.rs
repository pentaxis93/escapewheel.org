//! The names a package's signing certificates carry: who signed it.

use std::collections::BTreeSet;

use crate::zip::Zip;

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
    let zip = Zip::open(package).map_err(|e| e.to_string())?;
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
