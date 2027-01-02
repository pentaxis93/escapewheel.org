//! `site publish`: commit the rendering of canonical `main` to `pages`,
//! push it to this delegate's node, and confirm the seed serves it.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tempfile::TempDir;

use crate::Problems;
use crate::assets::{self, Addresses};
use crate::check;
use crate::git::Git;
use crate::kept;
use crate::radicle::Radicle;
use crate::redirects::Withdrawn;
use crate::render::{self, Cards, Mode};
use crate::song::{self, Curl, Served};
use crate::voiced;

/// Where and how to publish.
pub struct Options {
    /// The seed's clone URL; `None` means [`seed_url`] of the repository's RID.
    pub seed: Option<String>,
    /// How many times to look for the pushed commit on the seed.
    pub tries: u32,
    /// The pause between looks.
    pub pause: Duration,
    /// Environment for every `git` run, such as `GIT_CONFIG_GLOBAL`.
    pub git_env: Vec<(String, String)>,
    /// What draws the cards.
    pub cards: Box<dyn Cards>,
    /// What asks the live site for a song's address.
    pub served: Box<dyn Served>,
}

impl Options {
    /// The seed itself, looked at for a minute, with the cards drawn by
    /// the pinned Chromium.
    #[must_use]
    pub fn live() -> Self {
        Options {
            seed: None,
            tries: 12,
            pause: Duration::from_secs(5),
            git_env: Vec::new(),
            cards: Box::new(render::Chromium),
            served: Box::new(Curl),
        }
    }
}

/// The seed's anonymous clone URL for `rid`, which Pages reads.
#[must_use]
pub fn seed_url(rid: &str) -> String {
    let id = rid.strip_prefix("rad:").unwrap_or(rid);
    format!("https://seed.weforge.build/{id}.git")
}

/// What the checks found, for the publish that follows them.
struct Checked {
    rid: String,
    seed: String,
    node: String,
    head: String,
    seed_pages: Option<String>,
}

/// `git ls-remote`'s answer for `name`.
fn listed<'a>(listing: &'a str, name: &str) -> Option<&'a str> {
    listing.lines().find_map(|line| {
        let (id, listed) = line.split_once('\t')?;
        (listed == name).then_some(id)
    })
}

/// Refuse a checkout with changes, or one where a branch publishing moves is
/// checked out.
fn checkout(git: &Git) -> Result<(), String> {
    if !git
        .run(&["--no-optional-locks", "status", "--porcelain"])?
        .is_empty()
    {
        return Err("the working tree has uncommitted or untracked changes; \
                    commit or remove them and publish again"
            .to_owned());
    }
    if git.run(&["rev-parse", "--symbolic-full-name", "HEAD"])? == "refs/heads/pages" {
        return Err(
            "the checkout is on the pages branch, which publishing moves; \
                    check out main and publish again"
                .to_owned(),
        );
    }
    let worktrees = git.run(&["worktree", "list", "--porcelain"])?;
    let mut at = None;
    for line in worktrees.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            at = Some(path);
        } else if line == "branch refs/heads/pages" {
            return Err(format!(
                "the pages branch is checked out in the worktree at {}, which publishing \
                 would move; check out another branch there and publish again",
                at.unwrap_or("another path")
            ));
        }
    }
    Ok(())
}

/// Refuse anything but a clean checkout of the seed's `main`, with the
/// `pages` rule in an identity the seed has.
fn check(
    root: &Path,
    git: &Git,
    radicle: &dyn Radicle,
    options: &Options,
) -> Result<Checked, String> {
    checkout(git)?;
    let rid = radicle.rid(root)?;
    let node = git
        .run(&["remote", "get-url", "--push", "rad"])
        .map_err(|_| {
            "the checkout has no rad remote to push pages to; \
         publish from a checkout made with rad clone or rad init"
                .to_owned()
        })?;
    let seed = options.seed.clone().unwrap_or_else(|| seed_url(&rid));
    let listing = git
        .run(&[
            "ls-remote",
            &seed,
            "refs/heads/main",
            "refs/heads/pages",
            "refs/rad/id",
        ])
        .map_err(|err| format!("cannot read the seed at {seed}: {err}"))?;
    let main = listed(&listing, "refs/heads/main")
        .ok_or_else(|| format!("the seed at {seed} serves no main; push main and publish again"))?;
    let head = git.run(&["rev-parse", "HEAD"])?;
    if head != main {
        return Err(if !git.test(&["cat-file", "-e", main])? {
            format!(
                "the seed's main {main} has not been fetched; run rad sync --fetch and \
                 git fetch rad, check out the seed's main and publish again"
            )
        } else if git.test(&["merge-base", "--is-ancestor", &head, main])? {
            format!(
                "HEAD {head} is behind the seed's main {main}; \
                 check out the seed's main and publish again"
            )
        } else if git.test(&["merge-base", "--is-ancestor", main, &head])? {
            format!(
                "HEAD {head} is ahead of the seed's main {main}; \
                 push main with git push rad main and publish again"
            )
        } else {
            format!(
                "HEAD {head} and the seed's main {main} are apart; \
                 publish from the seed's main, or merge and push main first"
            )
        });
    }
    let identity = radicle.identity(&rid)?;
    if !identity.pages_rule {
        return Err(
            "the identity has no xyz.radicle.crefs rule for refs/heads/pages, so the seed \
             would not serve pages; add it with rad id update --title \"Configure pages \
             canonical branch\" --payload xyz.radicle.crefs rules '{ \"refs/heads/pages\": \
             { \"allow\": \"delegates\", \"threshold\": 1 } }', have a second delegate \
             accept it with rad id accept, since an identity change needs a majority of the \
             delegates, run rad sync, and publish again"
                .to_owned(),
        );
    }
    match listed(&listing, "refs/rad/id") {
        Some(id) if id == identity.head => {}
        served => {
            return Err(format!(
                "the seed's identity is at {}, not {}, so it may not have the pages rule yet; \
                 run rad sync and publish again",
                served.unwrap_or("nothing"),
                identity.head
            ));
        }
    }
    Ok(Checked {
        seed_pages: listed(&listing, "refs/heads/pages").map(str::to_owned),
        rid,
        seed,
        node,
        head,
    })
}

/// Fetch `pages` from `url` unless `id` is already here.
fn fetch(git: &Git, url: &str, id: &str) -> Result<(), String> {
    if !git.test(&["cat-file", "-e", id])? {
        git.run(&[
            "fetch",
            "--no-tags",
            "--no-write-fetch-head",
            url,
            "refs/heads/pages",
        ])?;
    }
    Ok(())
}

/// The parent of the next `pages` commit: the newer of the seed's `pages` and
/// this delegate's own, or none.
fn parent(git: &Git, checked: &Checked) -> Result<Option<String>, String> {
    let listing = git
        .run(&["ls-remote", &checked.node, "refs/heads/pages"])
        .map_err(|err| format!("cannot read this delegate's node: {err}"))?;
    let own = listed(&listing, "refs/heads/pages");
    let seed = checked.seed_pages.as_deref();
    if let Some(id) = seed {
        fetch(git, &checked.seed, id)?;
    }
    if let Some(id) = own {
        fetch(git, &checked.node, id)?;
    }
    let newer = match (seed, own) {
        (None, None) => return Ok(None),
        (Some(one), None) | (None, Some(one)) => one,
        (Some(seed), Some(own)) => {
            if git.test(&["merge-base", "--is-ancestor", seed, own])? {
                own
            } else if git.test(&["merge-base", "--is-ancestor", own, seed])? {
                seed
            } else {
                return Err(format!(
                    "this delegate's pages {own} and the seed's pages {seed} have diverged, \
                     as when a publish from here never reached the seed and another was made \
                     since; while both stand, the seed cannot move pages for any delegate, so \
                     move yours back to the seed's with \
                     git push --force rad {seed}:refs/heads/pages and publish again"
                ));
            }
        }
    };
    Ok(Some(newer.to_owned()))
}

/// How long a reader may hold a page after another replaced it, in seconds.
const RETENTION: u64 = 24 * 60 * 60;

/// Adds to the rendering at `out` the assets of each publication a reader may
/// still hold a page of: the last, `parent`, and each replaced within
/// [`RETENTION`] before `now`. Each is known by its own manifest, which names
/// nothing that it carried.
fn carry(git: &Git, parent: &str, out: &Path, now: u64) -> Result<(), String> {
    let history = git.run(&["log", "--first-parent", "--format=%H %ct", parent])?;
    let mut replaced = now;
    for line in history.lines() {
        let (commit, date) = line.split_once(' ').ok_or("malformed pages history")?;
        let date = date.parse().map_err(|_| "malformed pages history")?;
        if std::mem::replace(&mut replaced, date) < now.saturating_sub(RETENTION) {
            continue;
        }
        let manifest = git.bytes(&["show", &format!("{commit}:{}", assets::MANIFEST)])?;
        let addresses: Addresses = serde_json::from_slice(&manifest).map_err(|e| e.to_string())?;
        for path in addresses.values() {
            let bytes = git.bytes(&["show", &format!("{commit}:{path}")])?;
            let target = out.join(path);
            let other = fs::read(&target).is_ok_and(|held| held != bytes);
            if !path.starts_with("assets/") || other || !assets::named_by(path, &bytes) {
                return Err(format!("{commit}: {path} is no asset's own address"));
            }
            let dir = target.parent().ok_or("asset has no parent")?;
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            fs::write(target, bytes).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Writes the files of `commit` to `to`, with a temporary index beside it. A
/// symbolic link, which could lead out of the commit, is refused.
fn export(git: &Git, commit: &str, to: &Path) -> Result<(), String> {
    let files = git.run(&["ls-tree", "-r", commit])?;
    if let Some(link) = files.lines().find(|file| file.starts_with("120000 ")) {
        return Err(format!("{commit} holds a symbolic link: {link}"));
    }
    let index = to.with_extension("index");
    let env = [("GIT_INDEX_FILE", index.as_os_str())];
    git.run_with(&["read-tree", commit], &env)?;
    let prefix = format!("--prefix={}/", to.display());
    git.run_with(
        &[
            "-c",
            "core.autocrlf=false",
            "checkout-index",
            "--all",
            &prefix,
        ],
        &env,
    )
    .map(|_| ())
}

/// Checks that the rendering at `site` keeps the addresses of the publication
/// `pages`, but for those `withdrawn`.
///
/// # Errors
///
/// Each address lost, or why they could not be compared.
pub fn keeps(git: &Git, pages: &str, withdrawn: &[Withdrawn], site: &Path) -> Result<(), Problems> {
    let one = |line: String| Problems(vec![line]);
    let dir = TempDir::new().map_err(|e| one(e.to_string()))?;
    let old = dir.path().join("pages");
    export(git, pages, &old).map_err(one)?;
    kept::check(&old, site, withdrawn).map_err(Problems)
}

/// Renders the commit `head`, exported into `dir`, and gives the tree of the
/// result and the sources it was made from. A clean status does not prove the
/// working tree equal to the commit.
fn render(
    root: &Path,
    git: &Git,
    head: &str,
    dir: &Path,
    options: &Options,
    parent: Option<&str>,
    now: u64,
) -> Result<(String, check::Checked), Problems> {
    let cards = options.cards.as_ref();
    let one = |line: String| Problems(vec![line]);
    let source = dir.join("source");
    export(git, head, &source).map_err(one)?;
    let packages = root.join("tools/frames/node_modules");
    if packages.exists() {
        fs::canonicalize(packages)
            .and_then(|at| symlink(at, source.join("tools/frames/node_modules")))
            .map_err(|e| one(format!("tools/frames/node_modules: {e}")))?;
    }
    let sources = check::check(&source).map_err(Problems)?;
    voiced::check(&source, &sources).map_err(Problems)?;
    let site = dir.join("site");
    render::render(&source, &sources, &site, Mode::Publication(cards)).map_err(Problems)?;
    if let Some(parent) = parent {
        carry(git, parent, &site, now).map_err(one)?;
    }
    render::weigh(&site, render::CEILING).map_err(one)?;
    let _ = std::fs::remove_file(site.join(render::MARK));
    let index = dir.join("index");
    let env = [("GIT_INDEX_FILE", index.as_os_str())];
    let work_tree = format!("--work-tree={}", site.display());
    git.run_with(
        &[
            "-c",
            "core.autocrlf=false",
            &work_tree,
            "add",
            "--all",
            "--force",
        ],
        &env,
    )
    .map_err(one)?;
    let tree = git.run_with(&["write-tree"], &env).map_err(one)?;
    Ok((tree, sources))
}

/// Look for `pages` at `commit` on the seed, `tries` times.
fn confirm(git: &Git, checked: &Checked, commit: &str, options: &Options) -> Result<(), String> {
    let mut seen = String::new();
    for attempt in 0..options.tries.max(1) {
        if attempt > 0 {
            thread::sleep(options.pause);
        }
        seen = match git.run(&["ls-remote", &checked.seed, "refs/heads/pages"]) {
            Ok(listing) => match listed(&listing, "refs/heads/pages") {
                Some(id) if id == commit => return Ok(()),
                Some(id) => format!("the seed lists pages at {id}"),
                None => "the seed lists no pages".to_owned(),
            },
            Err(err) => format!("the seed could not be read ({err})"),
        };
    }
    Err(format!(
        "{seen}, not {commit}; run site publish again to push and confirm it"
    ))
}

/// Publish the checkout at `root`, which must be canonical `main`, to `pages`;
/// the lines to report.
///
/// # Errors
///
/// Why it was refused or failed, one line.
pub fn publish(
    root: &Path,
    radicle: &dyn Radicle,
    options: &Options,
) -> Result<Vec<String>, Problems> {
    let one = |line: String| Problems(vec![line]);
    let git = Git::new(root, &options.git_env);
    let checked = check(root, &git, radicle, options).map_err(one)?;
    let dir =
        TempDir::new().map_err(|err| one(format!("cannot make a temporary directory: {err}")))?;
    let parent = parent(&git, &checked).map_err(one)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| one(e.to_string()))?
        .as_secs();
    let (tree, sources) = render(
        root,
        &git,
        &checked.head,
        dir.path(),
        options,
        parent.as_deref(),
        now,
    )?;
    let served = options.served.as_ref();
    song::proven(&sources.entries, &sources.settings, served).map_err(Problems)?;
    if let Some(pages) = &parent {
        keeps(
            &git,
            pages,
            &sources.redirects.withdrawn,
            &dir.path().join("site"),
        )?;
    }
    let unchanged = match &parent {
        Some(parent) => {
            git.run(&["rev-parse", &format!("{parent}^{{tree}}")])
                .map_err(one)?
                == tree
        }
        None => false,
    };
    let commit = match parent {
        Some(parent) if unchanged => {
            if checked.seed_pages.as_deref() == Some(parent.as_str()) {
                let subject = git
                    .run(&["log", "-1", "--format=%s", &parent])
                    .map_err(one)?;
                let main = subject.strip_prefix("Publish main at ").unwrap_or(&subject);
                return Ok(vec![format!(
                    "the seed already serves pages at {parent}, published from main at {main}"
                )]);
            }
            parent
        }
        parent => {
            let message = format!("Publish main at {}", checked.head);
            let mut args = vec!["commit-tree", &tree, "-m", &message];
            if let Some(parent) = &parent {
                args.extend(["-p", parent]);
            }
            git.run(&args).map_err(one)?
        }
    };
    git.run(&[
        "push",
        "--quiet",
        &checked.node,
        &format!("{commit}:refs/heads/pages"),
    ])
    .map_err(|err| one(format!("cannot push pages to this delegate's node: {err}")))?;
    git.run(&["update-ref", "refs/heads/pages", &commit])
        .map_err(one)?;
    let mut lines = Vec::new();
    if let Err(err) = radicle.announce(&checked.rid) {
        lines.push(format!("{err}; looking for the commit on the seed anyway"));
    }
    confirm(&git, &checked, &commit, options).map_err(one)?;
    lines.push(format!(
        "published main at {} as pages {commit}",
        checked.head
    ));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::text::sha256;

    #[test]
    fn assets_live_for_a_day_after_replacement_without_renewal_from_copies() {
        let repo = TempDir::new().unwrap();
        let env = vec![
            ("GIT_CONFIG_GLOBAL".to_owned(), "/dev/null".to_owned()),
            ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
            ("GIT_AUTHOR_NAME".to_owned(), "Test".to_owned()),
            ("GIT_AUTHOR_EMAIL".to_owned(), "test@example.org".to_owned()),
            ("GIT_COMMITTER_NAME".to_owned(), "Test".to_owned()),
            (
                "GIT_COMMITTER_EMAIL".to_owned(),
                "test@example.org".to_owned(),
            ),
        ];
        let git = Git::new(repo.path(), &env);
        git.run(&["init", "-q"]).unwrap();
        fs::create_dir(repo.path().join("assets")).unwrap();
        let now = 1_800_000_000;
        let mut paths = Vec::new();
        let mut tip = String::new();
        for (i, date) in [
            now - 10 * RETENTION,
            now - 5 * RETENTION,
            now - 7200,
            now - 3600,
            now - 100,
        ]
        .into_iter()
        .enumerate()
        {
            let bytes = format!("style {i}");
            let path = format!("assets/site-{}.css", &sha256(bytes.as_bytes())[..12]);
            fs::write(repo.path().join(&path), bytes).unwrap();
            // Every tree also holds all former files, as a carried set would.
            // Its manifest names only its own style.
            let manifest = Addresses::from([("assets/site.css".to_owned(), path.clone())]);
            fs::write(
                repo.path().join(assets::MANIFEST),
                serde_json::to_vec(&manifest).unwrap(),
            )
            .unwrap();
            paths.push(path);
            git.run(&["add", "--all"]).unwrap();
            let date = format!("@{date} +0000");
            git.run_with(
                &["commit", "-q", "-m", "Publish"],
                &[
                    ("GIT_AUTHOR_DATE", date.as_ref()),
                    ("GIT_COMMITTER_DATE", date.as_ref()),
                ],
            )
            .unwrap();
            tip = git.run(&["rev-parse", "HEAD"]).unwrap();
        }
        let out = TempDir::new().unwrap();
        carry(&git, &tip, out.path(), now).unwrap();
        assert!(
            !out.path().join(&paths[0]).exists(),
            "an expired copy is not renewed by later trees"
        );
        for path in &paths[1..] {
            assert!(out.path().join(path).is_file(), "{path}");
        }
        assert!(
            render::weigh(out.path(), 1)
                .unwrap_err()
                .contains("above its ceiling")
        );
        // Boundary inclusive: a page could have been served just before its
        // successor went live exactly a day ago.
        let boundary = TempDir::new().unwrap();
        carry(&git, &tip, boundary.path(), now - 7200 + RETENTION).unwrap();
        assert!(boundary.path().join(&paths[1]).exists());
        let later = TempDir::new().unwrap();
        carry(&git, &tip, later.path(), now + RETENTION).unwrap();
        for path in &paths[..4] {
            assert!(!later.path().join(path).exists(), "{path}");
        }
        assert!(
            later.path().join(&paths[4]).exists(),
            "the immediate predecessor survives any idle interval"
        );
    }
}
