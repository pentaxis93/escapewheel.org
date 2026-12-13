use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use course::author::{Author, LivePublication};
use site::song::Curl;

const USAGE: &str = "usage: course-author <new|preview|verify|pack> --root PATH [--site PATH]\n\
                     verify and pack require --site. For new and preview it defaults to the current directory.\n\
                     Write numbered Markdown in lessons/. After reviewing the preview,\n\
                     save its digest in approved.sha256. Pack creates a numbered directory in editions/.";

enum Command {
    New,
    Preview,
    Verify,
    Pack,
}

fn arguments(mut args: impl Iterator<Item = OsString>) -> Option<(Command, PathBuf, PathBuf)> {
    let command = match args.next()?.to_str()? {
        "new" => Command::New,
        "preview" => Command::Preview,
        "verify" => Command::Verify,
        "pack" => Command::Pack,
        _ => return None,
    };
    let mut root = None;
    let mut site = None;
    while let Some(flag) = args.next() {
        let field = match flag.to_str()? {
            "--root" => &mut root,
            "--site" => &mut site,
            _ => return None,
        };
        if field.is_some() {
            return None;
        }
        let value = args.next()?;
        if value.is_empty() || value.to_string_lossy().starts_with("--") {
            return None;
        }
        *field = Some(PathBuf::from(value));
    }
    let site = match (site, &command) {
        (Some(site), _) => site,
        (None, Command::New | Command::Preview) => PathBuf::from("."),
        (None, _) => return None,
    };
    Some((command, root?, site))
}

fn run(command: Command, root: PathBuf, site: PathBuf) -> Result<(), course::author::Error> {
    let author = Author::open(&root, &site)?;
    match command {
        Command::New => print!("{}", author.suggest()?),
        Command::Preview => print!("{}", author.preview()?),
        Command::Verify => {
            let publication = LivePublication::fetch()?;
            author.verify(&publication, &Curl)?;
            println!("The edition's public sources match the publication.");
        }
        Command::Pack => {
            let publication = LivePublication::fetch()?;
            let edition = author.pack(&publication, &Curl)?;
            println!("Packed edition {edition}.");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let Some((command, root, site)) = arguments(std::env::args_os().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if let Err(error) = run(command, root, site) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
