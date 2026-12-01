//! What `site` refuses of a package, from made-up packages: each is written
//! by the writer face-unpack's tests keep, so that every refusal is proven
//! through the package's own bytes, as `site check` reads them.
#![allow(clippy::unwrap_used)]

#[path = "../../unpack/tests/support/mod.rs"]
mod support;

use site::package::{Package, read};
use support::{ANDROID, El, axml, el, zip};

/// A certificate's naming attribute as DER: the common name `name`.
fn common_name(name: &str) -> Vec<u8> {
    let mut der = vec![
        0x06,
        0x03,
        0x55,
        0x04,
        0x03,
        0x0c,
        u8::try_from(name.len()).unwrap(),
    ];
    der.extend_from_slice(name.as_bytes());
    der
}

/// A face's manifest: `sdk` holds its minimum API level, `application` its
/// application's attributes, and `extra` goes among the manifest's children.
fn manifest(
    sdk: &[(&'static str, &'static str, &'static str)],
    application: &[(&'static str, &'static str, &'static str)],
    extra: Vec<El>,
) -> Vec<u8> {
    let mut children = vec![
        el(
            "uses-feature",
            &[(ANDROID, "name", "android.hardware.type.watch")],
            vec![],
        ),
        el("uses-sdk", sdk, vec![]),
        el(
            "application",
            application,
            vec![el(
                "property",
                &[
                    (ANDROID, "name", "com.google.wear.watchface.format.version"),
                    (ANDROID, "value", "4"),
                ],
                vec![],
            )],
        ),
    ];
    children.extend(extra);
    axml(&el(
        "manifest",
        &[("", "package", "com.example.watchfacepush.madeup")],
        children,
    ))
}

const SDK: &[(&str, &str, &str)] = &[(ANDROID, "minSdkVersion", "int:36")];
const NO_CODE: &[(&str, &str, &str)] = &[(ANDROID, "hasCode", "false")];

/// A package of `manifest`, a face's files, a certificate that names
/// `signer`, and `extra` files.
fn package(manifest: &[u8], signer: &str, extra: &[(&str, &[u8])]) -> Vec<u8> {
    let certificate = common_name(signer);
    let mut entries: Vec<(&str, &[u8], bool)> = vec![
        ("AndroidManifest.xml", manifest, true),
        ("resources.arsc", b"table", false),
        ("res/raw/watchface.xml", b"<WatchFace/>", true),
        ("res/drawable/preview.png", b"image", false),
        ("res/font/made_up.ttf", b"font", false),
        ("META-INF/MADEUP.RSA", &certificate, false),
    ];
    for (name, data) in extra {
        entries.push((name, data, false));
    }
    zip(&entries)
}

fn refused(bytes: &[u8]) -> Vec<String> {
    read(bytes).unwrap_err()
}

#[test]
fn a_faces_package_gives_its_facts() {
    let bytes = package(&manifest(SDK, NO_CODE, vec![]), "Pujie", &[]);
    assert_eq!(
        read(&bytes),
        Ok(Package {
            sha256: site::source::sha256(&bytes),
            min_sdk: 36,
            format: "4".to_owned(),
        })
    );
}

#[test]
fn a_package_that_declares_a_permission_is_refused() {
    let permission = el(
        "uses-permission",
        &[(ANDROID, "name", "android.permission.BODY_SENSORS")],
        vec![],
    );
    let bytes = package(&manifest(SDK, NO_CODE, vec![permission]), "Pujie", &[]);
    assert_eq!(
        refused(&bytes),
        ["its manifest holds <uses-permission>, which a Watch Face Push package may not"]
    );
}

#[test]
fn a_package_that_may_hold_code_is_refused() {
    for application in [&[][..], &[(ANDROID, "hasCode", "true")][..]] {
        let bytes = package(&manifest(SDK, application, vec![]), "Pujie", &[]);
        assert_eq!(
            refused(&bytes),
            ["its manifest does not declare hasCode=\"false\""]
        );
    }
}

#[test]
fn a_package_with_no_minimum_level_is_refused() {
    let bytes = package(&manifest(&[], NO_CODE, vec![]), "Pujie", &[]);
    assert_eq!(
        refused(&bytes),
        ["its manifest declares no minimum API level"]
    );
}

#[test]
fn a_package_that_holds_more_than_a_face_is_refused() {
    let bytes = package(
        &manifest(SDK, NO_CODE, vec![]),
        "Pujie",
        &[("classes.dex", b"code"), ("res/raw/program.bin", b"code")],
    );
    assert_eq!(
        refused(&bytes),
        [
            "holds classes.dex, which is not a face's XML, image or font",
            "holds res/raw/program.bin, which is not a face's XML, image or font"
        ]
    );
}

#[test]
fn a_package_another_signed_is_refused() {
    let bytes = package(&manifest(SDK, NO_CODE, vec![]), "Someone", &[]);
    assert_eq!(
        refused(&bytes),
        [
            "its certificates name Someone, not Pujie, whose app the Installation page says signed it"
        ]
    );
}

#[test]
fn every_problem_of_a_package_is_named_at_once() {
    let bytes = package(
        &manifest(SDK, &[], vec![]),
        "Someone",
        &[("classes.dex", b"code")],
    );
    assert_eq!(
        refused(&bytes),
        [
            "holds classes.dex, which is not a face's XML, image or font",
            "its manifest does not declare hasCode=\"false\"",
            "its certificates name Someone, not Pujie, whose app the Installation page says signed it"
        ]
    );
}
