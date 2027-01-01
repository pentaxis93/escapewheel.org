//! face-unpack's command line.

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  face-unpack unpack <package.apk> <sitting log> <faces/<face>>
  face-unpack check <faces/<face>> [<package.apk>]";

/// What to print, and whether all is well.
fn run(args: &[&str]) -> Result<(String, bool), String> {
    let (dir, problems, what) = match args {
        ["unpack", package, log, dir] => {
            let n = face_unpack::unpack_into(Path::new(package), Path::new(log), Path::new(dir))?;
            return Ok((format!("unpacked {n} files into {dir}"), true));
        }
        ["check", dir] => (
            dir,
            face_unpack::check(Path::new(dir))?,
            "the one its manifest records",
        ),
        ["check", dir, package] => (
            dir,
            face_unpack::check_package(Path::new(dir), Path::new(package))?,
            "faithful to its package",
        ),
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    Ok(if problems.is_empty() {
        (format!("{dir}: the tree is {what}"), true)
    } else {
        (problems.join("\n"), false)
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok((text, well)) => {
            println!("{text}");
            ExitCode::from(u8::from(!well))
        }
        Err(e) => {
            eprintln!("face-unpack: {e}");
            ExitCode::FAILURE
        }
    }
}
