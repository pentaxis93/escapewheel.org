//! `publish`, against real git repositories standing in for the checkout, its
//! node and the seed, with `rad` faked.
#![allow(clippy::unwrap_used)]

mod common;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use common::{Told, edit, made};
use site::publish::{Options, publish};
use site::radicle::{Identity, Radicle};
use site::render::{Card, Cards};
use site::song::Served;
use tempfile::TempDir;

/// The Method page's copy, which the tests change to move main, and a part of
/// it that they change.
const METHOD: &str = "site/copy/method.md";
const RULE: &str = "## The rule\n";

/// A made-up voice, with one word that it refuses.
const VOICE: &str = "```rules\n1 | witness elsewhere | zorps\n```\n\n```cases\npass | The face turns.\nrefuse 1 | The face is zorps.\n```\n";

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

/// The live site, made up: it answers every address alike.
struct Live(u16, Option<u64>);

impl Served for Live {
    fn head(&self, _: &str) -> Result<(u16, Option<u64>), String> {
        Ok((self.0, self.1))
    }

    fn get(&self, _: &str) -> Result<Vec<u8>, String> {
        unreachable!("a publish asks for no song whole")
    }
}

/// The size of the one song that the made-up entries have.
const SONG: u64 = 8332;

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

    /// One whose push the seed does not show.
    fn unseen(&self) -> FakeRad {
        FakeRad {
            reaches_seed: false,
            ..self.rad()
        }
    }

    fn options(&self) -> Options {
        Options {
            seed: Some(path(&self.seed).to_owned()),
            tries: 2,
            pause: Duration::ZERO,
            git_env: ENV.map(|(k, v)| (k.to_owned(), v.to_owned())).to_vec(),
            cards: Box::new(Told),
            served: Box::new(Live(200, Some(SONG))),
        }
    }

    /// Commits one edit in the checkout and pushes `main` to its node and the
    /// seed; the new commit.
    fn advance(&self, file: &str, from: &str, to: &str) -> String {
        edit(&self.work, file, from, to);
        git(&self.work, &["add", "--all"]);
        git(&self.work, &["commit", "-q", "-m", "Change"]);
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
    fs::rename(made().keep(), &work).unwrap();
    edit(&work, "craft/voice/voice.md", "", VOICE);
    let passages = [
        "function",
        "synthesis",
        "formulation",
        "reflections",
        "field-notes",
    ];
    let passages = passages.map(|name| format!("```{name}\nThe dial is still.\n```\n\n"));
    edit(
        &work,
        "craft/voice/voice-passages.md",
        "",
        &passages.concat(),
    );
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

/// What a refused publish says, which changed nothing.
fn refused(f: &Fixture, rad: &FakeRad, options: &Options) -> String {
    let before = (
        snapshot(f),
        [&f.work, &f.node, &f.seed].map(|repo| pages(repo)),
    );
    let problems = publish(&f.work, rad, options).unwrap_err().0;
    assert_eq!(
        (
            snapshot(f),
            [&f.work, &f.node, &f.seed].map(|repo| pages(repo))
        ),
        before
    );
    problems.join("\n")
}

fn assert_has(said: &str, parts: &[&str]) {
    for part in parts {
        assert!(said.contains(part), "{part:?} not in {said:?}");
    }
}

/// A file of the publication `commit`, as the seed serves it.
fn served(f: &Fixture, commit: &str, file: &str) -> String {
    git(&f.seed, &["show", &format!("{commit}:{file}")])
}

fn manifest(f: &Fixture, commit: &str) -> site::assets::Addresses {
    serde_json::from_str(&served(f, commit, site::assets::MANIFEST)).unwrap()
}

#[test]
fn refuses_a_commit_whose_site_is_not_sound() {
    for (file, from, to, why) in [
        ("site/site.toml", "", "origin = 1\n", "site/site.toml"),
        (
            "craft/voice/voice.md",
            "",
            "No rules.\n",
            "craft/voice/voice.md",
        ),
        (
            METHOD,
            RULE,
            "The face is zorps.\n",
            "\"zorps\" breaks clause 1 of the voice reference",
        ),
    ] {
        let f = fixture();
        f.advance(file, from, to);
        assert_has(&refused(&f, &f.rad(), &f.options()), &[why]);
    }
}

#[test]
fn refuses_uncommitted_changes() {
    let f = fixture();
    for (file, from) in [("notes.txt", ""), (METHOD, RULE)] {
        edit(&f.work, file, from, "Changed.\n");
        assert_has(
            &refused(&f, &f.rad(), &f.options()),
            &["uncommitted or untracked"],
        );
        git(&f.work, &["clean", "-fdq"]);
    }
}

#[test]
fn renders_the_commit_not_the_working_tree() {
    let f = fixture();
    git(&f.work, &["update-index", "--skip-worktree", METHOD]);
    edit(&f.work, METHOD, RULE, "Hidden from status.\n");
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let page = served(&f, "pages", "method/index.html");
    assert!(!page.contains("Hidden from status."), "{page}");

    // A link could lead out of the commit.
    let f = fixture_with(|work| {
        let (secret, tokens) = (work.with_file_name("secret"), "design/tokens.css");
        fs::rename(work.join(tokens), &secret).unwrap();
        std::os::unix::fs::symlink(secret, work.join(tokens)).unwrap();
    });
    let said = refused(&f, &f.rad(), &f.options());
    assert_has(&said, &["holds a symbolic link", "design/tokens.css"]);
}

#[test]
fn an_address_published_is_kept_or_withdrawn() {
    let f = fixture();
    // One that the seed has yet to show may reach it at any time.
    publish(&f.work, &f.unseen(), &f.options()).unwrap_err();
    f.advance(METHOD, RULE, "## Another heading\n");
    let said = refused(&f, &f.rad(), &f.options());
    assert!(
        said.starts_with("/method/#the-rule: published, and lost"),
        "{said}"
    );
    let before = pages(&f.seed);
    f.advance(
        "site/redirects.toml",
        "[[withdrawn]]",
        "[[withdrawn]]\naddress = \"/method/#the-rule\"\nreason = \"Renamed.\"\n\n[[withdrawn]]",
    );
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_ne!(pages(&f.seed), before);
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
fn draws_the_cards_with_the_commits_own_driver() {
    let f = fixture_with(|work| {
        let frames = work.join("tools/frames");
        fs::create_dir_all(frames.join("node_modules/playwright")).unwrap();
        fs::write(frames.join("cards.mjs"), "the commit's driver").unwrap();
    });
    let driver = "tools/frames/cards.mjs";
    git(&f.work, &["update-index", "--skip-worktree", driver]);
    fs::write(f.work.join(driver), "the folder's driver").unwrap();
    let options = Options {
        cards: Box::new(Driver),
        ..f.options()
    };
    publish(&f.work, &f.rad(), &options).unwrap();
    let names = git(&f.seed, &["ls-tree", "--name-only", "pages"]);
    let card = names.lines().find(|n| n.starts_with("card-")).unwrap();
    assert_eq!(served(&f, "pages", card), "the commit's driver");
}

#[test]
fn refuses_on_the_pages_branch() {
    let f = fixture();
    git(&f.work, &["switch", "-q", "-c", "pages"]);
    assert_has(
        &refused(&f, &f.rad(), &f.options()),
        &["on the pages branch"],
    );
}

#[test]
fn refuses_behind() {
    let f = fixture();
    let ahead = f.advance("notes.txt", "", "notes\n");
    git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
    assert_has(
        &refused(&f, &f.rad(), &f.options()),
        &["behind", &f.head, &ahead],
    );
}

#[test]
fn refuses_ahead_or_apart() {
    let f = fixture();
    git(&f.work, &["commit", "-q", "--allow-empty", "-m", "Ahead"]);
    assert_has(
        &refused(&f, &f.rad(), &f.options()),
        &["ahead", "push main"],
    );
    // With a main elsewhere too, the two are apart.
    git(&f.work, &["push", "-q", path(&f.seed), "main"]);
    git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
    git(&f.work, &["commit", "-q", "--allow-empty", "-m", "Apart"]);
    assert_has(&refused(&f, &f.rad(), &f.options()), &["apart"]);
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
    assert_has(
        &refused(&f, &f.rad(), &f.options()),
        &["has not been fetched"],
    );
}

#[test]
fn refuses_without_the_pages_rule() {
    let f = fixture();
    let rad = FakeRad {
        pages_rule: false,
        ..f.rad()
    };
    assert_has(
        &refused(&f, &rad, &f.options()),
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
    assert_has(
        &refused(&f, &rad, &f.options()),
        &["rad sync and publish again", &stale, &f.head],
    );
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
    assert_has(&refused(&f, &f.rad(), &f.options()), &["no rad remote"]);
}

/// The parents of the commit `id`, and its message.
fn commit(repo: &Path, id: &str) -> (Vec<String>, String) {
    let parents = git(repo, &["log", "-1", "--format=%P", id]);
    let parents = parents.split_whitespace().map(str::to_owned).collect();
    (parents, git(repo, &["log", "-1", "--format=%B", id]))
}

fn published(head: &str, pages: &str) -> String {
    format!("published main at {head} as pages {pages}")
}

#[test]
fn first_publish_is_an_orphan() {
    let f = fixture();
    // A file's time alone is no change, and a publish leaves the index be.
    let method = fs::File::open(f.work.join(METHOD)).unwrap();
    method.set_modified(std::time::UNIX_EPOCH).unwrap();
    fs::write(f.work.join(".git/info/exclude"), "*.png\n*.xml\n").unwrap();
    let before = (snapshot(&f), fs::read(f.work.join(".git/index")).unwrap());
    let rad = f.rad();
    let lines = publish(&f.work, &rad, &f.options()).unwrap();
    assert_eq!(
        (snapshot(&f), fs::read(f.work.join(".git/index")).unwrap()),
        before
    );
    let c = pages(&f.seed).unwrap();
    assert_eq!(lines, [published(&f.head, &c)]);
    assert_eq!(
        commit(&f.seed, &c),
        (Vec::new(), format!("Publish main at {}", f.head))
    );
    assert_eq!(pages(&f.node), Some(c.clone()));
    assert_eq!(pages(&f.work), Some(c.clone()));
    assert!(
        rad.calls
            .borrow()
            .contains(&"announce rad:zTest".to_owned())
    );
    // What the checkout's own excludes name is published too, and a script
    // asks for another by the address that it is served at.
    assert!(served(&f, &c, "feed.xml").contains("<entry>"));
    let addresses = manifest(&f, &c);
    let face = served(&f, &c, &addresses["assets/face.js"]);
    assert!(face.contains(&format!("/{}", addresses["assets/wff_web.js"])));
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
    f.advance("README.md", "", "Not rendered.\n");
    assert_eq!(publish(&f.work, &f.rad(), &f.options()).unwrap(), [served]);
    assert_eq!(pages(&f.seed), Some(c));
}

#[test]
fn a_new_main_is_a_child() {
    let f = fixture();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c = pages(&f.seed).unwrap();
    let head = f.advance(METHOD, RULE, "## The rule\n\nChanged.\n");
    let lines = publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c2 = pages(&f.seed).unwrap();
    assert_eq!(lines, [published(&head, &c2)]);
    assert_eq!(
        commit(&f.seed, &c2),
        (vec![c], format!("Publish main at {head}"))
    );
}

#[test]
fn continues_another_machines_pages() {
    let f = fixture();
    let (other, other_rad) = f.second();
    publish(&other, &other_rad, &f.options()).unwrap();
    let c1 = pages(&f.seed).unwrap();
    assert_eq!(pages(&f.node), None);
    f.advance(METHOD, RULE, "## The rule\n\nChanged.\n");
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let c2 = pages(&f.seed).unwrap();
    assert_eq!(commit(&f.seed, &c2).0, [c1]);
}

#[test]
fn a_rerun_after_an_unconfirmed_push() {
    let f = fixture();
    let problems = publish(&f.work, &f.unseen(), &f.options()).unwrap_err().0;
    let o = pages(&f.node).unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_has(&problems[0], &[&o, "lists no pages", "publish again"]);
    assert_eq!(pages(&f.seed), None);
    let lines = publish(&f.work, &f.rad(), &f.options()).unwrap();
    assert_eq!(lines, [published(&f.head, &o)]);
    for repo in [&f.work, &f.node, &f.seed] {
        assert_eq!(pages(repo), Some(o.clone()), "{}", repo.display());
    }
}

#[test]
fn diverged_pages_are_refused() {
    let f = fixture();
    publish(&f.work, &f.unseen(), &f.options()).unwrap_err();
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

#[test]
fn a_song_not_served_stops_the_publish_before_anything_is_pushed() {
    let f = fixture();
    for (live, what) in [
        (Live(404, None), "answered 404"),
        (Live(200, Some(SONG + 1)), "answered 200 with"),
    ] {
        let options = Options {
            served: Box::new(live),
            ..f.options()
        };
        let said = refused(&f, &f.rad(), &options);
        assert_has(
            &said,
            &[
                "entries/salt-and-void: its song is not served at",
                what,
                "; place it, then publish",
            ],
        );
    }
}

#[test]
fn a_publish_carries_old_assets_but_records_only_its_own_set() {
    let f = fixture();
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let old = manifest(&f, "pages");
    f.advance("site/studies/lamp-list/notes.txt", "", "New data.\n");
    f.advance(
        "design/components/99-test.css",
        "",
        "/* A changed stylesheet. */\n",
    );
    publish(&f.work, &f.rad(), &f.options()).unwrap();
    let new = manifest(&f, "pages");
    assert_eq!(
        old.len(),
        new.len(),
        "the manifest never includes carried files"
    );
    let names = git(&f.seed, &["ls-tree", "-r", "--name-only", "pages"]);
    assert!(
        old.values()
            .chain(new.values())
            .all(|path| names.lines().any(|name| name == path))
    );
    let notes = "assets/research/lamp-list/notes.txt";
    assert_eq!(served(&f, "pages", &new[notes]), "New data.");
    assert_ne!(served(&f, "pages", &old[notes]), "New data.");
    let page = served(&f, "pages", "404.html");
    assert!(page.contains(&new["assets/site.css"]) && !page.contains(&old["assets/site.css"]));
}
