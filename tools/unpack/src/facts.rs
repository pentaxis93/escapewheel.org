//! The facts of a face's package that the Installation page states of
//! every face: that it holds the face and nothing else, declares no code and
//! no permission, the API level it requires and the Watch Face Format version
//! it declares, and who signed it. No face is kept whose package would make
//! the page untrue. The facts are written into the face's manifest, so that
//! the page reads them there once the package itself is gone.

use std::collections::BTreeSet;

use crate::axml::Element;
use crate::tree::Files;

/// The facts of one face's package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The lowest API level it declares it runs on.
    pub min_sdk: u32,
    /// The version of the Watch Face Format it declares.
    pub format: String,
    /// The common name its certificates bear: [`SIGNER`].
    pub signer: String,
}

/// Who signs the packages: the maker of the app the faces are made in. The
/// Installation page states it as the signer.
pub const SIGNER: &str = "Pujie";

/// Every name the signer's certificate bears.
const CERTIFICATE: [&str; 6] = [
    "C=Netherlands",
    "CN=Pujie",
    "L=Amsterdam",
    "O=PujieWatchFaces",
    "OU=PujieMain",
    "ST=Noord-Holland",
];

/// The attributes that name someone in a certificate, by object identifier.
const NAMES: [(&[u8], &str); 7] = [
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

/// The property that declares a package's Watch Face Format version.
const FORMAT: &str = "com.google.wear.watchface.format.version";

/// The elements a Watch Face Push package's manifest may hold, by Android's
/// rule for such a package. None of them asks a permission.
const ELEMENTS: [&str; 6] = [
    "manifest",
    "uses-feature",
    "uses-sdk",
    "application",
    "property",
    "meta-data",
];

/// The facts of `package`, which holds the files `held` and declares
/// `manifest`; or everything in it that would make the page untrue.
pub(crate) fn read(package: &[u8], held: &Files, manifest: &Element) -> Result<Facts, String> {
    let mut problems: Vec<String> = held
        .keys()
        .filter(|name| !of_a_face(name))
        .map(|name| format!("holds {name}, which is not a face's XML, image or font"))
        .collect();
    let (min_sdk, format) = declared(manifest, &mut problems);
    // A certificate stands in the package's signing block and in META-INF.
    let mut signers = names(package);
    for (_, bytes) in held.iter().filter(|(n, _)| n.starts_with("META-INF/")) {
        signers.extend(names(bytes));
    }
    if !signers.iter().map(String::as_str).eq(CERTIFICATE) {
        problems.push(format!(
            "its certificates name {signers:?}, not {SIGNER}, who the Installation page says signed it"
        ));
    }
    match (min_sdk, format) {
        (Some(min_sdk), Some(format)) if problems.is_empty() => Ok(Facts {
            min_sdk,
            format,
            signer: SIGNER.to_owned(),
        }),
        _ => Err(format!(
            "the package is not what the Installation page says of every face's package: {}",
            problems.join("; ")
        )),
    }
}

/// True for a file a face's package holds: its manifest, its resource table,
/// its signature, and the face's XML, images and fonts, each in its own
/// directory of resources.
fn of_a_face(name: &str) -> bool {
    let (dir, file) = name.rsplit_once('/').unwrap_or(("", name));
    let kind = file.rsplit_once('.').map_or("", |(_, kind)| kind);
    match dir {
        "" => matches!(name, "AndroidManifest.xml" | "resources.arsc"),
        "res/raw" | "res/xml" => kind == "xml",
        "res/drawable" => matches!(kind, "png" | "jpg" | "jpeg" | "webp" | "gif"),
        "res/font" => matches!(kind, "ttf" | "otf"),
        _ => name.starts_with("META-INF/"),
    }
}

/// The minimum API level and the format version a manifest declares. Every
/// way it departs from what the page says of a package is added to
/// `problems`.
fn declared(manifest: &Element, problems: &mut Vec<String>) -> (Option<u32>, Option<String>) {
    let mut min_sdk = None;
    let mut format = None;
    let mut code = None;
    let mut seen = BTreeSet::new();
    let mut stack = vec![manifest];
    while let Some(e) = stack.pop() {
        let name = e.name.as_str();
        if !ELEMENTS.contains(&name) {
            problems.push(format!(
                "its manifest holds <{name}>, which a Watch Face Push package may not"
            ));
        }
        match name {
            // One of each: a second would leave it unsaid which the watch
            // takes.
            "uses-sdk" | "application" if !seen.insert(name) => {
                problems.push(format!("its manifest holds <{name}> twice"));
            }
            "uses-sdk" => {
                min_sdk = e.attr("android:minSdkVersion").and_then(|v| v.parse().ok());
            }
            "application" => code = e.attr("android:hasCode"),
            "property" if e.attr("android:name") == Some(FORMAT) => {
                format = e.attr("android:value").map(str::to_owned);
            }
            _ => {}
        }
        stack.extend(&e.children);
    }
    if code != Some("false") {
        problems.push("its manifest does not declare hasCode=\"false\"".to_owned());
    }
    if min_sdk.is_none() {
        problems.push("its manifest declares no minimum API level".to_owned());
    }
    if format.is_none() {
        problems.push("its manifest declares no Watch Face Format version".to_owned());
    }
    (min_sdk, format)
}

/// Every name in the certificates `bytes` hold, as `CN=Pujie`, found by a
/// scan for the DER of each naming attribute.
fn names(bytes: &[u8]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (oid, label) in NAMES {
        let attribute = [&[0x06, oid.len() as u8], oid].concat();
        for at in 0..bytes.len() {
            let Some(value) = bytes[at..].strip_prefix(attribute.as_slice()) else {
                continue;
            };
            // A string: the tag of its type, its length in one byte, its text.
            let text = match value {
                [0x0c | 0x13 | 0x14 | 0x16, len @ 0..=0x7f, rest @ ..] => rest
                    .get(..*len as usize)
                    .map(|text| String::from_utf8_lossy(text).into_owned()),
                _ => None,
            };
            out.insert(format!(
                "{label}={}",
                text.as_deref().unwrap_or("(not decoded)")
            ));
        }
    }
    out
}
