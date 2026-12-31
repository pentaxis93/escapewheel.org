use std::{env, ffi::OsString, fs, path::Path, process::ExitCode};

fn checked(args: &[OsString]) -> Result<song_map::CheckedMap, String> {
    let map = fs::read_to_string(&args[0]).map_err(|e| format!("map: {e}"))?;
    let receipts = fs::read_to_string(&args[1]).map_err(|e| format!("receipts: {e}"))?;
    let wav = fs::read(&args[2]).map_err(|e| format!("WAV: {e}"))?;
    song_map::check_map(&map, &receipts, &wav)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let run = || -> Option<Result<(), String>> {
        match args.first().and_then(|s| s.to_str()) {
            Some("clock") if args.len() == 5 => Some((|| {
                let map = checked(&args[1..4])?;
                song_map::write_clock(&map, Path::new(&args[4]))?;
                println!("{}", map.sha256);
                Ok(())
            })()),
            Some("check") if args.len() == 4 => {
                Some(checked(&args[1..]).map(|map| println!("{}", map.sha256)))
            }
            Some("write") if args.len() == 6 => Some((|| {
                let notes = fs::read_to_string(&args[1]).map_err(|e| format!("notes: {e}"))?;
                let receipts =
                    fs::read_to_string(&args[2]).map_err(|e| format!("receipts: {e}"))?;
                let wav = fs::read(&args[3]).map_err(|e| format!("WAV: {e}"))?;
                let mp3 = fs::read(&args[4]).map_err(|e| format!("MP3: {e}"))?;
                song_map::write_map(&notes, &receipts, &wav, &mp3, Path::new(&args[5]))
            })()),
            _ => None,
        }
    };
    match run() {
        Some(Ok(())) => ExitCode::SUCCESS,
        Some(Err(e)) => {
            eprintln!("song-map: {e}");
            ExitCode::FAILURE
        }
        None => {
            eprintln!(
                "usage: song-map write <notes.md> <receipts.json> <take.wav> <take.mp3> <song-map.md>\n       song-map check <song-map.md> <receipts.json> <take.wav>\n       song-map clock <song-map.md> <receipts.json> <take.wav> <clock.blood>\nexit status: 0: success; 1: command failure; 2: usage error"
            );
            ExitCode::from(2)
        }
    }
}
