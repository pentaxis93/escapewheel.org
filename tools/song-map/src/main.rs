use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 5 && args[0] == "clock" {
        let run = || -> Result<(), String> {
            let map = fs::read_to_string(&args[1]).map_err(|e| format!("map: {e}"))?;
            let receipts = fs::read_to_string(&args[2]).map_err(|e| format!("receipts: {e}"))?;
            let wav = fs::read(&args[3]).map_err(|e| format!("WAV: {e}"))?;
            let checked = song_map::check_map(&map, &receipts, &wav)?;
            song_map::write_clock(&checked, Path::new(&args[4]))?;
            println!("{}", checked.sha256);
            Ok(())
        };
        return match run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("song-map: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 4 && args[0] == "check" {
        let run = || -> Result<(), String> {
            let map = fs::read_to_string(&args[1]).map_err(|e| format!("map: {e}"))?;
            let receipts = fs::read_to_string(&args[2]).map_err(|e| format!("receipts: {e}"))?;
            let wav = fs::read(&args[3]).map_err(|e| format!("WAV: {e}"))?;
            println!("{}", song_map::check_map(&map, &receipts, &wav)?.sha256);
            Ok(())
        };
        return match run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("song-map: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() != 6 || args[0] != "write" {
        eprintln!(
            "usage: song-map write <notes.md> <receipts.json> <take.wav> <take.mp3> <song-map.md>\n       song-map check <song-map.md> <receipts.json> <take.wav>\n       song-map clock <song-map.md> <receipts.json> <take.wav> <clock.blood>\nexit status: 0: success; 1: command failure; 2: usage error"
        );
        return ExitCode::from(2);
    }
    let run = || -> Result<(), String> {
        let notes = fs::read_to_string(&args[1]).map_err(|e| format!("notes: {e}"))?;
        let receipts = fs::read_to_string(&args[2]).map_err(|e| format!("receipts: {e}"))?;
        let wav = fs::read(&args[3]).map_err(|e| format!("WAV: {e}"))?;
        let mp3 = fs::read(&args[4]).map_err(|e| format!("MP3: {e}"))?;
        song_map::write_map(&notes, &receipts, &wav, &mp3, Path::new(&args[5]))
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("song-map: {e}");
            ExitCode::FAILURE
        }
    }
}
