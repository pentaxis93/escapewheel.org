mod support;

use face_unpack::arsc::{Table, Value};
use support::{Cfg, Val, arsc, file, res};

#[test]
fn every_resource_is_named_by_type_name_and_configuration() {
    let bytes = arsc(
        "com.example.watchfacepush.madeup",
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
                Cfg {
                    density: 0xffff,
                    ..Cfg::default()
                },
                file("res/drawable-nodpi-v4/seal.png"),
            ),
            res(
                "drawable",
                "ink",
                Cfg {
                    density: 320,
                    round: 2,
                    ..Cfg::default()
                },
                file("res/drawable-round-xhdpi-v4/ink.png"),
            ),
            res("raw", "seal", Cfg::default(), file("res/raw/seal.bin")),
            res(
                "string",
                "title",
                Cfg {
                    language: *b"fr",
                    ..Cfg::default()
                },
                Val::Str("Sel et vide".into()),
            ),
            res("integer", "count", Cfg::default(), Val::Int(12)),
            res(
                "color",
                "ink",
                Cfg {
                    night: 0x20,
                    ..Cfg::default()
                },
                Val::Color(0xff10_2030),
            ),
        ],
    );
    let table = Table::parse(&bytes).unwrap();
    assert_eq!(table.package, "com.example.watchfacepush.madeup");
    let named: Vec<(String, String, String, Value)> = table
        .resources
        .iter()
        .map(|r| {
            (
                r.kind.clone(),
                r.name.clone(),
                r.config.qualifier(),
                r.value.clone(),
            )
        })
        .collect();
    let want = [
        ("color", "ink", "night", Value::Color(0xff10_2030)),
        (
            "drawable",
            "ink",
            "round-xhdpi",
            Value::String("res/drawable-round-xhdpi-v4/ink.png".into()),
        ),
        (
            "drawable",
            "seal",
            "",
            Value::String("res/drawable/seal.png".into()),
        ),
        (
            "drawable",
            "seal",
            "nodpi",
            Value::String("res/drawable-nodpi-v4/seal.png".into()),
        ),
        ("integer", "count", "", Value::Int(12)),
        ("raw", "seal", "", Value::String("res/raw/seal.bin".into())),
        ("string", "title", "fr", Value::String("Sel et vide".into())),
    ];
    for (kind, name, q, value) in want {
        assert!(
            named.contains(&(
                kind.to_string(),
                name.to_string(),
                q.to_string(),
                value.clone()
            )),
            "{kind}/{name} [{q}] in {named:?}"
        );
    }
    assert_eq!(table.resources.len(), 7);
    let seal = table
        .resources
        .iter()
        .find(|r| r.kind == "drawable" && r.name == "seal")
        .unwrap();
    assert_eq!(seal.id >> 24, 0x7f);
    assert_eq!(table.name_of(seal.id), Some(("drawable", "seal")));
}

#[test]
fn a_file_that_is_not_a_table_is_refused() {
    assert!(Table::parse(b"not a table at all").is_err());
}
