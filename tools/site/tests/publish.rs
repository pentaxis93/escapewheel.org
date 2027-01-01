//! `publish`, against real git repositories standing in for the checkout, its
//! node and the seed, with `rad` faked.
#![allow(clippy::unwrap_used)]

mod common;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use common::FakeCards;
use site::publish::{Options, publish};
use site::radicle::{Identity, Radicle};
use site::render::{Card, Cards};
use site::song::Served;
use tempfile::TempDir;

/// The Philosophy page's copy, which the tests change to move main.
const HOME: &str = "site/copy/philosophy.md";

const ENV: [(&str, &str); 2] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
];

/// Run `git` in `dir`, apart from the user's and the system's configuration;
/// its trimmed standard output.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs(ENV)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// `refs/heads/pages` in `repo`, if it has one.
fn pages(repo: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--verify", "-q", "refs/heads/pages"])
        .current_dir(repo)
        .envs(ENV)
        .output()
        .unwrap();
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).unwrap().trim().to_owned())
}

fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// `rad`, faked: the node and the seed are local bare repositories, and an
/// announcement copies the node's `pages` to the seed.
struct FakeRad {
    node: PathBuf,
    seed: PathBuf,
    head: String,
    pages_rule: bool,
    reaches_seed: bool,
    announce_fails: bool,
    calls: RefCell<Vec<String>>,
}

impl Radicle for FakeRad {
    fn rid(&self, root: &Path) -> Result<String, String> {
        self.calls
            .borrow_mut()
            .push(format!("rid {}", root.display()));
        Ok("rad:zTest".into())
    }

    fn identity(&self, rid: &str) -> Result<Identity, String> {
        self.calls.borrow_mut().push(format!("identity {rid}"));
        Ok(Identity {
            head: self.head.clone(),
            pages_rule: self.pages_rule,
        })
    }

    fn announce(&self, rid: &str) -> Result<(), String> {
        self.calls.borrow_mut().push(format!("announce {rid}"));
        if self.reaches_seed {
            let node = path(&self.node);
            git(
                &self.seed,
                &["fetch", "-q", node, "+refs/heads/pages:refs/heads/pages"],
            );
        }
        if self.announce_fails {
            Err("rad sync --announce failed: timed out".into())
        } else {
            Ok(())
        }
    }
}

/// The live site, made up: each address answers from a map, or 404; each
/// address asked is kept where the test can see it.
#[derive(Default)]
struct Live {
    heads: HashMap<String, (u16, Option<u64>)>,
    asked: Rc<RefCell<Vec<String>>>,
}

impl Served for Live {
    fn head(&self, url: &str) -> Result<(u16, Option<u64>), String> {
        self.asked.borrow_mut().push(format!("HEAD {url}"));
        Ok(self.heads.get(url).copied().unwrap_or((404, None)))
    }

    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        self.asked.borrow_mut().push(format!("GET {url}"));
        Err("answered 404".to_owned())
    }
}

/// A checkout, its node and the seed, all serving one commit of `main`.
struct Fixture {
    tmp: TempDir,
    work: PathBuf,
    node: PathBuf,
    seed: PathBuf,
    head: String,
}

impl Fixture {
    fn rad(&self) -> FakeRad {
        FakeRad {
            node: self.node.clone(),
            seed: self.seed.clone(),
            head: self.head.clone(),
            pages_rule: true,
            reaches_seed: true,
            announce_fails: false,
            calls: RefCell::default(),
        }
    }

    fn options(&self) -> Options {
        Options {
            seed: Some(path(&self.seed).to_owned()),
            tries: 2,
            pause: Duration::ZERO,
            git_env: ENV.map(|(k, v)| (k.to_owned(), v.to_owned())).to_vec(),
            cards: Box::new(FakeCards),
            served: Box::new(Live::default()),
        }
    }

    /// The options, with the live site as `live`.
    fn options_with(&self, live: Live) -> Options {
        Options {
            served: Box::new(live),
            ..self.options()
        }
    }

    /// Commit `text` as `file` in the checkout and push `main` to its node and the
    /// seed; the new commit.
    fn advance(&self, file: &str, text: &str) -> String {
        fs::write(self.work.join(file), text).unwrap();
        git(&self.work, &["add", "--all"]);
        git(
            &self.work,
            &["commit", "-q", "-m", &format!("Change {file}")],
        );
        git(&self.work, &["push", "-q", "rad", "main"]);
        git(&self.work, &["push", "-q", path(&self.seed), "main"]);
        git(&self.work, &["rev-parse", "HEAD"])
    }

    /// Another delegate's checkout of the seed, with its own node.
    fn second(&self) -> (PathBuf, FakeRad) {
        let other = self.tmp.path().join("other");
        let node = self.tmp.path().join("node2.git");
        git(
            self.tmp.path(),
            &["init", "-q", "--bare", "-b", "main", path(&node)],
        );
        git(
            self.tmp.path(),
            &["clone", "-q", "-o", "seed", path(&self.seed), path(&other)],
        );
        git(&other, &["config", "user.name", "Other"]);
        git(&other, &["config", "user.email", "other@example.org"]);
        git(&other, &["remote", "add", "rad", path(&node)]);
        let rad = FakeRad { node, ..self.rad() };
        (other, rad)
    }
}

fn fixture() -> Fixture {
    fixture_with(|_| {})
}

/// A fixture whose first commit holds the site as `setup` leaves it.
fn fixture_with(setup: impl FnOnce(&Path)) -> Fixture {
    let tmp = TempDir::new().unwrap();
    let work = tmp.path().join("work");
    common::site_in(&work);
    setup(&work);
    fs::write(work.join(".gitignore"), "public/\n").unwrap();
    git(&work, &["init", "-q", "-b", "main"]);
    git(&work, &["config", "user.name", "Publisher"]);
    git(&work, &["config", "user.email", "publisher@example.org"]);
    git(&work, &["add", "--all"]);
    git(&work, &["commit", "-q", "-m", "Start"]);
    let node = tmp.path().join("node.git");
    let seed = tmp.path().join("seed.git");
    for bare in [&node, &seed] {
        git(
            tmp.path(),
            &["init", "-q", "--bare", "-b", "main", path(bare)],
        );
    }
    git(&work, &["remote", "add", "rad", path(&node)]);
    git(&work, &["push", "-q", "rad", "main"]);
    git(&work, &["push", "-q", path(&seed), "main"]);
    let head = git(&work, &["rev-parse", "HEAD"]);
    git(&seed, &["update-ref", "refs/rad/id", &head]);
    Fixture {
        tmp,
        work,
        node,
        seed,
        head,
    }
}

/// What a refused publish must leave as it was.
fn snapshot(f: &Fixture) -> (String, String, String) {
    (
        git(&f.work, &["status", "--porcelain"]),
        git(&f.work, &["rev-parse", "--symbolic-full-name", "HEAD"]),
        git(&f.work, &["rev-parse", "HEAD"]),
    )
}

/// The one line of a refused publish, which changed nothing.
fn refused(f: &Fixture, rad: &FakeRad, options: &Options) -> String {
    let before = snapshot(f);
    let problems = publish(&f.work, rad, options).unwrap_err().0;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(snapshot(f), before);
    for repo in [&f.work, &f.node, &f.seed] {
        assert_eq!(pages(repo), None, "{}", repo.display());
    }
    problems[0].clone()
}

fn assert_has(line: &str, parts: &[&str]) {
    for part in parts {
        assert!(line.contains(part), "{part:?} not in {line:?}");
    }
}

#[test]
fn refuses_uncommitted_changes() {
    let f = fixture();
    fs::write(f.work.join(HOME), "Changed.\n").unwrap();
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["uncommitted or untracked"]);
}

#[test]
fn refuses_untracked_files() {
    let f = fixture();
    fs::write(f.work.join("notes.txt"), "notes\n").unwrap();
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["uncommitted or untracked"]);
}

#[test]
fn refuses_a_commit_that_lacks_its_voice_reference() {
    let f = fixture_with(|work| {
        fs::remove_file(work.join(site::check::REFERENCE)).unwrap();
    });
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(
        &line,
        &["the voice reference (craft/voice/voice.md) cannot be read"],
    );
}

#[test]
fn refuses_a_text_the_voice_refuses() {
    let f = fixture_with(|work| {
        let path = work.join(HOME);
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("{text}\nThe face is zorps.\n")).unwrap();
    });
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["\"zorps\" breaks clause 1 of the voice reference"]);
}

#[test]
fn ignored_files_do_not_count() {
    let f = fixture();
    fs::create_dir(f.work.join("public")).unwrap();
    fs::write(f.work.join("public/x"), "x").unwrap();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert!(pages(&f.seed).is_some());
}

/// Draws each card as the bytes of the driver, which must have its packages.
struct Driver;

impl Cards for Driver {
    fn draw(&self, root: &Path, out: &Path, cards: &[Card]) -> Result<(), String> {
        let frames = root.join("tools/frames");
        assert!(frames.join("node_modules/playwright").is_dir());
        for card in cards {
            fs::copy(frames.join("cards.mjs"), out.join(card.path())).unwrap();
        }
        Ok(())
    }
}

#[test]
fn renders_the_commit_and_draws_its_cards_not_the_working_trees() {
    let driver = "tools/frames/cards.mjs";
    let f = fixture_with(|work| {
        fs::create_dir_all(work.join("tools/frames/node_modules/playwright")).unwrap();
        fs::write(work.join(driver), "the commit's driver").unwrap();
    });
    git(&f.work, &["update-index", "--skip-worktree", HOME, driver]);
    fs::write(f.work.join(HOME), "Hidden from status.\n").unwrap();
    fs::write(f.work.join(driver), "the folder's driver").unwrap();
    assert_eq!(git(&f.work, &["status", "--porcelain"]), "");
    let options = Options {
        cards: Box::new(Driver),
        ..f.options()
    };
    publish(&f.work, &f.rad(), &options).unwrap();
    let home = git(&f.seed, &["show", "pages:index.html"]);
    let philosophy = git(&f.seed, &["show", "pages:philosophy/index.html"]);
    assert!(!philosophy.contains("Hidden from status."), "{philosophy}");
    let image = "<meta property=\"og:image\" content=\"https://escapewheel.org/";
    let (_, card) = home.split_once(image).unwrap();
    let card = format!("pages:{}", card.split('"').next().unwrap());
    assert_eq!(git(&f.seed, &["show", &card]), "the commit's driver");
}

#[test]
fn a_published_address_is_kept_or_withdrawn() {
    let f = fixture();
    f.advance(HOME, "Text.\n\n## A kept heading\n\nMore.\n");
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    f.advance(HOME, "Text.\n\n## Another heading\n\nMore.\n");
    let served = pages(&f.seed);
    let problems = publish(&f.work, &f.rad(), &f.options()).unwrap_err().0;
    assert!(
        problems[0].starts_with("/philosophy/#a-kept-heading: published, and lost"),
        "{problems:?}"
    );
    assert_eq!(pages(&f.seed), served);
    f.advance(
        "site/redirects.toml",
        "[[withdrawn]]\naddress = \"/philosophy/#a-kept-heading\"\nreason = \"Renamed.\"\n",
    );
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_ne!(pages(&f.seed), served);
}

#[test]
fn refuses_on_the_pages_branch() {
    let f = fixture();
    git(&f.work, &["switch", "-q", "-c", "pages"]);
    let before = snapshot(&f);
    let problems = publish(&f.work, &f.rad(), &f.options()).unwrap_err().0;
    assert_has(&problems.join("\n"), &["on the pages branch"]);
    assert_eq!(snapshot(&f), before);
    assert_eq!(pages(&f.work), Some(f.head.clone()));
    assert_eq!(pages(&f.node), None);
    assert_eq!(pages(&f.seed), None);
}

#[test]
fn refuses_behind() {
    let f = fixture();
    let ahead = f.advance("notes.txt", "notes\n");
    git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["behind", &f.head, &ahead]);
}

#[test]
fn refuses_ahead() {
    let f = fixture();
    git(&f.work, &["commit", "-q", "--allow-empty", "-m", "Ahead"]);
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["ahead", "push main"]);
}

#[test]
fn refuses_apart() {
    let f = fixture();
    f.advance("notes.txt", "notes\n");
    git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
    git(&f.work, &["commit", "-q", "--allow-empty", "-m", "Apart"]);
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["apart"]);
}

#[test]
fn refuses_an_unfetched_main() {
    let f = fixture();
    let (other, _) = f.second();
    git(
        &other,
        &["commit", "-q", "--allow-empty", "-m", "Elsewhere"],
    );
    git(&other, &["push", "-q", "seed", "main"]);
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["has not been fetched"]);
}

#[test]
fn refuses_without_the_pages_rule() {
    let f = fixture();
    let rad = FakeRad {
        pages_rule: false,
        ..f.rad()
    };
    let line = refused(&f, &rad, &f.options());
    assert_has(
        &line,
        &[
            "xyz.radicle.crefs",
            "refs/heads/pages",
            "rad id update",
            "rad id accept",
        ],
    );
}

#[test]
fn refuses_a_stale_seed_identity() {
    let f = fixture();
    let stale = "ab".repeat(20);
    let rad = FakeRad {
        head: stale.clone(),
        ..f.rad()
    };
    let line = refused(&f, &rad, &f.options());
    assert_has(&line, &["rad sync and publish again", &stale, &f.head]);
}

#[test]
fn refuses_an_unreadable_seed() {
    let f = fixture();
    let missing = f.tmp.path().join("missing.git");
    let options = Options {
        seed: Some(path(&missing).to_owned()),
        ..f.options()
    };
    let line = refused(&f, &f.rad(), &options);
    assert_has(&line, &[path(&missing)]);

    let empty = f.tmp.path().join("empty.git");
    git(
        f.tmp.path(),
        &["init", "-q", "--bare", "-b", "main", path(&empty)],
    );
    let options = Options {
        seed: Some(path(&empty).to_owned()),
        ..f.options()
    };
    let line = refused(&f, &f.rad(), &options);
    assert_has(&line, &["serves no main"]);
}

#[test]
fn refuses_without_a_rad_remote() {
    let f = fixture();
    git(&f.work, &["remote", "remove", "rad"]);
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["no rad remote"]);
}

/// The `pages` commit's parents, its message and the names in its tree.
fn commit(repo: &Path, id: &str) -> (Vec<String>, String, String) {
    let parents = git(repo, &["rev-list", "--parents", "-n", "1", id]);
    let parents = parents.split(' ').skip(1).map(str::to_owned).collect();
    let message = git(repo, &["log", "-1", "--format=%B", id]);
    let names = git(repo, &["ls-tree", "--name-only", id]);
    (parents, message, masked(&names))
}

/// The names, with the home card's hash as `<hash>`: the card is named by
/// its bytes.
fn masked(names: &str) -> String {
    names
        .lines()
        .map(|name| {
            match name
                .strip_prefix("card-")
                .and_then(|n| n.strip_suffix(".png"))
            {
                Some(hash) if hash.len() == 12 && hash.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    "card-<hash>.png"
                }
                _ => name,
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn published(head: &str, pages: &str) -> String {
    format!("published main at {head} as pages {pages}")
}

const NAMES: &str = ".site-assets.json\n.well-known\n404.html\napple-touch-icon.png\napproaches\nassets\ncard-<hash>.png\ncolophon\nfavicon.ico\nfeed.xml\nglossary\nindex.html\nindex.md\ninstall\nllms.txt\nmethod\nphilosophy\nrobots.txt\nsearch\nsitemap.xml\nstatistics\nwheel";

#[test]
fn first_publish_is_an_orphan() {
    let f = fixture();
    let before = snapshot(&f);
    let index = fs::read(f.work.join(".git/index")).unwrap();
    let rad = f.rad();
    let lines = publish(&f.work, &rad, &f.options()).unwrap();
    let c = pages(&f.seed).unwrap();
    assert_eq!(lines, [published(&f.head, &c)]);
    assert_eq!(
        commit(&f.seed, &c),
        (
            Vec::new(),
            format!("Publish main at {}", f.head),
            NAMES.into()
        )
    );
    let addresses: site::assets::Addresses = serde_json::from_str(&git(
        &f.seed,
        &["show", &format!("{c}:{}", site::assets::MANIFEST)],
    ))
    .unwrap();
    let face = &addresses["assets/face.js"];
    let bytes = git(&f.seed, &["show", &format!("{c}:{face}")]);
    let source = git(&f.work, &["show", "HEAD:site/face.js"]);
    assert_eq!(
        bytes,
        source.replace(
            "/assets/wff_web.js",
            &format!("/{}", addresses["assets/wff_web.js"])
        )
    );
    assert_eq!(pages(&f.node), Some(c.clone()));
    assert_eq!(pages(&f.work), Some(c));
    assert_eq!(fs::read(f.work.join(".git/index")).unwrap(), index);
    assert_eq!(snapshot(&f), before);
    assert!(
        rad.calls
            .borrow()
            .contains(&"announce rad:zTest".to_owned())
    );
}

#[test]
fn nothing_to_publish() {
    let f = fixture();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c = pages(&f.seed).unwrap();
    let served = format!(
        "the seed already serves pages at {c}, published from main at {}",
        f.head
    );
    assert_eq!(
        publish(&f.work, &f.rad(), &f.options()).unwrap(),
        std::slice::from_ref(&served)
    );
    f.advance("README.md", "Not rendered.\n");
    assert_eq!(publish(&f.work, &f.rad(), &f.options()).unwrap(), [served]);
    assert_eq!(pages(&f.seed), Some(c));
}

#[test]
fn a_new_main_is_a_child() {
    let f = fixture();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c = pages(&f.seed).unwrap();
    let head = f.advance(HOME, "Changed.\n");
    let lines = publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c2 = pages(&f.seed).unwrap();
    assert_eq!(lines, [published(&head, &c2)]);
    assert_eq!(
        commit(&f.seed, &c2),
        (vec![c], format!("Publish main at {head}"), NAMES.into())
    );
}

#[test]
fn continues_another_machines_pages() {
    let f = fixture();
    let (other, other_rad) = f.second();
    publish(&other, &other_rad, &f.options()).unwrap();
    let c1 = pages(&f.seed).unwrap();
    assert_eq!(pages(&f.node), None);
    f.advance(HOME, "Changed.\n");
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c2 = pages(&f.seed).unwrap();
    assert_eq!(commit(&f.seed, &c2).0, [c1]);
}

#[test]
fn a_seed_that_does_not_show_the_push() {
    let f = fixture();
    let rad = FakeRad {
        reaches_seed: false,
        ..f.rad()
    };
    let problems = publish(&f.work, &rad, &f.options()).unwrap_err().0;
    let o = pages(&f.node).unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_has(&problems[0], &[&o, "lists no pages", "publish again"]);
    assert_eq!(pages(&f.seed), None);
}

#[test]
fn a_rerun_after_an_unconfirmed_push() {
    let f = fixture();
    let rad = FakeRad {
        reaches_seed: false,
        ..f.rad()
    };
    publish(&f.work, &rad, &f.options()).unwrap_err();
    let o = pages(&f.node).unwrap();
    let lines = publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_eq!(lines, [published(&f.head, &o)]);
    for repo in [&f.work, &f.node, &f.seed] {
        assert_eq!(pages(repo), Some(o.clone()), "{}", repo.display());
    }
}

#[test]
fn diverged_pages_are_refused() {
    let f = fixture();
    let rad = FakeRad {
        reaches_seed: false,
        ..f.rad()
    };
    publish(&f.work, &rad, &f.options()).unwrap_err();
    let o = pages(&f.node).unwrap();
    let (other, other_rad) = f.second();
    publish(&other, &other_rad, &f.options()).unwrap();
    let s = pages(&f.seed).unwrap();
    assert_ne!(o, s);
    let problems = publish(&f.work, &f.rad(), &f.options()).unwrap_err().0;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_has(
        &problems[0],
        &[
            &o,
            &s,
            &format!("git push --force rad {s}:refs/heads/pages"),
        ],
    );
    assert!(!problems[0].contains("rad sync"), "{}", problems[0]);
    assert_eq!(pages(&f.node), Some(o.clone()));
    assert_eq!(pages(&f.work), Some(o));
    assert_eq!(pages(&f.seed), Some(s));
}

#[test]
fn a_render_problem_stops_the_publish() {
    let f = fixture();
    f.advance("site/site.toml", "origin = 1\n");
    let line = refused(&f, &f.rad(), &f.options());
    assert_has(&line, &["site/site.toml"]);
}

#[test]
fn excluded_names_are_still_published() {
    let f = fixture();
    fs::write(f.work.join(".git/info/exclude"), "*.png\n*.xml\n").unwrap();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_eq!(commit(&f.seed, &pages(&f.seed).unwrap()).2, NAMES);
}

#[test]
fn publishes_from_a_detached_head() {
    let f = fixture();
    git(&f.work, &["switch", "-q", "--detach"]);
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert!(pages(&f.seed).is_some());
    assert_eq!(
        git(&f.work, &["rev-parse", "--symbolic-full-name", "HEAD"]),
        "HEAD"
    );
}

#[test]
fn a_failed_announce_still_confirms() {
    let f = fixture();
    let rad = FakeRad {
        announce_fails: true,
        ..f.rad()
    };
    let lines = publish(&f.work, &rad, &f.options()).unwrap();
    let c = pages(&f.seed).unwrap();
    assert_eq!(
        lines,
        [
            "rad sync --announce failed: timed out; looking for the commit on the seed anyway"
                .to_owned(),
            published(&f.head, &c)
        ]
    );
}

#[test]
fn the_index_is_not_rewritten() {
    let f = fixture();
    let status = Command::new("touch")
        .args(["-d", "2030-01-01", path(&f.work.join(HOME))])
        .status()
        .unwrap();
    assert!(status.success());
    let index = fs::read(f.work.join(".git/index")).unwrap();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_eq!(fs::read(f.work.join(".git/index")).unwrap(), index);
}

#[test]
fn refuses_a_worktree_on_the_pages_branch() {
    let f = fixture();
    git(&f.work, &["branch", "pages"]);
    let live = f.tmp.path().join("live");
    git(&f.work, &["worktree", "add", "-q", path(&live), "pages"]);
    let problems = publish(&f.work, &f.rad(), &f.options()).unwrap_err().0;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_has(&problems[0], &["pages branch", path(&live)]);
    assert_eq!(pages(&f.work), Some(f.head.clone()));
    assert_eq!(git(&live, &["status", "--porcelain"]), "");
    assert_eq!(pages(&f.node), None);
    assert_eq!(pages(&f.seed), None);
}

/// The first entry's song, as the fixture's silent file: the address the
/// live site would serve it at, and its size.
fn silence() -> (String, u64) {
    let audio = fs::read(common::repo().join("tools/test/song/silence.mp3")).unwrap();
    (
        format!(
            "https://escapewheel.org/audio/{}.mp3",
            site::source::sha256(&audio)
        ),
        audio.len() as u64,
    )
}

/// A site whose one entry has the silent song.
fn fixture_with_a_song() -> Fixture {
    fixture_with(|work| {
        common::entry(work, 0, "salt-and-void", "Salt & Void");
        common::song(work, "salt-and-void", None);
    })
}

#[test]
fn a_song_served_as_its_entry_says_publishes() {
    let f = fixture_with_a_song();
    let (url, bytes) = silence();
    let live = Live {
        heads: HashMap::from([(url.clone(), (200, Some(bytes)))]),
        ..Live::default()
    };
    let asked = live.asked.clone();
    publish(&f.work, &f.rad(), &f.options_with(live)).unwrap();
    assert!(pages(&f.seed).is_some());
    assert_eq!(*asked.borrow(), [format!("HEAD {url}")]);
}

#[test]
fn a_song_not_served_stops_the_publish_before_anything_is_pushed() {
    let (url, bytes) = silence();
    for (answer, what) in [
        (None, "answered 404"),
        (Some((404, None)), "answered 404"),
        (Some((200, Some(bytes + 1))), "answered 200 with"),
    ] {
        let f = fixture_with_a_song();
        let live = Live {
            heads: answer.map(|a| (url.clone(), a)).into_iter().collect(),
            ..Live::default()
        };
        let line = refused(&f, &f.rad(), &f.options_with(live));
        assert_eq!(
            line.split(" (").next().unwrap(),
            format!("entries/salt-and-void: its song is not served at {url} as {bytes} bytes")
        );
        assert_has(&line, &[what, "); place it, then publish"]);
        assert_eq!(pages(&f.node), None);
    }
}

#[test]
fn with_no_song_in_any_entry_the_live_site_is_asked_nothing() {
    let f = fixture();
    let live = Live::default();
    let asked = live.asked.clone();
    publish(&f.work, &f.rad(), &f.options_with(live)).unwrap();
    assert!(pages(&f.seed).is_some());
    assert!(asked.borrow().is_empty(), "{:?}", asked.borrow());
}

#[test]
fn a_publish_carries_old_assets_but_records_only_its_own_set() {
    let f = fixture();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let first = pages(&f.seed).unwrap();
    let manifest = |commit: &str| -> site::assets::Addresses {
        serde_json::from_str(&git(
            &f.seed,
            &["show", &format!("{commit}:{}", site::assets::MANIFEST)],
        ))
        .unwrap()
    };
    let old = manifest(&first);
    f.advance(
        "design/components/99-test.css",
        "/* A changed stylesheet. */\n",
    );
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let second = pages(&f.seed).unwrap();
    let new = manifest(&second);
    assert_ne!(old["assets/site.css"], new["assets/site.css"]);
    let names = git(&f.seed, &["ls-tree", "-r", "--name-only", &second]);
    for path in old.values().chain(new.values()) {
        assert!(names.lines().any(|name| name == path), "{path}");
    }
    let html = git(&f.seed, &["show", &format!("{second}:404.html")]);
    assert!(html.contains(&format!("/{}", new["assets/site.css"])));
    assert!(!html.contains(&format!("/{}", old["assets/site.css"])));
    assert_eq!(
        old.len(),
        new.len(),
        "the manifest never includes carried files"
    );
}

#[test]
fn replaced_research_text_keeps_its_old_address_and_bytes() {
    let f = fixture_with(|root| {
        common::write(
            root,
            "site/studies/test.toml",
            "title = 'Evidence'\npasses = []\npublished = 2027-01-01\ntext = '[Notes](/assets/research/test/notes.txt).'\n",
        );
        common::write(
            root,
            "site/studies/test/notes.txt",
            "Old /assets/example.css data.\n",
        );
    });
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let first = pages(&f.seed).unwrap();
    let manifest = |commit: &str| -> site::assets::Addresses {
        serde_json::from_str(&git(
            &f.seed,
            &["show", &format!("{commit}:{}", site::assets::MANIFEST)],
        ))
        .unwrap()
    };
    let old = manifest(&first)["assets/research/test/notes.txt"].clone();
    f.advance("site/studies/test/notes.txt", "New data.\n");
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let second = pages(&f.seed).unwrap();
    let new = manifest(&second)["assets/research/test/notes.txt"].clone();
    assert_ne!(old, new);
    assert_eq!(
        git(&f.seed, &["show", &format!("{second}:{old}")]),
        "Old /assets/example.css data."
    );
    assert_eq!(
        git(&f.seed, &["show", &format!("{second}:{new}")]),
        "New data."
    );
}
