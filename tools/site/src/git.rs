//! The `git` program, run in one directory.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};

use crate::source::one_line;

/// `git` in `dir`, with `env` added to every run.
pub struct Git<'a> {
    dir: &'a Path,
    env: &'a [(String, String)],
}

impl<'a> Git<'a> {
    #[must_use]
    pub fn new(dir: &'a Path, env: &'a [(String, String)]) -> Self {
        Git { dir, env }
    }

    fn output(&self, args: &[&str], env: &[(&str, &OsStr)]) -> Result<Output, String> {
        Command::new("git")
            .args(args)
            .current_dir(self.dir)
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .envs(env.iter().copied())
            .output()
            .map_err(|err| format!("cannot run git: {err}"))
    }

    /// The exact standard output, for a blob whose bytes must be preserved.
    pub fn bytes(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let output = self.output(args, &[])?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(failed(args, &output))
        }
    }

    /// The trimmed standard output.
    ///
    /// # Errors
    ///
    /// `git <args> failed: <its message>`, or why git cannot start.
    pub fn run(&self, args: &[&str]) -> Result<String, String> {
        self.run_with(args, &[])
    }

    /// As [`Git::run`], with `env` added, such as `GIT_INDEX_FILE`.
    ///
    /// # Errors
    ///
    /// As [`Git::run`].
    pub fn run_with(&self, args: &[&str], env: &[(&str, &OsStr)]) -> Result<String, String> {
        let output = self.output(args, env)?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            Err(failed(args, &output))
        }
    }

    /// Whether `git <args>` answers yes (exit 0) or no (exit 1), as
    /// `merge-base --is-ancestor` and `cat-file -e` do.
    ///
    /// # Errors
    ///
    /// Any other exit, or why git cannot start.
    pub fn test(&self, args: &[&str]) -> Result<bool, String> {
        let output = self.output(args, &[])?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(failed(args, &output)),
        }
    }
}

fn failed(args: &[&str], output: &Output) -> String {
    let message = one_line(&String::from_utf8_lossy(&output.stderr));
    format!("git {} failed: {message}", args.join(" "))
}
