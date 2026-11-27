//! `tokens`: design tokens to CSS, and their contrast check.
//!
//! ```text
//! tokens css <tokens.json> [--dark <tokens.json>] [--out <file>]
//! tokens check <tokens.json> [--dark <tokens.json>] --pairs <pairs.json>
//! ```
//!
//! Exit 0 when done, 1 when the tokens, the pairs or their contrast are at
//! fault, and 2 when it cannot run: a usage error, or a file it cannot read or
//! write.

use std::fs;
use std::io::{self, Write as _};
use std::process::ExitCode;

use tokens::{Theme, Tokens, contrast, css, parse, parse_pairs};

const DARK: &str = "(prefers-color-scheme: dark)";
const USAGE: &str = "usage: tokens css <tokens.json> [--dark <tokens.json>] [--out <file>]\n       \
                     tokens check <tokens.json> [--dark <tokens.json>] --pairs <pairs.json>";

struct Args {
    command: String,
    base: String,
    dark: Option<String>,
    out: Option<String>,
    pairs: Option<String>,
}

fn args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let command = it.next().ok_or(USAGE)?;
    let base = it.next().ok_or(USAGE)?;
    let mut parsed = Args {
        command,
        base,
        dark: None,
        out: None,
        pairs: None,
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--dark" => parsed.dark = Some(value),
            "--out" => parsed.out = Some(value),
            "--pairs" => parsed.pairs = Some(value),
            _ => return Err(USAGE.to_owned()),
        }
    }
    Ok(parsed)
}

/// A file that cannot be read is exit 2; tokens at fault are exit 1.
fn load(path: &str) -> Result<Tokens, (u8, Vec<String>)> {
    let text = fs::read_to_string(path).map_err(|e| (2, vec![format!("{path}: {e}")]))?;
    parse(&text).map_err(|p| (1, p.into_iter().map(|l| format!("{path}: {l}")).collect()))
}

fn run() -> Result<Vec<String>, (u8, Vec<String>)> {
    let args = args().map_err(|e| (2, vec![e]))?;
    if !matches!(args.command.as_str(), "css" | "check") {
        return Err((2, vec![USAGE.to_owned()]));
    }
    let base = load(&args.base)?;
    let dark = match &args.dark {
        Some(path) => Some(load(path)?),
        None => None,
    };
    let themes: Vec<Theme> = dark
        .iter()
        .map(|tokens| Theme {
            name: "dark",
            media: DARK,
            tokens,
        })
        .collect();
    let written = css(&base, &themes).map_err(|p| (1, p))?;
    match args.command.as_str() {
        "css" => {
            match &args.out {
                Some(path) => {
                    fs::write(path, &written).map_err(|e| (2, vec![format!("{path}: {e}")]))?
                }
                None => io::stdout()
                    .write_all(written.as_bytes())
                    .map_err(|e| (2, vec![format!("standard output: {e}")]))?,
            }
            Ok(Vec::new())
        }
        "check" => {
            let path = args.pairs.ok_or((2, vec![USAGE.to_owned()]))?;
            let text = fs::read_to_string(&path).map_err(|e| (2, vec![format!("{path}: {e}")]))?;
            let pairs = parse_pairs(&text).map_err(|e| (1, vec![format!("{path}: {e}")]))?;
            let findings = contrast(&base, &themes, &pairs);
            if findings.is_empty() {
                Ok(vec![format!(
                    "tokens: {} pairs pass in every theme",
                    pairs.len()
                )])
            } else {
                Err((1, findings))
            }
        }
        _ => unreachable!("the command was checked above"),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err((code, lines)) => {
            for line in lines {
                eprintln!("{line}");
            }
            ExitCode::from(code)
        }
    }
}
