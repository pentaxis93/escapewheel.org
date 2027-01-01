# Releasing a song on YouTube

A timer on Babbie reads the live site and releases an approved song on
YouTube. The song's entry remains its home. The description links to the
entry, and the frame uses that working's cover and master.
[ADR 0023](adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
records the decisions.

## The build and the timer

From the repository root, `sh tools/build-tool.sh song-release` builds
`target/bin/song-release`. A bare invocation prints its command list.

The service definition lives in `pentaxis93-nix-config`. On Babbie,
`weforge-infra` supplies its `escapewheel-org` input through `follows`;
that deployment pin selects the executable. Its `modules/song-release.nix` and
`modules/song-release/package.nix` supply the user service, timer, and
tools. The timer runs `song-release run` every ten minutes when
`~/.config/song-release/config.toml` exists. The package supplies
`SONG_RELEASE_TAKE` with its installed copy of `tools/take-release.sh`.
The take uses the working repository's deploy key, with the account's
GitHub sign-in until the deploy key is added.

## Settings

The required settings are the mail route, in a mode 0600 file in a mode
0700 directory. Use the actual city directory in place of the placeholder.

```toml
liaison = "liaison"
mayor = "mayor"
city = "<city directory>"
from = "controller"
fill = "black"
```

The sender is `controller` by the Mayor's decision of 2026-12-09.
Gas City requires a recognized sender. The [delivery evidence](evidence/2026-12-song-release.md#what-the-live-system-answered-otherwise)
records what the service answered. The frame is black by the operator's
decision of 2026-12-06. Keep `fill = "black"` in `config.toml` for
compatibility with the version 1 reader. Older readers reject unknown settings;
do not add film permission fields to this file.

An optional `[endpoints]` table overrides `feed`, `origin`, `token`,
`auth`, `api`, `upload`, `workings`, and `store`. The shipped settings
use the site's public feed, Google's OAuth and YouTube endpoints, and the
keepers' store at `~/.local/share/sigil-songs`. Use HTTPS, or HTTP on
`127.0.0.1` for local checks. The working repository accepts HTTPS or
`file://`. The store expands a leading `~/`.

## Commands

| Command | Use |
| --- | --- |
| `song-release run` | Read the live site, upload due songs, and send notices. It requires the mail settings. |
| `song-release channel` | Read each live entry's matching video ID. It can save a rotated refresh token. |
| `song-release unpark <entry>` | Return a parked entry to the job after inspecting it in YouTube Studio. |
| `song-release authorize` | Give a grant with the two scopes and confirm the channel. |
| `song-release frame <cover> <master> <out>` | Make an MP4 and print the cover's dimensions. |
| `song-release prove` | Prove the frame with synthetic inputs, ffmpeg, and ffprobe. |

Check the timer and its journal as the operator's account on Babbie.

```sh
systemctl --user list-timers song-release.timer
systemctl --user status song-release.service
journalctl --user -u song-release.service
```

Stop the timer and then the service before changing a grant or ledger.
The run and unpark commands share a lock. A held run exits quietly. A
failed start exits 2. A stopped run leaves its reason in the journal and
reports a job failure to the Mayor.

## A run and what it keeps

The job uses the feed ID as the song's identity. It takes the working's
`working.toml` and `release/` only. The MP3 hash must match exactly one
working, and the YouTube package must agree with the live entry's title,
credit, lyrics, and link. Both files supplied to the frame must match
their recorded lengths and SHA-256 digests. The frame keeps the whole
cover over black at 1920 × 1080 and uses the master's audio for its length.

A working with a completed `[film]` uses `release/film.json` and its kept,
digest-addressed MP4. An ordinary song uses `release/youtube.json` and the
still framer. Keep these names distinct: older readers wait for the missing
ordinary package when they encounter a film. The keeper nominates `song.cover`
as the still for the live entry; YouTube chooses the video thumbnail. Both
packages must agree with the live entry. Never copy a film package to the
ordinary name to make an older reader accept it.

The channel lookup recognizes both exact closing lines.

```text
The working this song belongs to: <entry's address>
How this song was made, and the working it belongs to: <entry's address>
```

New uploads use the first line. Keep that closing on the video so a
channel lookup can still find the entry after a correction or a move.

The job keeps `ledger.json` and the lock in `~/.local/state/song-release/`.
It writes the ledger atomically at mode 0600. The private `take/` holds
the gathered files and one temporary video during a run. The job and the
service clear it after use.

| Song state | Meaning and response |
| --- | --- |
| `waiting` | The song needs a valid live entry, approval, kept file, or frame. Correct the check named in the liaison's mail. Later songs can go on. |
| `pending` | The job recorded the entry and approved title before sending media. The next eligible run looks at the channel before it reads the current entry. |
| `uploaded` | A public video settled the song. The job sends the liaison its link once and keeps the ID. |
| `parked` | YouTube declined the publishing package or the channel lookup found no single public match. The liaison receives one notice and the job leaves the entry for a person. |

A failed mail send is tried again. The ledger records successful notices
and Gas City's deduplication suppresses a replay while the earlier message
is still live in its mailbox. A different waiting check or a new park after
unparking gets its own notice.

For a parked entry, inspect the channel in Studio, including its nonpublic
videos. If the ledger has an ID, resolve its visibility first. Unparking it
schedules a lookup of that video. If the ledger has no ID, establish whether
the first upload finished before you authorize another attempt by unparking.
The next run still checks the channel before sending media. YouTube quotas
and upload limits can defer channel access. The job keeps pending uploads
while it waits for access. An unreadable ledger stops the
job and is left in place for the Mayor to investigate.

## Permission for the first film

Films ship held. The liaison obtains the operator's permission for one film,
then reads the entry's actual ID in the live Atom feed. Compare the film's
`sha256` in the working's `[film]` record with `sha256sum` of the kept MP4 at
that digest-addressed path. Run `song-release channel` and inspect the row for
that feed ID in the current ledger and, where needed, YouTube Studio, including
nonpublic videos. Resolve earlier attempts first; a matching existing video
prevents a duplicate but does not prove a new film send. Do not authorize a
different pair by inference.

Stop the timer and service while changing the permission. In
`~/.config/song-release/film-release.toml`, owned by the service account, write
a regular file at mode 0600, without a symlink or additional fields:

```toml
entry = "<exact feed ID>"
sha256 = "<64 lowercase hex characters of the checked MP4>"
# Add only after confirming the approved send:
# fulfilled_video_id = "<public video ID>"
```

Create a temporary file in the same directory with `umask 077`, set its mode
to 0600, check its owner and contents, and rename it over the permission file
atomically. Restore the timer only after the check. Missing, unreadable,
malformed, wrongly owned or protected, and non-regular files hold films; the
timer can still release ordinary songs. Before fulfillment, only the exact
entry and digest may send. A grant, publication of the site, and `unpark` do
not provide this permission.

After the send, the liaison checks the new public video against the approved
entry and digest, the service journal's film send and reconciliation evidence,
and the ledger's uploaded row and video ID. A `Film send attempt` names the
entry and digest; a `Film send reply` names the video. A later reconciliation
of a pending attempt can instead supply that video after a lost reply. An
`Existing channel match` says no media was sent and cannot fulfill this
permission. Only when the evidence agrees may the liaison atomically add
`fulfilled_video_id` while the timer and service are stopped. The job checks that ID against the uploaded ledger row before allowing
other films. If confirmation is impossible, leave fulfillment absent and other
films held; retain any pending or parked attempt for inspection.

## Upgrade and rollback on Babbie

For each deployment or rollback, record the current deployment revision and
whether the user timer is masked, enabled, and active. Let an in-flight send
finish where possible. Stop the timer, then the service, and persistently mask the timer so
`timers.target` cannot start it across a restart:

```sh
systemctl --user stop song-release.timer
systemctl --user stop song-release.service
systemctl --user mask song-release.timer
```

With both stopped, keep a private mode 0600 copy of the current `ledger.json`,
the permission file, configuration, and grant. Record the ledger's digest for
comparison without publishing its contents. Update the `weforge-infra`
`escapewheel-org` pin to the intended merged revision and deploy. After the
restart, verify that the timer remains masked and inactive, the service is
stopped, the installed revision is the intended one, and the ledger is
unchanged before any run. For initial film cutover, also verify that no
enabling `film-release.toml` is present. Run the installed `song-release prove`
with the timer stopped; it uses the existing synthetic still proof.

Only after those checks, restore the timer's recorded initial mask, enabled,
and active state. Unmask it only if it was not masked before the hold. Inspect
the first completed service run and its journal and ledger:
confirmed IDs and notices must remain, and an in-doubt upload must settle,
remain pending, or be parked for inspection. After inspecting the new ledger,
remove the old `videos/` scratch directory while the service is stopped; the
current temporary files live in `take/`.

For rollback, repeat the same hold, private backup, deployment, post-restart
mask check, installed revision and ledger checks, and `song-release prove`
before restoring the timer. The deployed version 2 reader at `d9e7c646` reads
and rewrites the current version 2 ledger directly. The version 1 reader at
`90699f3c` refuses version 2 and requires `fill = "black"` in the configuration.
Convert the **current** ledger for that reader; never replace later upload
state with a pre-upgrade snapshot. Preserve the private pre-rollback copy.

This command parks every pending upload for inspection by a person.
It carries confirmed video IDs and sent notices into the older format.
Run it as the operator with the service stopped and retain the version
2 backup until the rollback is settled.

```sh
(
    set -eu
    umask 077
    cd ~/.local/state/song-release
    backup=$(mktemp ledger-v2.XXXXXXXX)
    cp ledger.json "$backup"
    replacement=$(mktemp ledger-v1.XXXXXXXX)
    trap 'rm -f "$replacement"' EXIT
    jq -e --arg at "$(date -u +%FT%TZ)" '
        if .version != 2 then error("expected version 2") else . end
        | {
            version: 1,
            job: ({
                renewed: .job.renewed,
                quota_until: .job.blocked_until,
                upload_limits: 0
            } | with_entries(select(.value != null))),
            songs: (.songs | map_values(
                {place: 0, title, video}
                + (if .state == "pending" then
                    {state: "parked", parked: "Pending at rollback. Inspect the channel."}
                  elif .state == "parked" then
                    {state, parked: .reason, told: (if .notified then {parked: $at} else {} end)}
                  elif .state == "uploaded" then
                    {state, liaison: (if .notified then $at else null end)}
                  elif .state == "waiting" then
                    {told: (if .notified and .reason then
                        {(.reason | split(":")[0]): $at}
                      else {} end)}
                  else error("unknown song state") end)
                | with_entries(select(.value != null))
            ))
        }
    ' "$backup" > "$replacement"
    mv "$replacement" ledger.json
)
```

Keep the permission file and both distinct package names through either
rollback. Older readers ignore the permission and leave films waiting. A
pending record converted to parked can be inspected with the old job's channel
command and Studio before any decision to unpark it; keep an unconfirmed
upload held or parked until it can be resolved.

On return to the new reader, carry forward the current ledger, including any
ordinary uploads made during rollback, rather than restoring an old backup.
Repeat the timer hold, deployment and proof above. Check that the confirmed
film's current uploaded ID still agrees with the liaison's fulfilled permission
before allowing later films. Resolve any disagreement or unconfirmed attempt
with the timer held and retain its state for inspection.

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
refresh token. The job renews before it calls YouTube and at least once every six
days, even if no song is due. This provides weekly use without a calendar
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
   `~/.config/song-release/`, using its `installed` client. If more than one file is present, leave only the intended one. If none exists,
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
