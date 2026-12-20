//! The facts of a face's package that the Installation page states of
//! every face: that it holds the face and nothing else, declares no code and
//! no permission, the API level it requires and the Watch Face Format version
//! it declares, and who signed it. `unpack` keeps no face whose package would
//! make the page untrue, and writes the facts into the face's manifest, so
//! that the page reads them there once the package itself is gone.

use std::collections::BTreeSet;

use crate::axml::{self, Element};
use crate::cert::package_certificates;
use crate::zip::Zip;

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

/// Who signs the packages: the common name every package's certificates
/// must bear, the maker of the app the faces are made in. The Installation
/// page states it as the signer.
pub const SIGNER: &str = "Pujie";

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

/// The package's facts.
///
/// # Errors
///
/// Everything in the package that would make the Installation page untrue.
pub fn read(bytes: &[u8]) -> Result<Facts, Vec<String>> {
    let zip = Zip::open(bytes).map_err(|e| vec![format!("is not a package: {e}")])?;
    let mut problems = held(zip.names());
    let (min_sdk, format) = match zip
        .read_name("AndroidManifest.xml")
        .and_then(|data| axml::decode(&data, None))
    {
        Ok(manifest) => {
            let (min_sdk, format, mut found) = declared(&manifest);
            problems.append(&mut found);
            (min_sdk, format)
        }
        Err(e) => {
            problems.push(format!("its manifest cannot be read: {e}"));
            (None, None)
        }
    };
    match package_certificates(bytes) {
        Ok(names) => problems.extend(signed(&names)),
        Err(e) => problems.push(format!("its certificates cannot be read: {e}")),
    }
    match (min_sdk, format) {
        (Some(min_sdk), Some(format)) if problems.is_empty() => Ok(Facts {
            min_sdk,
            format,
            signer: SIGNER.to_owned(),
        }),
        _ => Err(problems),
    }
}

/// A problem for each file that is not one a face's package holds: its
/// manifest, its resource table, its signature, and the face's XML, images
/// and fonts, each in its own directory of resources.
fn held<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    names
        .filter(|n| {
            // A directory's own entry holds nothing.
            !(n.ends_with('/')
                || *n == "AndroidManifest.xml"
                || *n == "resources.arsc"
                || n.starts_with("META-INF/")
                || resource(n))
        })
        .map(|n| format!("holds {n}, which is not a face's XML, image or font"))
        .collect()
}

/// True for the face's XML, an image or a font, where a package keeps each.
fn resource(name: &str) -> bool {
    let Some((dir, file)) = name
        .strip_prefix("res/")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    let kinds: &[&str] = match dir {
        "raw" | "xml" => &["xml"],
        "drawable" => &["png", "jpg", "jpeg", "webp", "gif"],
        "font" => &["ttf", "otf"],
        _ => return false,
    };
    !file.contains('/')
        && file
            .rsplit_once('.')
            .is_some_and(|(_, kind)| kinds.contains(&kind))
}

/// The minimum API level and the format version a manifest declares, and
/// every way it departs from what the page says of a package.
fn declared(manifest: &Element) -> (Option<u32>, Option<String>, Vec<String>) {
    let mut problems = Vec::new();
    let mut min_sdk = None;
    let mut format = None;
    let mut code = None;
    let mut seen = BTreeSet::new();
    let mut stack = vec![manifest];
    while let Some(e) = stack.pop() {
        if !ELEMENTS.contains(&e.name.as_str()) {
            problems.push(format!(
                "its manifest holds <{}>, which a Watch Face Push package may not",
                e.name
            ));
        }
        match e.name.as_str() {
            // One of each: a second would leave it unsaid which the watch
            // takes.
            "uses-sdk" | "application" if !seen.insert(e.name.as_str()) => {
                problems.push(format!("its manifest holds <{}> twice", e.name));
            }
            "uses-sdk" => {
                min_sdk = e
                    .attr("android:minSdkVersion")
                    .and_then(|v| v.parse::<u32>().ok());
            }
            "application" => code = e.attr("android:hasCode").map(str::to_owned),
            "property" if e.attr("android:name") == Some(FORMAT) => {
                format = e.attr("android:value").map(str::to_owned);
            }
            _ => {}
        }
        stack.extend(e.elements());
    }
    if code.as_deref() != Some("false") {
        problems.push("its manifest does not declare hasCode=\"false\"".to_owned());
    }
    if min_sdk.is_none() {
        problems.push("its manifest declares no minimum API level".to_owned());
    }
    if format.is_none() {
        problems.push("its manifest declares no Watch Face Format version".to_owned());
    }
    (min_sdk, format, problems)
}

/// A problem unless the certificates' common names are the signer's alone.
fn signed(names: &BTreeSet<String>) -> Vec<String> {
    let common: Vec<&str> = names.iter().filter_map(|n| n.strip_prefix("CN=")).collect();
    if common == [SIGNER] {
        Vec::new()
    } else {
        vec![format!(
            "its certificates name {}, not {SIGNER}, who the Installation page says signed it",
            if common.is_empty() {
                "no one".to_owned()
            } else {
                common.join(", ")
            }
        )]
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use crate::axml::Node;

    use super::*;

    fn element(name: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Element {
        Element {
            name: name.to_owned(),
            namespaces: Vec::new(),
            attrs: attrs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
            children: children.into_iter().map(Node::Element).collect(),
        }
    }

    /// A manifest as a face's package has it, with `extra` among its
    /// children and these attributes on its application.
    fn manifest(sdk: &str, application: &[(&str, &str)], extra: Vec<Element>) -> Element {
        let mut children = vec![
            element("uses-feature", &[], Vec::new()),
            element("uses-sdk", &[("android:minSdkVersion", sdk)], Vec::new()),
            element(
                "application",
                application,
                vec![element(
                    "property",
                    &[("android:name", FORMAT), ("android:value", "4")],
                    Vec::new(),
                )],
            ),
        ];
        children.extend(extra);
        element("manifest", &[], children)
    }

    #[test]
    fn a_faces_manifest_declares_its_level_and_format() {
        let m = manifest("36", &[("android:hasCode", "false")], Vec::new());
        assert_eq!(declared(&m), (Some(36), Some("4".to_owned()), Vec::new()));
    }

    #[test]
    fn a_permission_is_refused() {
        let m = manifest(
            "36",
            &[("android:hasCode", "false")],
            vec![element("uses-permission", &[], Vec::new())],
        );
        assert_eq!(
            declared(&m).2,
            ["its manifest holds <uses-permission>, which a Watch Face Push package may not"]
        );
    }

    #[test]
    fn code_is_refused() {
        for application in [&[][..], &[("android:hasCode", "true")][..]] {
            let m = manifest("36", application, Vec::new());
            assert_eq!(
                declared(&m).2,
                ["its manifest does not declare hasCode=\"false\""]
            );
        }
    }

    #[test]
    fn a_manifest_with_no_level_or_format_is_refused() {
        let m = element(
            "manifest",
            &[],
            vec![element(
                "application",
                &[("android:hasCode", "false")],
                Vec::new(),
            )],
        );
        assert_eq!(
            declared(&m).2,
            [
                "its manifest declares no minimum API level",
                "its manifest declares no Watch Face Format version"
            ]
        );
    }

    #[test]
    fn a_second_application_or_level_is_refused() {
        let m = manifest(
            "36",
            &[("android:hasCode", "false")],
            vec![
                element("application", &[("android:hasCode", "true")], Vec::new()),
                element("uses-sdk", &[], Vec::new()),
            ],
        );
        let found = declared(&m).2;
        for problem in [
            "its manifest holds <application> twice",
            "its manifest holds <uses-sdk> twice",
        ] {
            assert!(found.iter().any(|p| p == problem), "{problem}: {found:?}");
        }
    }

    #[test]
    fn a_file_that_is_no_resource_is_refused() {
        let names = [
            "res/",
            "res/raw/",
            "AndroidManifest.xml",
            "resources.arsc",
            "res/raw/watchface.xml",
            "res/xml/watch_face_info.xml",
            "res/drawable/preview.png",
            "res/font/cinzel_600_v26.ttf",
            "META-INF/MANIFEST.MF",
            "classes.dex",
            "res/raw/program.bin",
            "res/lib/code.so",
        ];
        assert_eq!(
            held(names.into_iter()),
            [
                "holds classes.dex, which is not a face's XML, image or font",
                "holds res/raw/program.bin, which is not a face's XML, image or font",
                "holds res/lib/code.so, which is not a face's XML, image or font",
            ]
        );
    }

    #[test]
    fn another_signer_is_refused() {
        let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect();
        assert_eq!(signed(&names(&["CN=Pujie", "O=PujieWatchFaces"])), [""; 0]);
        assert_eq!(
            signed(&names(&["CN=Someone", "O=PujieWatchFaces"])),
            ["its certificates name Someone, not Pujie, who the Installation page says signed it"]
        );
        assert_eq!(
            signed(&names(&["O=PujieWatchFaces"])),
            ["its certificates name no one, not Pujie, who the Installation page says signed it"]
        );
    }
}
