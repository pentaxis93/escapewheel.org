use std::process::Command;

#[test]
fn frame_count_covers_the_last_sample_without_starting_an_extra_frame() {
    for (samples, expected) in [(1999, "1"), (2000, "1"), (2001, "2")] {
        let output = Command::new(env!("CARGO_BIN_EXE_song-map"))
            .args(["film-frames", &samples.to_string(), "48000"])
            .output()
            .expect("run song-map");
        assert!(
            output.status.success(),
            "frame count for {samples} samples failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    }
}
