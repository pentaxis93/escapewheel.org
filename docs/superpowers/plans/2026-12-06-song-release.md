# Each song of the Escape Wheel goes up on YouTube when its entry goes live: implementation plan

Date: 2026-12-06. Status: planned by the hand song-release on 2026-12-06,
on the approved spec; reviewed by a model of another family
([The review's round](#the-reviews-round)). Slug: `song-release`. Home:
escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

> **For agentic workers:** Parts 2 and 3 are rig parts, built by the
> dispatched path over one convoy each, slung by the Mayor. A task's bead
> carries its brief and nothing else of this plan, so every brief names what
> it needs from [Global Constraints](#global-constraints) and
> [Decisions this plan makes](#decisions-this-plan-makes), which the builder
> reads here before the task. Parts 1, 4, and 5 are worked by hands and by
> the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** each song of the Escape Wheel goes up on YouTube, as a song that
stands on its own, when its entry goes live on escapewheel.org, with no
one's hand: the working keeps the song's cover and writes its publishing
package, a job on Babbie reads the live site and uploads each song once, and
the songs already live go up in Publication's order.

**Architecture:** the keeper gains `keep_cover` (Part 1); the craft's skills
have the song's renderer keep the cover and return YouTube's tags and the
sung language, and have the act write `[song.cover]`, `[song.youtube]`, and
`release/youtube.json` (Part 2). `song-release` is a Rust crate of
escapewheel.org's workspace (Part 3). Its decisions are pure functions over
the feed, the workings, and its ledger, and each thing outside it, the
site, the take tool, Google, ffmpeg, and the city's mail, is reached
through a trait the job owns, with a fake for the tests of a run and one
real adapter. The real adapter for Google speaks HTTP in-process and is
tested against a stand-in server on loopback. Babbie's configuration builds
the crate from a pinned commit of escapewheel.org's `main`, with ffmpeg in
its closure, and runs it by a systemd user timer (Part 4). The operator
gives the grant once, and the deploy brings the backlog up (Part 5).

**Tech Stack:** Rust 1.98.1 in escapewheel.org's workspace, by
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
and weforge-commons' ADR 0014, with the workspace's `serde`, `serde_json`,
`toml`, `sha2`, `roxmltree`, and `tempfile`, and one new crate, `ureq` 3
with its default rustls, for HTTP; POSIX shell for the take tool, which
glues `git` as `tools/take-entry.sh` does; ffmpeg and ffprobe; Node's
built-in test runner for the keeper, which is JavaScript already; Markdown
for the craft's skills; Nix (`rustPlatform.buildRustPackage`, a systemd
user service and timer) in pentaxis93-nix-config; YouTube Data API v3 and
Google's OAuth 2.0 for installed apps; Radicle for delivery, and GitHub for
sigil-workings.

**Spec:** `docs/superpowers/specs/2026-12-06-song-release-design.md`
(escapewheel.org), approved on 2026-12-06 by the liaison as the operator's
envoy. This plan restates none of its reasons.

## Global Constraints

Every task's brief rests on these.

- **This plan is public, and two of its repositories are private.**
  escapewheel.org and pentaxis93-nix-config are public; sigil-craft and
  sigil-workings are private. Public text (this plan, a commit or a patch
  in a public repository, a bead, a mail) names a private repository's
  file by its path and never says what the file holds: it quotes no skill,
  no document, and no code of theirs. A brief for a private repository
  therefore states the change in the approved spec's own terms, and its
  builder reads the files themselves. A commit message in a private
  repository holds nothing private either, since a message can be quoted
  where the text cannot.
- **No secret anywhere.** No token, secret, authorization code, client id,
  `Authorization` header, private host address, or work-store identifier
  appears in a file, a fixture, a test's name, a commit, a patch, a bead,
  or a mail, in any of the four repositories. Fixtures
  use made-up values that announce themselves: `ya29.MADE-UP-ACCESS`,
  `1//MADE-UP-REFRESH`, `GOCSPX-MADE-UP-SECRET`, `4/MADE-UP-CODE`,
  `made-up.apps.googleusercontent.com`, the channel `UCmadeup`, and the
  uploads playlist `UUmadeup`. Public text names the change by its slug,
  `song-release`, never by a store ID.
- **No working's private text leaves sigil-workings.** A fixture of a
  working is made up; no statement, intent, note, or name of a real
  unpublished working is copied into a test, a commit, or a mail.
- **Commits.** A commit's subject is one imperative sentence saying what
  changed, with no prefix; its body gives the reason where the subject
  cannot. No commit or patch carries `Co-Authored-By`, `Claude-Session`, or
  a session's link, in any of the four repositories, whatever a
  repository's history shows.
- **Prose.** American English with the serial comma, and no em-dash. The
  package's text and the documents hold to
  [the voice reference](../../../site/voice.md) where the spec says so.
- **Tests first.** Each task writes its tests before the code they hold,
  sees them fail for the reason the brief names, and then makes them pass.
  A test asserts on what is left after the act: the ledger, the mails
  sent, the videos the fake channel holds, a file's bytes. No test asserts
  that a call was made where a state can be read instead.
- **No test reaches a real service.** No test calls escapewheel.org,
  GitHub, Google, YouTube, or Suno. Answers typed from Google's
  documentation are kept as fixtures, and each fixture's first line names
  the page it was typed from and the day it was read. They are typed, not
  recorded, since no grant exists at the build; the deploy's first run is
  their check against the live API (Part 5).
- **escapewheel.org's checks** are `bin/check`, from the repository's
  root. On Babbie `cargo` is the city's compute client, which builds and
  tests on the compute host: a Rust test may use the loopback and `git`,
  and may not need ffmpeg, a browser, or the network. A tool is built for
  use on Babbie with `sh tools/build-tool.sh <tool>` and run from
  `target/bin/`. One Nix command runs at a time; `free -m` first, and stop
  below 1 GiB available.
- **sigil-workings is a shared checkout.** Circles run in
  `~/src/sigil-workings` on `main`, so a change there is live for a
  circle at once. Its work is done in a worktree of its own, on a branch,
  and reaches `main` and `origin` only outside circle hours (14:00Z to
  17:00Z) and while no act of the city's runs there.
- **The craft's repository has rules of its own for a change to a
  skill,** in its `AGENTS.md`, which its builder reads first and holds
  to. Its checks are `bin/check`.
- **A part's blockers form one chain:** each task is blocked by the one
  before it alone. What a part waits on outside itself is in
  [What each part waits on](#what-each-part-waits-on).
- **Each part's change is reviewed by a model of another family before it
  merges,** by the routine of the path that builds it: the dispatched
  path's for a rig part, and the `ship` skill's for a hand's patch. For
  sigil-workings, which has no patches, the hand runs that review on its
  branch's diff before the branch reaches `main`.

## What has happened since the spec

The plan rests on these, each read on 2026-12-06.

- **escapewheel.org's `main` moved.** The spec's branch was brought level
  with `main` at `fc504e9`. `main` now holds ADR 0019, the home page's, so
  the record the spec calls ADR 0019 takes the next free number, 0020 as
  `main` stands.
- **The operator's act is done but for the grant.** Steps 1 to 5 of the
  spec's list were worked with the operator in the change youtube-channel,
  and decision 7's verification is part of that setup. What exists: a
  Brand Account channel named "Escape Wheel", with the handle
  `@escapewheelsongs`; the Google Cloud project `escape-wheel-song-release`
  with the YouTube Data API v3 enabled; its consent screen with the
  audience External, published In production, unverified, with the two
  scopes saved; and an OAuth client of the Desktop type. Going In
  production asked for more than the spec's step 4: an application home
  page, `https://escapewheel.org`, a privacy policy link,
  `https://escapewheel.org/colophon/`, and `escapewheel.org` as an
  authorized domain, all set. The client's file is Google's own download,
  `client_secret_<client id>.json`, already in `~/.config/song-release/` on
  Babbie (the folder 0700, the file 0600). The project sits under an
  organization of the operator's, so Google offered Internal; External
  stands, as the spec says. At the grant Google asks which account or
  channel to authorize, and the Escape Wheel channel is the one. The
  operator's decisions, with their reasons, are on the change's epic.
- **The craft has moved since the spec was written.** Its skills name
  some things in other words than the spec's, and what the spec calls a
  row of a skill may stand in more than one place of it. Each skill is
  changed in the words and the places it holds at the build, wherever its
  rule stands.
- **The backlog is every song without a cover.** The spec names After
  the Squall. The request is run for each working that has a song kept
  and no cover, whether or not it is published, by the spec's own
  sentence on a song cast while the change is built.
- **sigil-craft's rig checkout is behind its seed's `main`.** Part 2 is
  built from the seed's `main`.
- **sigil-workings takes the craft from sigil-craft's mirror on GitHub,**
  so the craft's pointer can move only once the mirror holds Part 2's
  merge.

## Decisions this plan makes

Within the spec; each gives what was chosen and why.

**The record's number.** The ADR is the next free number in `docs/adr/` at
the build, 0020 as `main` stands, with the spec's title.

**HTTP in-process.** The job speaks HTTP through `ureq`, not through
`curl` as `site song --served` does. An access token then never stands in
a command line, a status and a header are read directly, a video is sent
from an offset of its file, and the real adapter is tested against a
stand-in on loopback wherever `cargo test` runs. weforge-commons' ADR 0014
counts a dependency's whole burden and makes no goal of a smaller count.
The version is the newest that is at least two weeks old at the build,
held by `Cargo.lock`.

**A pure core, a thin shell, and both kinds of stand-in** (library record,
1 to 6). What a run decides is decided by functions of plain values: which
songs are due, whether a package is whole and level with its entry, what a
song in doubt does next, whether a failure is told. They carry most of the
tests. The run itself is tested from its outermost function with fakes at
the job's own traits, which can fail on a chosen call. The one real
adapter that speaks a wire protocol, Google's, is tested against a
stand-in server. The moment, `now`, is a parameter of every decision, and
only the shell reads the system's clock; no passage of the library covers
that, or the atomic write of a file, and both are the plan's own.

**The seams.** In `tools/song-release/src/ports.rs`:

```rust
/// The live site.
pub trait Site {
    fn feed(&self) -> Result<String, Passing>;
    fn twin(&self, address: &str) -> Result<String, Passing>;
}
/// The workings, taken into an empty folder.
pub trait Take {
    fn take(&self, into: &Path) -> Result<(), Passing>;
}
/// Google and the channel. `renew` takes a new access token; no other
/// method renews, but once at a 401.
pub trait Channel {
    fn renew(&mut self) -> Result<(), Google>;
    fn uploads(&mut self) -> Result<Vec<Video>, Google>;
    fn open(&mut self, package: &str, size: u64) -> Result<String, Google>;
    fn send(&mut self, session: &str, video: &Path, from: u64, size: u64) -> Result<Video, Google>;
    fn ask(&mut self, session: &str, size: u64) -> Result<Asked, Google>;
}
/// The frame, by ffmpeg: the cover's width and height, as it was read.
pub trait Framer {
    fn frame(&self, cover: &Path, master: &Path, out: &Path) -> Result<(u32, u32), String>;
}
/// The city's mail.
pub trait Mail {
    fn send(&self, to: &str, notify: bool, subject: &str, body: &str) -> Result<(), String>;
}

pub struct Passing(pub String);            // a failure that may pass: told after a day
pub struct Video { pub id: String, pub title: String, pub description: String, pub privacy: Option<String> }
/// `Holds(n)`: the session holds the video's first `n` bytes.
pub enum Asked { Whole(Video), Holds(u64), Gone }
pub enum Google {
    Refused(String),      // the grant: invalid_grant, invalid_client, insufficientPermissions, a second 401, no grant
    Quota,                // quotaExceeded
    UploadLimit,          // uploadLimitExceeded
    Rejected(String),     // any other 4xx of the API: what was sent is refused
    Forbidden(String),    // 403 with any other reason
    Unanswered(String),   // 408, 429, 5xx, a session gone under a send, or no answer
    Unreachable(String),  // the token endpoint unreachable, 429, or 5xx
}
```

`run::run(&mut Outside, &Settings, now: Moment) -> Ended` is the
outermost function. `Outside` holds one of each trait and the writer the
run's lines go to, and `src/main.rs` is the one place that builds the
real ones. `Ended` says how the run ended (it ran, the lock was held, or
it stopped, with why), for the binary's status and for the tests.

**The subcommands.** `song-release run` is one run, and what the unit
starts. `song-release` with no argument prints its usage and ends with
status 2, as the repository's other tools do: `tools/build-tool.sh` runs
each tool it builds with no argument, and `bin/check` builds this one, so
a bare invocation must never be a run. The others are `unpark`,
`channel`, `authorize`, `frame`, `prove`, and `drill`.

**The settings.** `~/.config/song-release/config.toml`. `run`, `frame`,
and `drill` need it whole, and a missing file or key ends them with
status 2, naming it. `authorize`, `channel`, `prove`, and `unpark` run
without it, so that the grant can be given and the frame proven before
the job is turned on: they take the defaults below, and the file's
`[endpoints]` where the file is there.

```toml
fill = "black"          # the frame's sides (decision 6); "black" is its one value
liaison = "liaison"     # who hears of each song, once
mayor = "mayor"         # who hears of what needs a hand
city = "<the city's path>"   # where `gc mail send` sends, as GC_CITY
from = "song-release"   # the sender's name
```

The spec gives the fill and the two addresses; `city` and `from` are
added, since a systemd unit has neither a city nor a session to send as.
A mail to the Mayor asks for a turn (`--notify`), and a mail to the liaison
does not: the first needs a hand, and the second is read when the liaison
next speaks with the operator. An optional table, `[endpoints]`, replaces
any of the places the job reaches, and exists for the tests and for a
drill: `feed`, `origin`, `token`, `auth`, `api`, `upload`, `workings`, and
`store`. The first six are `https`, or `http` on `127.0.0.1` alone, so
that a token cannot be sent in the clear to another host; `workings` is
`https` or `file`; and `store` is a path, a leading `~/` being the home.
In the code the settings are two values: the places (the endpoints, and
the paths under the home, each a public field that a test sets to a
temporary folder), and the settings proper, which hold the places and the
five keys. Nothing reads `HOME` but the binary's `main`. The defaults:

| Key | Default |
| --- | --- |
| `feed` | `https://escapewheel.org/feed.xml` |
| `origin` | `https://escapewheel.org/` |
| `token` | `https://oauth2.googleapis.com/token` |
| `auth` | `https://accounts.google.com/o/oauth2/v2/auth` |
| `api` | `https://www.googleapis.com/youtube/v3` |
| `upload` | `https://www.googleapis.com/upload/youtube/v3/videos` |
| `workings` | `https://github.com/pentaxis93/sigil-workings.git` |
| `store` | `~/.local/share/sigil-songs` |

**The grant's file.** `~/.config/song-release/grant.json`, mode 0600,
written atomically:

```json
{
  "client_id": "…",
  "client_secret": "…",
  "refresh_token": "…",
  "scopes": ["https://www.googleapis.com/auth/youtube.upload", "https://www.googleapis.com/auth/youtube.readonly"],
  "channel": { "id": "…", "title": "…", "handle": "…", "uploads": "…" },
  "granted": "2026-12-06T00:00:00Z"
}
```

An access token is held in memory for one run and written nowhere.

**The client, read from Google's file.** `authorize` reads the client's id
and secret from the one `client_secret_*.json` in `~/.config/song-release/`,
under its `installed` key, since the operator's act left it there. Where
there is none, it asks for both at a prompt that does not echo, as the
spec says; where there are two, it stops and names them. It leaves
Google's file as it found it: the file is the operator's, and the
operations page says that it may be removed once `grant.json` holds the
client.

**The ledger.** `~/.local/state/song-release/ledger.json`, in a folder of
mode 0700 that the job makes, beside `lock`, `videos/<the MP3's hash>.mp4`,
and `take/`. Moments are RFC 3339 in UTC, to the second.

```json
{
  "version": 1,
  "songs": {
    "https://escapewheel.org/entries/0-isobar/": {
      "place": 0,
      "title": "…",
      "state": "uploaded",
      "video": "…",
      "attempts": [
        { "at": "…", "session": "…", "size": 0, "outcome": "uploaded" }
      ],
      "asked": "…",
      "liaison": "…",
      "told": { "package": "…" },
      "parked": "the reason, in one line"
    }
  },
  "job": {
    "renewed": "…",
    "quota_until": "…",
    "upload_limit_until": "…",
    "upload_limit_first": "…",
    "upload_limits": 0,
    "failing": { "site": { "since": "…", "told": "…" } },
    "grant_told": "…",
    "forbidden_told": "…"
  }
}
```

`state` is `uploaded`, `in-doubt`, or `parked`, and absent for a song that
only waits. `title` is the song's, kept from its package or from the
channel's own record of the video, so that the liaison can be told of a
song at a later run with nothing else read. An attempt's `outcome` is
`open` while it runs, then `uploaded`, `unresolved`, or `refused`; an
attempt found `open` by a later run is `unresolved`. `told` holds, by the check's name,
the moment the Mayor was told that the song waits; it is cleared when the
song passes step 4, so that a later failure is told anew. `failing` holds
each passing failure by its step (`site`, `take`, `listing`, `token`): the
moment its present run of failures began and the moment it was told; a
success of that step removes it. Every write is whole: a file of a
temporary name in the same folder, written, synced, renamed over the
ledger, and the folder synced. A ledger whose `version` the job does not
know, or that does not parse, ends the run and is told once a day, by a
moment kept in a file beside it; the job never rewrites what it cannot
read.

**What is due.** A live song is due where its state is absent; or
`in-doubt` and an hour has passed since the later of its last attempt and
its `asked`. A song that is uploaded and whose `liaison` is absent is told
at the start of the next run, which calls nothing else for it.

**A song settled.** Wherever the job learns that the channel holds a
song's video, from the answer to a send, from a session asked, or from
the channel's listing, it settles the song by one rule: it records the
video's id and the song's title; where the video's privacy is `public` it
records the song `uploaded` and tells the liaison in the same run; where
it is anything else, or unknown, it parks the song and tells the Mayor;
and it removes the song's kept video. The listing asks for each video's
status with its snippet, so that a video found there has its privacy.

**An attempt, and what parks.** An attempt begins at the write of step
7.1, and every attempt, a resumed one too, is written `open` before a
byte of it is sent. An error at the opening of the session, before any
byte of the video, is no doubt: `Rejected` parks the song, and every
other error but `Unanswered` records the attempt `refused` and returns
the song to waiting. `Unanswered` at the opening, and every error at a
send but `Rejected`, which parks, leaves the song in doubt and the
attempt `unresolved`. A song in doubt that is due is resolved before any
check of step 4 is made of it, since its entry may have been corrected
since it went up: its last session, where the ledger holds one, is asked;
then, where the session is gone or none was opened, the channel is
listed; and only a song the channel does not hold is checked by step 4
and uploaded anew. A resolution that gets no answer sets `asked` and
counts as no attempt. Resuming the session, or uploading anew, is a
second attempt, and an attempt that ends `unresolved` parks the song
where an earlier attempt of it ended so; a `refused` attempt counts for
nothing. A session is resumed only where the video kept in `videos/` is
of the size the ledger holds for it and the session holds less than
that; otherwise the session is treated as gone. A session's address is
used only where its scheme, host, and port are the `upload` endpoint's.

**The quota's day.** After `quotaExceeded` the job calls YouTube for
nothing until the next 08:00Z, which is midnight in Los Angeles in winter
and an hour past it in summer. The hour costs nothing, and no time zone's
rules enter the job. After `uploadLimitExceeded` it tries no upload for 24
hours, and tells the Mayor at the second in a row, a successful upload
ending the row. While either holds, a run ends after step 2.

**The renewals.** A run renews the access token at its start wherever
`renewed` is absent or six days old or older, whether or not a song is
due, so that the grant is used at least once in every seven days; and it
renews before its first call to YouTube where it has not yet. The run
makes both renewals itself and sets `renewed` at each. The adapter's own
renewal at a 401 is not recorded, which can only bring the next weekly
one sooner.

**Failures the table does not name.** A 403 whose reason is none of the
table's, and a refusal of a listing or of a session asked, end the run
and tell the Mayor once a day by a moment of their own, `forbidden_told`,
naming the reason, without the line that only the operator can grant
again: they are the channel's or the project's matter, not the song's.
`quotaExceeded` closes YouTube for the quota's day at whichever call it
comes. A twin that cannot be fetched is the site failing, as the feed is,
under `site`; a twin that is fetched and cannot be read makes its song
wait on `entry`. The channel's uploads playlist may not exist until the
channel has a video: a listing answered that the playlist is not found is
an empty channel.

**The description's normal form.** Each of its lines has no trailing
space; a stanza is its lines joined by one newline; the credit, each
stanza, and the closing line are joined by one blank line; and nothing
follows the closing line. The act writes it so, and the job builds the
same text from the live entry's twin and compares the two byte for byte.
The closing line is
`How this song was made, and the working it belongs to: ` followed by the
entry's address.

**The live entry, read from its twin.** A song's twin is its item's
`<id>` with `index.md`, and both must begin with `origin`. In the twin,
the title is the first paragraph under `## Song`; the credit is the
paragraph between the title and the paragraph that begins
`[The audio, as MP3](`, where there is one; and the lyrics are the text
under `## Lyrics` up to the next line that begins `## `.

**The package, whole.** A package is whole where it parses as JSON; holds
`snippet` and `status` and no other key; `snippet` holds `title`,
`description`, `tags`, `categoryId` of `"10"`, `defaultLanguage` of `"en"`,
and, where the song has lyrics and only there, `defaultAudioLanguage`;
`status` holds exactly the spec's five values; and three to eight tags.
Whether `defaultAudioLanguage` is rightly there is held where the live
entry is read, with the package's level. The job sends the file's bytes
as they are written.

**The take's folder.** The job takes into `take/` in its state folder,
which every run removes at its start and at its end. A run that is killed
cannot remove it, so the unit removes it too, by `ExecStopPost` (Part 4):
that is how "however it ends" is held.

**Three subcommands the spec does not name.** `song-release channel`
reads the feed and lists the channel, and prints for each live song the
video the channel holds for it, or that it holds none; it writes nothing
and uploads nothing. The deploy uses it to prove the grant, and that the
ledger can be rebuilt from the channel, without risking an upload, and
whoever reads why a song is parked uses it after. `song-release prove`
makes a cover and a master with ffmpeg, frames them, and reads the result
with ffprobe: it is the frame's test, written in Rust and run where
ffmpeg is, since `cargo test` runs on the compute host, which has none.
`bin/check` runs it, and so does a check of Babbie's configuration,
against the ffmpeg the unit is pinned to. `song-release drill` sends the
Mayor one mail that says it is a drill and asks nothing, by the job's own
adapter and settings: it proves, before the first song, that a unit of
the account can reach the city's mail.

**ffmpeg for the check.** `bin/check` takes `ffmpeg` and `ffprobe` from
`PATH` where both are there. Where they are not, it takes them by `nix
shell` from nixpkgs at the one commit named in
`tools/song-release/ffmpeg-pin`, which is the commit Babbie's
configuration is locked to at the build, so that the check asks no
registry and evaluates no moving branch.

**The tools the job runs.** `ffmpeg`, `ffprobe`, `sh`, `git`, `gh`, `gc`,
and `stty` are found on `PATH`, which the package's wrapper sets to its
own closure (Part 4), and the take tool at the path in the environment's
`SONG_RELEASE_TAKE`, which the wrapper also sets; where it is unset the
job stops and names it.

**The frame.** The cover's width and height are read by ffprobe first,
and printed by the run, which is how the deploy records the first
cover's size. 24 frames a second, `libx264` with `-tune stillimage`, the
filter `scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2:color=<fill>,setsar=1,format=yuv420p`,
AAC-LC at 384 kbit/s, 48 kHz, stereo, and `-movflags +faststart`, written
under a temporary name and renamed. The spec fixes the size, the codec,
and the audio; the rate and the tuning are the plan's.

**The grant's port.** `authorize` listens on `127.0.0.1:8765`, and its
redirect address is `http://127.0.0.1:8765/`.

**The evidence.** `docs/evidence/2026-12-song-release.md` in
escapewheel.org, written by the deploy.

## Review Focus

What the spec implies that no one task's tests show by themselves; each
line's test is added to the task that owns it.

1. **No secret anywhere.** Every test of a run, of the adapter, and of
   `authorize` ends by reading every mail sent, every line printed, and the
   ledger's bytes, and finds none of the made-up token, secret, or code
   (Tasks 3.5 to 3.8).
2. **Nothing of an unpublished working.** With two workings taken and one
   song due, the other working's folder name and every value of its
   `working.toml` are in no mail, line, or ledger (Task 3.6). A session's
   address is in the ledger alone, never in a mail or a line (Task 3.7).
3. **A closing line is matched whole.** A video whose description holds
   the entry's address in the middle of a line, or the address of
   `…/entries/1-x-2/` where `…/entries/1-x/` is sought, is not the song's
   (Task 3.6).
4. **A feed that points elsewhere.** An item whose `<id>` is not under
   `origin` is no song, and nothing is fetched for it (Task 3.3).
5. **A session at another host, or in the clear,** is never sent to
   (Task 3.5).
6. **A rotated refresh token is on disk before it is used** (Task 3.5).
7. **A run killed at each write.** The ledger is whole after a kill
   between any two of its writes, and the next run neither uploads a song
   twice nor forgets one (Task 3.7).
8. **`keep_song` is unchanged.** Its tests pass as they stand, but for
   what a second tool on the same server changes of them (Task 1.1).
9. **A bare invocation is never a run.** `song-release` with no argument
   reads no settings, takes no lock, and calls nothing (Task 3.1, and
   again in Task 3.6, where the run arrives).
10. **A song is told of in the run that settles it,** by each of the three
    ways a song is settled, and never twice (Tasks 3.6 and 3.7).

## Parts, in order

Five parts, one for each repository and one for the city. The spec's
"parts a plan should have" map to them so: its 1 is Task 1.1; its 2 is
Part 2 and Task 1.2; its 3 is Tasks 3.1 to 3.8; its 4 is Part 4; its 5 is
Task 3.9; its 6 is each part's own review, checks, and merge; its 7 is
Task 5.2; its 8 is Part 5. Parts 1 to 3 and Task 4.1 are the build; Task
4.2 and Part 5 are the deploy.

### Part 1: sigil-workings, the keeper keeps a song's cover, and the folder's documents say so

Repository sigil-workings, private, on GitHub alone, default branch
`main`, not a rig: a hand's, charged by the Mayor, in the city's scope
beneath the change's epic. Its work is done in a worktree under
`~/src/sigil-workings-worktrees/`, on the branch `song-release`, and
reaches `main` and `origin` only outside circle hours and while no act of
the city's runs in the checkout (Global Constraints). The repository is
private, so these briefs name its files by path and give the change in
the spec's terms; the hand reads each file whole before it changes it.
Task 1.1 can go first and alone: a tool that no skill names changes no
circle. Task 1.2 waits on Part 2's merge and on sigil-craft's mirror
holding it, since it moves the craft's pointer. The part is done when
both tasks are on `origin`'s `main`.

**Requirements**

1. `keep_cover` fetches a cover from `cdn2.suno.ai` alone, at every hop of
   a redirect, refuses a file that is not a JPEG by its bytes and one
   larger than 10 MiB, keeps it whole as `<sha256>.jpeg` in the keepers'
   store, and answers its hash and size.
2. The keeper's hosts are a list for each tool, so that `keep_song` still
   refuses the cover's host and `keep_cover` the audio's, and `keep_song`
   does what it did.
3. The song's renderer, the folder's documents, and the README say that
   the keeper keeps a cover, name `release/`, `[song.cover]`, and
   `[song.youtube]`, and the craft's pointer is at Part 2's merge.

#### Task 1.1: `keep_cover`, a list of hosts for each tool, and the cover's ceiling

**Covers:** 1, 2

**Files:**
- Modify: in `.agents/plugins/keeper/`, the keeper's module, its server, its list of hosts, and `keep.test.mjs`

**Brief:**

Read this plan's Global Constraints first, the spec's "In the working"
under "The cover", and the four files whole. The change, in the spec's
terms and the plan's:

- **A list of hosts for each tool.** The keeper's hosts become two lists,
  keyed by the tool's name: `keep_song`'s, which holds what the one list
  holds today and nothing more, and `keep_cover`'s, which holds
  `cdn2.suno.ai` and nothing wider. Each tool is handed its own list, and
  the check of the host at every hop of a redirect holds for both.
- **A ceiling for each tool.** The fetch takes its ceiling and the name
  of what it fetches from its caller; the cover's is 10 MiB, held as the
  audio's is, by the answer's stated length and by the bytes as they
  arrive.
- **A JPEG by its bytes:** a file is a JPEG where it begins with the
  three bytes `FF D8 FF`.
- **`keep_cover`:** fetches under the cover's ceiling from the cover's
  hosts, refuses what is not a JPEG, keeps the file whole as
  `<sha256>.jpeg` in the keepers' store by the same placing the audio
  uses, and answers the hash and the size. It takes the cover's address
  under the same argument name `keep_song` takes its address by, so that
  the craft calls both alike. The server lists both tools, answers each by
  its name, and refuses a name it does not have. `keep_cover`'s answer is
  the table the act will write:

  ```text
  [song.cover]
  sha256 = "<the JPEG's hash>"
  bytes = <its size>
  ```

- No pixel size is read or answered, since nothing reads it.

Tests, written first in `keep.test.mjs`, in the file's present style and
with a made-up host for the cover:

- a JPEG is a JPEG, and a PNG, a WAV, or text is not;
- a cover is kept whole under its hash, and its hash and size are
  answered;
- a file that is not a JPEG is refused, and nothing is stored;
- a cover over its ceiling is refused, by its stated length and by its
  bytes;
- a cover on another host is refused, and so is a redirect to one at the
  second hop;
- `keep_song` refuses the cover's host, and `keep_cover` the audio's;
- the server lists both tools, refuses another host by each call, and
  refuses a tool it does not have.

Every present test passes, changed only where a second tool and a list
of hosts for each tool change what it is handed or what the server
lists.

Verify: `node --test .agents/plugins/keeper/keep.test.mjs` passes, with
no test skipped that is not skipped today; `git diff --stat` names files
of `.agents/plugins/keeper/` alone.

Commit: `Keep a song's cover by keep_cover, from its own host, as a JPEG of 10 MiB at most`.

- [ ] **Step 1: read the four files; write the tests**; expected: they fail, there being no `keep_cover`.
- [ ] **Step 2: the two lists of hosts, the ceiling handed in, the JPEG's check, `keep_cover`, and the server's two tools.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit on the branch; have the diff reviewed by a model of another family; outside circle hours, bring the branch onto `main` and push.**

#### Task 1.2: the song's renderer, the folder's documents, the README, and the craft's pointer

**Covers:** 3

**Files:**
- Modify: `.agents/craft` (the submodule's pointer), `.agents/agents/song-renderer.md`, `AGENTS.md`, `README.md`

**Brief:**

After Part 2 has merged and sigil-craft's mirror on GitHub, which this
repository takes the craft from, holds the merged commit. Bring
`.agents/craft` to that commit, as the history's earlier commits that
bring the craft level do, and bring the documents level in the same
commit, so that no circle reads a craft that names `keep_cover` beside
documents that do not. Read each file whole first. What each comes to
say, by the spec's "What changes, by repository":

- `.agents/agents/song-renderer.md`: the renderer keeps the cover as
  well as the audio. What it may write does not widen: a request for a
  cover alone writes its notes and nothing in `entry/`.
- `AGENTS.md`: the folder's table gains `release/`, the song's publishing
  package, `youtube.json`, which the act writes; the account of
  `working.toml` gains the spec's two tables, `[song.cover]` and
  `[song.youtube]`, with their fields and when each is written, whole or
  not at all, wherever the document says which tables the file may hold;
  the keeper's line names the cover among what it stores; and wherever
  the keeper's tools are named, `keep_cover` is.
- `README.md`: the keeper keeps a song's cover as well, as
  `<sha256>.jpeg`; and it says what to do when a circle does not find
  a tool that is new.

Verify: `git -C .agents/craft rev-parse HEAD` is Part 2's merged commit;
`node --test .agents/plugins/keeper/keep.test.mjs` still passes; `grep -n
'keep_cover\|song.cover\|song.youtube\|release/' AGENTS.md README.md
.agents/agents/song-renderer.md` shows each named above.

Commit: `Bring the craft level with the song's cover and its package, and say what the folder holds of them`.

- [ ] **Step 1: the mirror holds Part 2's merge; the pointer and the three documents.**
- [ ] **Step 2: the checks above; have the diff reviewed by a model of another family.**
- [ ] **Step 3: commit; outside circle hours, bring the branch onto `main` and push.**

### Part 2: sigil-craft, the song's cover, its tags, its language, and its package in the craft

Repository sigil-craft, `rad:z3Sog9utKVCh7LtJbeexN6qzijvgL`, private,
default branch `main`, rig `sigil-craft` (prefix `sc`). Built by the
dispatched path over one convoy of Tasks 2.1 to 2.3 in that order, from
the seed's `main`, which the rig's checkout is brought level with before
the sling. Its checks are `bin/check`. The repository is private and no
text of a skill leaves it, so these briefs name each skill by its path
and give what it must come to hold in the approved spec's terms; they
say nothing of what a skill holds today, which the builder reads. The
skills are prose in the craft's own voice: the builder writes each
change in the words and the order the skill has, by that repository's
own rules, and its commit messages hold nothing private. The part changes no
circle until sigil-workings moves the craft's pointer (Task 1.2). The
part is done when the three tasks are on `main`.

**Requirements**

1. `suno-sigils` has the song's renderer keep the song's cover once its
   audio is kept, and return the cover's hash and size, three to eight of
   YouTube's tags through the title's gate, and the lyric's language; a
   cover that cannot be kept leaves the song standing; and a request in a
   later circle keeps a cover not yet kept, generating nothing.
2. `archetypal-invocation` has the act write `[song.cover]`,
   `[song.youtube]`, and `release/youtube.json` by the spec's rule, once
   what the package rests on stands and again whenever it changes; read
   the tags as it reads the title; and take the cover and the package in a
   request about a song, with the lyrics of a retired draft read from the
   published entry.
3. `circle-opening` admits a request to keep a cover and gather a package
   on a published working, and no cast on one; `circle-closing` names a
   cover not kept on its `Waits:` line.
4. `docs/workflows.md` names `release/youtube.json`, `[song.cover]`, and
   `[song.youtube]` in the build's and the request's rows, each changed in
   the commit that changes its skill.

#### Task 2.1: `suno-sigils`, the cover, YouTube's tags, and the language

**Covers:** 1

**Files:**
- Modify: `skills/suno-sigils/SKILL.md`

**Brief:**

Before anything, read Global Constraints in the plan,
`docs/superpowers/plans/2026-12-06-song-release.md` on `main` of
escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`; on Babbie,
`~/src/escapewheel.org-fresh-root/`), its spec's "In the working" and
"The backlog", `docs/superpowers/specs/2026-12-06-song-release-design.md`
beside it, and the skill whole. The skill comes to hold, each in the
place that is its rule's home:

- **The cover,** where the skill keeps the keeper's audio, once the audio
  is kept: the renderer calls Suno's `audio-retrieve` for the keeper,
  which is read-only and spends no credit, and hands its
  `cover_image_large_url` at once to the keeper's tool `keep_cover`,
  reached as the skill reaches the keeper's other tool and by the same
  argument's name. `keep_cover` fetches from Suno's own CDN alone and
  keeps a JPEG of at most 10 MiB. The cover's hash and size are recorded
  where the audio's are, and returned.
- **Where the cover cannot be kept,** the song stands, as where its audio
  is not kept: the notes say that the cover is not yet kept, and the
  return says which step failed, `audio-retrieve` or `keep_cover`, with
  what it answered. Nothing is retried in a loop.
- **YouTube's tags,** chosen with the title: three to eight words or short
  phrases a listener would search for the song by, of its form, its
  instruments, and its mood. They pass the gate the title passes: no
  artist's name, nothing of the working, and no occult diction. The skill
  calls them YouTube's tags wherever it names them, so that they are
  never taken for a working's own tags. Their limits, so that the job
  never refuses them: each of 2 to 100 characters, none twice, none
  holding `<` or `>`, and all together under 500 characters, counting one
  character between each two and two more for a tag that holds a space.
- **The language:** the lyric's, as a BCP-47 code, and none for a
  wordless song. It follows the skill's own rule on a lyric's language
  and does not restate it, so that a change to that rule changes nothing
  else.
- **The return** gains the cover's hash and size, YouTube's tags, and the
  language or that there is none.
- **A request in a later circle** may keep the cover of a song already
  cast and return YouTube's tags and the language for it. The renderer
  works from the song as its notes record it, makes no call that
  generates, and writes its notes alone: where the working's draft is
  retired it writes nothing there.

Verify: `bin/check` passes; `grep -n
'keep_cover\|audio-retrieve\|cover_image_large_url\|BCP-47' skills/suno-sigils/SKILL.md`
shows each; the rule on a lyric's language stands once, where it stood.

Commit: `Keep a song's cover with its audio, and return what YouTube takes of the song: its tags and its language`.

- [ ] **Step 1: read the skill whole, and the spec's sections.**
- [ ] **Step 2: write the changes, each in the place that is its rule's home.**
- [ ] **Step 3: `bin/check` and the grep**; expected: pass, each phrase found.
- [ ] **Step 4: commit.**

#### Task 2.2: `archetypal-invocation`, the two tables and the package, with the map's rows

**Covers:** 2, 4

**Files:**
- Modify: `skills/archetypal-invocation/SKILL.md`, `docs/workflows.md`
- Create, where the builder judges the package's form too long for the place it is written from: `skills/archetypal-invocation/references/youtube-package.md`, named there

**Brief:**

Before anything, read Global Constraints, "The description's normal
form", and "The package, whole" in the plan,
`docs/superpowers/plans/2026-12-06-song-release.md` on `main` of
escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`; on Babbie,
`~/src/escapewheel.org-fresh-root/`), its spec's "In the working" whole
and "The backlog",
`docs/superpowers/specs/2026-12-06-song-release-design.md` beside it, and
the skill and the map whole. The two tables, the package, the
description, the closing line, and "No date" are given in the spec to
the letter and are not restated here. The skill comes to hold:

- **The gather writes two more tables,** each whole or not at all, as the
  song's renderer returns them: `[song.cover]` (`sha256`, `bytes`) once
  the cover is kept, and `[song.youtube]` (`tags`, and `language` where
  the song has words). A cover not kept is handled as audio not kept is:
  the song stands, the table is not written, and the closing names what
  waits.
- **The gather writes the package,** `release/youtube.json` in the
  working's folder, outside `entry/`, once `face`, `[song]`,
  `[song.cover]`, and `[song.youtube]` all stand, whole or not at all, in
  the form the spec gives: the JSON, with `defaultLanguage` of `en` for
  every song and `defaultAudioLanguage` left out for a wordless one. The
  act authors nothing in it: every value is one the renderers returned or
  the spec fixes.
- **The description,** by the spec's rule and in the plan's normal form:
  the credit where there is one, the lyrics as the draft's song file
  holds them, and the closing line, one blank line between each; no line
  ends in a space, and nothing follows the closing line. In the JSON each
  newline is written `\n`.
- **The entry's address in the closing line:** the `entry` of
  `working.toml` where the working is published; otherwise
  `https://escapewheel.org/entries/<number>-<the face's directory>/`, the
  directory by escapewheel.org's rule, which the skill states: the face's
  name in lowercase, its diacritics dropped, "&" written "and", and each
  other run of characters that are not letters or digits made one hyphen,
  as Salt & Void's is `salt-and-void`.
- **A later gather** writes the package again whenever what it rests on
  has changed: the face's name, the title, the credit, the lyrics,
  YouTube's tags, or the language.
- **The act's reading of one rendering against the other** reads
  YouTube's tags as it reads the title.
- **The requests about a song** gain one: to keep the cover and gather
  the package of a song already cast. The act starts the song's renderer
  alone and gathers its return as in a build: `[song.cover]`,
  `[song.youtube]`, and the package. Where the working's draft is
  retired, the lyrics and the credit are the published entry's, read
  with the reading tool from the address `entry` gives with `index.md`:
  the title under `## Song`, the credit under the title, and the lyrics
  under `## Lyrics`.
- **`docs/workflows.md`:** the build's row and the request's row name
  `[song.cover]`, `[song.youtube]`, and `release/youtube.json` among what
  the act writes, and the request's row names the published entry among
  what is read.

Verify: `bin/check` passes; `grep -n
'song.cover\|song.youtube\|release/youtube.json' skills/archetypal-invocation/SKILL.md docs/workflows.md`
shows each in the skill and in both rows; the JSON in the skill or its
reference parses (`python3 -c 'import json,sys; json.load(sys.stdin)'` on
the block, with its placeholders quoted).

Commit: `Write a song's cover, its YouTube tags, and its publishing package in the gather, and again when what they rest on changes`.

- [ ] **Step 1: read the skill whole, `docs/workflows.md`, and the spec's sections.**
- [ ] **Step 2: write the changes, the package's form in one place.**
- [ ] **Step 3: `bin/check`, the grep, and the JSON's parse**; expected: pass.
- [ ] **Step 4: commit, the skill and the map together.**

#### Task 2.3: `circle-opening` admits the request on a published working, and `circle-closing` names a cover that waits

**Covers:** 3, 4

**Files:**
- Modify: `skills/circle-opening/SKILL.md`, `skills/circle-closing/SKILL.md`, `docs/workflows.md`

**Brief:**

Before anything, read Global Constraints in the plan,
`docs/superpowers/plans/2026-12-06-song-release.md` on `main` of
escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`; on Babbie,
`~/src/escapewheel.org-fresh-root/`), its spec's "The backlog",
`docs/superpowers/specs/2026-12-06-song-release-design.md` beside it, and
both skills and the map whole. The skills come to hold:

- **`circle-opening` names the new request,** to keep a song's cover and
  gather its package, wherever it names the requests about a song.
- **`circle-opening` admits it on a published working,** as it admits
  the re-pass and an interview, and it alone of the requests about a
  song: a cast on a published working is still refused. Every place of
  the skill that says what is admitted or refused on a published working
  says so, not one of them alone.
- **`circle-opening`,** wherever it says what the keeper's tool stores,
  names the cover with the audio.
- **`circle-closing`,** where it says what is named on the `Waits:`
  line, names a cover not kept, so that the next circle's opening reads
  it.
- **`docs/workflows.md`:** the request's row names the new request where
  it lists the requests, and says that it alone is admitted on a
  published working.

Verify: `bin/check` passes; a reading of `circle-opening` whole finds the
request admitted on a published working and a cast still refused there,
with no place of the skill saying otherwise; `grep -n 'cover'
skills/circle-opening/SKILL.md skills/circle-closing/SKILL.md
docs/workflows.md` shows each place named above.

Commit: `Admit a request for a song's cover and package on a published working, and name a cover that waits at the closing`.

- [ ] **Step 1: read both skills whole and the map.**
- [ ] **Step 2: write the changes.**
- [ ] **Step 3: `bin/check`, the reading, and the grep**; expected: pass.
- [ ] **Step 4: commit, the skills and the map together.**

### Part 3: escapewheel.org, the job that uploads each live song once

Repository escapewheel.org, `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, public,
default branch `main`, rig `escapewheel.org` (prefix `ew`). Built by the
dispatched path over one convoy of Tasks 3.1 to 3.9 in that order, with
`bin/check` at publish's preflight. The crate is `tools/song-release/`,
the package and the binary `song-release`, a library with one binary. Its
tests run by `cargo test -p song-release`, and one by its name with
`cargo test -p song-release --test <file> <name>`. Nothing in the part
reaches a real service, and nothing in it needs the channel, the grant,
or Babbie's configuration. The site's pages, its sources, and `site
check` do not change. The part is done when the nine tasks are on `main`
and `bin/check` passes there.

**Requirements**

1. `song-release` is a crate of the workspace with its settings read from
   `config.toml`, its moments written as RFC 3339, and a ledger written
   atomically in a folder of mode 0700 under a lock that refuses a second
   run; invoked with no argument it runs nothing.
2. `tools/take-release.sh` takes every working's `working.toml` and
   `release/`, one level under `workings/`, and no other path or blob.
3. The job reads the live feed in Publication's order, matches each live
   song to the one working that holds its MP3's hash, and holds its
   package to YouTube's limits and to the live entry.
4. The frame is an MP4 of 1920 by 1080 with the cover whole at its
   center, the fill at its sides, and the master's audio for its whole
   length, proven against a real ffmpeg.
5. The job renews its grant, lists the channel's uploads, and opens,
   sends, asks, and resumes a resumable upload, telling Google's refusals
   apart, with a rotated refresh token on disk before it is used.
6. A run takes each due song oldest first through the checks, the
   channel, the frame, and the upload; tells the liaison once of each
   song and the Mayor of each song that waits; parks a song that goes up
   other than public; and a parked song is cleared by `unpark`.
7. A song in doubt is resolved by its session and then by the channel,
   two unresolved attempts park it, every failure follows the spec's
   table, the grant is renewed weekly, and a run killed at any point
   loses no song and uploads none twice.
8. `song-release authorize` gives the grant by the installed-app flow on
   Babbie's loopback, with PKCE, both scopes checked, and the channel
   confirmed, and writes it whole with its modes.
9. The job's operations page, the entry routine, the decision's record,
   the README, and the project's instructions describe the job.
10. No mail, line, ledger, or error holds a token, a secret, a code, or
    anything of a working that is not due.

#### Task 3.1: the crate, its settings, its moments, and its ledger

**Covers:** 1

**Files:**
- Create: `tools/song-release/Cargo.toml`, `tools/song-release/src/lib.rs`, `tools/song-release/src/main.rs`, `tools/song-release/src/time.rs`, `tools/song-release/src/settings.rs`, `tools/song-release/src/ledger.rs`, `tools/song-release/tests/ledger.rs`, `tools/song-release/tests/cli.rs`
- Modify: `Cargo.toml` (the workspace's members), `Cargo.lock`, `tools/build-tool.sh` (its usage line names the tool)

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "The subcommands", "The settings", "The ledger", "What is
due", and "The quota's day"
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's
"The job" (`docs/superpowers/specs/2026-12-06-song-release-design.md`).
This task lays the crate's ground; nothing in it reaches outside the
file system.

The manifest inherits the workspace's package fields as `tools/site`'s
does, with `serde`, `serde_json`, and `toml` from the workspace, and
`tempfile` for the tests. `src/main.rs` reads its arguments and, in this
task, answers every invocation with its usage and status 2, reading no
file and making none. It stays so for no argument in every later task:
`tools/build-tool.sh` ends by running the tool it built with no
argument, and takes status 2 as well built.

`src/time.rs`: `pub struct Moment(pub u64)`, seconds since the epoch in
UTC, ordered and copyable; `Moment::now()`, the one place the system's
clock is read; `Display` and `FromStr` as RFC 3339 to the second
(`2026-12-06T19:29:00Z`), by the civil-date arithmetic written out in the
module, with no crate; `plus(seconds)`; `since(earlier) -> u64`; and
`next_eight_utc(self) -> Moment`, the first 08:00:00Z after the moment.
Serde writes a moment as its string.

`src/settings.rs`, two values, every field public so that a test builds
either over a temporary folder:

```rust
/// Where the job reaches and what it keeps where.
pub struct Places {
    pub feed: String, pub origin: String, pub token: String, pub auth: String,
    pub api: String, pub upload: String, pub workings: String, pub store: PathBuf,
    pub config: PathBuf,   // the settings' folder
    pub state: PathBuf,    // the state's folder
}
/// The places, and the five keys.
pub struct Settings {
    pub places: Places, pub fill: String,
    pub liaison: String, pub mayor: String, pub city: String, pub from: String,
}
```

`Places::read(home) -> Result<Places, String>` gives the defaults under
`home`, with the file's `[endpoints]` over them where
`config.toml` is there, and is what `authorize`, `channel`, `prove`, and
`unpark` take. `Settings::read(home) -> Result<Settings, String>` needs
the file whole: it names a missing file or key and refuses a key it does
not know and a `fill` other than `"black"`. Both refuse one of the six
addresses that is neither `https` nor `http` on `127.0.0.1`, and a
`workings` that is neither `https` nor `file`; `store` is a path, its
leading `~/` the home. `Places` gives the paths the job uses by methods:
the settings' file, the grant's file, the ledger, the lock, `videos/`,
and `take/`. Nothing in the library reads `HOME`; the binary's `main`
does, once.

`src/ledger.rs`: the types of "The ledger" in the Decisions, every field
of its JSON among them (`Ledger`, `Song`, `Attempt`, `Job`, and
`Failing`, with `State` and `Outcome` as enums written in the ledger's
words), with serde, every optional field left out when absent;
`Ledger::read(path) -> Result<Ledger, Unreadable>`, an absent file being
an empty ledger of version 1, and a file that does not parse or is of
another version being `Unreadable`, with the file left as it is;
`Ledger::write(&self, path) -> io::Result<()>`, atomic as the Decisions
give it, the temporary file made in the ledger's own folder with mode
0600; `state_folder(path) -> io::Result<()>`, which makes the folder with
mode 0700 and sets that mode where the folder exists; and
`Lock::take(path) -> Result<Lock, Held>` by `File::try_lock`, held until
it is dropped.

Tests. Unit tests in `time.rs`: `a_moment_is_written_and_read_as_rfc_3339`
(the epoch, a leap day, 2026-12-06T19:29:00Z, and a string that is not
one), `the_next_eight_utc_is_today_before_eight_and_tomorrow_from_eight`.
In `settings.rs`: `the_settings_are_read_whole`,
`a_missing_file_and_a_missing_key_are_named`, `a_key_it_does_not_know_is_refused`,
`a_fill_other_than_black_is_refused`,
`an_address_in_the_clear_is_refused_unless_on_loopback`,
`the_workings_may_be_a_file_address_and_the_store_is_a_path`,
`an_absent_endpoint_is_its_default`,
`the_places_are_the_defaults_where_there_is_no_file_and_the_files_endpoints_where_there_is`.
In `tests/cli.rs`, which runs the built binary with a temporary folder as
its `HOME`: `no_argument_is_usage_with_status_2_and_nothing_is_read_or_made`,
`an_unknown_argument_is_usage_with_status_2`. In `tests/ledger.rs`:
`an_absent_ledger_is_an_empty_one`,
`a_ledger_is_written_whole_and_read_back` (one song in each state, every
field of the job's),
`a_write_leaves_one_file_and_no_temporary_one`,
`a_write_that_cannot_finish_leaves_the_last_ledger` (the folder made
read-only before the second write),
`a_ledger_of_another_version_is_refused_and_left_as_it_is`,
`a_ledger_that_does_not_parse_is_refused_and_left_as_it_is`,
`the_state_folder_is_made_and_kept_at_mode_0700`,
`a_second_lock_is_refused_while_the_first_is_held_and_given_after`.

Verify: `cargo test -p song-release`, `cargo clippy -p song-release
--all-targets -- -D warnings`, and `cargo fmt --check` pass; `sh
tools/build-tool.sh song-release` prints `target/bin/song-release`.

Commit: `Lay song-release's crate: its settings, its moments, and a ledger written whole under a lock`.

- [ ] **Step 1: the manifest, the member, and the tests**; expected: the tests fail to build, the modules being empty.
- [ ] **Step 2: `time.rs`, `settings.rs`, `ledger.rs`, and the binary's usage.**
- [ ] **Step 3: the tests, clippy, fmt, and the build**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.2: the take tool

**Covers:** 2

**Files:**
- Create: `tools/take-release.sh`, `tools/test/test-take-release.sh`
- Modify: `bin/check`

**Brief:**

Before anything, read this plan's Global Constraints
(`docs/superpowers/plans/2026-12-06-song-release.md`) and the spec's "The
take tool". `tools/take-release.sh` is built as `tools/take-entry.sh` is,
which this task reads first and changes nothing of: shell that glues
`git`, with `gh`'s credential helper and no other.

```text
Usage: take-release.sh <empty directory> [<repository>]
```

It clones the repository (by default
`https://github.com/pentaxis93/sigil-workings.git`) with
`--filter=blob:none --no-checkout --depth 1`, sets a sparse checkout
without cones of exactly `/workings/*/working.toml` and
`/workings/*/release/`, and checks out. A directory that is not empty is
refused with status 2 before anything is cloned.

`tools/test/test-take-release.sh` follows `tools/test/test-take-entry.sh`:
a made-up repository served by `file://`, with two workings that each
hold `working.toml`, `release/youtube.json`, a private file, `notes/`, and
`entry/`; one working with no `release/`; a `working.toml` two levels
under `workings/` (`workings/5-trial/notes/working.toml`); and a file at
the root. It holds that after the take each working's `working.toml` and
`release/youtube.json` are there; that no private file, `notes/`,
`entry/`, root file, or deeper `working.toml` is; that the private
files' blob is listed as missing by `git rev-list --objects --all
--missing=print`, and so was never fetched; and that a directory that is
not empty is refused and left as it was. It ends
`All of take-release's tests pass.` `bin/check` runs it after
`test-take-entry.sh`, and its opening comment names it.

Verify: `sh tools/test/test-take-release.sh` prints its last line; `sh
tools/test/test-take-entry.sh` still passes.

Commit: `Take every working's working.toml and release/ from sigil-workings, and nothing else`.

- [ ] **Step 1: the test**; expected: it fails, there being no `take-release.sh`.
- [ ] **Step 2: the tool, and the line in `bin/check`.**
- [ ] **Step 3: both take tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: the feed, the working, the package, and the live entry

**Covers:** 3

**Files:**
- Create: `tools/song-release/src/feed.rs`, `tools/song-release/src/working.rs`, `tools/song-release/src/package.rs`, `tools/song-release/src/entry.rs`, `tools/song-release/tests/fixtures/site/feed.xml`, `tools/song-release/tests/fixtures/site/twin.md`, `tools/song-release/tests/fixtures/site/twin-wordless.md`, `tools/song-release/tests/fixtures/working/` (two made-up workings), `tools/song-release/tests/reading.rs`
- Modify: `tools/song-release/src/lib.rs`, `tools/song-release/Cargo.toml` (`roxmltree` from the workspace)

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "The description's normal form", "The live entry, read from
its twin", and "The package, whole"
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's "The
package" and steps 1, 3, and 4 of "A run". Everything in this task is a
function of text and of a folder on disk; nothing calls out.

The fixtures are made up in the site's own forms: the feed as
`tools/site/src/render.rs` writes it (its `feed` function), with four
items, the newest first, of which three have an audio enclosure, one
has an `<updated>` later than a newer item's, and one more has an `<id>`
at another host; and the twins as the render's `twin` module writes an
entry's (`## Song`, the title, the credit, the audio's link, `## Lyrics`).
The two workings hold `working.toml` in sigil-workings' form, with
`[song]`, `[song.master]`, `[song.cover]`, and `[song.youtube]`, and
`release/youtube.json` in the spec's.

```rust
// feed.rs
pub struct Live { pub entry: String, pub twin: String, pub mp3: String, pub place: usize }
/// The live songs, the oldest first. `place` counts every item of the feed
/// from the oldest, 0 first.
pub fn songs(feed: &str, origin: &str) -> Result<Vec<Live>, String>;

// working.rs
pub struct Kept { pub sha256: String, pub bytes: u64 }
pub struct Working { pub mp3: String, pub master: Kept, pub cover: Option<Kept>, pub package: Option<String> }
/// Every working under `taken/workings/` whose working.toml holds [song].
pub fn workings(taken: &Path) -> Vec<Working>;
pub fn matching<'a>(workings: &'a [Working], mp3: &str) -> Result<&'a Working, Wait>;
/// The cover and the master in the keepers' store, each of its size.
pub fn kept(store: &Path, working: &Working) -> Result<(PathBuf, PathBuf), Wait>;

// package.rs
pub struct Package { pub title: String, pub description: String, pub tags: Vec<String>, pub sung: Option<String> }
pub fn read(json: &str) -> Result<Package, Wait>;
pub fn limits(package: &Package) -> Result<(), Wait>;
pub fn description(song: &entry::Song, entry: &str) -> String;
/// The package's title and description are the live entry's, and it
/// names a sung language where the entry has lyrics and only there.
pub fn level(package: &Package, song: &entry::Song, entry: &str) -> Result<(), Wait>;

// entry.rs
pub struct Song { pub title: String, pub credit: Option<String>, pub lyrics: Option<String> }
pub fn song(twin: &str) -> Result<Song, String>;

// lib.rs
/// Why a song waits: the check's name, as the ledger's `told` keys it, and
/// one line for the Mayor.
pub struct Wait { pub check: &'static str, pub why: String }
```

The checks' names are `working`, `package`, `limits`, `entry`, and
`kept`. `songs` takes an item as a live song where it has a `link` of
`rel="enclosure"` and `type="audio/mpeg"` whose file name is 64
hexadecimal digits and `.mp3`, and where its `<id>` begins with `origin`;
the twin is the `<id>` with `index.md`. It orders by the feed's own
order reversed and reads no date. `workings` reads no file but
`working.toml` and `release/youtube.json`, passes over a `working.toml`
that does not parse or has no `[song]`, and carries no folder's name, so
that none can reach a line or a mail. `limits` holds YouTube's limits as
the spec's step 4 gives them, counting the description in UTF-8 bytes and
the tags as the Video resource counts them. `read` holds the package's
form, which it can know from the file alone; whether a sung language is
rightly there depends on the live entry, so `level` holds it, with the
package's title to the twin's and its description, byte for byte, to
`description(song, entry)`. `level` says which of the three differs and
not what either side holds.

Tests in `tests/reading.rs`:
`the_feeds_order_reversed_is_publications_order_whatever_the_dates_say`,
`an_item_without_audio_is_no_song`,
`an_item_whose_id_is_not_under_the_origin_is_no_song`,
`an_enclosure_that_is_not_a_hash_is_refused`,
`a_feed_that_is_not_a_feed_is_an_error`,
`a_working_is_read_with_its_master_its_cover_and_its_package`,
`a_working_without_a_song_or_that_does_not_parse_is_passed_over`,
`a_song_matches_the_one_working_of_its_hash`,
`no_working_and_two_workings_both_wait_on_the_working`,
`a_working_without_a_package_waits_on_the_package`,
`a_package_is_read_whole` (and each way it is not: a key added, a key
missing, `categoryId` other than `"10"`, a `status` value other than the
spec's, two tags, nine tags, a `defaultAudioLanguage` that is empty),
`the_limits_are_youtubes` (a title of 100 characters and of 101; a
description of 5,000 bytes and of 5,001, with a letter of two bytes; tags
of 500 and of 501 counted with their commas and a spaced tag's two; a tag
of one character and of 101; a tag twice; `<` or `>` in the title, the
description, and a tag),
`the_song_is_read_from_the_twin` (with a credit and without; with lyrics
and wordless),
`the_description_is_in_its_normal_form` (credit, stanzas, and closing
line; no credit; wordless; trailing spaces and runs of blank lines in the
twin's lyrics brought to the form),
`a_package_level_with_its_entry_passes`,
`a_title_or_a_description_that_differs_waits_on_the_entry` (a mended
credit; a lyric line changed; a closing line of another entry),
`a_sung_language_on_a_wordless_song_or_none_on_a_song_with_lyrics_waits_on_the_entry`,
`the_cover_and_the_master_are_in_the_store_at_their_sizes` (and each
missing, and each of another size, waits on `kept`).

Verify: `cargo test -p song-release`, clippy, fmt.

Commit: `Read the live feed, a working's package, and the live entry, and hold the package to YouTube's limits and to the entry`.

- [ ] **Step 1: the fixtures and the tests**; expected: they fail to build.
- [ ] **Step 2: `feed.rs`, `working.rs`, `entry.rs`, `package.rs`.**
- [ ] **Step 3: the tests, clippy, fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.4: the frame, and its proof against a real ffmpeg

**Covers:** 4

**Files:**
- Create: `tools/song-release/src/ports.rs`, `tools/song-release/src/frame.rs`, `tools/song-release/tests/frame.rs`, `tools/song-release/ffmpeg-pin`
- Modify: `tools/song-release/src/lib.rs`, `tools/song-release/src/main.rs`, `bin/check`

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "The seams", "The frame", "Three subcommands the spec does not
name", "ffmpeg for the check", and "The tools the job runs"
(`docs/superpowers/plans/2026-12-06-song-release.md`),
and the spec's step 6 of "A run". `src/ports.rs` takes the traits and
types of "The seams" as the Decisions give them; this task implements
`Framer`.

`src/frame.rs`:

```rust
/// ffmpeg's arguments for one frame, in order.
pub fn arguments(cover: &Path, master: &Path, out: &Path, fill: &str) -> Vec<OsString>;
pub struct Ffmpeg { pub ffmpeg: PathBuf, pub ffprobe: PathBuf, pub fill: String }
impl Framer for Ffmpeg { /* reads the cover's width and height with `ffprobe`; runs `ffmpeg` with `arguments`, writing `<out>.part.mp4`, and renames it to `out`; answers the cover's size; a failure removes the part and answers the program's last line */ }
/// Makes covers and a master with `ffmpeg`, frames them, and reads each
/// result with `ffprobe`: Ok with the lines to print, or what did not hold.
pub fn prove(ffmpeg: &Path, ffprobe: &Path, scratch: &Path) -> Result<Vec<String>, String>;
```

The arguments are the Decisions': `-nostdin`, the cover looped at 24
frames a second, the master, the filter that fits the cover whole and
pads with the fill, `libx264` with `-tune stillimage`, `yuv420p`, AAC at
384 kbit/s, 48 kHz, and two channels, `+faststart`, and the master's
length as the video's. The builder chooses the flags that end the video
with the audio (`-shortest` alone can overrun a looped image) so that
`prove` holds.

`prove` makes, with ffmpeg's `lavfi`, a master of three seconds of a
sine at 44.1 kHz in one channel, and three covers of one flat color: a
square of 600 by 600, a wide one of 800 by 300, and a tall one of 300 by
800. For each it frames and holds, by `ffprobe -of json -show_streams
-show_format`: one video stream, H.264, 1920 by 1080, `yuv420p`; one
audio stream, AAC, 48,000 Hz, two channels; the audio's length within
0.05 s of the master's, and the container's within 1 s. Then it reads
one frame as raw RGB (`-frames:v 1 -f rawvideo -pix_fmt rgb24`) and holds
that the four corners are the fill, that the center is the cover's color,
and that the cover is whole and centered: for the square, which fills
the frame's height as 1080 by 1080, the color reaches the top and the
bottom edges at the center column, the fill stands from each side edge
to 420 pixels in, and the color from there; for the wide one, the color
reaches both side edges and the fill stands above and below; for the
tall one, as the square with narrower color. A color is held within 24
of 255 in each channel, and sampled 8 pixels clear of an edge between
the two, where the chroma of 4:2:0 blurs. It also holds that the size
`frame` answers is each cover's own.

`song-release frame <cover> <master> <out>` frames one video by the
settings' fill and prints the cover's size, and `song-release prove`,
which needs no settings, runs `prove` in a temporary folder, prints its
lines, and exits 1 where it does not hold. `tools/song-release/ffmpeg-pin`
holds one line, the nixpkgs commit that pentaxis93-nix-config's
`flake.lock` holds at the build. `bin/check` builds the tool and runs
`target/bin/song-release prove`, with `ffmpeg` and `ffprobe` from `PATH`
where both are there, and otherwise through `nix shell
github:NixOS/nixpkgs/<the pin>#ffmpeg-headless --command`, after `free
-m`, and fails where neither can be had; its opening comment says so.

Tests in `tests/frame.rs`, none of which needs ffmpeg:
`the_arguments_fit_the_cover_whole_and_pad_with_the_fill`,
`the_audio_is_aac_at_384_kbit_48_khz_and_two_channels`,
`the_video_is_h264_yuv420p_for_a_still_at_24_frames`,
`the_video_is_written_under_another_name_and_renamed`,
`the_covers_size_is_answered_as_ffprobe_gave_it`, and
`a_failed_ffmpeg_leaves_no_video_and_answers_its_last_line`, the last
three against a stand-in `ffmpeg` and `ffprobe` that the test writes as
shell scripts.

Verify: `cargo test -p song-release`, clippy, fmt; `sh
tools/build-tool.sh song-release`, then `target/bin/song-release prove`
with a real ffmpeg prints a line for each cover and exits 0.

Commit: `Frame a song's cover on a black 1920 by 1080 ground with its master's audio, and prove the frame against ffmpeg`.

- [ ] **Step 1: `ports.rs` and the tests**; expected: they fail to build.
- [ ] **Step 2: `frame.rs`, the two subcommands, and `bin/check`'s line.**
- [ ] **Step 3: the tests, clippy, fmt, the build, and `prove`**; expected: pass, and `prove` holds for the three covers.
- [ ] **Step 4: commit.**

#### Task 3.5: Google and the channel, against a stand-in on loopback

**Covers:** 5, 10

**Files:**
- Create: `tools/song-release/src/google.rs`, `tools/song-release/tests/common/mod.rs`, `tools/song-release/tests/common/standin.rs`, `tools/song-release/tests/google.rs`, `tools/song-release/tests/fixtures/google/` (the typed answers)
- Modify: `Cargo.toml` (`ureq` among the workspace's dependencies), `Cargo.lock`, `tools/song-release/Cargo.toml`, `tools/song-release/src/lib.rs`

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "HTTP in-process", "The seams", "The settings", "The grant's
file", "A song settled", "An attempt, and what parks", and "Failures the
table does not name"
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's "The
grant" and its table under "When it fails". This task writes the one
real implementation of `Channel`, and the stand-in every later task's
wire tests use. Read Google's pages as they stand at the build, and type
each fixture from them: "Using OAuth 2.0 for Installed Applications"
(the refresh), "Resumable Uploads" of the YouTube Data API, and the
references of `playlistItems.list`, `videos.insert`, and the API's
errors. As read on 2026-12-06 the calls are these.

| Call | Request | Answers |
| --- | --- | --- |
| renew | `POST <token>`, a form of `client_id`, `client_secret`, `refresh_token`, and `grant_type=refresh_token` | 200 with `access_token`, and `refresh_token` where Google rotates it; 400 `{"error":"invalid_grant"}`; 401 `{"error":"invalid_client"}` |
| uploads | `GET <api>/playlistItems?part=snippet,status&playlistId=<uploads>&maxResults=50`, with `pageToken` after the first | 200 with `items[].snippet.resourceId.videoId`, `items[].snippet.title`, `items[].snippet.description`, `items[].status.privacyStatus`, and `nextPageToken` while more remain; 404 with the reason `playlistNotFound` where the channel has no video yet |
| open | `POST <upload>?uploadType=resumable&part=snippet,status`, `Content-Type: application/json; charset=UTF-8`, `X-Upload-Content-Type: video/mp4`, `X-Upload-Content-Length: <size>`, the package's bytes | 200 with the session's address in `Location` |
| send | `PUT <session>`, `Content-Type: video/mp4`, the whole file; or, from an offset, `Content-Range: bytes <from>-<size-1>/<size>` and the file's rest | 200 or 201 with the video: `id`, `snippet.title`, `snippet.description`, `status.privacyStatus` |
| ask | `PUT <session>`, `Content-Range: bytes */<size>`, no body | 200 or 201 with the video; 308 with `Range: bytes=0-<last>`, or no `Range` where nothing is held; 404 or 410 |

Every call but the renewal carries `Authorization: Bearer <access
token>`. An error of the API is JSON whose `error.errors[0].reason` names
it; an error of the token endpoint is flat JSON whose `error` names it.

`src/google.rs`: `Grant`, the grant's file as the Decisions give it, with
`Grant::read(path) -> Result<Grant, Google>` (no file is
`Google::Refused`) and an atomic `write` at mode 0600; and
`pub struct Api`, built from the places and the grant's path, which
implements `Channel`. It holds the access token in memory alone.

- **`renew`** writes a rotated refresh token to the grant's file before
  it returns. No other method renews, but once at a 401, after which a
  second 401 is `Google::Refused`; a method called with no token held
  answers `Google::Refused`, saying that the run did not renew.
- **A 308 is an answer.** The client follows no redirect and reads every
  status as an answer, not as an error: Google's 308 at a session asked
  carries no `Location`, and a client that takes it for a redirect fails.
- **`ask`:** `Range: bytes=0-<last>` is inclusive, so the session holds
  `last + 1` bytes: `Asked::Holds(last + 1)`, and `Holds(0)` with no
  `Range`. **`send`** refuses a `from` that is not less than the size,
  before anything is sent.
- **A session's address** is refused, before anything is sent to it,
  unless its scheme, host, and port are the `upload` endpoint's.
- **A listing answered `playlistNotFound`** at its first page is an empty
  list.
- **The mapping to `Google`:**

  | The answer | Is |
  | --- | --- |
  | the token endpoint: `invalid_grant`, `invalid_client`, or any other 4xx but 429 | `Refused`, with the error's name |
  | the token endpoint: unreachable, 429, or 5xx | `Unreachable` |
  | the API: 401 twice; 403 `insufficientPermissions` | `Refused` |
  | the API: 403 `quotaExceeded` | `Quota` |
  | the API: `uploadLimitExceeded`, at 400 or 403 | `UploadLimit` |
  | the API: any other 403 | `Forbidden`, with the reason |
  | the API: 408, 429, 5xx, a connection closed, a timeout; 404 or 410 at a send | `Unanswered` |
  | the API: any other 4xx | `Rejected`, with the reason |

No `Google` value, and nothing the adapter prints, holds a token, the
secret, a header, a session's address, or a request's or an answer's raw
text. Connecting times out at 30 seconds; a send has no overall limit,
and a silence of two minutes ends it.

`tests/common/standin.rs`: a server on `127.0.0.1` at a port the system
gives, on a thread of the test, with no crate beyond `std`. A test
scripts it with answers by method and path, popped in order, each a
status, headers, and a body, or a closed connection; an answer may be a
closure that reads the request, so that a test can look at the disk in
the middle of a call. It records each request: its method, its path and
query, its headers, and its body. Its address goes into the places'
endpoints.

Tests in `tests/google.rs`:
`a_renewal_posts_the_refresh_token_and_keeps_the_access_token_off_the_disk`,
`a_rotated_refresh_token_is_on_disk_before_the_next_call`,
`invalid_grant_and_invalid_client_are_a_refused_grant`,
`no_grants_file_is_a_refused_grant`,
`the_token_endpoint_down_or_busy_is_unreachable`,
`a_call_before_any_renewal_is_refused_and_sends_nothing`,
`the_uploads_are_listed_fifty_to_a_call_to_the_last_page_with_each_videos_privacy`,
`a_channel_whose_playlist_is_not_found_lists_nothing`,
`a_session_is_opened_with_the_package_as_written`,
`a_video_is_sent_whole_and_its_id_title_and_privacy_are_read`,
`a_session_asked_is_whole_holds_some_holds_none_or_is_gone` (a `Range`
of `bytes=0-99` is `Holds(100)`),
`a_308_is_read_as_an_answer_and_nothing_is_followed`,
`a_video_is_resumed_from_where_the_session_holds_it` (the header, and
the bytes received are the file's rest),
`a_send_from_the_files_end_or_past_it_is_refused`,
`a_401_renews_once_and_tries_again_and_a_second_is_a_refused_grant`,
`googles_answers_are_told_apart` (each row of the mapping),
`a_session_at_another_host_another_port_or_in_the_clear_is_never_sent_to`,
`no_error_and_no_line_holds_a_token_a_secret_a_session_or_a_request`
(every error of the tests above, printed with `{:?}` and `{}`).

Verify: `cargo test -p song-release`, clippy, fmt; `cargo tree -p
song-release -e normal --depth 1` shows `ureq` as the one crate the
workspace did not hold.

Commit: `Renew the grant, list the channel's uploads, and open, send, ask, and resume an upload, against a stand-in Google`.

- [ ] **Step 1: the stand-in, the fixtures, and the tests**; expected: they fail to build.
- [ ] **Step 2: `google.rs`.**
- [ ] **Step 3: the tests, clippy, fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.6: a run, for the songs that go up and the songs that wait

**Covers:** 6, 10

**Files:**
- Create: `tools/song-release/src/decide.rs`, `tools/song-release/src/run.rs`, `tools/song-release/src/site.rs`, `tools/song-release/src/take.rs`, `tools/song-release/src/mail.rs`, `tools/song-release/tests/common/fakes.rs`, `tools/song-release/tests/run.rs`
- Modify: `tools/song-release/src/lib.rs`, `tools/song-release/src/main.rs`, `tools/song-release/tests/common/mod.rs`, `tools/song-release/tests/cli.rs`

**Brief:**

Before anything, read this plan's Global Constraints, its Decisions
whole, and its Review Focus
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's "A
run" and "The ledger". This task writes the run's order for a song that
goes well and for a song that waits at step 4. Task 3.7 adds the song in
doubt and the failures of the steps themselves. Until then a song in
doubt that is due is left as it is, and any `Passing` or `Google` error
ends the run with the error printed.

`src/decide.rs`, functions of plain values:

```rust
pub struct Due<'a> { pub live: &'a Live, pub doubt: bool }
/// The live songs that are due at `now`, the oldest first.
pub fn due<'a>(ledger: &Ledger, live: &'a [Live], now: Moment) -> Vec<Due<'a>>;
/// The uploaded songs the liaison has not heard of, by their entries.
pub fn untold(ledger: &Ledger) -> Vec<String>;
/// The channel's video whose description's last line is the song's closing line, whole.
pub fn held<'a>(uploads: &'a [Video], entry: &str) -> Option<&'a Video>;
/// Whether the Mayor is told now that a song waits on `check`.
pub fn tell_wait(ledger: &Ledger, entry: &str, check: &str) -> bool;
/// Whether a video settles its song as uploaded: its privacy is `public`.
pub fn public(video: &Video) -> bool;
```

`src/run.rs`: `pub struct Outside<'a>` holding `&mut dyn` of each trait
of `ports.rs` and a `&mut dyn Write` for the run's lines; `pub fn
run(outside: &mut Outside, settings: &Settings, now: Moment) -> Ended`;
and `settle`, the one function by which a song's video is recorded, as
"A song settled" in the Decisions gives it. The run, in the spec's
order:

1. Take the lock; a lock that is held ends the run quietly. Read the
   ledger. Remove `take/`. Tell the liaison of each song of `untold`,
   from the title and the video the ledger holds.
2. Read the feed (`Site::feed`, `feed::songs`), and record each live
   song's `place`. Keep what is `due`; where nothing is due, end.
3. `Take::take` into `take/`, and read `working::workings`.
4. For each due song that is not in doubt, the oldest first: `matching`,
   the package's `read` and `limits`, the twin (`Site::twin`,
   `entry::song`) and `level`, and `kept`. A song that fails one waits:
   where `tell_wait` says so the Mayor is told, naming the entry's
   address and the check, and `told` records it. A song that passes has
   its `told` cleared and its `title` recorded.
5. Where a song passed, renew (`Channel::renew`), record `renewed`, and
   list the channel once (`Channel::uploads`). A song `held` there is
   settled by the video the channel holds, and is not uploaded.
6. For each song that passed and is not held, in order: frame its video
   into `videos/<the MP3's hash>.mp4` (`Framer::frame`), and print the
   cover's width and height; a failure makes the song wait on `frame`,
   told as step 4's are.
7. Write the song as `in-doubt` with an attempt `open` at `now`; open
   the session with the package's bytes, and record its address and the
   video's size; send; record the attempt `uploaded`, and settle the song
   by the video answered.
8. Remove `take/`, and end.

The ledger is written after each change of a song's record, before the
next call out. A mail that cannot be sent is not recorded, so that the
next run sends it. The mails:

| To | Subject | Body |
| --- | --- | --- |
| the liaison | `song-release: <title> is on YouTube` | one line: the title, the entry's address, and `https://www.youtube.com/watch?v=<id>` |
| the Mayor, a song that waits | `song-release: a song waits (<check>)` | the entry's address, the check, and the one line of why |
| the Mayor, a song parked | `song-release: a song is parked` | the entry's address, the reason, the video's address where it has one, and that `song-release unpark <entry's address>` clears it once someone has read why |
| the Mayor, a drill | `song-release: a drill of the job's mail` | that it is a drill, and that nothing is asked |

`src/site.rs` is the real `Site`, by `ureq`, with a limit of 30 seconds
and of 2 MiB for an answer; `src/take.rs` the real `Take`, which runs
`sh` with the tool at `SONG_RELEASE_TAKE` and the places' `workings`;
`src/mail.rs` the real `Mail`, which runs `gc mail send` with `GC_CITY`
set to the settings' `city`, `--from`, the address, `-s`, `-m`, and
`--notify` where asked, in the form `gc mail send --help` gives at the
build. `src/main.rs` builds the real `Outside` and gains:

- `song-release run`: one run. It prints one line for each thing it did,
  and exits 0 unless it could not start. `song-release` with no argument
  stays its usage, with status 2.
- `song-release unpark <entry's address>`: under the lock, a parked song
  that holds a video becomes `uploaded` with `liaison` absent, so that
  the next run tells of it; one that holds none loses its state and its
  attempts, so that the next run takes it afresh, listing the channel
  before any upload; its `told` is cleared either way. An address the
  ledger does not hold as parked is refused with status 2.
- `song-release channel`: renews, reads the feed and the channel, prints
  for each live song its entry's address and the video the channel holds
  for it or `none`, and writes nothing but a rotated refresh token.
- `song-release drill`: sends the Mayor the drill's mail, and exits 1
  where it cannot be sent, printing why.

`tests/common/fakes.rs`: a fake of each trait. The fake channel holds
its videos in a list, gives each upload an id and the privacy the test
chose, answers `uploads` from the list, counts its renewals, and can be
told to answer a given error at its Nth call of a method; the fake mail
keeps what it was sent and can refuse; the fake site and take serve a
made-up feed, twins, and a folder of workings built by the test; the fake
framer writes a file of a size the test gives. Each test builds its
places under a temporary folder.

Tests in `tests/run.rs`:
`an_idle_run_reads_the_feed_and_calls_nothing_else` (every live song
uploaded and told, and `renewed` an hour old),
`a_live_song_goes_up_once_and_the_liaison_hears_once` (two runs),
`the_ledger_says_in_doubt_before_the_session_is_opened` (the fake's
`open` reads the ledger from the disk),
`a_backlog_goes_up_in_publications_order`,
`a_song_with_no_working_or_with_two_waits_and_the_mayor_is_told_once`,
`each_check_of_step_four_is_named_to_the_mayor` (no package; a limit; a
package not the live entry; a sung language on a wordless song; a cover
missing; a master of another size),
`a_song_that_waits_does_not_hold_the_songs_after_it`,
`a_song_that_waited_and_passed_is_told_anew_when_it_waits_again`,
`a_song_the_channel_holds_is_settled_and_not_uploaded_and_the_liaison_hears_in_that_run_once`,
`a_song_the_channel_holds_other_than_public_is_parked`,
`a_closing_line_is_matched_whole`,
`ffmpeg_failing_leaves_the_song_waiting_and_the_others_going_on`,
`a_song_that_goes_up_private_is_parked_and_the_mayor_told_and_not_the_liaison`,
`a_parked_song_is_left_alone_until_it_is_unparked`,
`unpark_of_a_song_with_a_video_has_the_liaison_hear_at_the_next_run_by_the_ledgers_title`,
`unpark_of_a_song_without_one_takes_it_afresh`,
`unpark_of_a_song_that_is_not_parked_is_refused`,
`the_video_is_kept_until_its_song_is_settled_and_then_removed`,
`what_was_taken_is_removed_when_the_run_ends_and_when_it_fails`,
`nothing_of_a_working_that_is_not_due_is_in_a_mail_a_line_or_the_ledger`,
`a_mail_that_cannot_be_sent_is_sent_by_the_next_run`,
`a_second_run_ends_quietly_while_the_first_holds_the_lock`,
`channel_prints_what_the_channel_holds_and_writes_nothing`,
`the_cover_s_size_is_printed_when_a_song_is_framed`.
In `tests/cli.rs`: `no_argument_is_still_usage_and_runs_nothing`, and
`run_without_settings_names_the_file_with_status_2`.

Verify: `cargo test -p song-release`, clippy, fmt; `sh
tools/build-tool.sh song-release` still prints its line, the tool's bare
invocation ending with status 2.

Commit: `Run song-release: take each due song through its checks, the channel, the frame, and the upload, and tell of it once`.

- [ ] **Step 1: the fakes and the tests**; expected: they fail to build.
- [ ] **Step 2: `decide.rs` and `run.rs`**; expected: the run's tests pass.
- [ ] **Step 3: `site.rs`, `take.rs`, `mail.rs`, and the binary's four forms.**
- [ ] **Step 4: the tests, clippy, fmt, and the build**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 3.7: a song in doubt, and every failure by its rule

**Covers:** 7, 10

**Files:**
- Modify: `tools/song-release/src/decide.rs`, `tools/song-release/src/run.rs`, `tools/song-release/tests/common/fakes.rs`
- Create: `tools/song-release/tests/doubt.rs`, `tools/song-release/tests/failures.rs`

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "The ledger", "What is due", "A song settled", "An attempt,
and what parks", "The quota's day", "The renewals", and "Failures the
table does not name"
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's "A
song in doubt" and "When it fails", whose table this task holds row by
row.

`src/decide.rs` gains, as functions of plain values:

```rust
pub enum Resolve { AskSession { session: String, size: u64 }, ListChannel }
/// What a song in doubt that is due does first.
pub fn resolve(song: &ledger::Song) -> Resolve;
/// Whether an attempt of this song that ends unresolved now parks it: an
/// earlier attempt of it ended unresolved, or was left open. A refused
/// attempt counts for nothing.
pub fn parks(song: &ledger::Song) -> bool;
/// Whether a passing failure of `step` is told now, having lasted a day and not been told.
pub fn tell_passing(job: &ledger::Job, step: &str, now: Moment) -> bool;
/// Whether something told once a day is told now.
pub fn tell_daily(told: Option<Moment>, now: Moment) -> bool;
/// Whether YouTube may be called at `now`, by the quota's day and the upload limit's.
pub fn youtube_open(job: &ledger::Job, now: Moment) -> bool;
/// Whether the grant is renewed at this run's start: `renewed` is absent, or six days old.
pub fn renews(job: &ledger::Job, now: Moment) -> bool;
```

`src/run.rs` comes to hold the whole of the spec's rules. The run's
order becomes:

1. As before, and after the ledger is read: where `renews` says so,
   renew and record `renewed`.
2. As before; and while YouTube is closed (`youtube_open` false), the
   run ends here.
3. As before.
4. **The songs in doubt, first,** the oldest first, after the run's
   renewal where it has not renewed: an attempt found `open` is written
   `unresolved`; then, by `resolve`, the session is asked.
   `Asked::Whole` settles the song. `Asked::Holds(n)`, where the kept
   video is of the session's size and `n` is less, is resumed: a new
   attempt is written `open`, with the same session and size, before the
   send from `n`, and its answer settles the song. `Asked::Gone`, no
   session, or a kept video of another size, leaves the song for the
   listing. An ask that gets no answer sets `asked` and leaves the song
   in doubt.
5. Step 4 of the spec, for the due songs that are not in doubt, as
   before.
6. The listing, once, where a song passed or a song in doubt was left
   for it. A song `held` is settled. A song in doubt that is not held is
   now checked by step 4 as the others were, and where it passes it joins
   those to upload, in Publication's order.
7. The frame and the upload, as before, for each.

By the error, wherever it comes:

| The error | At the opening | At a send | At a listing or an ask |
| --- | --- | --- | --- |
| `Rejected` | the song is parked, its kept video removed, the Mayor told | the same | the run ends; told once a day by `forbidden_told` |
| `Quota` | the attempt `refused`, the song back to waiting; `quota_until` is `now.next_eight_utc()`; the run ends; no mail | the attempt `unresolved`; the same closing | the same closing |
| `UploadLimit` | the attempt `refused`, the song back to waiting; `upload_limit_until` a day on; the run ends | the attempt `unresolved`; the same | (not answered there) |
| `Unanswered` | the attempt `unresolved`, the song in doubt | the same | a listing: the passing failure `listing`, and the run ends; an ask: `asked` is set |
| `Refused` | the attempt `refused`, the song back to waiting; the run ends; told once a day by `grant_told` | the attempt `unresolved`; the same | the run ends; the same |
| `Forbidden` | as `Refused`, by `forbidden_told` and without the grant's line | the attempt `unresolved`; the same | the run ends; the same |
| `Unreachable` | as `Refused`, but as the passing failure `token` | the attempt `unresolved`; the same | the same |

An attempt that ends `unresolved` parks its song where `parks` says so,
and the Mayor is told. The upload limit is counted in a row:
`upload_limit_first` keeps the first's moment, the Mayor is told at the
second and not again in that row, and a song settled as uploaded by a
send ends the row. A renewal that fails is its own error's row: `Refused`
or `Unreachable`.

- **Passing failures:** the site (`Passing` from `Site::feed` or
  `Site::twin`, or a feed that is not one), the take, the listing, and
  the token endpoint each end the run, record `failing[step].since`
  where it is absent, and tell the Mayor once when the failure has
  lasted a day; a success of the step removes its record. A twin that is
  fetched and cannot be read makes its song wait on `entry`.
- **A ledger the job cannot read** ends the run with the ledger left as
  it is, and tells the Mayor once a day, by a moment kept in
  `unreadable-told` beside it.

The Mayor's mails, with Task 3.6's:

| What | Subject | Body |
| --- | --- | --- |
| a passing failure, after a day | `song-release: <step> has failed for a day` | the step, since when, and the last reason |
| a refused grant | `song-release: the grant is refused` | Google's reason, that only the operator can grant it again, and where the page gives the command |
| a reason the table does not name | `song-release: YouTube refuses (<reason>)` | the call and the reason |
| the upload limit, twice in a row | `song-release: the channel's upload limit, twice` | the two moments |
| an unreadable ledger | `song-release: the ledger cannot be read` | the path, and that the job has left it |

The fakes gain a way to stop a run in the middle: the fake channel,
framer, and mail can each panic at their Nth call, which a test catches
as a kill.

Tests in `tests/doubt.rs`:
`a_send_that_gets_no_answer_leaves_the_song_in_doubt_for_an_hour`,
`an_opening_that_gets_no_answer_leaves_the_song_in_doubt`,
`a_song_in_doubt_is_settled_where_its_session_is_whole`,
`a_song_in_doubt_whose_whole_video_is_not_public_is_parked`,
`a_song_in_doubt_is_resumed_from_where_its_session_holds_it`,
`the_resumed_attempt_is_in_the_ledger_before_its_first_byte`,
`a_song_in_doubt_whose_session_is_gone_is_found_on_the_channel`,
`a_song_in_doubt_whose_session_is_gone_and_is_not_on_the_channel_goes_up_anew`,
`a_song_in_doubt_with_no_session_is_asked_of_the_channel`,
`a_song_in_doubt_whose_entry_was_corrected_since_is_still_found_on_the_channel`,
`a_resolution_that_gets_no_answer_is_no_attempt`,
`a_kept_video_of_another_size_is_not_resumed`,
`two_unresolved_attempts_park_a_song_and_the_mayor_is_told`,
`a_refused_attempt_counts_for_nothing_toward_parking`,
`the_liaison_hears_in_the_run_that_settles_a_song_by_each_of_the_three_ways`,
`a_run_killed_at_any_call_loses_no_song_and_uploads_none_twice` (for
each call of a run of two songs, in turn: kill there, then run with
nothing failing an hour and a minute on, and hold that the channel has
one video for each song, the ledger reads, each song is uploaded, and
the liaison heard once of each).

Tests in `tests/failures.rs`:
`the_feed_failing_ends_the_run_and_is_told_once_after_a_day`,
`a_twin_that_cannot_be_fetched_is_the_site_failing`,
`a_twin_that_cannot_be_read_makes_its_song_wait_on_the_entry`,
`the_take_failing_ends_the_run_and_is_told_once_after_a_day`,
`the_listing_failing_ends_the_run_and_is_told_once_after_a_day`,
`the_token_endpoint_failing_ends_the_run_and_is_told_once_after_a_day`,
`a_passing_failure_that_passes_is_forgotten`,
`a_refused_grant_ends_the_run_and_is_told_once_a_day`,
`no_grant_is_a_refused_grant`,
`a_refusal_at_the_opening_or_at_a_send_parks_the_song_and_removes_its_video`,
`quota_exceeded_at_any_call_closes_youtube_until_eight_utc_and_mails_no_one`,
`the_upload_limit_stops_uploads_for_a_day_and_is_told_at_the_second_in_a_row_alone`,
`a_reason_the_table_does_not_name_is_told_once_a_day_apart_from_the_grant`,
`an_error_at_a_send_leaves_the_song_in_doubt_whatever_the_error`,
`the_grant_is_renewed_at_six_days_on_an_idle_run_and_on_a_first_run_and_not_before`,
`a_ledger_that_cannot_be_read_ends_the_run_is_left_and_is_told_once_a_day`,
`no_secret_is_in_any_mail_line_or_ledger_and_no_session_in_a_mail_or_a_line`
(a run of each kind above, with the made-up token and secret in the
fakes, and a made-up session's address, which the ledger alone may
hold).

Verify: `cargo test -p song-release`, clippy, fmt; each row of the
spec's table under "When it fails" has a test named above, which the
commit's body lists row by row.

Commit: `Resolve a song in doubt by its session and then the channel, park it after two unresolved attempts, and hold every failure to its rule`.

- [ ] **Step 1: the tests of the decisions and of the runs**; expected: they fail, the run ending at every error.
- [ ] **Step 2: `decide.rs`'s functions.**
- [ ] **Step 3: `run.rs`'s rules.**
- [ ] **Step 4: the tests, clippy, fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 3.8: `song-release authorize`

**Covers:** 8, 10

**Files:**
- Create: `tools/song-release/src/authorize.rs`, `tools/song-release/tests/authorize.rs`, `tools/song-release/tests/fixtures/google/channels.json`, `tools/song-release/tests/fixtures/google/client_secret_made-up.json`
- Modify: `tools/song-release/Cargo.toml` (`sha2` from the workspace), `tools/song-release/src/lib.rs`, `tools/song-release/src/main.rs`, `tools/song-release/src/google.rs`

**Brief:**

Before anything, read this plan's Global Constraints and, in its
Decisions, "The settings", "The grant's file", "The client, read from
Google's file", and "The grant's port"
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's
"How it is granted". Read Google's "Using OAuth 2.0 for Installed
Applications" as it stands at the build, for the loopback redirect and
PKCE, RFC 7636 for the verifier and the challenge, and the reference of
`channels.list`. `authorize` needs no settings' file.

`src/authorize.rs`:

```rust
pub struct Terminal<'a> { pub input: &'a mut dyn BufRead, pub output: &'a mut dyn Write, pub echo: &'a dyn Fn(bool) }
pub fn authorize(places: &Places, port: u16, terminal: &mut Terminal) -> Result<(), String>;
```

In order:

1. **The client.** The one `client_secret_*.json` in the settings'
   folder, its `installed.client_id` and `installed.client_secret`; with
   two such files, stop and name them; with none, ask for the id and then
   the secret, `echo(false)` before each and `echo(true)` after, however
   the reading ends. The binary's `echo` runs `stty -echo` and `stty
   echo` where the input is a terminal.
2. **The listener** on `127.0.0.1:<port>`; a port that is taken is said
   and ends it.
3. **The verifier, the challenge, and the state.** The verifier is the
   URL-safe base64, without padding, of 32 bytes read from
   `/dev/urandom`: 43 characters. The challenge is the URL-safe base64,
   without padding, of the SHA-256 of the verifier's 43 characters as
   ASCII, not of the 32 bytes. The state is made as the verifier is,
   from 32 bytes of its own.
4. **The address to open,** printed for the operator: the `auth`
   endpoint with `client_id`, `redirect_uri=http://127.0.0.1:<port>/`,
   `response_type=code`, both scopes, `access_type=offline`,
   `prompt=consent`, `code_challenge_method=S256`, the challenge, and the
   state.
5. **The redirect.** The listener answers requests for ten minutes
   until one for `/` carries a `code` or an `error`: a browser may open a
   connection and send nothing, or ask for `/favicon.ico`, and neither
   ends the wait; any other path is answered 404. A `state` that is not
   this run's is refused; an `error` is shown as Google names it;
   otherwise the browser is answered a page of one line, that the grant
   is received and the terminal has the rest.
6. **The exchange:** `POST <token>` with the code, the verifier, the
   client, the redirect address, and `grant_type=authorization_code`. An
   answer with no `refresh_token` is refused; an answer whose `scope`
   lacks either scope is refused, saying which was left unticked.
7. **The channel:** `GET <api>/channels?part=snippet,contentDetails&mine=true`
   with the new access token: the first item's `id`, `snippet.title`,
   `snippet.customUrl`, and `contentDetails.relatedPlaylists.uploads`. No
   item is refused, as an account with no channel. The name and the
   handle are shown and the operator is asked whether this is the
   channel; anything but `yes` writes nothing.
8. **The grant** is written by `Grant::write`, the settings' folder
   brought to mode 0700, and one line says where it is.

Nothing printed holds the secret, the code, the verifier, or a token.
`song-release authorize` runs it on port 8765 with the real terminal.

Tests in `tests/authorize.rs`, with the stand-in as Google's token
endpoint and API, and the test as the browser: it reads the address
printed, and asks the listener for
`/?code=4/MADE-UP-CODE&state=<the state>`:
`the_address_asks_for_both_scopes_offline_with_consent_and_pkce`,
`the_verifier_sent_is_43_characters_and_its_sha_256_is_the_challenge`,
`a_state_that_is_not_ours_is_refused_and_nothing_is_written`,
`an_error_at_the_redirect_is_shown_and_nothing_is_written`,
`a_silent_connection_and_a_favicon_do_not_end_the_wait`,
`a_scope_left_unticked_is_refused_and_named`,
`an_answer_without_a_refresh_token_is_refused`,
`the_channel_is_shown_and_anything_but_yes_writes_nothing`,
`an_account_with_no_channel_is_refused`,
`the_grant_is_written_whole_at_mode_0600_in_a_folder_of_0700`,
`the_client_is_read_from_googles_file_and_two_files_are_refused`,
`without_googles_file_the_client_is_asked_for_with_the_echo_off`,
`a_port_that_is_taken_is_said`,
`authorize_runs_with_no_settings_file`,
`nothing_printed_holds_the_secret_the_code_the_verifier_or_a_token`.

Verify: `cargo test -p song-release`, clippy, fmt.

Commit: `Give song-release its grant by the installed-app flow on loopback, with both scopes checked and the channel confirmed`.

- [ ] **Step 1: the fixtures and the tests**; expected: they fail to build.
- [ ] **Step 2: `authorize.rs` and the binary's subcommand.**
- [ ] **Step 3: the tests, clippy, fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.9: the operations page, the routine, the record, and the README

**Covers:** 9

**Files:**
- Create: `docs/song-release.md`, `docs/adr/<next>-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md`
- Modify: `docs/new-entry.md`, `README.md`, `AGENTS.md`

**Brief:**

Before anything, read this plan's Global Constraints, "What has happened
since the spec", and its Decisions
(`docs/superpowers/plans/2026-12-06-song-release.md`), and the spec's
"The records", "What changes, by repository", and "The operator's one
act". The documents are written with the `weforge-method.documentation`
skill where the session holds it, in the repository's English, and
against the code as Tasks 3.1 to 3.8 left it: every path, key,
subcommand, and mail's subject is read from the code, not from this plan.

- **`docs/song-release.md`,** the job's operations, for whoever must run,
  read, or mend it: what the job is, in one paragraph, and where its
  design and its record are; its unit, its timer, and its pinned build in
  Babbie's configuration, named by the repository and not by a path of a
  host; the settings' file, whole, and each key; the state's folder and
  the ledger's form, with what each state means and what to do about it;
  the subcommands, `run`, `authorize`, `unpark`, `channel`, `frame`,
  `prove`, and `drill`, with which need the settings' file and which do
  not; the mails, each with what it asks of whoever reads it; the
  grant: its two scopes, how it lasts, the weekly renewal, where its file
  is, and the grant's steps, below; what was set on Google's side in the
  operator's act, from "What has happened since the spec", without the
  operator's addresses or the client's id; and where to read YouTube's
  and Google's limits again, each page by its title and address, with the
  day it was last read. The page holds no credential and no private host
  address: Babbie is named `<Babbie>` in a command, as Oreb's SSH names
  it.
- **The grant's steps** in that page, as they stand at the build, for the
  operator at Oreb: the one command,
  `ssh -t -L 8765:127.0.0.1:8765 <Babbie> song-release authorize`; the
  address it prints, opened in Oreb's browser; the account that owns the
  channel, and then the Escape Wheel channel where Google asks which
  account or channel to authorize; on Google's unverified-app screen,
  Advanced, then Go to the app; both permissions ticked, then Continue;
  the terminal then shows the channel's name and handle, and `yes`
  confirms it. Its undo: the app's connection removed in the Google
  Account's third-party connections. Google's file may be removed once
  `grant.json` is written. The steps name each screen and button as
  Google names it on the day the task is done.
- **`docs/new-entry.md`:** step 5 says that `entry.toml` takes neither
  `[song.cover]` nor `[song.youtube]`, where it says so of
  `[song.master]`; and "The song's audio" says that the routine uploads
  nothing to YouTube, since a job reads the live site and uploads each
  live song, and names `docs/song-release.md`.
- **The record,** numbered the next free number in `docs/adr/`, titled "A
  song goes up on YouTube by a job that reads the live site", in the form
  of the records beside it: decisions 1 to 7 of the spec with their
  reasons and dates; the four answers the envoy derived from the record;
  and the consequences: the job writes into no repository, its ledger
  can be rebuilt from the channel, the site needs nothing from YouTube,
  and a song can go up out of Publication's order. Its Status is
  `Accepted.`
- **`README.md`:** the index gains the record's row, first; the layout's
  row for `tools/` names `song-release` and the take tool; and the
  commands gain `sh tools/build-tool.sh song-release` with one line on
  what the tool is and where its page is.
- **`AGENTS.md`:** the paragraph on the checks says that `bin/check`
  also needs `ffmpeg` and `ffprobe`, from `PATH` or through Nix at the
  pinned commit.

Verify: `bin/check` passes whole, which holds the record against the
README's index (`tools/test/test-adr-index.sh`); `grep -rn
'googleusercontent\|GOCSPX\|ya29\.\|1//' docs/song-release.md
docs/new-entry.md docs/adr/ README.md AGENTS.md` finds nothing; every
subcommand `target/bin/song-release` answers is named in
`docs/song-release.md`, and every one the page names is answered.

Commit: `Describe song-release: its operations, the grant's steps, and the decision that a job reads the live site`.

- [ ] **Step 1: read the code of Tasks 3.1 to 3.8, and the records beside the new one.**
- [ ] **Step 2: the page, the routine's two places, the record, the README, and `AGENTS.md`.**
- [ ] **Step 3: `bin/check`, and the greps**; expected: pass, nothing found.
- [ ] **Step 4: commit.**

### Part 4: pentaxis93-nix-config, the job built and run on Babbie

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
public, default branch `main`, not a rig: a hand's, charged by the Mayor,
in the city's scope beneath the change's epic, on the branch
`song-release`. After Part 3 has merged, since it pins Part 3's merged
commit. Task 4.1 is the build's; Task 4.2, the pin in weforge-infra and
the deploy to Babbie, is the deploy's and the Mayor's by that
repository's routine. Nothing private is committed here: the grant and
the settings are files in the operator's home that Nix never writes. The
part is done when Babbie runs the timer and `song-release prove` passes
there.

**Requirements**

1. `song-release` is built from escapewheel.org's `main` at a pinned
   commit, with its tests, and finds ffmpeg, ffprobe, git, gh, gc, sh,
   and stty in its own closure and its take tool beside it, so that the
   unit depends on no checkout and on nothing of the account's `PATH`.
2. A systemd user service and timer of the operator's account run it
   every ten minutes, one run at a time, only where its settings exist,
   remove what a killed run took, and give `gc mail send` what a unit of
   the account needs to reach the city.
3. The configuration's checks build the package, prove the frame against
   the pinned ffmpeg, and hold the unit and the timer in the VM.
4. Babbie takes the configuration, and the timer is listed there.

#### Task 4.1: the input, the package, the unit, the timer, and their checks

**Covers:** 1, 2, 3

**Files:**
- Create: `modules/song-release.nix`, `modules/song-release/package.nix`
- Modify: `flake.nix`, `flake.lock`, `hosts/weforge/default.nix`, `checks/weforge.nix`, `README.md`, `AGENTS.md`

**Brief:**

Read the repository's `AGENTS.md` first, then `modules/library.nix` and
`modules/gold-reference.nix`, which this module stands beside and
follows, and `modules/gascity.nix` for how a unit of the account is given
`gc`.

- **The input.** `flake.nix` gains
  `escapewheel-org = { url = "git+https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git?ref=main&rev=<Part 3's merged commit>"; flake = false; };`,
  passed to the module through `inputs'` and `importApply`, as
  `weforge-method` is.
- **The package,** `modules/song-release/package.nix`:
  `rustPlatform.buildRustPackage` with the input as its source,
  `cargoLock.lockFile` the source's `Cargo.lock`, and `cargoBuildFlags`
  and `cargoTestFlags` of `-p song-release`, so that the crate's tests
  run in the build. After the install it copies `tools/take-release.sh`
  to `$out/libexec/song-release/` and wraps the binary so that `PATH` is
  set, not prefixed, to `ffmpeg-headless`, `git`, `gh`, the city's `gc`
  (`config.pentaxis93.gascity.package`), `coreutils`, and `bash`, and
  `SONG_RELEASE_TAKE` is the copied tool. `gc mail send` is given what
  `modules/gascity.nix` gives `gc` in the city's own units, which the
  hand reads there and does not guess: the tools `gc` runs beside itself,
  on the wrapper's `PATH`; the environment file of the account's lane,
  where there is one; and the two settings by which the operator opted
  out of usage metrics.
- **The unit and the timer,** `modules/song-release.nix`, for the account
  `pentaxis93`:
  - the service: `Type = "oneshot"`, `ExecStart` the package's binary
    with `run`, `ConditionUser`,
    `ConditionPathExists = "%h/.config/song-release/config.toml"`,
    `TimeoutStartSec = "1h"`, and
    `ExecStopPost` removing `%h/.local/state/song-release/take`;
  - the timer: `OnCalendar = "*:0/10"`, with `ConditionUser`, wanted by
    `timers.target`. It is a calendar's timer and not one counted from
    the unit's last activation, since a service skipped by its condition
    is never active, and a timer counted from it would stop for good
    while the settings are absent;
  - the package in `environment.systemPackages`, so that the operator
    and a hand run `song-release authorize`, `unpark`, `channel`,
    `prove`, and `drill` by name.
- **The checks.** `flake.nix`'s checks gain `song-release`, the package,
  and `song-release-frame`, a derivation that runs `song-release prove`
  and fails where it does; `checks/weforge.nix` holds, in the VM, that
  `song-release.timer` is active for the account and has a next
  elapse while `config.toml` is absent, that the service is skipped
  then, that `song-release` with no argument answers its usage with
  status 2, and, with made-up settings written in the VM, that
  `song-release drill` leaves one mail for the Mayor's address in the
  VM's city. Where the VM's city cannot take a mail, the hand says so on
  its task, and the drill of Task 5.3 is the proof. The README's table of checks and
  its count, and `AGENTS.md`'s Checks line, gain the two names; the
  README gains the module among those it lists.

Verify: with the three exports the README gives for a controller without
Nix, `tests/run --quick`, then `tests/run`, one at a time, each started
detached with its log read from its end, `free -m` before each; every
check passes, `song-release`, `song-release-frame`, and `weforge` among
them. `git diff --stat` names the files above and no other.

Commit: `Build song-release from escapewheel.org's main and run it every ten minutes on Babbie, with its ffmpeg pinned`.

- [ ] **Step 1: the input and its lock.**
- [ ] **Step 2: the package, and `nix build` of it**; expected: the crate's tests pass in the build.
- [ ] **Step 3: the module, the host's import, and the two checks.**
- [ ] **Step 4: the VM's assertions, the README, and `AGENTS.md`.**
- [ ] **Step 5: `tests/run --quick`, then `tests/run`**; expected: every check passes.
- [ ] **Step 6: commit, open the patch by the `radicle` skill, and carry it through `ship`.**

#### Task 4.2: weforge-infra, the pin and the deploy

**Covers:** 4

**Brief:**

The Mayor's, by weforge-infra's own routine, after Task 4.1 has merged:
weforge-infra's input of pentaxis93-nix-config moves to Task 4.1's merged
commit, and Babbie is deployed from it. The job stays off: no
`config.toml` exists yet, so the unit is skipped.

Verify: on Babbie, `systemctl --user list-timers song-release.timer`
lists the timer with a next elapse; `systemctl --user status
song-release.service` shows the last run skipped by its condition;
`song-release prove` exits 0, with no settings' file; and `command -v
song-release` answers from the system's profile.

- [ ] **Step 1: the pin and the deploy, by weforge-infra's routine.**
- [ ] **Step 2: the four checks above, recorded on the task.**

### Part 5: weforge, the grant, the backlog, and the first run

The city's, in its scope beneath the change's epic: the deploy, worked by
the Mayor and the hands the Mayor charges. It waits on Parts 1 to 4 and
on the channel's setup with the operator (youtube-channel), which holds
decision 7's verification. Its tasks are in order, though Task 5.1 waits
only on Parts 1 and 2 and may run as soon as they are done. The job is
off until its settings are written, which Task 5.3 does last, so that
nothing uploads before the grant and the backlog's packages are there;
`authorize`, `channel`, and `prove` need no settings, so the grant is
given and proven while the job is off. The part is done when After the
Squall is on the channel as the spec's "The first run" says, and the
evidence is on escapewheel.org's `main`.

**Requirements**

1. Each working that has a song and no cover takes its cover and its
   package by the request about a song, run by the city in the project,
   outside circle hours.
2. The operator gives the grant once, by the operations page's steps,
   put to them through the liaison in their smallest form.
3. The job is turned on, After the Squall goes up, and what went up is
   checked live against the spec.
4. The evidence records each proof of the spec's "How it is proven", and
   what the live API answered otherwise than the typed fixtures is
   mended.

#### Task 5.1: the backlog's request, run by the city

**Covers:** 1

**Brief:**

After Task 1.2 is on sigil-workings' `main`. The city runs the request
about a song, to keep the cover and gather the package of a song already
cast, unattended, in the project, outside circle hours, by the operator's
decision of 3 December 2026 on the circle's acts the city may run, as the
deploy of the song-masters change did
(`docs/evidence/2026-12-song-masters.md`): once for the working whose
entry is Isobar's, whose draft is retired, so that its lyrics come from
the published entry; and once for each other working whose
`working.toml` holds `[song]` and no `[song.cover]`, published or not.
Suno must be signed in; where it is not, the Mayor asks the operator
through the liaison, and the task waits. Where a circle does not find
the new tool, it is started again in a new conversation.

Verify: on sigil-workings' `main`, each such working's `working.toml`
holds `[song.cover]` and `[song.youtube]`, and its folder
`release/youtube.json`; the cover is in `~/.local/share/sigil-songs/` as
`<sha256>.jpeg` at its size; and the package parses as JSON and its
description's last line is the closing line with the entry's address.
Nothing of a working that is not published is written on the task but
that it was done. Where the cover's host or its form is
not what the keeper holds (a redirect to another host, a file that is not
a JPEG), nothing is widened by hand: the finding goes to the Mayor, and
a change to the keeper is a task beneath Part 1.

- [ ] **Step 1: the request for the published working, and its checks.**
- [ ] **Step 2: the request for each other working with a song and no cover, and its checks.**

#### Task 5.2: the grant, the operator's one act

**Covers:** 2

**Brief:**

After Task 4.2, and after the channel's setup with the operator is
closed, verification included. What remains of the spec's operator's act
is its step 6 alone. The Mayor reads the grant's steps in
`docs/song-release.md` against Google's pages as they stand that day,
mends the page first where a screen or a button has changed, and puts
the steps to the operator through the liaison as one numbered list, with
its undo: one command at Oreb, one address opened in the browser, the
Escape Wheel channel chosen, Advanced and Go to the app, both
permissions ticked, Continue, and `yes` at the terminal to the channel
shown. Nothing else is asked of them.

Verify: on Babbie, `~/.config/song-release/grant.json` is of mode 0600
in a folder of mode 0700; `song-release channel` exits 0 and prints each
live song's entry with `none`, which proves the grant, the read scope,
the feed, and the listing of a channel that has no video yet, against
the live API and without an upload; and
nothing the command or `authorize` printed holds a token or the secret.
The channel's name and handle, as `authorize` showed them, are recorded
on the task, and nothing of the grant's file is.

- [ ] **Step 1: the page's steps read against Google's pages, and mended where they differ.**
- [ ] **Step 2: the list, put to the operator through the liaison.**
- [ ] **Step 3: the checks above.**

#### Task 5.3: the settings, the first run, and the live check

**Covers:** 3

**Brief:**

After Tasks 5.1 and 5.2. Stop `song-release.timer`, so that the job
stays off while its mail is drilled. Write
`~/.config/song-release/config.toml`, of mode 0600, as
`docs/song-release.md` gives it. Run `song-release drill` through the
unit's own environment (`systemd-run --user --wait --pipe`, with the
unit's settings), and see the drill's mail arrive at the Mayor's; where
it does not, the job stays off and the finding goes to Part 4. Then
start the timer, which turns the job on, and start
`song-release.service` once by hand or wait for the timer, and read its
journal.

Verify, each recorded on the task:

- the drill's mail reached the Mayor from a unit of the account;
- the journal shows one song due, the cover's width and height, the
  song framed and uploaded, and no token;
- the video is on the Escape Wheel channel, public, in Music, at 1920 by
  1080 with the cover whole on black;
- its title is the song's, and its description holds the credit, the
  lyrics whole, and the closing line, whose address is a link that can be
  clicked and leads to Isobar's entry (decision 7);
- YouTube shows its label for altered or synthetic content;
- the liaison has one mail naming the song, its entry, and the video;
- the ledger holds the song as `uploaded` with the video's id;
- the next run is idle: its journal shows the feed read and nothing
  else;
- `song-release channel` prints the video for Isobar's entry, which
  proves that the ledger can be rebuilt from the channel;
- each field the adapter reads of the live answers (the token's, the
  listing's, the opened session's, the sent video's) is as the typed
  fixtures have it; where one is not, a task beneath Part 3 mends the
  fixture and the adapter.

Where the song does not go up, the Mayor's mail from the job names the
step, and the task follows it: a package that is not the live entry goes
back to a request about the song (Task 5.1); a refusal by YouTube is read
before any `unpark`. Every later song goes up by itself when its entry
goes live, and the first of them is checked then by the same list, as
the spec's "every song made since".

- [ ] **Step 1: the timer stopped, the settings' file, and the drill's mail.**
- [ ] **Step 2: the timer started, the first run, and its journal.**
- [ ] **Step 3: the live check, item by item.**

#### Task 5.4: the evidence

**Covers:** 4

**Brief:**

A hand's, in escapewheel.org:
`docs/evidence/2026-12-song-release.md`, in the form of the evidence
beside it, with each item of the spec's "How it is proven" and where its
proof is: `bin/check` and the keeper's tests, with their commits; the
job's, `authorize`'s, the take tool's, the frame's, and `keep_cover`'s
tests, by their names; `song-release prove` on Babbie against the pinned
ffmpeg; the first cover's pixel size; the first run, with the video's
address and the day; and what the live API answered otherwise than the
fixtures, with the task that mended it. It holds no token, no secret, no
client id, and nothing of a working that is not published. Delivered as
a Radicle patch to `main`, merged.

Verify: `bin/check` passes; the patch is merged; each item of the spec's
"How it is proven" has a line in the evidence.

- [ ] **Step 1: the evidence, from the tasks' records.**
- [ ] **Step 2: `bin/check`, the patch, and the merge.**

## What each part waits on

| Part or task | Waits on |
| --- | --- |
| Task 1.1 | this plan merged |
| Part 2 | this plan merged; the rig's checkout level with the seed's `main` |
| Task 1.2 | Task 1.1 and Part 2 merged; sigil-craft's mirror holding Part 2's merge |
| Part 3 | this plan merged |
| Task 4.1 | Part 3 merged |
| Task 4.2 | Task 4.1 merged |
| Task 5.1 | Task 1.2 on `main`; Suno signed in |
| Task 5.2 | Task 4.2; the channel's setup closed, its verification included |
| Task 5.3 | Tasks 5.1 and 5.2 |
| Task 5.4 | Task 5.3 |

Parts 1, 2, and 3 need nothing of each other to be built, and can run at
once. The build's phase is Parts 1 to 3 and Task 4.1; the deploy's is
Task 4.2 and Part 5, and it alone waits on the channel's setup.

## The spec's proof, mapped

| The spec's "How it is proven" | Where |
| --- | --- |
| `bin/check` passes in escapewheel.org; the keeper's tests pass | Part 3's merge; Task 1.1 |
| the match by the MP3's hash, with no working and with two; the feed's order reversed; the package held to the live entry; YouTube's limits | Task 3.3, and Task 3.6's runs |
| the ledger's atomic writes | Task 3.1 |
| a run killed during an upload; a song in doubt, by its session (200, 308, 404) and by the channel; two unresolved attempts | Task 3.7 (`tests/doubt.rs`), and Task 3.5 for the wire |
| a song not ready, with the songs after it going on; a song that goes up private; a parked song and its unparking; the liaison told once; a backlog's order; an idle run | Task 3.6 |
| the weekly renewal; a refused grant; a passing failure told after a day; `quotaExceeded` and `uploadLimitExceeded` | Task 3.7 (`tests/failures.rs`) |
| a rotated refresh token written before use | Task 3.5 |
| no secret in any mail, log, or ledger | Tasks 3.5 to 3.8, by Review Focus 1 |
| `authorize`: a scope left unticked, the channel shown, the file's modes | Task 3.8 |
| the take tool takes two paths and no other, and the job removes what it took | Task 3.2; Task 3.6; Task 4.1's `ExecStopPost` |
| the frame | Task 3.4's `prove`, in `bin/check` and in Task 4.1's check |
| `keep_cover`, and `keep_song` still refusing the cover's host | Task 1.1 |
| the first run | Task 5.3 |
| the evidence records each | Task 5.4 |

## Left to the builder

Within the spec and the Decisions above:

- The crate's internals behind the seams and the functions named; the
  error text, within the rule that it holds nothing secret; the lines a
  run prints.
- ffmpeg's flags that end the video with the audio, within what `prove`
  holds.
- `ureq`'s version and its settings, within the time limits given.
- The fixtures' text, typed from Google's pages as they stand at the
  build, and the stand-in's form.
- The skills', the documents', and the record's prose, given what each
  must say.
- The Nix expressions' form, beside the modules they follow.

## Left to the Mayor

- **The beads.** `gc weforge-method derive` makes Parts 2 and 3 in their
  rigs' scopes; its dry runs are recorded on the plan's phase. Parts 1,
  4, and 5 are made in the city's scope beneath the change's epic, with
  their tasks chained in order, and the edges of
  [What each part waits on](#what-each-part-waits-on) added: Task 1.2 on
  Part 2; Task 4.1 on Part 3; Task 5.1 on Task 1.2; Task 5.2 on Task 4.2
  and on the channel's setup.
- **sigil-craft's checkout** is brought level with its seed's `main`
  before Part 2 is slung.
- **sigil-workings' hours.** Part 1's hand reaches `main` only outside
  circle hours and while no act of the city's runs there; the Mayor
  knows when that is.
- **Task 4.2 and Part 5** are the Mayor's own, by weforge-infra's
  routine and the city's.
- **Suno's sign-in** for Task 5.1, and the grant for Task 5.2, are asked
  of the operator through the liaison, and nothing else is.
- **What may come back.** Three things the build cannot prove without
  the live services, each with where it returns: the cover's host and
  form (Task 5.1, to Part 1); the typed fixtures against the live API,
  the listing of an empty channel among them (Tasks 5.2 and 5.3, to Part
  3); and `gc mail send` from a unit's environment with the sender
  `song-release` (Task 4.1's check in the VM and Task 5.3's drill, to
  Part 4 or to the settings' `from`).

## Library

The need: which techniques published books give for testing a job
without the services it calls (fakes, stubs, a stand-in server, a seam
the program owns, recorded answers), for keeping its decisions apart
from its effects, and for writing a state file atomically, to decide the
plan's task structure, its seams, and its list of tests. The design's
own questions, the trigger, the receipt, the failures, and the grant, are
answered by the spec's reading, in its section Library, and are not read
again.

**Citations.** A delegated reader read passages of four books at the
depth of a technique. The record holds them:
`pentaxis93-library: citations/escapewheel.org/2026-12-06-song-release.md`.
The plan takes from them that a job's decisions are functions of plain
values with the effects in a thin shell around them (library record, 1),
tested mostly there and, for a whole run, from its outermost function
with fakes whose resulting state is asserted, not their calls (library
record, 2, 4, and 6); that a fake at the program's own boundary and a
stand-in server on the wire are layers and not rivals, the second for the
one real adapter (library record, 3 and 5); that a hand-written stand-in
drifts from the service it stands for, which the plan answers by naming
each fixture's source and day and by checking the live answers at the
deploy, since Google publishes no contract to generate one from (library
record, 7); and that a fake may fail on a chosen call, so that a restart
after a kill is tested as a case of its own (library record, 8). The
library holds nothing on writing a file atomically, on a clock as a
parameter, or on Rust: the ledger's write and the moment passed to every
decision are the plan's own. The record lists two corrections to the
catalogue.

## The review's round

The plan was reviewed on 2026-12-06 by Orchestrator (Neon), with Gemini 4
Neon (High) as its planner and Gemini 4 Hydrogen (High) as its executor,
through agy 1.5.20, read-only, in plan mode, from this checkout, with the
four repositories' sources, the derive command's reader, and the
library's record. It gave twenty-two findings, and named the three it
was least sure of (7, 14, and 18 with 21). The hand checked each against
the sources. All twenty-two were taken, two of them in part; none was
set aside.

1. **A bare invocation was a run, and `tools/build-tool.sh` runs the tool
   it builds with no argument.** Taken: the run is `song-release run`,
   and no argument is the usage with status 2 (The subcommands; Tasks
   3.1 and 3.6; Task 4.1's `ExecStart`).
2. **Settings needed at every start would stop `prove`, `authorize`, and
   `channel` before the job is on.** Taken: only `run`, `frame`, and
   `drill` need the file (The settings; Task 3.1's two values).
3. **A timer counted from the unit's last activation stops while the
   service is skipped by its condition.** Taken: a calendar's timer, and
   the condition on the timer too (Task 4.1).
4. **The liaison's mail needs the song's title, which the ledger did not
   hold, and two ways of settling a song did not say they tell.** Taken:
   the ledger holds the title, and one rule settles a song by all three
   ways and tells in the same run (A song settled).
5. **The PKCE challenge was the hash of the wrong thing.** Taken: the
   verifier is 43 characters and the challenge the hash of those
   characters (Task 3.8), with `sha2` in the task's files.
6. **A video found on the channel had no privacy, and a session found
   whole skipped the check.** Taken: the listing asks for each video's
   status, and the one rule holds for all three (A song settled; Task
   3.5).
7. **An empty channel's uploads playlist may answer as not found.**
   Taken, though the reviewer was unsure: it is cheap, and Task 5.2
   proves it live.
8. **A song in doubt was checked against its entry before it was
   resolved; a resumed attempt was not written before its bytes; and a
   refused song was returned to waiting.** Taken, all three (An attempt,
   and what parks; Task 3.7's order and table).
9. **The test of secrets forbade the session's address in the ledger,
   which the spec requires there.** Taken: the ledger alone may hold it.
10. **Failures with no rule:** a twin that fails, a moment for a refusal
    the table does not name, the upload limit's two moments, errors at a
    send and at a listing, and the token endpoint's own form of error.
    Taken (Failures the table does not name; Task 3.5's mapping; Task
    3.7's table).
11. **`read` could not know whether a song has lyrics.** Taken: `level`
    holds the sung language against the live entry (Task 3.3).
12. **The keeper's argument was named two ways.** Taken: `keep_cover`
    takes its address under the name `keep_song` takes its by, which
    neither brief now states.
13. **sigil-craft is private, and the draft quoted both private
    repositories.** Taken, and the gravest: Parts 1 and 2 are rewritten
    to name paths and give the change in the spec's terms, the draft's
    commits are off the branch, and Global Constraints holds the rule.
14. **`gc mail send` from the wrapper's bare `PATH`.** Taken in part:
    the hand gives `gc` what the city's own units give it, read from the
    module and not guessed here; a drill subcommand and a check in the VM
    prove it before the first song. Which packages that is stays the
    hand's to read.
15. **Task 5.1 needed an ffprobe that only Part 4 brings.** Taken: the
    run prints the cover's size when it frames, and Task 5.3 records it.
16. **The rule for an endpoint refused the store's path and a `file`
    address.** Taken (The settings).
17. **A first run's renewal, and renewals the run could not see.**
    Taken: an absent `renewed` renews, and the run itself makes every
    renewal it records (The renewals).
18. **A 308 taken for a redirect, the inclusive `Range`, and a session
    in the clear.** Taken: Task 3.5 names each, and the session's scheme,
    host, and port are held. Which options of the client make a 308 an
    answer stays the builder's, within the test that holds it.
19. **Paths from `HOME` cannot be set apart by tests that run at once.**
    Taken: the places are public fields, and only `main` reads `HOME`.
20. **An unpinned `nix shell`, and the square cover's test described
    backwards.** Taken: a pin file, and the description mended (ffmpeg
    for the check; Task 3.4).
21. **A listener that takes one request fails on a browser's silent
    connection or its favicon.** Taken (Task 3.8).
22. **A check that would find this plan; the craft's pointer follows the
    mirror; the map's cells.** Taken: the check names its files, Task 1.2
    waits on the mirror, and Task 2.3 names the map's row by what it must
    say.

## Self-review

The hand read the plan against the spec, section by section, before the
outside review and again after the rewrite.

- **The spec's parts.** Each of "The parts a plan should have" has its
  task ([Parts, in order](#parts-in-order)), and each line of "How it is
  proven" its place ([The spec's proof, mapped](#the-specs-proof-mapped)).
  Each row of the table under "When it fails" has a test named in Task
  3.7, and each item of "What changes, by repository" a task: the keeper
  and the folder's documents in Part 1, the five documents of the craft
  in Part 2, the tool, the take tool, the page, the routine, the record,
  and the index in Part 3, and Babbie's configuration in Part 4.
- **Where the plan departs from the spec's letter,** it says so in
  Decisions with its reason: the record's number; the client read from
  Google's file before a prompt; `city` and `from` in the settings; the
  run as a subcommand; the take's folder in the job's state; three
  subcommands the spec does not name; and the backlog as every song
  without a cover.
- **Names.** The traits, `Video`, `Asked`, `Google`, `Places`,
  `Settings`, `Wait`, `Live`, `Working`, `Package`, `Song`, `Due`,
  `Resolve`, and `Ended` are each named one way wherever a task uses
  them; the ledger's fields are those of its JSON; the checks' names are
  `working`, `package`, `limits`, `entry`, `kept`, and `frame`; and the
  passing failures' are `site`, `take`, `listing`, and `token`.
- **No placeholder.** Every step says what is done and what is expected;
  what is left open is listed in "Left to the builder", within stated
  bounds.
- **The library.** The section states its need, names its record, cites
  by number, names no book, and says that the record lists two
  corrections.
- **Derive.** `gc weforge-method derive --dry-run` passes for Part 2 and
  Part 3.
