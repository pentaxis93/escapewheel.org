mod support;

use face_unpack::zip::Zip;

#[test]
fn the_zip_reader_reads_stored_and_deflated_entries() {
    let bytes = support::zip(&[
        ("a.txt", b"stored", false),
        ("b.txt", b"deflated deflated deflated", true),
    ]);
    let zip = Zip::open(&bytes).unwrap();
    assert_eq!(zip.names().collect::<Vec<_>>(), ["a.txt", "b.txt"]);
    assert_eq!(zip.read_name("a.txt").unwrap(), b"stored");
    assert_eq!(
        zip.read_name("b.txt").unwrap(),
        b"deflated deflated deflated"
    );
}

#[test]
fn a_damaged_entry_fails_its_crc() {
    let mut bytes = support::zip(&[("a.txt", b"stored", false)]);
    let at = bytes.windows(6).position(|w| w == b"stored").unwrap();
    bytes[at] = b'S';
    assert!(Zip::open(&bytes).unwrap().read_name("a.txt").is_err());
}
