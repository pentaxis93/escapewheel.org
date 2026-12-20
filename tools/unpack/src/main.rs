//! face-unpack's command line.

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  face-unpack unpack <package.apk> <sitting log> <faces/<face>>
  face-unpack check <faces/<face>> [<package.apk>]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parts: Vec<&str> = args.iter().map(String::as_str).collect();
    match parts.as_slice() {
        ["unpack", package, log, dir] => {
            match face_unpack::unpack_into(Path::new(package), Path::new(log), Path::new(dir)) {
                Ok(files) => {
                    println!("unpacked {} files into {dir}", files.len());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("face-unpack: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        ["check", dir] => report(
            dir,
            face_unpack::check(Path::new(dir)),
            "the one its manifest records",
        ),
        ["check", dir, package] => report(
            dir,
            face_unpack::check_package(Path::new(dir), Path::new(package)),
            "faithful to its package",
        ),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The check's verdict on `dir`: the tree is `what`, or each problem.
fn report(dir: &str, checked: face_unpack::bytes::Result<Vec<String>>, what: &str) -> ExitCode {
    match checked {
        Ok(problems) if problems.is_empty() => {
            println!("{dir}: the tree is {what}");
            ExitCode::SUCCESS
        }
        Ok(problems) => {
            for p in problems {
                println!("{p}");
            }
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("face-unpack: {e}");
            ExitCode::FAILURE
        }
    }
}
