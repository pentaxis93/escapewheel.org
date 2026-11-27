mod support;

use support::{ANDROID, axml, el};

#[test]
fn typed_attributes_are_written_as_their_values() {
    let doc = axml(&el(
        "manifest",
        &[(ANDROID, "versionCode", "int:42")],
        vec![],
    ));
    let root = face_unpack::axml::decode(&doc, None).unwrap();
    assert_eq!(root.attr("android:versionCode"), Some("42"));
}

#[test]
fn a_document_is_written_as_plain_xml() {
    let doc = axml(&el(
        "WatchFaceInfo",
        &[],
        vec![
            el("Preview", &[("", "value", "@drawable/preview")], vec![]),
            el(
                "Editable",
                &[(ANDROID, "value", "a \"quoted\" & <odd> value")],
                vec![],
            ),
        ],
    ));
    let root = face_unpack::axml::decode(&doc, None).unwrap();
    assert_eq!(
        face_unpack::axml::to_xml(&root),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <WatchFaceInfo xmlns:android=\"http://schemas.android.com/apk/res/android\">\n  \
         <Preview value=\"@drawable/preview\" />\n  \
         <Editable android:value=\"a &quot;quoted&quot; &amp; &lt;odd&gt; value\" />\n\
         </WatchFaceInfo>\n"
    );
}

#[test]
fn binary_xml_is_told_from_text() {
    let doc = axml(&el("x", &[], vec![]));
    assert!(face_unpack::axml::is_binary_xml(&doc));
    assert!(!face_unpack::axml::is_binary_xml(b"<x/>"));
}
