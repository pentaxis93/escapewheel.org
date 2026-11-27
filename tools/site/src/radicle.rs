//! The repository's Radicle side, through the `rad` program: its RID, what a
//! publish needs from its identity, and announcing what was pushed.

use std::path::Path;

use std::process::Command;

use crate::source::one_line;

/// Runs a program with arguments: its exit code and its standard output, or
/// its standard error when it fails.
pub type Runner = Box<dyn Fn(&str, &[&str]) -> Result<(i32, String), String>>;

/// [`Runner`] by starting the program.
///
/// # Errors
///
/// Why the program cannot start.
pub fn run(program: &str, args: &[&str]) -> Result<(i32, String), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("cannot run {program}: {err}"))?;
    let stream = if output.status.success() {
        output.stdout
    } else {
        output.stderr
    };
    Ok((
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&stream).into_owned(),
    ))
}

/// Whether `s` is a Radicle repository ID, `rad:z` and base58.
#[must_use]
pub fn is_rid(s: &str) -> bool {
    s.strip_prefix("rad:z").is_some_and(|id| {
        let base58 =
            |c| matches!(c, '1'..='9' | 'A'..='H' | 'J'..='N' | 'P'..='Z' | 'a'..='k' | 'm'..='z');
        !id.is_empty() && id.chars().all(base58)
    })
}

/// What a publish needs from the repository's identity.
#[derive(Debug, PartialEq, Eq)]
pub struct Identity {
    /// The commit of the identity's latest accepted revision.
    pub head: String,
    /// Whether `xyz.radicle.crefs` has a rule for `refs/heads/pages`.
    pub pages_rule: bool,
}

/// Radicle, each failure a one-line message.
pub trait Radicle {
    /// The RID of the repository at `root`.
    ///
    /// # Errors
    ///
    /// Why it could not be read.
    fn rid(&self, root: &Path) -> Result<String, String>;

    /// The repository's identity.
    ///
    /// # Errors
    ///
    /// Why it could not be read.
    fn identity(&self, rid: &str) -> Result<Identity, String>;

    /// Announce the repository's refs to the seeds.
    ///
    /// # Errors
    ///
    /// Why the announcement failed.
    fn announce(&self, rid: &str) -> Result<(), String>;
}

/// Radicle through `rad`.
pub struct Rad {
    run: Runner,
}

impl Rad {
    /// Radicle through the `rad` program on `PATH`.
    #[must_use]
    pub fn new() -> Self {
        Self::with_runner(Box::new(run))
    }

    /// Radicle through `run` in place of starting programs.
    #[must_use]
    pub fn with_runner(run: Runner) -> Self {
        Rad { run }
    }

    /// `rad <args>`'s output, or its message on one line.
    fn rad(&self, args: &[&str]) -> Result<String, String> {
        let (code, out) = (self.run)("rad", args)?;
        if code == 0 {
            return Ok(out);
        }
        let message = one_line(&out);
        Err(if message.is_empty() {
            format!("rad {} failed", args.join(" "))
        } else {
            message
        })
    }
}

impl Default for Rad {
    fn default() -> Self {
        Self::new()
    }
}

impl Radicle for Rad {
    fn rid(&self, root: &Path) -> Result<String, String> {
        let root = root.display().to_string();
        let out = self.rad(&["inspect", &root])?;
        out.split_whitespace()
            .find(|word| is_rid(word))
            .map(str::to_owned)
            .ok_or_else(|| format!("rad inspect {root} printed no RID"))
    }

    fn identity(&self, rid: &str) -> Result<Identity, String> {
        let doc: serde_json::Value =
            serde_json::from_str(&self.rad(&["inspect", "--identity", rid])?)
                .map_err(|_| format!("rad inspect --identity {rid} did not print an identity"))?;
        let pages_rule =
            doc["payload"]["xyz.radicle.crefs"]["rules"]["refs/heads/pages"].is_object();
        let head = self
            .rad(&["inspect", "--history", rid])?
            .lines()
            .find_map(|line| line.strip_prefix("commit "))
            .map(str::trim)
            .filter(|id| id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()))
            .map(str::to_owned)
            .ok_or_else(|| format!("rad inspect --history {rid} printed no revision"))?;
        Ok(Identity { head, pages_rule })
    }

    fn announce(&self, rid: &str) -> Result<(), String> {
        let (code, out) = (self.run)("rad", &["sync", "--announce", rid])?;
        if code == 0 {
            Ok(())
        } else {
            Err(format!("rad sync --announce failed: {}", one_line(&out)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    type Answer<'a> = Result<(i32, &'a str), &'a str>;
    type Calls = Rc<RefCell<Vec<String>>>;
    type Owned = Result<(i32, String), String>;

    /// A [`Runner`] that answers each call by the first pattern its line
    /// holds, and records the calls.
    fn script(script: &[(&str, Answer)]) -> (Runner, Calls) {
        let calls = Calls::default();
        let seen = Rc::clone(&calls);
        let script: Vec<(String, Owned)> = script
            .iter()
            .map(|(p, a)| {
                (
                    (*p).to_owned(),
                    a.map(|(c, o)| (c, o.to_owned())).map_err(str::to_owned),
                )
            })
            .collect();
        let run: Runner = Box::new(move |program, args| {
            let line = format!("{program} {}", args.join(" "));
            seen.borrow_mut().push(line.clone());
            script
                .iter()
                .find(|(pattern, _)| line.contains(pattern.as_str()))
                .map_or_else(|| Err(format!("unscripted: {line}")), |(_, a)| a.clone())
        });
        (run, calls)
    }

    const HEAD: &str = "1aeeda6301d2b2b26fd92e2c190fe4690c728247";
    const HISTORY: &str = "commit 1aeeda6301d2b2b26fd92e2c190fe4690c728247\n\
                           parent a4ec00cea64a4fcbb71accc7a70451bfa213aa7e\n\
                           blob   a8949d2beb5746e9f78b9e58a32c839dffac27de\n\n    Propose revision\n";

    fn identity(payload: &str) -> String {
        format!(r#"{{"payload": {payload}, "delegates": ["did:key:z6Mkj"], "threshold": 1}}"#)
    }

    #[test]
    fn rid_is_read_from_the_root() {
        let (run, calls) = script(&[(
            "rad inspect",
            Ok((0, "rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K\n")),
        )]);
        let rad = Rad::with_runner(run);
        assert_eq!(
            rad.rid(Path::new("/r")),
            Ok("rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K".into())
        );
        assert_eq!(*calls.borrow(), ["rad inspect /r"]);
    }

    #[test]
    fn rid_failures() {
        let cases: [(Answer, &str); 3] = [
            (
                Ok((1, "✗ Error: not a repository\nat /r\n")),
                "✗ Error: not a repository at /r",
            ),
            (Ok((0, "nonsense\n")), "rad inspect /r printed no RID"),
            (Err("cannot run rad: gone"), "cannot run rad: gone"),
        ];
        for (answer, expected) in cases {
            let (run, _) = script(&[("rad inspect", answer)]);
            let err = Rad::with_runner(run).rid(Path::new("/r")).unwrap_err();
            assert_eq!(err, expected);
        }
    }

    #[test]
    fn identity_reads_the_rule_and_the_head() {
        let doc = identity(
            r#"{"xyz.radicle.crefs": {"rules": {"refs/heads/pages": {"allow": "delegates", "threshold": 1}}},
                "xyz.radicle.project": {"name": "x", "description": "y", "defaultBranch": "main"}}"#,
        );
        let (run, calls) = script(&[
            ("--identity", Ok((0, &doc))),
            ("--history", Ok((0, HISTORY))),
        ]);
        assert_eq!(
            Rad::with_runner(run).identity("rad:zX"),
            Ok(Identity {
                head: HEAD.into(),
                pages_rule: true
            })
        );
        assert_eq!(
            *calls.borrow(),
            [
                "rad inspect --identity rad:zX",
                "rad inspect --history rad:zX"
            ]
        );
    }

    #[test]
    fn identity_without_the_rule() {
        for payload in [
            r#"{"xyz.radicle.project": {"name": "x"}}"#,
            r#"{"xyz.radicle.crefs": {"rules": {"refs/tags/*": {"allow": "delegates", "threshold": 1}}}}"#,
        ] {
            let doc = identity(payload);
            let (run, _) = script(&[
                ("--identity", Ok((0, &doc))),
                ("--history", Ok((0, HISTORY))),
            ]);
            let read = Rad::with_runner(run).identity("rad:zX").unwrap();
            assert!(!read.pages_rule, "{payload}");
        }
    }

    #[test]
    fn identity_failures() {
        let doc = identity("{}");
        let cases: [(Answer, Answer, &str); 4] = [
            (
                Ok((0, "not json")),
                Ok((0, HISTORY)),
                "rad inspect --identity rad:zX did not print an identity",
            ),
            (
                Ok((0, &doc)),
                Ok((0, "nothing here\n")),
                "rad inspect --history rad:zX printed no revision",
            ),
            (
                Ok((1, "✗ Error: no\nsuch repository\n")),
                Ok((0, HISTORY)),
                "✗ Error: no such repository",
            ),
            (
                Ok((0, &doc)),
                Ok((1, "")),
                "rad inspect --history rad:zX failed",
            ),
        ];
        for (identity, history, expected) in cases {
            let (run, _) = script(&[("--identity", identity), ("--history", history)]);
            let err = Rad::with_runner(run).identity("rad:zX").unwrap_err();
            assert_eq!(err, expected);
        }
    }

    #[test]
    fn announce_runs_sync() {
        let (run, calls) = script(&[("rad sync", Ok((0, "✓ Synced\n")))]);
        assert_eq!(Rad::with_runner(run).announce("rad:zX"), Ok(()));
        assert_eq!(*calls.borrow(), ["rad sync --announce rad:zX"]);
        let (run, _) = script(&[("rad sync", Ok((1, "timed out\n")))]);
        assert_eq!(
            Rad::with_runner(run).announce("rad:zX"),
            Err("rad sync --announce failed: timed out".into())
        );
    }
}
