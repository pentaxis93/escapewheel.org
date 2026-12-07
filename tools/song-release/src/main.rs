use song_release::{
    authorize::{self, Terminal},
    frame::{Ffmpeg, prove},
    google::Api,
    mail::MailCommand,
    ports::{Asked, Channel, Framer, Google, Video},
    run::{self, Ended, Outside},
    settings::{Places, Settings},
    site::Web,
    take::TakeCommand,
    time::Moment,
};
use std::{
    ffi::OsStr,
    fs,
    io::IsTerminal,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [command] if command == OsStr::new("authorize") => {
            let result = home().and_then(|home| Places::read(&home));
            let places = match result {
                Ok(places) => places,
                Err(why) => {
                    eprintln!("{why}");
                    return ExitCode::from(2);
                }
            };
            let stdin = std::io::stdin();
            let is_terminal = stdin.is_terminal();
            let echo = |on| {
                if is_terminal {
                    let _ = std::process::Command::new("stty")
                        .arg(if on { "echo" } else { "-echo" })
                        .stderr(std::process::Stdio::null())
                        .status();
                }
            };
            let mut input = stdin.lock();
            let mut output = std::io::stdout().lock();
            match authorize::authorize(
                &places,
                8765,
                &mut Terminal {
                    input: &mut input,
                    output: &mut output,
                    echo: &echo,
                },
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(why) => {
                    eprintln!("{why}");
                    ExitCode::FAILURE
                }
            }
        }
        [command]
            if command == OsStr::new("run")
                || command == OsStr::new("channel")
                || command == OsStr::new("drill") =>
        {
            let home = match home() {
                Ok(home) => home,
                Err(why) => {
                    eprintln!("{why}");
                    return ExitCode::from(2);
                }
            };
            if command == OsStr::new("channel") {
                let places = match Places::read(&home) {
                    Ok(places) => places,
                    Err(why) => {
                        eprintln!("{why}");
                        return ExitCode::from(2);
                    }
                };
                return inspect_channel(&places);
            }
            let settings = match Settings::read(&home) {
                Ok(settings) => settings,
                Err(why) => {
                    eprintln!("{why}");
                    return ExitCode::from(2);
                }
            };
            let mut mail = MailCommand {
                program: "gc".into(),
                city: settings.city.clone(),
                from: settings.from.clone(),
            };
            if command == OsStr::new("drill") {
                return match run::drill(&mail, &settings) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(why) => {
                        eprintln!("{why}");
                        ExitCode::FAILURE
                    }
                };
            }
            let places = &settings.places;
            let mut site = Web::new(places);
            let mut take = TakeCommand {
                tool: std::env::var_os("SONG_RELEASE_TAKE").map(PathBuf::from),
                workings: places.workings.clone(),
            };
            let mut channel = DeferredChannel { places, api: None };
            let mut framer = Ffmpeg {
                ffmpeg: "ffmpeg".into(),
                ffprobe: "ffprobe".into(),
                fill: settings.fill.clone(),
            };
            let mut lines = std::io::stdout().lock();
            let mut outside = Outside {
                site: &mut site,
                take: &mut take,
                channel: &mut channel,
                framer: &mut framer,
                mail: &mut mail,
                lines: &mut lines,
            };
            match run::run(&mut outside, &settings, Moment::now()) {
                Ended::CouldNotStart(why) => {
                    eprintln!("{why}");
                    ExitCode::from(2)
                }
                Ended::Ran | Ended::Held | Ended::Stopped(_) => ExitCode::SUCCESS,
            }
        }
        [command, entry] if command == OsStr::new("unpark") => {
            let result = home()
                .and_then(|home| Places::read(&home))
                .and_then(|places| {
                    entry
                        .to_str()
                        .ok_or_else(|| "The entry address is not UTF-8.".into())
                        .and_then(|entry| run::unpark(&places, entry))
                });
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(why) => {
                    eprintln!("{why}");
                    ExitCode::from(2)
                }
            }
        }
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
            eprintln!(
                "usage: song-release run | unpark <entry> | channel | authorize | drill | frame <cover> <master> <out> | prove"
            );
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

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".into())
}

// Constructing the wire adapter reads the grant, so defer it until the run
// actually needs the channel. An idle run only needs the public feed.
struct DeferredChannel<'a> {
    places: &'a Places,
    api: Option<Api>,
}
impl DeferredChannel<'_> {
    fn api(&mut self) -> Result<&mut Api, Google> {
        if self.api.is_none() {
            self.api = Some(Api::new(self.places, &self.places.grant_file())?);
        }
        Ok(self.api.as_mut().unwrap())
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
    fn send(&mut self, session: &str, video: &Path, from: u64, size: u64) -> Result<Video, Google> {
        self.api()?.send(session, video, from, size)
    }
    fn ask(&mut self, session: &str, size: u64) -> Result<Asked, Google> {
        self.api()?.ask(session, size)
    }
}
fn inspect_channel(places: &Places) -> ExitCode {
    let mut site = Web::new(places);
    let mut channel = DeferredChannel { places, api: None };
    let mut take = TakeCommand {
        tool: None,
        workings: places.workings.clone(),
    };
    let mut framer = Ffmpeg {
        ffmpeg: "ffmpeg".into(),
        ffprobe: "ffprobe".into(),
        fill: "black".into(),
    };
    let mut mail = MailCommand {
        program: "gc".into(),
        city: String::new(),
        from: String::new(),
    };
    let mut lines = std::io::stdout().lock();
    let mut outside = Outside {
        site: &mut site,
        take: &mut take,
        channel: &mut channel,
        framer: &mut framer,
        mail: &mut mail,
        lines: &mut lines,
    };
    match run::channel(&mut outside, places) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
