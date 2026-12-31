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
    assert!(
        combined.to_lowercase().contains("usage"),
        "bare invocation must print usage: {combined}"
    );
}
