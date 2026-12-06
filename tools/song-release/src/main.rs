fn main() -> std::process::ExitCode {
    let _arguments = std::env::args_os().skip(1);
    eprintln!("usage: song-release <command>");
    std::process::ExitCode::from(2)
}
