use std::process::Command;

#[test]
fn bare_invocation_prints_usage_and_exits_two() {
    let output = Command::new(env!("CARGO_BIN_EXE_song-map"))
        .output()
        .expect("run song-map");
    assert_eq!(
        output.status.code(),
        Some(2),
        "bare invocation must exit 2; stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    for expected in [
        "song-map write <notes.md> <receipts.json> <take.wav> <take.mp3> <song-map.md>",
        "song-map check <song-map.md> <receipts.json> <take.wav>",
        "song-map clock <song-map.md> <receipts.json> <take.wav> <clock.blood>",
        "song-map film-frames",
        "song-map film-check",
        "song-map entry-check",
        "0: success",
        "1: command failure",
        "2: usage error",
    ] {
        assert!(
            combined.contains(expected),
            "missing {expected}: {combined}"
        );
    }
}
