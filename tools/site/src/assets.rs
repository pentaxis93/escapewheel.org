//! Content addresses for the rendering's assets: each asset is named by its
//! bytes, and what names it follows.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::text;

/// Lists this rendering's assets alone, never those a publish carries along:
/// publishing reads it from the publications before, so that a carried file
/// cannot renew its own life.
pub const MANIFEST: &str = ".site-assets.json";

/// Each asset's path in the sources' spelling, with the one it is served at.
pub type Addresses = BTreeMap<String, String>;

/// The icon, which also keeps its fixed address.
const ICON: &str = "assets/mark-small.svg";

/// Every file under `dir`, by its path from it.
///
/// # Errors
///
/// A directory that cannot be read.
pub fn files(dir: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let fail = |e: std::io::Error| format!("{}: {e}", dir.display());
    for item in fs::read_dir(dir).map_err(fail)? {
        let path = item.map_err(fail)?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            out.extend(files(&path)?.iter().map(|file| format!("{name}/{file}")));
        } else {
            out.push(name.into_owned());
        }
    }
    out.sort();
    Ok(out)
}

/// Whether `rel` names its bytes, by the first 12 digits of their SHA-256
/// before its extension.
#[must_use]
pub fn named_by(rel: &str, bytes: &[u8]) -> bool {
    let stem = rel.rsplit_once('.').map_or(rel, |(stem, _)| stem);
    stem.ends_with(&format!("-{}", &text::sha256(bytes)[..12]))
}

/// What the file `rel` holds once each `/assets/…` in it is led to that
/// asset's address. What a study offers as evidence is served as it is.
fn led(out: &Path, rel: &str, addresses: &Addresses) -> Result<Vec<u8>, String> {
    let bytes = fs::read(out.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    let text = ["html", "css", "js", "json", "md", "txt", "xml", "svg"];
    let kind = rel.rsplit_once('.').map_or("", |(_, kind)| kind);
    if !text.contains(&kind) || rel.starts_with("assets/research/") {
        return Ok(bytes);
    }
    let text = String::from_utf8(bytes).map_err(|e| format!("{rel}: {e}"))?;
    let mut led = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find("/assets/") {
        let (before, after) = rest.split_at(at + 1);
        let path = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
        let (named, after) = after.split_at(after.find(|c| !path(c)).unwrap_or(after.len()));
        let address = addresses
            .get(named)
            .ok_or_else(|| format!("{rel}: /{named} is no asset, or names this one in turn"))?;
        led += before;
        led += address;
        rest = after;
    }
    Ok((led + rest).into_bytes())
}

/// Names every asset under `out` by its bytes, and leads each file that names
/// one to its address. An asset is named after those it names.
///
/// # Errors
///
/// An asset named that there is not, or assets that name each other.
pub fn version(out: &Path) -> Result<Addresses, String> {
    let fail = |rel: &str, e: std::io::Error| format!("{rel}: {e}");
    let (mut assets, rest): (Vec<_>, Vec<_>) = files(out)?
        .into_iter()
        .partition(|rel| rel.starts_with("assets/"));
    let mut addresses = Addresses::new();
    while !assets.is_empty() {
        let (mut later, mut problems) = (Vec::new(), Vec::new());
        let before = assets.len();
        for rel in assets {
            match led(out, &rel, &addresses) {
                Ok(bytes) => {
                    let (stem, kind) = rel
                        .rsplit_once('.')
                        .ok_or_else(|| format!("{rel}: an asset needs an extension"))?;
                    let name = format!("{stem}-{}.{kind}", &text::sha256(&bytes)[..12]);
                    // A file that already has that name is not written over.
                    fs::File::create_new(out.join(&name))
                        .and_then(|mut file| file.write_all(&bytes))
                        .map_err(|e| fail(&name, e))?;
                    if rel != ICON {
                        fs::remove_file(out.join(&rel)).map_err(|e| fail(&rel, e))?;
                    }
                    addresses.insert(rel, name);
                }
                Err(problem) => {
                    later.push(rel);
                    problems.push(problem);
                }
            }
        }
        if later.len() == before {
            return Err(problems.join("\n"));
        }
        assets = later;
    }
    for rel in rest {
        let bytes = led(out, &rel, &addresses)?;
        fs::write(out.join(&rel), bytes).map_err(|e| fail(&rel, e))?;
    }
    let listed = serde_json::to_vec(&addresses).map_err(|e| e.to_string())?;
    fs::write(out.join(MANIFEST), listed).map_err(|e| fail(MANIFEST, e))?;
    Ok(addresses)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn site(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        dir
    }

    const SITE: [(&str, &str); 6] = [
        ("assets/f.woff2", "font"),
        ("assets/a.css", "@font-face{src:url(/assets/f.woff2)}"),
        ("assets/b.js", "import '/assets/c.js';"),
        ("assets/c.js", "c"),
        ("assets/mark-small.svg", "<svg/>"),
        (
            "p/index.html",
            "<link href='/assets/a.css?x#y'><a href='https://e.org/assets/b.js'>",
        ),
    ];

    #[test]
    fn an_asset_is_named_by_its_bytes_after_those_it_names_and_every_file_follows() {
        let dir = site(&SITE);
        let named = version(dir.path()).unwrap();
        let read = |rel: &str| fs::read_to_string(dir.path().join(rel)).unwrap();
        for (rel, address) in &named {
            assert!(named_by(address, read(address).as_bytes()), "{address}");
            assert_eq!(dir.path().join(rel).exists(), rel == ICON, "{rel}");
        }
        let (font, css, js) = (
            &named["assets/f.woff2"],
            &named["assets/a.css"],
            &named["assets/b.js"],
        );
        assert_eq!(read(css), format!("@font-face{{src:url(/{font})}}"));
        assert_eq!(
            read("p/index.html"),
            format!("<link href='/{css}?x#y'><a href='https://e.org/{js}'>")
        );
        // A changed asset changes those that name it, and no other.
        let mut changed = SITE;
        changed[0].1 = "another font";
        let again = version(site(&changed).path()).unwrap();
        let moved = named.keys().filter(|rel| named[*rel] != again[*rel]);
        assert_eq!(
            moved.collect::<Vec<_>>(),
            ["assets/a.css", "assets/f.woff2"]
        );
    }

    #[test]
    fn an_asset_that_is_not_there_or_a_ring_of_them_is_refused() {
        let of = |files: &[(&str, &str)]| version(site(files).path()).unwrap_err();
        assert!(of(&[("index.html", "/assets/x.js")]).starts_with("index.html: /assets/x.js"));
        assert!(of(&[("assets/a.js", "/assets/x.js")]).starts_with("assets/a.js: /assets/x.js"));
        let ring = of(&[
            ("assets/a.js", "/assets/b.js"),
            ("assets/b.js", "/assets/a.js"),
        ]);
        assert_eq!(ring.lines().count(), 2, "{ring}");
    }
}
