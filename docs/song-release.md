# Releasing a song on YouTube

`song-release` uploads each live song of the Escape Wheel to YouTube. It
reads the site's feed, checks the working's publishing package against the
live entry, frames the cover with the master's audio, and checks the channel
before uploading. Its ledger lets an interrupted run resume without starting
the song over blindly. The site remains the song's home. The
[design](superpowers/specs/2026-12-06-song-release-design.md) gives the reasons,
and [ADR 0023](adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
records the decisions.

## The build and the timer

The tool belongs to this repository, in `tools/song-release/`. For a local
build, from the repository's root:

```sh
sh tools/build-tool.sh song-release
```

The executable is `target/bin/song-release`. A bare invocation prints its
usage and exits 2; it never starts a run.

The deployment on Babbie, the maintainer's main computer, belongs to
`pentaxis93-nix-config`, the separate repository for the maintainer's
system configuration, in
`modules/song-release.nix` and `modules/song-release/package.nix`:
the `escapewheel-org` input pins a merged commit of this repository's `main`
in `flake.lock`, and the package builds and tests the crate with that
source's `Cargo.lock`. That deployment follows this tool's build; the unit
commands below apply once it has been deployed.

The deployment contract is a user service, `song-release.service`, and a
calendar timer, `song-release.timer`, of the operator's account. Every ten
minutes (`OnCalendar = "*:0/10"`), the service runs `song-release run`.
It is a oneshot service with a one-hour timeout, conditioned on the account
and on `%h/.config/song-release/config.toml` existing. The calendar keeps
advancing while that file is absent. `ExecStopPost` removes the state's
`take/` folder, including after a killed run.

The package supplies the tools on its `PATH` and sets `SONG_RELEASE_TAKE` to
its installed copy of `tools/take-release.sh`; no checkout supplies the
service's executable. The required programs are `ffmpeg`, `ffprobe`, `sh`,
`git`, `ssh`, `gh`, `gc` (the command for Gas City, the system that
coordinates agent sessions on Babbie), and `stty`. The take tool reads the
workings with their repository's deploy key, and with the account's GitHub
sign-in until that key is added at GitHub
([README](../README.md#publishing-and-the-maintainers-services)). The
configuration pins ffmpeg too. For this repository's checks, `bin/check`
uses ffmpeg and ffprobe from `PATH` where both exist, otherwise Nix at the
commit in `tools/song-release/ffmpeg-pin`. That commit is the nixpkgs
Babbie's configuration locks, so the check proves the frame against the
ffmpeg the job runs.

Run these as the operator's account on Babbie, after deployment:

```sh
systemctl --user list-timers song-release.timer
systemctl --user status song-release.service
journalctl --user -u song-release.service
```

To take the job out of service for maintenance, stop the timer and then the
service. Start the timer again when the work is done. A hand invocation and
the service share a lock: a second `run` ends quietly while it is held.

To put the job into service on a machine that has not run it, prove it while it is
off:

1. After the deployment, with no settings file yet, the timer has a next elapse,
   the service's last run was skipped by its condition, and `song-release prove`
   exits 0.
2. [Give the grant](#give-the-grant-from-oreb) and prove it.
3. Stop the timer and then the service, and write the [settings](#settings). Run
   `song-release drill` by `systemd-run --user --wait --pipe` with the service's
   own environment, and see its mail reach the Mayor. Where it does not, leave
   the timer stopped.
4. Start the timer, which turns the job on.

After a change of the job's mail, take steps 3 and 4 again.

## Settings

`~/.config/song-release/config.toml` holds the settings. This is the
whole required file. `<city directory>` stands for the path to the
local directory of the city, the sessions Gas City runs on Babbie.

```toml
fill = "black"
liaison = "liaison"
mayor = "mayor"
city = "<city directory>"
from = "controller"
```

`fill` is the frame's surrounding color. Its only accepted value is
`black`. `liaison`, the session that speaks for the operator in the
city, receives a song's success mail. `mayor` receives the mail that
needs a hand. `city` becomes `GC_CITY` for `gc mail send`, and `from`
is its sender. `gc` refuses a sender that is no session's, such as
`song-release`. `controller` is the name Gas City keeps for its own
machinery. The job sends as `controller` by the decision of the Mayor,
the city's coordinating session, of 9 December 2026, and its subjects
open with `song-release`
([the evidence](evidence/2026-12-song-release.md#what-the-live-system-answered-otherwise)
gives the reason). All five keys are required for `run`, `frame`, and
`drill`.
Keep the file at mode 0600 in the settings folder at mode 0700.

An optional `[endpoints]` table overrides individual defaults, principally
for a local drill or test. These are all its keys, with their defaults:

```toml
[endpoints]
feed = "https://escapewheel.org/feed.xml"
origin = "https://escapewheel.org/"
token = "https://oauth2.googleapis.com/token"
auth = "https://accounts.google.com/o/oauth2/v2/auth"
api = "https://www.googleapis.com/youtube/v3"
upload = "https://www.googleapis.com/upload/youtube/v3/videos"
workings = "https://github.com/pentaxis93/sigil-workings.git"
store = "~/.local/share/sigil-songs"
```

`feed` is the live feed; `origin` bounds both entry and Markdown twin
addresses. `token` renews the grant, `auth` grants it, `api` reads the
channel, and `upload` opens upload sessions. `workings` is the repository
the take tool reads. `store` is the keepers' folder of audio and covers;
its leading `~/` expands to the account's home. The first six addresses
must use HTTPS, or HTTP on `127.0.0.1`. `workings` accepts HTTPS or a
`file://` address. Unknown keys and malformed settings are refused.

## Commands

The commands below use the installed executable's name. In a checkout,
use `target/bin/song-release` instead.

| Command | Needs the required settings | What it does |
| --- | --- | --- |
| `song-release run` | Yes | Makes one run, printing what it did. It may upload live songs and send mail. |
| `song-release authorize` | No | Obtains the grant through the browser and confirms the channel, as below. |
| `song-release unpark <entry>` | No | Clears a parked song under the lock, after its reason has been read. |
| `song-release channel` | No | Renews the grant and prints each live entry's address and its video ID, or `none`. It uploads nothing and changes no ledger. A rotated refresh token is still saved. |
| `song-release frame <cover> <master> <out>` | Yes | Makes one MP4 from the given files, replacing the output on success, and prints the cover's width and height. |
| `song-release prove` | No | Makes temporary test covers and audio, proves the frame with real ffmpeg and ffprobe, prints each result, and removes its temporary folder. |
| `song-release drill` | Yes | Sends the Mayor one drill mail through the job's own mail adapter. |

`authorize`, `channel`, and `unpark` use the default places when the settings
file is absent, and read its endpoint overrides when it exists. `prove`
does not read the file at all. `frame` and `prove` need the media programs
but no grant. `channel` needs the grant and network access. `unpark` is
local; `drill` reaches the city's mail.

Missing settings or invalid arguments exit 2. `run` also exits 2 if it
cannot start; an ordinary stopped run and a held lock exit 0, so read the
journal and the ledger to learn what needs attention. `authorize`,
`channel`, `frame`, `prove`, and `drill` exit 1 on an operational failure.
`unpark` exits 2 if it cannot clear the given entry.

## A run and what it keeps

The feed's audio enclosures identify live songs by the MP3's hash. Its
reverse order is Publication's order, oldest first; a corrected entry's
date does not change that order. The take tool takes only
`sigil-workings: workings/*/working.toml` and `workings/*/release/`, one
level under `workings/`. It does not take a working's private notes.
Each due song must match exactly one working and have a complete package
at `release/youtube.json`. The title, credit, lyrics, and closing entry
link must agree with the live entry's Markdown twin. The feed item's one
Markdown alternate gives the twin's address, which must be an entry's
`index.md` under `origin`; the run stops at the feed where a song has none,
more than one, or another address. The item's ID is the entry's address in
the ledger and in the closing line. An entry that has moved keeps its ID,
and its old address leads readers to the new one. Under the audio link
the twin's Song section may hold only the line that leads to the next song
([site.md](site.md)); anything else there stops that song's upload. The job
checks the cover and master in the store against their recorded names and
sizes.
An earlier package can use the former closing line shown below. The job
substitutes the current line in the upload request and keeps the package
as gathered. A difference elsewhere stops that song's upload.

A package has Music category `10`, text language `en`, three to eight tags,
and a sung language only where the song has lyrics. Its status requests
`public`, `selfDeclaredMadeForKids = false`, `containsSyntheticMedia = true`,
the `youtube` license, and embedding. The job allows at most 100 characters
in the title and 5,000 UTF-8 bytes in the description. Tags together allow
500 characters, including separators and two extra characters around each
tag with spaces; each tag has 2 to 100 characters, with none repeated.
Title, description, and tags contain no angle brackets.

New uploads close the description with the working's entry:

```text
The working this song belongs to: <entry's address>
```

Before a new upload the job lists the channel's uploads. It matches either
the current closing line or the former one, with the exact entry address:

```text
How this song was made, and the working it belongs to: <entry's address>
```

A video already there is settled without another upload. A new video is
1920 by 1080, the cover whole and centered with black around it, H.264 at
24 frames a second, YUV 4:2:0, and AAC-LC audio at 384 kbit/s, 48 kHz,
stereo, for the master's length. No custom thumbnail is uploaded.

The state folder is `~/.local/state/song-release/`, mode 0700:

| Path within it | Use |
| --- | --- |
| `ledger.json` | The job's record, version 1, written atomically at mode 0600. |
| `lock` | The shared run and unpark lock; the file's existence alone does not mean a run holds it. |
| `videos/<MP3 hash>.mp4` | A framed video kept until its song is settled; interrupted uploads can resume from it. |
| `take/` | The sparse take, removed at the start and end of a run; the deployed service also removes it when stopped. |
| `unreadable-told` | The last mail about an unreadable ledger, as a UTC moment, kept outside that ledger. |

This is a minimal ledger, before it knows any songs:

```json
{
  "version": 1,
  "songs": {},
  "job": { "upload_limits": 0 }
}
```

`songs` maps entry addresses to records. Every record has `place`, its
position in Publication's order; optional `title`, `state`, and `video`;
`attempts`; `asked`; `liaison`; `told`; and `parked`. Empty collections and
absent optional fields are omitted. `video` is the video's ID, `liaison`
is when its success mail was sent, and `parked` is the reason it stopped.
`told` maps each waiting check's name to when the Mayor was told.

An attempt has `at`, optional `session` and `size`, and `outcome`: `open`
before the upload, then `uploaded`, `unresolved`, or `refused`. A later run
counts an attempt left `open` as unresolved. `asked` is the last session
query that got no answer. Moments are RFC 3339 strings in UTC, to the
second. A session address stays in the ledger, never in mail or a run's
printed lines.

`job` holds `renewed`, `quota_until`, `upload_limit_until`,
`upload_limit_first`, `upload_limits`, `failing`, `grant_told`, and
`forbidden_told`. A `failing` entry is keyed by `site`, `take`, `listing`,
or `token`, and holds `since` and optional `told`. A success clears that
step's continuous failure. `upload_limits` tracks the sequence of upload
limit failures and its notice; a completed send clears the sequence.

| Song state | Meaning and response |
| --- | --- |
| Absent | Waiting, or not yet attempted. Correct the check named in its mail; the next run checks again. Other songs continue. |
| `in-doubt` | The upload may have reached YouTube. Leave its ledger and kept video intact. After an hour from the later of the last attempt and `asked`, the job asks the session, resumes where possible, then checks the channel before considering a new upload. |
| `uploaded` | The channel reported a public video. No upload is retried. If `liaison` is absent, a later run retries the mail. |
| `parked` | A refusal, a video whose privacy is not public or is unknown, or two unresolved attempts needs a hand. Read the reason and inspect the channel before clearing it. |

For a parked entry, `song-release channel` shows the channel's matching
video, and YouTube Studio shows its visibility. Resolve the cause before
`song-release unpark <entry>`. If the ledger holds a video, unpark records
it uploaded and leaves its success mail for the next run. It does not
change visibility or recheck it. With no video, unpark clears the attempts
and returns the song to waiting; the next run checks the channel first.

After `quotaExceeded`, YouTube calls wait until the next 08:00 UTC. After
`uploadLimitExceeded`, they wait 24 hours. Neither requires clearing the
ledger. A refused grant ends the run and needs the operator to authorize
again. The adapter retries a 401 once after renewal. A passing failure of
the site, take, listing, or token endpoint stops the run and is told only
after a continuous day. A song's failed package or frame check leaves
the other songs free to go on.

Each ledger write is a complete temporary file, synced, renamed, and
followed by a directory sync. An unreadable ledger or unknown version is
left untouched; preserve it and stop the timer before investigating.
Restore a known good backup where possible. If state is lost, the channel
can rebuild the public upload record: `channel` inspects it, and a later
run reconciles against it before uploading. This does not restore old
attempts or notice history, so a rebuilt ledger may send success mail
again. Keep the closing entry link on each video intact.
After a video uses the current closing line, use a build that recognizes
both lines to reconcile the channel. A build that knows only the former
line can miss a release during ledger recovery and upload it again.

## Mail and the hand it asks for

The job sends mail by `gc mail send` with the settings' sender and city.
The liaison's mail waits for their next reading; each Mayor mail requests
a turn with `--notify`. A failed send is left untold for a later run.

| Recipient and subject | What to do |
| --- | --- |
| Liaison: `song-release: <title> is on YouTube` | Read the song's title, entry, and video link; carry the result to the operator. Recorded once per settled song. |
| Mayor: `song-release: a song waits (<check>)` | Read the entry, check, and reason. Repair the matching working, package, live-entry agreement, kept files, or frame. Told once per check until it passes. |
| Mayor: `song-release: a song is parked` | Read the reason and any video link; resolve it and then use unpark. Told once while parked. |
| Mayor: `song-release: <step> has failed for a day` | Investigate the named service, sign-in, or tool, using the start time and last reason. Told once per continuous failure. |
| Mayor: `song-release: the grant is refused` | Bring the operator the grant steps below. Told at most once a day while refused; only the operator can grant again. |
| Mayor: `song-release: YouTube refuses (<reason>)` | Investigate the named call and reason on the channel or project. This is separate from the grant's notice, at most once a day. |
| Mayor: `song-release: the channel's upload limit, twice` | Read the two moments and inspect the channel's limit. The job waits a day automatically. Told once in that sequence of failures. |
| Mayor: `song-release: the ledger cannot be read` | Preserve the named file and investigate; the job has left it alone. At most once a day. |
| Mayor: `song-release: a drill of the job's mail` | Nothing is asked. Its arrival proves the job's mail route. |

## The grant

The grant uses two scopes:

- `https://www.googleapis.com/auth/youtube.upload`, to upload videos.
- `https://www.googleapis.com/auth/youtube.readonly`, to read the channel.

It uses the Desktop app flow with offline access, consent, and PKCE through
a loopback listener. The device flow does not offer the upload scope.
`~/.config/song-release/grant.json` holds `client_id`, `client_secret`,
`refresh_token`, `scopes`, `channel` (its `id`, `title`, `handle`, and
`uploads` playlist), and `granted`. It is written atomically at mode 0600
in a folder of mode 0700 and belongs in the home's backup, outside every
repository. Access tokens stay in memory for the run. A rotated refresh
token is saved before use.

Google's External consent screen stays **In production**. Testing would
expire this grant after seven days; six months without use can also end a
refresh token. The job renews on its first run and whenever its recorded
renewal is six days old, even if no song is due, and before its first
YouTube call where needed. This provides weekly use without a calendar
appointment for the operator. It does not prevent revocation or Google's
other expiry rules.

### Give the grant from Oreb

The browser runs on Oreb, the maintainer's side computer that reaches
the watch. The authorization command runs on Babbie.

The steps and English screen labels below were checked against Google's
documentation on 2026-12-07; they have not been exercised as a live grant
by the build. `<Babbie>` means Babbie's name in Oreb's SSH configuration.
Substitute it in the command. No settings file is needed.

Where the job is in service, first stop its timer and then its service on Babbie:
a run may upload as soon as the grant is written.

1. In Oreb's terminal, run:

   ```sh
   ssh -t -L 8765:127.0.0.1:8765 <Babbie> song-release authorize
   ```

   Leave it open. It connects Oreb's port 8765 to Babbie's loopback and
   runs the command there. If either port is occupied, free that port
   before trying again. The callback wait lasts ten minutes.
2. The command reads the one `client_secret_*.json` in
   `~/.config/song-release/`, using its `installed` client. Two files
   are refused and named; leave only the intended one. If none exists,
   paste the client's ID and secret at the two hidden terminal prompts.
3. Open the address printed by the command in Oreb's browser. Choose the
   Google Account that owns the channel, then **Escape Wheel** where
   Google asks which account or channel to authorize.
4. On **Google hasn't verified this app**, choose **Advanced**, then
   `Go to <app name> (unsafe)`, with the name shown for this app.
   On the consent screen select both requested permissions,
   **Manage your YouTube videos** and **View your YouTube account**, then
   **Continue**. The command checks both scopes; leaving one unticked
   ends the grant without writing it.
5. The browser says the grant is received and the terminal has the rest.
   In the terminal, read `Channel: Escape Wheel (@escapewheelsongs)`.
   Only if that is the intended channel, type `yes` and press Enter.
   Anything else leaves the grant unwritten. The final line names
   `grant.json`. Once it is written, Google's downloaded client file
   may be removed; the grant already holds the client.
6. On Babbie, prove the grant before the job may upload: `song-release channel`
   exits 0 and lists each live song's entry with its video, or `none` for one the
   channel does not hold; the grant's file and folder have the modes above; and
   nothing it or `authorize` printed holds a token or the client's secret. Then
   start the timer again where the job was in service.

To undo the grant, open the Google Account's
[third-party connections](https://myaccount.google.com/connections), select
the app, and remove its access. Google's current help calls this
**Access to your Google Account**, **See details**, **Remove access**,
then **Confirm**. Where the app has several connection types, removing
all of them is `Delete all connections you have with <app name>`.
Revocation ends the job's ability to upload; it does not delete videos.

### What is already set on Google's side

The operator completed the setup on 2026-12-06: the Brand Account channel **Escape Wheel**, handle
`@escapewheelsongs`; the Cloud project `escape-wheel-song-release` with
YouTube Data API v3 enabled; an External, In production, unverified consent
screen with both scopes saved; and a Desktop OAuth client. Its branding
uses `https://escapewheel.org` as the application home,
`https://escapewheel.org/colophon/` as the privacy policy, and
`escapewheel.org` as an authorized domain. The downloaded client file was
placed in the settings folder at mode 0600. The project's organization
offered Internal; External was kept. The channel's phone and identity
verification for Advanced features belongs to that setup, so its entry
links can be clickable from the first song. No address of the operator
or value of the client is needed here.

## Read the outside limits again

These pages were last read on **2026-12-07**. They are the places to check
when Google changes a screen, a limit, or the upload protocol.

| Page | What it establishes |
| --- | --- |
| [REST Resource: videos](https://developers.google.com/youtube/data/reference/rest/v3/videos) | Title, description, tags, language, visibility, and synthetic-media fields. The job's 5,000-byte description bound is stricter than the page's 5,000-character bound. |
| [Method: videos.insert](https://developers.google.com/youtube/data/reference/rest/v3/videos/insert) | Upload types, scopes, and the dedicated upload quota: 1 unit per call, normally 100 per day and 100 per minute per project. |
| [Quota and Compliance Audits](https://developers.google.com/youtube/data/guides/quota_and_compliance_audits) | Separate upload and search buckets, 10,000 shared daily units for other endpoints, and audits for more quota. Unverified API projects can upload public videos within the default quota. OAuth's unverified-app warning is a separate matter. |
| [Resumable Uploads](https://developers.google.com/youtube/data/guides/using_resumable_upload_protocol) | Opening a session, querying its progress, and resuming it after interruption. |
| [Understand three-minute YouTube Shorts](https://support.google.com/youtube/answer/15424877) | Square or vertical videos up to three minutes can become Shorts; the job's 16:9 frame keeps a song in the ordinary video format. |
| [Get access to intermediate and advanced features](https://support.google.com/youtube/answer/9891124) | Phone verification, identity or channel history, and feature eligibility. |
| [OAuth 2.0 for Desktop Apps](https://developers.google.com/identity/protocols/oauth2/native-app) | Desktop credentials, browser consent, loopback redirects, and PKCE. |
| [Using OAuth 2.0 to Access Google APIs](https://developers.google.com/identity/protocols/oauth2#expiration) | Refresh-token expiry, including External Testing's seven days and six months of disuse. |
| [OAuth 2.0 Scopes for Google APIs](https://developers.google.com/identity/protocols/oauth2/scopes#youtube) | The two requested YouTube permissions. |
| [Unverified apps](https://support.google.com/cloud/answer/7454865) and [OAuth app verification](https://developers.google.com/data-manager/api/devguides/concepts/oauth-verification) | The warning and user cap, and the Advanced / Go to app route through the warning. |
| [Manage links between your Google Account & apps from other developers](https://support.google.com/accounts/answer/13533235) | Removing the app's account access. |

The project's API quota and the channel's own daily upload cap are distinct.
The job follows `quotaExceeded` and `uploadLimitExceeded` rather than
assuming a backlog will fit. A song that waits does not hold the next one,
so YouTube's upload order can differ from Publication's order.
