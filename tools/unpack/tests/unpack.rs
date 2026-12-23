mod support;

use std::fs;

use face_unpack::arsc::{Table, Value};
use face_unpack::facts::Facts;
use face_unpack::tree::{self, Files};
use face_unpack::watch::Watch;
use face_unpack::zip::Zip;
use support::{Cfg, Res, Val, axml, el, file, package, res};

const XML: &str = "<WatchFace width=\"456\" height=\"456\"><Scene><PartImage resource=\"seal\"/></Scene></WatchFace>\n";

fn watch() -> Watch {
    Watch {
        model: "Pixel Watch 5".into(),
        build: "CP3A.260905.002, Android 17".into(),
        screen: "Physical size: 456x456; Physical density: 320".into(),
        hour_format: "24".into(),
        locale: "en-US".into(),
        config: "en-rUS-round-watch-notnight-xhdpi-v37".into(),
    }
}

fn nodpi() -> Cfg {
    Cfg {
        density: 0xffff,
        ..Cfg::default()
    }
}

fn round_xhdpi() -> Cfg {
    Cfg {
        density: 320,
        round: 2,
        ..Cfg::default()
    }
}

fn notround() -> Cfg {
    Cfg {
        round: 1,
        ..Cfg::default()
    }
}

fn seal_package() -> Vec<u8> {
    package(
        XML,
        &[
            ("res/drawable/seal.png", b"seal default".to_vec()),
            ("res/drawable-nodpi-v4/seal.png", b"seal nodpi".to_vec()),
            (
                "res/drawable-round-xhdpi-v4/seal.png",
                b"seal round xhdpi".to_vec(),
            ),
            (
                "res/drawable-notround-v4/seal.png",
                b"seal not round".to_vec(),
            ),
            ("res/font/salt.ttf", b"made-up font".to_vec()),
            ("res/raw/seal.bin", b"raw seal".to_vec()),
        ],
        &[
            res(
                "drawable",
                "seal",
                Cfg::default(),
                file("res/drawable/seal.png"),
            ),
            res(
                "drawable",
                "seal",
                nodpi(),
                file("res/drawable-nodpi-v4/seal.png"),
            ),
            res(
                "drawable",
                "seal",
                round_xhdpi(),
                file("res/drawable-round-xhdpi-v4/seal.png"),
            ),
            res(
                "drawable",
                "seal",
                notround(),
                file("res/drawable-notround-v4/seal.png"),
            ),
            res("font", "salt", Cfg::default(), file("res/font/salt.ttf")),
            res("raw", "seal", Cfg::default(), file("res/raw/seal.bin")),
            res(
                "string",
                "title",
                Cfg::default(),
                Val::Str("Salt & 'Void'".into()),
            ),
            res(
                "string",
                "title",
                Cfg {
                    language: *b"fr",
                    ..Cfg::default()
                },
                Val::Str("Sel et vide".into()),
            ),
            res("color", "ink", Cfg::default(), Val::Color(0xff10_2030)),
        ],
    )
}

/// What the Installation page states of a made-up package.
fn facts() -> Facts {
    Facts {
        min_sdk: 36,
        format: "4".into(),
        signer: "Pujie".into(),
    }
}

fn unpack(bytes: &[u8]) -> Files {
    tree::unpack(bytes, &facts(), &watch(), &tree::default_person()).expect("unpack")
}

fn text(files: &Files, path: &str) -> String {
    String::from_utf8(
        files
            .get(path)
            .unwrap_or_else(|| panic!("no {path}"))
            .clone(),
    )
    .unwrap()
}

#[test]
fn the_table_names_each_resource_by_type_name_and_configuration() {
    let bytes = seal_package();
    let zip = Zip::open(&bytes).unwrap();
    let table = Table::parse(&zip.read_name("resources.arsc").unwrap()).unwrap();
    assert_eq!(table.package, "com.example.watchfacepush.madeup");
    let seals: Vec<String> = table
        .resources
        .iter()
        .filter(|r| r.kind == "drawable" && r.name == "seal")
        .map(|r| r.config.qualifier())
        .collect();
    assert_eq!(seals.len(), 4);
    for q in ["", "nodpi", "round-xhdpi", "notround"] {
        assert!(seals.contains(&q.to_string()), "{q} in {seals:?}");
    }
    let ink = table.resources.iter().find(|r| r.name == "ink").unwrap();
    assert_eq!(ink.value, Value::Color(0xff10_2030));
    assert_eq!(ink.id >> 24, 0x7f);
}

#[test]
fn types_sharing_a_name_do_not_collide() {
    let files = unpack(&seal_package());
    assert!(files.contains_key("face/assets/drawable/seal.png"));
    assert!(files.contains_key("face/assets/raw/seal.bin"));
}

#[test]
fn every_configuration_is_kept_under_its_qualifier() {
    let files = unpack(&seal_package());
    assert_eq!(files["face/assets/drawable/seal.png"], b"seal default");
    assert_eq!(files["face/assets/drawable-nodpi/seal.png"], b"seal nodpi");
    assert_eq!(
        files["face/assets/drawable-round-xhdpi/seal.png"],
        b"seal round xhdpi"
    );
    assert_eq!(
        files["face/assets/drawable-notround/seal.png"],
        b"seal not round"
    );
}

#[test]
fn the_map_names_the_configuration_the_watch_would_use() {
    let files = unpack(&seal_package());
    let json: serde_json::Value = serde_json::from_slice(&files["face/resources.json"]).unwrap();
    let assets = json["assets"].as_array().unwrap();
    let seal = assets.iter().find(|a| a["key"] == "seal").unwrap();
    assert_eq!(seal["path"], "assets/drawable-round-xhdpi/seal.png");
    let salt = assets.iter().find(|a| a["key"] == "salt").unwrap();
    assert_eq!(salt["path"], "assets/font/salt.ttf");
    let manifest = text(&files, "manifest.toml");
    assert!(manifest.contains("config = \"round-xhdpi\"\nid = "));
    let selected: Vec<&str> = manifest
        .split("\n\n")
        .filter(|b| b.contains("name = \"seal\"") && b.contains("type = \"drawable\""))
        .collect();
    assert_eq!(
        selected
            .iter()
            .filter(|b| b.contains("selected = true"))
            .count(),
        1
    );
}

#[test]
fn a_square_watch_takes_the_notround_file() {
    let mut w = watch();
    w.config = "en-rUS-notround-watch-notnight-hdpi-v37".into();
    let files = tree::unpack(&seal_package(), &facts(), &w, &tree::default_person()).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&files["face/resources.json"]).unwrap();
    let seal = json["assets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["key"] == "seal")
        .unwrap()
        .clone();
    assert_eq!(seal["path"], "assets/drawable-notround/seal.png");
}

#[test]
fn the_face_xml_is_kept_exactly() {
    let files = unpack(&seal_package());
    assert_eq!(text(&files, "face/watchface.xml"), XML);
    assert_eq!(text(&files, "face/assets/raw/watchface.xml"), XML);
}

#[test]
fn string_resources_are_written_as_strings_xml() {
    let files = unpack(&seal_package());
    assert_eq!(
        text(&files, "face/res/values/strings.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n  <string name=\"title\">Salt &amp; \\'Void\\'</string>\n</resources>\n"
    );
    assert!(text(&files, "face/res/values-fr/strings.xml").contains(">Sel et vide<"));
    let json: serde_json::Value = serde_json::from_slice(&files["face/resources.json"]).unwrap();
    assert_eq!(
        json["strings"],
        serde_json::json!(["res/values/strings.xml", "res/values-fr/strings.xml"])
    );
}

#[test]
fn the_binary_manifest_gives_package_version_and_wff_version() {
    let files = unpack(&seal_package());
    let manifest = text(&files, "manifest.toml");
    assert!(manifest.contains("package = \"com.example.watchfacepush.madeup\"\n"));
    assert!(manifest.contains("version_code = \"7\"\n"));
    assert!(manifest.contains("wff_version = \"4\"\n"));
    assert!(manifest.contains("min_sdk = \"36\"\nsigner = \"Pujie\"\n"));
    assert!(!manifest.contains("time_zone"), "{manifest}");
    assert!(
        !files.contains_key("package.apk"),
        "the package is not kept"
    );
}

#[test]
fn the_manifest_opens_by_saying_what_writes_it_and_from_what() {
    let files = unpack(&seal_package());
    let manifest = text(&files, "manifest.toml");
    assert!(
        manifest.starts_with(concat!(
            "# face-code's kept face. face-unpack writes this file from the face's package\n",
            "# and the log of its copy off the watch; [person] is written by hand, and\n",
            "# face-unpack keeps it. The package is not kept: [face] records its SHA-256.\n",
            "\n[face]\n",
        )),
        "{manifest}"
    );
}

#[test]
fn binary_xml_under_res_xml_is_decoded() {
    let info = axml(&el(
        "WatchFaceInfo",
        &[],
        vec![
            el("Preview", &[("", "value", "@drawable/preview")], vec![]),
            el("Editable", &[("", "value", "true")], vec![]),
        ],
    ));
    let bytes = package(
        XML,
        &[("res/xml/watch_face_info.xml", info.clone())],
        &[res(
            "xml",
            "watch_face_info",
            Cfg::default(),
            file("res/xml/watch_face_info.xml"),
        )],
    );
    let files = unpack(&bytes);
    assert_eq!(files["face/assets/xml/watch_face_info.xml"], info);
    assert_eq!(
        text(&files, "face/xml/xml/watch_face_info.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<WatchFaceInfo xmlns:android=\"http://schemas.android.com/apk/res/android\">\n  <Preview value=\"@drawable/preview\" />\n  <Editable value=\"true\" />\n</WatchFaceInfo>\n"
    );
}

#[test]
fn unpacking_is_deterministic() {
    assert_eq!(unpack(&seal_package()), unpack(&seal_package()));
}

#[test]
fn the_manifest_hashes_every_file_of_the_tree() {
    let files = unpack(&seal_package());
    let manifest = text(&files, "manifest.toml");
    for (path, bytes) in &files {
        if path.starts_with("face/") {
            let line = format!(
                "path = \"{path}\"\nsha256 = \"{}\"",
                tree::sha256_hex(bytes)
            );
            assert!(manifest.contains(&line), "{path}");
        }
    }
    assert!(manifest.contains(&format!(
        "sha256 = \"{}\"\n\n[watch]",
        tree::sha256_hex(&seal_package())
    )));
}

#[test]
fn a_package_without_a_face_is_refused() {
    let zip = support::zip(&[("resources.arsc", &support::arsc("x", &[] as &[Res]), false)]);
    assert!(tree::unpack(&zip, &facts(), &watch(), &tree::default_person()).is_err());
}

#[test]
fn check_mode_proves_a_tree_and_finds_a_change() {
    let dir = tempfile::tempdir().unwrap();
    let face = dir.path().join("salt-and-void");
    let pkg = dir.path().join("package.apk");
    let log = dir.path().join("log.txt");
    let bytes = one_image_face("seal", b"seal default");
    fs::write(&pkg, &bytes).unwrap();
    let sha = tree::sha256_hex(&bytes);
    fs::write(
        &log,
        format!(
            "2026-11-25T01:00:00Z model: Pixel Watch 5\n2026-11-25T01:00:00Z config: en-rUS-round-watch-notnight-xhdpi-v37\n2026-11-25T01:02:03Z Salt & Void copied: sha256 {sha}\n"
        ),
    )
    .unwrap();
    face_unpack::unpack_into(&pkg, &log, &face).unwrap();
    assert!(
        !face.join("package.apk").exists(),
        "the package is not kept"
    );
    assert_eq!(face_unpack::check(&face).unwrap(), Vec::<String>::new());
    assert_eq!(
        face_unpack::check_package(&face, &pkg).unwrap(),
        Vec::<String>::new()
    );
    let manifest = fs::read_to_string(face.join("manifest.toml")).unwrap();
    assert!(
        manifest.contains(&format!("sha256 = \"{sha}\"\n")),
        "{manifest}"
    );
    assert!(!manifest.contains("copied_at"), "{manifest}");

    // Another package is not the one the manifest records.
    let other = dir.path().join("other.apk");
    fs::write(&other, one_image_face("seal", b"another dial")).unwrap();
    let problems = face_unpack::check_package(&face, &other).unwrap();
    assert!(
        problems.contains(&"differs: manifest.toml".to_string()),
        "{problems:?}"
    );

    fs::write(face.join("face/assets/drawable/seal.png"), b"changed").unwrap();
    fs::write(face.join("face/stray.txt"), b"stray").unwrap();
    fs::copy(&pkg, face.join("package.apk")).unwrap();
    let problems = face_unpack::check(&face).unwrap();
    assert!(problems.contains(&"differs: face/assets/drawable/seal.png".to_string()));
    assert!(problems.contains(&"extra: face/stray.txt".to_string()));
    assert!(
        problems.contains(&"extra: package.apk".to_string()),
        "{problems:?}"
    );
}

#[test]
fn a_manifest_that_records_no_tree_or_a_file_twice_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let face = dir.path().join("faces/seal");
    keep(dir.path(), "seal", &one_image_face("seal", b"seal default")).unwrap();
    let path = face.join("manifest.toml");
    let manifest = fs::read_to_string(&path).unwrap();
    let first = manifest.find("\n[[file]]").unwrap();
    let end = manifest[first + 1..]
        .find("\n[")
        .map_or(manifest.len(), |i| first + 1 + i);
    let record = &manifest[first..end];

    fs::write(&path, format!("{manifest}{record}")).unwrap();
    let e = face_unpack::check(&face).unwrap_err();
    assert!(e.to_string().contains("twice"), "{e}");

    let none: String = manifest[..first].to_owned();
    fs::write(&path, none).unwrap();
    fs::remove_dir_all(face.join("face")).unwrap();
    let e = face_unpack::check(&face).unwrap_err();
    assert!(e.to_string().contains("records no [[file]]"), "{e}");

    fs::write(&path, format!("file = []\n{}", &manifest[..first])).unwrap();
    let e = face_unpack::check(&face).unwrap_err();
    assert!(e.to_string().contains("records no [[file]]"), "{e}");
}

#[test]
fn a_package_the_installation_page_would_misstate_is_not_kept() {
    let dir = tempfile::tempdir().unwrap();
    let e = keep(dir.path(), "seal", &seal_package()).expect_err("a raw file that is no XML");
    assert!(
        e.to_string()
            .contains("holds res/raw/seal.bin, which is not a face's XML, image or font"),
        "{e}"
    );
    assert!(!dir.path().join("faces/seal").exists());
}

#[test]
fn the_persons_fields_survive_a_re_run() {
    let dir = tempfile::tempdir().unwrap();
    let face = dir.path().join("salt-and-void");
    let pkg = dir.path().join("package.apk");
    let log = dir.path().join("log.txt");
    fs::write(&pkg, one_image_face("seal", b"seal default")).unwrap();
    fs::write(
        &log,
        "2026-11-25T01:00:00Z config: en-rUS-round-watch-notnight-xhdpi-v37\n",
    )
    .unwrap();
    face_unpack::unpack_into(&pkg, &log, &face).unwrap();
    let path = face.join("manifest.toml");
    let new = fs::read_to_string(&path).unwrap();
    let start = "name = \"\"\nthread = -1\n";
    assert!(new.contains(start), "{new}");
    // A manifest from before the Thread has its station's old number.
    let edited = new
        .replace(start, "name = \"Salt & Void\"\nnumber = 0\n")
        .replace("licence_clear = false", "licence_clear = true");
    fs::write(&path, &edited).unwrap();
    face_unpack::unpack_into(&pkg, &log, &face).unwrap();
    let again = fs::read_to_string(&path).unwrap();
    assert!(again.contains("name = \"Salt & Void\"\nnumber = 0"));
    assert!(!again.contains("thread"), "{again}");
    assert!(again.contains("licence_clear = true"));
    assert_eq!(face_unpack::check(&face).unwrap(), Vec::<String>::new());
}

#[test]
fn a_resource_name_cannot_leave_the_tree() {
    let bad = package(
        XML,
        &[("res/drawable/a.png", b"a".to_vec())],
        &[res(
            "drawable",
            "../../evil",
            Cfg::default(),
            file("res/drawable/a.png"),
        )],
    );
    let e = tree::unpack(&bad, &facts(), &watch(), &tree::default_person()).unwrap_err();
    assert!(format!("{e:?}").contains("evil"), "{e:?}");
}

#[test]
fn two_resources_on_one_path_are_refused() {
    let bad = package(
        XML,
        &[
            ("res/drawable/x.png", b"a".to_vec()),
            ("res/drawable/x", b"b".to_vec()),
        ],
        &[
            res("drawable", "x.png", Cfg::default(), file("res/drawable/x")),
            res("drawable", "x", Cfg::default(), file("res/drawable/x.png")),
        ],
    );
    let e = tree::unpack(&bad, &facts(), &watch(), &tree::default_person()).unwrap_err();
    assert!(format!("{e:?}").contains("x.png"), "{e:?}");
}

#[test]
fn a_string_resource_name_is_escaped() {
    let p = package(
        XML,
        &[],
        &[res("string", "a\"b", Cfg::default(), Val::Str("t".into()))],
    );
    let s = text(&unpack(&p), "face/res/values/strings.xml");
    assert!(s.contains("<string name=\"a&quot;b\">t</string>"), "{s}");
}

/// A face of one image, `name`, holding `image`.
fn one_image_face(name: &'static str, image: &[u8]) -> Vec<u8> {
    let xml = format!(
        "<WatchFace width=\"456\" height=\"456\"><Scene><PartImage resource=\"{name}\"/></Scene></WatchFace>\n"
    );
    let path: &'static str = Box::leak(format!("res/drawable/{name}.png").into_boxed_str());
    package(
        &xml,
        &[(path, image.to_vec())],
        &[res("drawable", name, Cfg::default(), file(path))],
    )
}

/// Unpacks `bytes` into `faces/<face>` under `root`, with a log beside it.
fn keep(root: &std::path::Path, face: &str, bytes: &[u8]) -> face_unpack::bytes::Result<Files> {
    let pkg = root.join(format!("{face}.apk"));
    let log = root.join("log.txt");
    fs::write(&pkg, bytes).unwrap();
    fs::write(&log, "2026-11-27T14:56:04Z model: Pixel Watch 5\n").unwrap();
    face_unpack::unpack_into(&pkg, &log, &root.join("faces").join(face))
}

#[test]
fn a_face_already_kept_is_refused_under_another_name() {
    let dir = tempfile::tempdir().unwrap();
    keep(
        dir.path(),
        "nadir",
        &one_image_face("seal", b"nadir's dial"),
    )
    .unwrap();
    let e = keep(
        dir.path(),
        "cupel",
        &one_image_face("seal", b"nadir's dial"),
    )
    .expect_err("yesterday's face, kept again under today's name");
    assert!(e.to_string().contains("faces/nadir"), "{e}");
    assert!(!dir.path().join("faces/cupel").exists());
}

#[test]
fn a_re_send_with_new_image_names_is_the_face_already_kept() {
    let dir = tempfile::tempdir().unwrap();
    keep(
        dir.path(),
        "nadir",
        &one_image_face("seal", b"nadir's dial"),
    )
    .unwrap();
    let e = keep(
        dir.path(),
        "cupel",
        &one_image_face("mark", b"nadir's dial"),
    )
    .expect_err("a re-send of Nadir, its image renamed");
    assert!(e.to_string().contains("faces/nadir"), "{e}");
}

#[test]
fn a_new_face_is_kept_beside_the_others_and_again_in_its_own_folder() {
    let dir = tempfile::tempdir().unwrap();
    keep(
        dir.path(),
        "nadir",
        &one_image_face("seal", b"nadir's dial"),
    )
    .unwrap();
    keep(
        dir.path(),
        "cupel",
        &one_image_face("seal", b"cupel's dial"),
    )
    .unwrap();
    keep(
        dir.path(),
        "cupel",
        &one_image_face("seal", b"cupel's dial"),
    )
    .unwrap();
}
