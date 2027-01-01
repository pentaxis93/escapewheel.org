mod support;

use std::fs;
use std::path::{Path, PathBuf};

use face_unpack::{check, check_package};
use support::{Package, axml, face};
use tempfile::TempDir;

const LOG: &str = "2026-11-25T01:00:00Z model: Pixel Watch 5
2026-11-25T01:00:00Z time zone: Europe/Nowhere
2026-11-25T01:00:00Z config: en-rUS-round-watch
2026-11-25T01:02:03Z first face: the Wheel working Seal, package com.example.watchfacepush.madeup, sha256 0
";

/// A folder for the faces of one test.
struct Faces(TempDir);

impl Faces {
    fn new() -> Self {
        Faces(tempfile::tempdir().unwrap())
    }

    fn dir(&self, name: &str) -> PathBuf {
        self.0.path().join("faces").join(name)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.path().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    /// Keeps a face as `name`, with its package beside the faces.
    fn keep(&self, name: &str, package: &[u8], log: &str) -> Result<usize, String> {
        let package = self.write(&format!("{name}.apk"), package);
        face_unpack::unpack_into(&package, &self.write("log.txt", log), &self.dir(name))
    }
}

/// The face kept of a package, in a folder of its own.
fn kept(package: &Package) -> (Faces, PathBuf) {
    let faces = Faces::new();
    faces.keep("seal", &package.bytes(), LOG).unwrap();
    let dir = faces.dir("seal");
    (faces, dir)
}

fn text(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).unwrap()
}

/// What the unpacker says as it refuses a package, of which it keeps nothing.
fn refused(package: &[u8]) -> String {
    let faces = Faces::new();
    let e = faces.keep("seal", package, LOG).unwrap_err();
    assert!(!faces.dir("seal").exists());
    e
}

#[test]
fn a_kept_face_is_the_packages_files_and_their_manifest() {
    let mut package = face("seal", b"an image");
    package.add("font", "salt", "res/font/salt.ttf", b"a font");
    let title = "Salt & 'Void'\nin two lines".to_owned();
    package.resources.push(("string", "a\"b", title));
    let (_faces, dir) = kept(&package);
    let xml = "<WatchFace><Scene><PartImage resource=\"seal\"/></Scene></WatchFace>\n";
    for (path, held) in [
        ("face/watchface.xml", xml),
        ("face/assets/raw/watchface.xml", xml),
        ("face/assets/drawable/seal.png", "an image"),
        ("face/assets/font/salt.ttf", "a font"),
        (
            "face/res/values/strings.xml",
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n  \
             <string name=\"a&quot;b\">Salt &amp; \\'Void\\'\\nin two lines</string>\n</resources>\n",
        ),
    ] {
        assert_eq!(text(dir.join(path)), held, "{path}");
    }
    let map: serde_json::Value =
        serde_json::from_str(&text(dir.join("face/resources.json"))).unwrap();
    assert_eq!(
        map,
        serde_json::json!({
            "xml": "watchface.xml",
            "assets": [
                {"key": "salt", "path": "assets/font/salt.ttf"},
                {"key": "seal", "path": "assets/drawable/seal.png"},
            ],
            "strings": ["res/values/strings.xml"],
        })
    );
    let manifest = text(dir.join("manifest.toml"));
    for lines in [
        "package = \"com.example.watchfacepush.madeup\"\nversion_code = \"7\"\n\
         wff_version = \"4\"\nmin_sdk = \"36\"\nsigner = \"Pujie\"\n",
        "model = \"Pixel Watch 5\"\n",
        "config = \"en-rUS-round-watch\"\n",
        "type = \"drawable\"\nname = \"seal\"\nconfig = \"\"\nid = \"0x7f010000\"\n",
    ] {
        assert!(manifest.contains(lines), "{lines} in {manifest}");
    }
    // What the log says of the day and the place stays in the log.
    assert!(!manifest.contains("Nowhere") && !manifest.contains("2026"));
}

#[test]
fn binary_xml_under_res_xml_is_decoded() {
    let info = axml(
        r#"<WatchFaceInfo><Preview value="@0x7f010000"/><Editable value="true"/></WatchFaceInfo>"#,
    );
    let mut package = face("seal", b"an image");
    package.add("xml", "info", "res/xml/info.xml", &info);
    let (_faces, dir) = kept(&package);
    assert_eq!(
        fs::read(dir.join("face/assets/xml/info.xml")).unwrap(),
        info
    );
    assert_eq!(
        text(dir.join("face/xml/xml/info.xml")),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<WatchFaceInfo>\n  \
         <Preview value=\"@drawable/seal\" />\n  <Editable value=\"true\" />\n</WatchFaceInfo>\n"
    );
}

#[test]
fn check_mode_proves_a_tree_and_finds_a_change() {
    let (faces, dir) = kept(&face("seal", b"an image"));
    let package = faces.0.path().join("seal.apk");
    let none = Vec::<String>::new();
    assert_eq!(check(&dir).unwrap(), none);
    assert_eq!(check_package(&dir, &package).unwrap(), none);

    let other = faces.write("other.apk", face("seal", b"another image").bytes());
    assert_eq!(
        check_package(&dir, &other).unwrap(),
        [
            "differs: face/assets/drawable/seal.png",
            "differs: manifest.toml"
        ]
    );

    fs::write(dir.join("face/assets/drawable/seal.png"), b"changed").unwrap();
    fs::remove_file(dir.join("face/watchface.xml")).unwrap();
    fs::write(dir.join("face/stray.txt"), b"stray").unwrap();
    fs::copy(&package, dir.join("package.apk")).unwrap();
    let problems = [
        "differs: face/assets/drawable/seal.png",
        "missing: face/watchface.xml",
        "extra: face/stray.txt",
        "extra: package.apk",
    ];
    assert_eq!(check(&dir).unwrap(), problems);
    assert_eq!(check_package(&dir, &package).unwrap(), problems);
}

#[test]
fn a_manifest_that_records_no_tree_or_a_file_twice_is_refused() {
    let (_faces, dir) = kept(&face("seal", b"an image"));
    let manifest = text(dir.join("manifest.toml"));
    let (head, files) = manifest.split_once("\n[[file]]").unwrap();
    let record = files.split("\n[[").next().unwrap();
    for (changed, problem) in [
        (format!("{manifest}\n[[file]]{record}"), "twice"),
        (head.to_owned(), "records no [[file]]"),
        (format!("file = []\n{head}"), "records no [[file]]"),
    ] {
        fs::write(dir.join("manifest.toml"), changed).unwrap();
        let e = check(&dir).unwrap_err();
        assert!(e.contains(problem), "{e}");
    }
}

#[test]
fn the_persons_fields_survive_a_re_run() {
    let package = face("seal", b"an image");
    let (faces, dir) = kept(&package);
    let path = dir.join("manifest.toml");
    let new = text(&path);
    // A manifest from before the Thread has its station's old number.
    let edited = new
        .replace(
            "name = \"\"\nthread = -1\n",
            "name = \"Salt & Void\"\nnumber = 0\n",
        )
        .replace("licence_clear = false", "licence_clear = true");
    assert!(
        edited.contains("number = 0") && edited.contains("licence_clear = true"),
        "{new}"
    );
    fs::write(&path, &edited).unwrap();
    fs::write(dir.join("face/stray.txt"), b"stray").unwrap();
    faces.keep("seal", &package.bytes(), LOG).unwrap();
    assert_eq!(text(&path), edited);
    assert!(check(&dir).unwrap().is_empty());
}

#[test]
fn a_face_already_kept_is_refused_whatever_its_images_are_named() {
    let (faces, _) = kept(&face("seal", b"an image"));
    for name in ["seal", "mark"] {
        let e = faces
            .keep("cupel", &face(name, b"an image").bytes(), LOG)
            .unwrap_err();
        assert!(e.contains("faces/seal"), "{e}");
        assert!(!faces.dir("cupel").exists());
    }
    faces
        .keep("cupel", &face("seal", b"another image").bytes(), LOG)
        .unwrap();
}

#[test]
fn a_log_that_names_another_face_is_refused() {
    let faces = Faces::new();
    let log = format!("{LOG}x stray com.example.watchfacepush.secret.\n");
    let e = faces
        .keep("seal", &face("seal", b"an image").bytes(), &log)
        .unwrap_err();
    assert!(
        e.contains("names com.example.watchfacepush.secret, "),
        "{e}"
    );
    assert!(!faces.dir("seal").exists());
}

#[test]
fn a_package_the_installation_page_would_misstate_is_refused() {
    for (from, to, problem) in [
        (
            "<uses-sdk",
            "<uses-permission/><uses-sdk",
            "holds <uses-permission>, which a Watch Face Push package may not",
        ),
        (
            "android:hasCode=\"false\"",
            "",
            "does not declare hasCode=\"false\"",
        ),
        (
            "\"false\"",
            "\"true\"",
            "does not declare hasCode=\"false\"",
        ),
        (
            "android:minSdkVersion=\"36\"",
            "",
            "declares no minimum API level",
        ),
        (
            "http://schemas.android.com/apk/res/android",
            "http://example.com/",
            "a namespace that is not Android's",
        ),
        (
            "format.version",
            "other",
            "declares no Watch Face Format version",
        ),
        (
            "<uses-sdk",
            "<uses-sdk/><uses-sdk",
            "holds <uses-sdk> twice",
        ),
        (
            "<application",
            "<application/><application",
            "holds <application> twice",
        ),
    ] {
        let mut package = face("seal", b"an image");
        assert!(package.manifest.contains(from));
        package.manifest = package.manifest.replacen(from, to, 1);
        let e = refused(&package.bytes());
        assert!(e.contains(problem), "{problem} in {e}");
    }

    let mut package = face("seal", b"an image");
    package.add("raw", "program", "res/raw/program.bin", b"code");
    package
        .files
        .push(("classes.dex".to_owned(), b"code".to_vec()));
    package.files[0].1.clear();
    let e = refused(&package.bytes());
    for problem in [
        "holds classes.dex, which is not a face's XML, image or font",
        "holds res/raw/program.bin, which is not a face's XML, image or font",
        "its certificates name {}, not Pujie",
    ] {
        assert!(e.contains(problem), "{problem} in {e}");
    }
}

#[test]
fn a_package_another_signed_too_is_refused() {
    let mut package = face("seal", b"an image");
    let mut other = package.files[0].1.clone();
    other[7] = b'B';
    package.files.push(("META-INF/OTHER.RSA".to_owned(), other));
    let e = refused(&package.bytes());
    assert!(e.contains("\"CN=Bujie\", \"CN=Pujie\""), "{e}");
}

#[test]
fn a_package_not_in_the_form_of_pujies_is_refused() {
    type Case = (fn(&mut Package), &'static str);
    let cases: [Case; 7] = [
        (|p| p.configuration = 1, "one configuration of watch alone"),
        (|p| p.value = 0x1c, "drawable/seal, which is no string"),
        (|p| p.pool = 0, "not in UTF-8"),
        (|p| p.resources[0].1 = "../../evil", "leaves the tree"),
        (
            |p| {
                p.add("drawable", "x", "res/drawable/x.png", b"an image");
                p.resources
                    .push(("drawable", "x", "res/drawable/x.png".to_owned()));
            },
            "would both be face/assets/drawable/x.png",
        ),
        (|p| p.resources.truncate(1), "no res/raw/watchface.xml"),
        (|p| p.files.truncate(2), "no res/raw/watchface.xml"),
    ];
    for (change, problem) in cases {
        let mut package = face("seal", b"an image");
        change(&mut package);
        let e = refused(&package.bytes());
        assert!(e.contains(problem), "{problem} in {e}");
    }

    // A second file of the same name: written under another of the same length,
    // and renamed in both of its headers.
    let (name, other) = ("res/drawable/seal.png", "res/drawable/twin.png");
    let mut twice = face("seal", b"an image");
    twice.files.push((other.to_owned(), b"another".to_vec()));
    let mut twice = twice.bytes();
    while let Some(at) = twice.windows(21).position(|w| w == other.as_bytes()) {
        twice[at..at + 21].copy_from_slice(name.as_bytes());
    }
    refused(&twice);

    let mut damaged = face("seal", b"an image").bytes();
    let at = damaged.windows(8).position(|w| w == b"an image").unwrap();
    damaged[at] = b'A';
    let e = refused(&damaged);
    assert!(e.contains("res/drawable/seal.png"), "{e}");
}
