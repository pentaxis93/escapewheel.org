use std::process::Command;

#[test]
fn the_journey_fixture_is_a_separate_executable() {
    let binary = env!("CARGO_BIN_EXE_course-fixture");
    let output = Command::new(binary)
        .output()
        .expect("start fixture without arguments");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "usage: course-fixture SOCKET-DIRECTORY\n"
    );
}
