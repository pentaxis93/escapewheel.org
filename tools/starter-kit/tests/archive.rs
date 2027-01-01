mod common;
use common::fixture;
use starter_kit::archive::Kit;
use std::io::{Cursor, Read};

const GUIDE: &[u8] = b"A test guide.\n";

fn written(kit: &Kit) -> Vec<u8> {
    let mut buffer = Cursor::new(Vec::new());
    kit.write(&mut buffer).unwrap();
    buffer.into_inner()
}

#[test]
fn the_guide_is_short_plain_text() {
    let f = fixture();
    Kit::load(&f.root, &f.audio, vec![b'a'; 65536], None).unwrap();
    for invalid in [
        vec![],
        vec![255],
        b"   \n".to_vec(),
        b"one\0two".to_vec(),
        b"one\x07two".to_vec(),
        vec![b'a'; 65537],
    ] {
        assert!(Kit::load(&f.root, &f.audio, invalid, None).is_err());
    }
    let valid = "A test.\r\n\tRésumé.\n".as_bytes().to_vec();
    let kit = Kit::load(&f.root, &f.audio, valid.clone(), None).unwrap();
    let mut zip = zip::ZipArchive::new(Cursor::new(written(&kit))).unwrap();
    let mut bytes = Vec::new();
    zip.by_index(0).unwrap().read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, valid);
}

#[test]
fn the_reader_catches_malformed_archives_and_changed_members() {
    use std::io::Write;
    let f = fixture();
    let kit = Kit::load(&f.root, &f.audio, GUIDE.to_vec(), None).unwrap();
    let bytes = written(&kit);
    kit.verify(Cursor::new(&bytes)).unwrap();
    assert!(kit.verify(Cursor::new(&bytes[..bytes.len() - 20])).is_err());
    let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let repack = |members: &[(String, Vec<u8>)]| {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in members {
            writer
                .start_file(
                    name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    };
    let mut members: Vec<_> = (0..zip.len())
        .map(|i| {
            let mut file = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            (file.name().unwrap().into_owned(), data)
        })
        .collect();
    kit.verify(Cursor::new(repack(&members))).unwrap();
    members[1].1[0] ^= 1;
    assert!(kit.verify(Cursor::new(repack(&members))).is_err());
    members[1].1[0] ^= 1;
    let last = members[2].1.pop().unwrap();
    assert!(kit.verify(Cursor::new(repack(&members))).is_err());
    members[2].1.push(last);
    members.swap(2, 3);
    assert!(kit.verify(Cursor::new(repack(&members))).is_err());
    members.swap(2, 3);
    assert!(kit.verify(Cursor::new(repack(&members[..8]))).is_err());
    members.push(("Extra.txt".into(), GUIDE.to_vec()));
    let mut extra = repack(&members);
    assert!(kit.verify(Cursor::new(&extra)).is_err());
    // Change the name in both headers so a reader that collapses equal
    // names would see just the nine expected files.
    for i in 0..extra.len() - 9 {
        if &extra[i..i + 9] == b"Extra.txt" {
            extra[i..i + 9].copy_from_slice(b"Guide.txt")
        }
    }
    assert!(kit.verify(Cursor::new(extra)).is_err());
}
