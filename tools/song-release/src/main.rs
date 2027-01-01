use song_release::{
    authorize::{self, Terminal},
    frame::{Ffmpeg, prove},
    google::Api,
    mail::MailCommand,
    ports::{Channel, Ffprobe, Framer, Google, Video},
    run::{self, Ended, Outside},
    settings::{Places, Settings},
    site::Web,
    take::TakeCommand,
    time::Moment,
};
use std::{
    ffi::OsStr,
    io::IsTerminal,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

fn main() -> ExitCode {
    match command() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}

fn command() -> Result<(), (u8, String)> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let startup = |why| (2, why);
    let operation = |why| (1, why);
    let places = || home().and_then(|home| Places::read(&home)).map_err(startup);
    let stdout = std::io::stdout();
    match args.as_slice() {
        [cmd] if cmd == OsStr::new("run") => {
            let settings = home().and_then(|home| Settings::read(&home)).map_err(startup)?;
            let places = &settings.places;
            let mut outside = Outside {
                site: &mut Web::new(places),
                take: &mut TakeCommand {
                    tool: std::env::var_os("SONG_RELEASE_TAKE").map(PathBuf::from),
                    workings: places.workings.clone(),
                },
                channel: &mut DeferredChannel(places, None),
                framer: &mut framer(),
                probe: &Ffprobe("ffprobe".into()),
                mail: &mut MailCommand {
                    program: "gc".into(),
                    city: settings.city.clone(),
                    from: settings.from.clone(),
                },
                lines: &mut stdout.lock(),
            };
            match run::run(&mut outside, &settings, Moment::now()) {
                Ended::CouldNotStart(why) => Err(startup(why.into())),
                Ended::Ran | Ended::Held | Ended::Stopped(_) => Ok(()),
            }
        }
        [cmd] if cmd == OsStr::new("channel") => {
            let places = places()?;
            run::channel(&Web::new(&places), &mut DeferredChannel(&places, None), &places, &mut stdout.lock())
                .map_err(operation)
        }
        [cmd, entry] if cmd == OsStr::new("unpark") => {
            let entry = entry.to_str().ok_or_else(|| startup("The entry address is not UTF-8.".into()))?;
            run::unpark(&places()?, entry).map_err(startup)
        }
        [cmd] if cmd == OsStr::new("authorize") => {
            let stdin = std::io::stdin();
            let terminal = stdin.is_terminal();
            let echo = |on| {
                if terminal {
                    let _ = Command::new("stty").arg(if on { "echo" } else { "-echo" })
                        .stderr(Stdio::null()).status();
                }
            };
            authorize::authorize(&places()?, 8765, &mut Terminal {
                input: &mut stdin.lock(),
                output: &mut stdout.lock(),
                echo: &echo,
            }).map_err(operation)
        }
        [cmd, cover, master, out] if cmd == OsStr::new("frame") => {
            let (width, height) = framer().frame(Path::new(cover), Path::new(master), Path::new(out)).map_err(operation)?;
            println!("{width} by {height}");
            Ok(())
        }
        [cmd] if cmd == OsStr::new("prove") => {
            let scratch = tempfile::tempdir().map_err(|why| operation(why.to_string()))?;
            for line in prove(Path::new("ffmpeg"), Path::new("ffprobe"), scratch.path()).map_err(operation)? {
                println!("{line}");
            }
            Ok(())
        }
        _ => Err(startup("usage: song-release run | unpark <entry> | channel | authorize | frame <cover> <master> <out> | prove".into())),
    }
}

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".into())
}

fn framer() -> Ffmpeg {
    Ffmpeg {
        ffmpeg: "ffmpeg".into(),
        ffprobe: "ffprobe".into(),
    }
}

// An idle run only needs the public feed. Defer opening the grant.
struct DeferredChannel<'a>(&'a Places, Option<Api>);

impl DeferredChannel<'_> {
    fn api(&mut self) -> Result<&mut Api, Google> {
        if self.1.is_none() {
            self.1 = Some(Api::new(self.0, &self.0.grant_file())?);
        }
        Ok(self.1.as_mut().unwrap())
    }
}

impl Channel for DeferredChannel<'_> {
    fn renew(&mut self) -> Result<(), Google> {
        self.api()?.renew()
    }
    fn uploads(&mut self) -> Result<Vec<Video>, Google> {
        self.api()?.uploads()
    }
    fn open(&mut self, package: &str, size: u64) -> Result<String, Google> {
        self.api()?.open(package, size)
    }
    fn send(&mut self, session: &str, video: &Path, size: u64) -> Result<Video, Google> {
        self.api()?.send(session, video, size)
    }
}
