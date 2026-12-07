use song_release::{
    frame::{Ffmpeg, prove},
    ports::Framer,
    settings::Settings,
};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [command, cover, master, out] if command == OsStr::new("frame") => {
            let Some(home) = std::env::var_os("HOME") else {
                eprintln!("HOME is not set");
                return ExitCode::from(2);
            };
            let settings = match Settings::read(Path::new(&home)) {
                Ok(settings) => settings,
                Err(why) => {
                    eprintln!("{why}");
                    return ExitCode::from(2);
                }
            };
            let framer = Ffmpeg {
                ffmpeg: "ffmpeg".into(),
                ffprobe: "ffprobe".into(),
                fill: settings.fill,
            };
            match framer.frame(Path::new(cover), Path::new(master), Path::new(out)) {
                Ok((width, height)) => {
                    println!("{width} by {height}");
                    ExitCode::SUCCESS
                }
                Err(why) => {
                    eprintln!("{why}");
                    ExitCode::FAILURE
                }
            }
        }
        [command] if command == OsStr::new("prove") => {
            let result = Scratch::new()
                .and_then(|scratch| prove(Path::new("ffmpeg"), Path::new("ffprobe"), &scratch.0));
            match result {
                Ok(lines) => {
                    for line in lines {
                        println!("{line}");
                    }
                    ExitCode::SUCCESS
                }
                Err(why) => {
                    eprintln!("{why}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: song-release frame <cover> <master> <out> | prove");
            ExitCode::from(2)
        }
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        for number in 0..1000 {
            let path = std::env::temp_dir().join(format!(
                "song-release-prove-{}-{number}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(format!(
                        "could not make the proof's temporary folder: {error}"
                    ));
                }
            }
        }
        Err("could not find an unused temporary folder for the proof".into())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
