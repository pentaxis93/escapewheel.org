# Each song of the Escape Wheel goes up on YouTube when its entry goes live: design

Slug: song-release
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`). The change
also reaches sigil-craft, sigil-workings, and Babbie's configuration, each
named where it changes.

Status: written on 2026-12-06 by the hand song-release, from an envoy
brainstorm. The liaison sat in the operator's chair, answered from the
operator's record, and took one question, of taste, to the operator. Every
answer that no decision of the operator's covers is in
[Answered from silence](#answered-from-silence). Revised the same day to the
outside review, which gave sixteen findings: fourteen were taken, one with
its premise corrected, and one was not taken
([The outside review](#the-outside-review)). The one finding that was the
operator's, the link's being clickable, they answered the same day
(decision 7). Approved on 2026-12-06 by the liaison, as the operator's
envoy. Its wording on the two private repositories, sigil-craft and
sigil-workings, was revised the same day after the plan's outside review,
so that it names their files by path and says only what changes in them;
no decision and no design changed, and the liaison confirmed the
revision.

## Intent

Each song of the Escape Wheel is also published on YouTube, as a song that
stands on its own: its audio, its own cover, and everything YouTube takes
about it, in YouTube's own shape. The package is made in the working, in the
same act that makes the face and the song. It goes up when the song's entry
goes live on escapewheel.org, with no one's hand, and its YouTube page leads
back to the entry. escapewheel.org stays each song's home, unchanged.

The operator's intent: the songs reach listeners where many people already
listen, and some of them come through a song to the Wheel. A song carries
its own surface meaning as well as its deeper one, so on YouTube it is met
as a song, and its depth waits on the site for whoever follows the link.

## The operator's decisions

Given to the liaison on 5 December 2026, each with its reason.

1. **The site is the songs' home; YouTube carries them for reach.** Each
   song's YouTube page links to its entry, and the entry does not link to
   YouTube. Reason: YouTube as the home, embedded in the entry, would bring
   ads (YouTube may run them on any video, whether or not the channel is
   monetized) and Google's scripts and cookies onto a practice page, which
   the site's rule against loading anything from another host keeps out
   ([ADR 0012](../../adr/0012-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md)).
   YouTube's part is to reach listeners and bring some to the site, so the
   entry needs nothing from it.
2. **A publishing package is a facet of each working.** It holds all the
   data and metadata YouTube takes for a video, in YouTube's own shape, and
   the song's cover. Reason: publishing on YouTube makes the package part of
   the work, made with it and not after it.
3. **The cover is the one Suno makes with the song, not the face, and the
   site does not show it.** Reason: the songs have their own names and stand
   alone as songs; in a music library a row of watch faces would be
   monotone and mean nothing to anyone who has not studied the site; Suno's
   cover is already made in the same act, from the same song, and is good,
   so making another adds work for nothing. The decision kept the cover on
   condition that it is the operator's: the liaison's reading of Suno's
   terms, which assign the subscriber its "audio and visual output" on the
   operator's plan, was put to the operator and meets it. That Suno's own
   tool gives the cover was checked on 6 December 2026 by one read-only
   call in the operator's session: it answers two addresses, a large cover
   and a regular one, both JPEGs on Suno's own CDN, and no pixel size.
4. **A song goes up when its entry goes live, not on the working's own
   day.** Reason: the working stays with the operator for its first day,
   through its wear; and once the entry is live its full address exists, so
   the upload is right the first time.
5. **The upload declares YouTube's "AI use".** Reason: there is no problem
   with saying the songs are made with AI. The site does not talk about AI
   because its topic is the Escape Wheel, not AI; that is the site's
   matter, and no rule for the package, whose text is written for the song
   with common sense, including about how it was made.

The liaison answered on the same day, as the operator's envoy: songs made
before the upload exists go up once it is built, in Publication's order
([docs/site.md](../../site.md#the-two-orders)), and none by hand. Reason:
nothing waits on them, since each is already on the site, and the
operator's hands are kept for what only they can do.

One more, given through the liaison on 6 December 2026 at 17:33Z, on the
one question of taste that the brainstorm put to them:

6. **The frame's sides are black.** Reason: black is quiet and neutral
   beside any cover, and adds no look to the channel that has not been
   chosen. It stays one setting, with black as its value.

And one, given through the liaison on 6 December 2026 at 19:29Z, on the
one finding of the outside review that was theirs:

7. **The entry's link is clickable from the first song.** The channel
   verifies its phone and then its identity, in YouTube Studio's Feature
   eligibility, as a step of the channel's setup, so that it has Advanced
   features before its first upload. Reason: the link back to the site is
   the main thing YouTube is for here. The check stays in the operator's
   Google account and gives the site and the city nothing.

## What the envoy answered from the record

- **The job reads the live site, and no session starts it** (derived from
  decisions 1 and 4). "Without anyone's hand" means that no person and no
  session's memory stands between a live entry and its song going up. A
  job that reads what the site actually serves is the only form in which
  nothing can be forgotten, and decision 4 ties the upload to the entry
  being live, which reading the live feed tests. A step in `site publish`
  was refused by decision 1: nothing of YouTube's may stand in the way of
  the songs' home. A few minutes between the entry going live and the
  upload satisfies the brief.
- **The video is 16:9, 1920 by 1080, with the square cover whole at its
  center, and has no custom thumbnail** (the liaison's, from the operator's
  intent). YouTube classes a square or vertical video of three minutes or
  less as a Short, and a 16:9 video never; a song is met as a song, and its
  place should not depend on its length.
- **The upload's record is kept only on Babbie, in the job's own ledger**
  (derived from decision 1). The site needs nothing from YouTube, and the
  channel itself holds the public record, so the ledger is the job's own
  working memory and no one else's record. A job that writes into no
  repository cannot collide with a circle, an entry, or a hand. The job
  matches against the channel's own uploads before every upload, so the
  ledger can be rebuilt from the channel if Babbie's state is lost; that is
  what makes keeping it outside every repository safe.
- **The package is a file in the working's folder, gathered by the build's
  act** (derived from decisions 1 and 2). Decision 2 makes the package a
  facet of the working, in YouTube's own shape, which rules out assembling
  it at upload time; decision 1 keeps YouTube's package out of the site's
  public sources, which rules out carrying it in the entry. The renderers'
  bounds stand as they are: the act gathers, and authors nothing.

## The design

Three parts, in the order a song meets them: what the working makes; the
job that uploads it; and the grant the job holds.

### In the working

**The cover.** `suno-sigils` comes to keep the cover: once the song's
audio is kept, the song's renderer calls Suno's `audio-retrieve` for the
keeper, which is read-only and spends no credit, and hands its
`cover_image_large_url` at once to a new tool of the keeper's,
`keep_cover`. The keeper:

- fetches a cover from Suno's own CDN, `cdn2.suno.ai`, alone, at every hop
  of a redirect. The keeper's hosts become a list for each tool, so that
  neither tool fetches from the other's hosts, and the cover's list holds
  that one host and nothing wider;
- refuses a file that is not a JPEG, by its bytes, and a file larger than
  10 MiB;
- keeps the file whole, as `<sha256>.jpeg` in the keepers' store,
  `~/.local/share/sigil-songs/`, beside the song's master and MP3;
- answers the file's hash and size.

Suno's answer gives no pixel size, and the design depends on none: the job
fits whatever the cover is, whole, into the frame. The deploy's evidence
records the first cover's size, read by the job's ffmpeg. Where the cover
cannot be kept, the song stands: its notes say so, `[song.cover]` is not
written, the renderer's return says which step failed, and the circle's
closing names the cover among what waits. A later request keeps it
([The backlog](#the-backlog)).

**The tags and the language.** The renderer also returns three to eight of
YouTube's tags: words a listener would search for the song by, its form,
its instruments, and its mood. They hold no artist's name, nothing of the
working, and no occult diction, and the skill holds them as it holds a
song's title. With them the renderer returns the lyric's language as a
BCP-47 code, and none for a wordless song. Which language a lyric is in is
the craft's rule to hold; the package fixes none and takes the code
returned, so that a change to that rule changes nothing here.

**What `working.toml` records.** The act records the song's two new facts
in `working.toml` as they are returned, beside `[song]`, so that a later
gather can write the package without starting the song's renderer again:

```toml
[song.cover]        # the song's cover, Suno's, kept in the keepers' store
sha256 = "…"        # its SHA-256, 64 hex digits
bytes = 0           # its size

[song.youtube]      # what the song's renderer chose for YouTube
tags = ["…"]        # three to eight
language = "en"     # the lyric's language; absent for a wordless song
```

Each table is written whole or not at all. The entry routine takes neither
into `entry.toml`, as it takes no `[song.master]`.

**The package.** The act writes `release/youtube.json` once `face`,
`[song]`, `[song.cover]`, and `[song.youtube]` all stand, and writes it
again at every later gather that changes any of them. It is written whole
or not at all. The file is outside `entry/`, so that the routine's retiring
of the draft leaves it. It is YouTube's video resource, in the parts an
upload sends:

```json
{
  "snippet": {
    "title": "<[song].title>",
    "description": "<the description, below>",
    "tags": ["<[song.youtube].tags>"],
    "categoryId": "10",
    "defaultLanguage": "en",
    "defaultAudioLanguage": "<[song.youtube].language>"
  },
  "status": {
    "privacyStatus": "public",
    "selfDeclaredMadeForKids": false,
    "containsSyntheticMedia": true,
    "license": "youtube",
    "embeddable": true
  }
}
```

`defaultLanguage` is the language of the title and the description, which
YouTube's Video resource names as such: the credit and the closing line are
the site's English, and it is `en` for every song. `defaultAudioLanguage`
is the language sung, and is left out for a wordless song. `categoryId` 10
is Music. `containsSyntheticMedia` is the AI declaration of decision 5,
which YouTube shows as a label of its own and returns on no later read of
the video: the package is its one record.

**The description** joins, with one blank line between each, those of
these three that the song has, in this order:

1. the credit line, `[song].credit`, where there is one;
2. the lyrics as `entry/song.md` holds them, stanza by stanza, where the
   song has words;
3. the closing line:

   ```text
   How this song was made, and the working it belongs to: https://escapewheel.org/entries/<n>-<face>/
   ```

The entry's address is the working's number and the face's directory, by
the rule that names a face's directory and its entry's
([new-entry.md](../../new-entry.md#1-the-mail)): the face's name in
lowercase, its diacritics dropped, "&" written "and", and each other run of
characters that are not letters or digits made one hyphen, as Salt & Void's
entry is `0-salt-and-void`. The act writes the line, since the line needs
the working's number and its face. Where the act reads one rendering
against the other, it comes to read the tags too.

The working writes no prose about the working for YouTube: its statement,
its archetype, and its station wait on the site.

**The closing line, read against the voice reference by its reasons.** The
package's text is held to [the voice reference](../../../site/voice.md)
clause by clause, each by its reason. Clause 1, no address, rests on "an
observer reports what is, and directs no one": that reason belongs to the
site's pages, and a friendly line to the entry would not cross the
operator's taste on YouTube. The line keeps the plain form all the same,
since it is the first sentence of the site that a listener meets, and it
says where to go without saying go. Clauses 4 and 12 hold in full: their
reasons, that there is no data for an effect and that promotion claims
one, do not depend on the surface. The credit is already held by the
Song's clause. The lyrics are verse and the song's own, as on the entry.
The other clauses meet nothing, since the package holds no prose.

**No date.** The package sets no recording date. A song's one public date
is its entry's published day, and the cast's day is not public. YouTube
shows its own upload day, which is the published day for every song the
job uploads as it runs, and a later day for the backlog.

**The package against the published entry.** The entry routine may mend a
draft as it copies it (a credit that fails its reading, a lyric that holds
a tag), and nothing in the routine edits the working. So the job holds the
package to the live entry before it uploads ([A run](#the-job), step 4),
and a package that differs waits until a later gather brings it level.

### The job

**Where it lives.** A tool of escapewheel.org's, `song-release`, under
`tools/`, with its tests. Babbie's configuration builds it from a pinned
commit of escapewheel.org's `main` and runs it every ten minutes, as a
systemd user service and timer of the operator's account, beside the
library's timer, with ffmpeg pinned there too: the service depends on no
checkout and no worktree's `node_modules`. It writes into no repository.
Its ledger is in `~/.local/state/song-release/`, a folder of mode 0700, and
its settings in `~/.config/song-release/config.toml`, which holds `fill =
"black"` (decision 6) and the two mail addresses, the liaison's and the
Mayor's. It mails by `gc mail send` from the operator's account.

**The take tool.** `tools/take-release.sh` is built as
`tools/take-entry.sh` is: a clone of sigil-workings with no blobs, and a
sparse checkout of `/workings/*/working.toml` and `/workings/*/release/`,
anchored one level under `workings/`, and nothing else. No private file of
a working can reach the job, its ledger, or its log. It reaches GitHub as
`take-entry.sh` does, through `gh`'s sign-in, which is the job's second
credential: the operator's, already on Babbie, and used here as the
routine uses it. The job takes into a temporary folder that it removes when
it ends, however it ends. It reads `working.toml` and `release/` of the
workings whose song is live and due, and no other: an unpublished working's
name and fields go into no log, ledger, or mail.

**A run**, in order:

1. **Read the live feed,** `https://escapewheel.org/feed.xml`. Each item
   with an audio enclosure is a live song: its entry's address, the item's
   `<id>`; its MP3's hash, the enclosure's file name without `.mp3`; and
   its place in Publication's order. The feed lists the newest first, so
   its order reversed is Publication's order; the job does not sort by a
   date, since a corrected entry moves its `<updated>` and two faces of one
   day share their day. Songs are taken oldest first.
2. **Keep the songs that are due:** not uploaded, not parked, and not in
   doubt within an hour of their last attempt. Where none is due, the run
   ends here and calls nothing, but for the weekly renewal of the grant
   (below).
3. **Take the workings,** by the take tool, and match each due song to the
   one working whose `[song].sha256` is its MP3's hash.
4. **Check each due song:** exactly one working matches; its package is
   whole and within YouTube's limits; the package's title, credit, and
   lyrics are the live entry's, as its Markdown twin gives them, and its
   closing line's address is the item's `<id>`; and the cover and the master
   are in the keepers' store under their hashes, with their sizes. YouTube's
   limits, as its Video resource gives them: a title of at most 100
   characters; a description of at most 5,000, which the job counts in
   UTF-8 bytes, a stricter measure that the site's diacritics cannot slip
   past; tags of at most 500 characters together, counting one character
   between each two and two more for each tag that holds a space, with no
   tag of one character or of more than 100 and none twice; and no `<` or
   `>` in the title, the description, or a tag.
5. **Reconcile with the channel,** only where a song passed step 4 or a
   song in doubt is due. A song in doubt whose upload session the ledger
   holds is asked of that session first (below). Then the job lists the
   channel's uploads playlist (`playlistItems.list`, 50 videos to a call)
   and matches each video whose description holds the entry's address as
   the whole of its closing line. A song found there is recorded as
   uploaded, and is not uploaded again.
6. **Make the video** in the job's state folder: an MP4 at 1920 by 1080,
   H.264 in YUV 4:2:0 for a still image, the cover scaled to fit the frame
   whole and centered, the sides by the fill setting; and the audio made
   from the song's master as AAC-LC at 384 kbit/s, 48 kHz, stereo, for the
   master's whole length, which is YouTube's recommended upload setting for
   audio. The video is kept until its song is settled, uploaded or parked,
   and then removed.
7. **Upload:**
   1. Write the song into the ledger as in doubt, with the moment, before
      any byte is sent. Every write of the ledger is atomic: a file in its
      folder written whole, synced, and renamed over the last.
   2. Open a resumable upload with the package as written, and record the
      session's address and the video's size in the ledger.
   3. Send the video. YouTube's answer names the video's id and its
      privacy. Record the id and the moment, and the song as uploaded.
   4. Where the answer's privacy is not public, as a channel's own settings
      can make it, the song is parked and the Mayor is told: it is on the
      channel, and not yet heard.
   5. Mail the liaison one line, the song's title, its entry, and its
      address on YouTube, and record that the mail is sent. A song found on
      the channel by step 5 that the liaison has not yet heard of is
      mailed the same way, so that each song is told of once.

**A song in doubt.** A call that fails once bytes may have been sent, or
that gets no answer, or a run that ends during the upload, leaves the song
in doubt, which the first write of step 7 already recorded. No run tries it
again within the hour. Then, where the ledger holds the upload's session,
the job asks the session how much it holds: an answer of 200 or 201 names
the video, which is recorded as uploaded; 308 says it is not whole, and the
upload is resumed from where it stopped. Where the session is gone (404 or
410), or was never opened, the job lists the channel (step 5), and only a
song not found there is uploaded anew. A song in doubt at the end of a
second attempt is parked, and the Mayor is told: two unresolved uploads in
a row are no longer a passing failure.

**When it fails.** A song that cannot go on waits, and the songs after it
go on: nothing holds the others. Each failure is told once, by the ledger's
record of the mails sent; a passing failure is told only when it has
lasted a day.

| Where | What | The job |
| --- | --- | --- |
| step 1 | the feed unreachable, an answer not 200, or not a feed | ends the run; tells the Mayor after a day |
| step 3 | the take tool fails, `gh`'s sign-in refused | ends the run; tells the Mayor after a day |
| step 4 | no working, or two, for a song's hash | the song waits; tells the Mayor, naming the entry |
| step 4 | no package; a limit broken; the package not the live entry; a cover or master missing | the song waits; tells the Mayor, naming the entry and the check |
| step 5 | the listing fails | ends the run; tells the Mayor after a day |
| step 6 | ffmpeg fails | the song waits; tells the Mayor, naming the entry |
| step 7 | YouTube refuses the song (400) | parks it; tells the Mayor |
| step 7 | `quotaExceeded` | ends the run, and runs call YouTube for nothing until the quota's day turns at midnight in Los Angeles; no mail |
| step 7 | `uploadLimitExceeded`, the channel's own daily cap | ends the run, and no upload is tried for a day; tells the Mayor if it comes twice |
| step 7 | 401 | renews the access token once and tries again; a second 401 is a refused grant |
| step 7 | 429, 5xx, or no answer | the song is in doubt |
| any | the grant refused (`invalid_grant`, `invalid_client`, `insufficientPermissions`), or no grant | ends the run; tells the Mayor once a day; only the operator can grant it again |
| any | the token endpoint unreachable, or 5xx | ends the run; tells the Mayor after a day |

A mail names the entry, the step, and YouTube's or Google's reason. No mail,
log, or ledger holds a token, a secret, an authorization code, an
`Authorization` header, or a request's raw text.

`song-release unpark <entry's address>` clears a parked song, and the
record of the mails sent for it, after someone has read why it was parked.

**Two runs never overlap:** the unit runs one at a time, and the job holds
a lock in its folder.

A song that waits does not hold the ones after it, so a song can go up out
of Publication's order. This is known and accepted: nothing should hold the
others.

**The ledger** holds, for each song by its entry's address: its place in
Publication's order, from the feed; its state (uploaded, in doubt, or
parked); the video's id where it has one; each attempt's moment, its upload
session's address, and its outcome; whether the liaison has heard; and the
mails sent for it. For the job as a whole it holds the moment of the last
renewal of the grant, and of each kind of mail last sent. It is the job's
working memory and no one else's record, and step 5 rebuilds what it knows
of uploads from the channel.

**Quota.** By YouTube's documentation as read on 6 December 2026,
`videos.insert` costs 1 unit, in a bucket of its own of 100 calls a day,
and `playlistItems.list` and `channels.list` 1 unit each of the 10,000
shared. A day with one song spends one upload and one or two listings, and
so does the backlog of one song. A new channel also has an upload cap of its
own, which YouTube does not publish; a larger backlog meets it as
`uploadLimitExceeded`, and goes on the next day. An idle run spends
nothing.

### The grant

**Its scopes.** `https://www.googleapis.com/auth/youtube.upload`, to
upload, and `https://www.googleapis.com/auth/youtube.readonly`, to list the
channel's uploads, and nothing wider: neither can delete or change a video.

**How it lasts.** By Google's OAuth 2.0 overview as read on 6 December
2026, a refresh token expires after 7 days when the project's consent
screen is External and its publishing status is Testing, and also when it
has not been used for six months. So:

- the consent screen's publishing status is **In production**. An
  unverified app may be: Google shows the operator its unverified-app
  screen once, at the grant, and counts them among the app's 100 users;
- the job uses the grant at least once a week, renewing its access token on
  a run even when no song is due, which spends no quota.

The mail on a refused grant is then the rare case and not the rhythm.

**How it is granted.** Google's device flow, a code typed on a phone, does
not admit `youtube.upload`, only the full `youtube` scope. So the grant
takes the installed-app flow, with an OAuth client of the Desktop type.
`song-release authorize`:

- reads the client's id and secret at a prompt that does not echo them, so
  that neither is in a command line, a history, or a file the operator must
  move;
- listens on Babbie's loopback at a fixed port, which the operator reaches
  from Oreb's browser through an SSH tunnel to that port;
- asks for offline access and for consent each time, with PKCE, so that
  Google returns a refresh token on every grant;
- checks that both scopes were granted, since Google lets the operator
  untick one;
- asks `channels.list` for the channel granted, shows its name and handle
  for the operator to confirm, and keeps its id and its uploads playlist's
  id;
- writes the grant, the client with it, to
  `~/.config/song-release/grant.json`, mode 0600, in a folder of mode 0700,
  atomically.

**Where it is kept.** That one file, in the operator's home on Babbie,
readable by their account alone, held by the home's backup, and in no
repository, store, mail, bead, or log. Where Google returns a new refresh
token, the job writes it to the file before it uses it. A refused grant is
a hard stop, never a retry.

### The operator's one act

The largest part of this design that falls to the operator's hand. It is
put to them through the liaison when the build needs it, and not before,
in its smallest form: one numbered list of exact steps, with the screens
and buttons named as Google names them on that day, each with its undo,
and only the choices that are truly theirs left open: the channel's name,
handle, and look. The plan writes the list from Google's pages as they then
stand; as read on 6 December 2026 the steps are these.

1. **The channel.** On youtube.com, signed in, the profile picture, then
   Create a channel: its name and handle are theirs. Undo: YouTube Studio,
   Settings, Channel, Advanced settings, Remove YouTube content.
2. **The project.** In the Google Cloud console, the project picker, New
   project, a name, Create. Undo: IAM & Admin, Settings, Shut down.
3. **The API.** APIs & Services, Library, YouTube Data API v3, Enable.
   Undo: the API's page, Disable API.
4. **The consent screen.** Google Auth platform, Branding, Get started: an
   App name, a User support email, Next; Audience: External, Next; Contact
   Information, Next; Finish: the agreement, Continue, Create. Then Data
   Access, Add or Remove Scopes: the two scopes above by their addresses,
   Update, then Save. Then Audience, Publish app, Confirm. Undo: Audience,
   Back to testing.
5. **The client.** Google Auth platform, Clients, Create Client:
   Application type Desktop app, a name, Create; the dialog shows the
   client's id and secret, which the next step asks for. Undo: the client's
   Delete.
6. **The grant.** From Oreb, the one command the job's operations page
   gives, which opens the tunnel and runs `song-release authorize`; paste
   the id and the secret at its prompt; in the browser, the account that
   owns the channel, then on Google's unverified-app screen Advanced and
   Go to the app, then both permissions ticked, then Continue; the command
   then shows the channel granted, which the operator confirms. Undo:
   myaccount.google.com, Security, Third-party apps and services, the app,
   Delete all connections.

The channel needs no custom thumbnail, and every song is shorter than
fifteen minutes, so neither asks for its verification. The clickable link
does, and decision 7 makes the verification a step of the channel's setup,
before the grant.

The operator took this act up on 6 December 2026, with the change
youtube-channel as a phase of its own, which the deploy waits on. Where
Google asked for more than these steps, such as the consent screen's home
page and privacy policy for an app in production, the choices are in that
change's record, which the plan reads before it writes the list again.

## The backlog

After the Squall, the song of the working whose entry is Isobar's, has been
live since 6 December 2026, and its draft is retired. It was cast before
this change, so it has no cover kept and no package. Once the change is
deployed, it takes them by a request about a song, which
`archetypal-invocation` gains: to keep the cover and gather the package
of a song already cast. `circle-opening` comes to admit that request on a
published working, and no cast on one. The city runs it unattended, in
the project,
outside circle hours, by the operator's decision of 3 December 2026 on the
circle's acts the city may run, as the song-masters change's deploy did:

- the song's renderer retrieves the keeper's cover and keeps it, spending
  no credit, and returns the tags and the language;
- the act writes `[song.cover]`, `[song.youtube]`, and the package; where
  `entry/` is retired, it takes the lyrics from the published entry, read
  from the site.

Suno must be signed in for it. Any song cast while this change is built
goes the same way, and the job then finds each on its next run.

## What changes, by repository

- **sigil-craft**
  - `skills/suno-sigils/SKILL.md`: the song's renderer keeps the cover
    once the audio is kept; its return carries the cover's hash and size,
    the tags, and the language; the tags are held as a title is; a
    request in a later circle may keep a cover not yet kept.
  - `skills/archetypal-invocation/SKILL.md`: the gather writes
    `[song.cover]`, `[song.youtube]`, and `release/youtube.json`, the
    description by its rule, and writes the package again when what it
    rests on changes; the act's reading of one rendering against the
    other reads the tags; a request about a song may ask for the cover and
    the package.
  - `skills/circle-opening/SKILL.md`: names the request to keep a cover
    and gather a package, and admits it on a published working, and no
    cast on one.
  - `skills/circle-closing/SKILL.md`: names a cover not kept among what
    waits.
  - `docs/workflows.md`: the build's and the request's rows name
    `release/youtube.json`, `[song.cover]`, and `[song.youtube]`.
- **sigil-workings**
  - `.agents/plugins/keeper`: `keep_cover`, a list of hosts for each tool,
    the cover's ceiling, and their tests.
  - `.agents/agents/song-renderer.md`: the renderer keeps the cover as well
    as the audio.
  - `AGENTS.md`: says that a working's folder may hold `release/`, that
    `working.toml` may hold `[song.cover]` and `[song.youtube]`, and that
    the keeper stores a cover.
  - `README.md`: the keeper keeps a song's cover as well.
- **escapewheel.org**
  - `tools/song-release/` and `tools/take-release.sh`, with their tests.
  - `docs/song-release.md`: the job's operations: its unit and its pinned
    build, the ledger, the settings, the grant and its renewal, the one
    command that grants it from Oreb, `unpark`, the mails, and where to read
    YouTube's and Google's limits again.
  - `docs/new-entry.md`: step 5 says that `entry.toml` takes neither
    `[song.cover]` nor `[song.youtube]`; "The song's audio" says that the
    routine uploads nothing to YouTube, since the job reads the live site,
    and names `docs/song-release.md`.
  - An ADR, below, and the README's index.
- **Babbie's configuration** (`pentaxis93-nix-config`): the job's build,
  its pinned ffmpeg, its service, and its timer.

The site's pages, its sources, and `site check` do not change.

## The records

ADR 0019, "A song goes up on YouTube by a job that reads the live site",
records decisions 1 to 6 with their reasons, the four answers derived from
the record, and the consequences: the job writes into no repository, its
ledger is rebuildable from the channel, the site needs nothing from
YouTube, and a song can go up out of Publication's order. The README's
index gains it.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision, or principle of the operator's covers. Each
gives what was chosen and what it rests on.

The liaison's answers:

- **The description holds the lyrics.** On YouTube a song is met as a
  song, and its depth waits on the site for whoever follows the link. The
  credit and the lyrics belong to the song as a listener meets it, and a
  listener of a song expects its lyrics there; prose about the working
  belongs on the site.
- **YouTube's standard licence.** It reserves the most, and can be
  loosened later.
- **Embedding is allowed.** It lets a song be shared where people listen,
  and can be turned off later.

The design's own choices:

- **The closing line's words,** and its plain form without address, by
  the reading in [In the working](#in-the-working).
- **Three to eight tags,** of the song's form, instruments, and mood,
  held as a song's title is.
- **The language sung is returned by the renderer,** and none is set for a
  wordless song; the language of the text is the site's, English.
- **`[song.cover]` and `[song.youtube]` in `working.toml`.** The two
  tables keep in the working's record what the renderer returned, so that
  a later gather writes the package without casting or starting the
  renderer again.
- **The cover's ceiling is 10 MiB,** far above a cover's size, and its
  hosts are a list of their own.
- **No recording date.**
- **Public at once.** The song goes up public, since its entry is already
  live.
- **The job runs every ten minutes.** The upload follows the entry within
  minutes, and an idle run spends nothing.
- **A song in doubt waits an hour,** then is asked of its upload session,
  and only then of the channel's uploads, so that a video still being
  processed has time to appear there; **two unresolved attempts park it.**
- **The job holds the package to the live entry** and does not rewrite it:
  a package that differs waits for a gather.
- **A passing failure is told after a day,** and a lasting one at once,
  so that a minute's outage of the site, GitHub, or Google does not reach
  the Mayor.
- **Successes are mailed to the liaison, and failures to the Mayor.** The
  liaison carries the operator's side of the work, and the Mayor
  coordinates the city's.
- **A parked song is cleared by a command of the job's,** after someone has
  read why YouTube refused it.
- **The video is made for each upload and kept only until its song is
  settled.** It is made again from the master and the cover, which are
  kept; it is kept that long so that an interrupted upload can resume.
- **The video's settings:** an MP4 of H.264 for a still image at 1920 by
  1080, and AAC-LC at 384 kbit/s and 48 kHz from the master, YouTube's
  recommended setting for audio.
- **A song that goes up other than public is parked** and the Mayor told.
- **The grant's scopes are the two narrow ones,** and the grant takes the
  installed-app flow through a tunnel rather than the device flow, which
  would need the full scope.
- **The grant is renewed weekly** by a run that has no song due.
- **The client's id and secret are pasted at `authorize`'s prompt,** and
  never moved as a file or typed on a command line.

## Library

The need: how an unattended job that publishes each released item to a
third-party API exactly once is structured (its trigger inside the release
or as a reconciling watcher, its receipt and idempotency, its retries,
failure report and ordered backfill, and its long-lived OAuth credential),
to decide the song-release job's trigger, receipt, failure handling, and
grant.

**Citations.** A delegated reader read passages of several books at the
depth of a decision. The record holds them:
`pentaxis93-library: citations/escapewheel.org/2026-12-06-song-release-design.md`.
The library gives the building blocks and leaves the job's central hazard
to the design: a durable mark after a call closes the loss of an item but
not its duplication (library record, 1), and where a call cannot be made
idempotent it is treated as at most once for each attempt, with a verified
retry (library record, 5). The design's in-doubt rule, which asks the
upload's own session and then lists the channel before any second upload,
is its own answer to that hazard, since no passage gives one; the ledger is
written as in doubt before a byte is sent, so that a crash cannot pass for
a song never tried. The ledger's shape follows the polling form of a
relay over a source with no log (library record, 3); a song that fails
again and again is parked and reported, not retried forever (library
record, 6 and 7); and a refused grant is a stop and a call for a new grant,
never a retry (library record, 10). The library holds nothing that weighs
a trigger inside the release against a watcher, or on ordered backfill:
those judgments are the design's. The record lists two corrections to the
catalogue.

## How it is proven

- `bin/check` passes in escapewheel.org, with the job's and the take
  tool's tests; the keeper's tests pass in sigil-workings
  (`node --test .agents/plugins/keeper/keep.test.mjs`).
- **The job,** against a stand-in feed and a stand-in YouTube: the match by
  the MP3's hash, with no working and with two; the feed's order reversed;
  the package held to the live entry; YouTube's limits, counted as the
  Video resource counts them; the ledger's atomic writes; a run killed
  during an upload; a song in doubt, resolved by its session (200, 308, and
  404) and by the channel, found and not found; two unresolved attempts
  parking a song; a song not ready, with the songs after it going on; a
  song that goes up private; a parked song and its unparking; the liaison
  told once of each song; the order of a backlog; an idle run that calls
  nothing; the weekly renewal; a refused grant, which stops the run and
  mails once a day; a passing failure told after a day; `quotaExceeded`
  and `uploadLimitExceeded`; a rotated refresh token written before use;
  and no secret in any mail, log, or ledger.
- **`authorize`,** against a stand-in Google: a scope left unticked is
  refused; the channel is shown; the file is written whole with its modes.
- **The take tool** takes `working.toml` and `release/` and no other path,
  one level under `workings/`, and the job removes what it took.
- **The frame:** 1920 by 1080, the cover whole at its center, black at the
  sides, and the audio the master's length.
- **`keep_cover`:** refuses another host, at any hop of a redirect, a file
  that is not a JPEG, and one above its ceiling, and keeps a cover by its
  hash; `keep_song` still refuses the cover's host.
- **The first run:** After the Squall on the channel, public, with its
  cover, its description whole, its link to its entry, and YouTube's label
  for the AI declaration; then every song made since.
- The evidence records each of these.

## The outside review

The spec was reviewed on 2026-12-06 by Orchestrator (Neon), with Gemini 4
Neon (High) as its planner and Gemini 4 Hydrogen (High) as its executor,
through agy 1.5.20, read-only, in plan mode, from this checkout, with the
sources and the library's record. It gave sixteen findings, and named the
three it was least sure of (14's hosts, 2, and 12). The hand checked each
against the sources and, for YouTube's and Google's rules, against their
own pages as they stand today. Fourteen were taken, wholly or in the part
that held; one was taken with its premise corrected; one was not taken.

1. **An unaudited project's uploads are locked private.** Not taken:
   YouTube's revision history records that lock lifted on 2 November 2026.
   Its second half is taken: the job reads the privacy YouTube answers, and
   parks a song that is not public.
2. **A link in a description is clickable only with Advanced features; a
   new channel has its own upload cap.** Taken: YouTube's Video resource
   says the clickable link depends on the channel. Put to the operator
   through the liaison, who answered with decision 7; the cap is handled as
   `uploadLimitExceeded`.
3. **The language.** Taken with its premise corrected: `defaultLanguage` is
   the text's, English for every song, and `defaultAudioLanguage` the
   sung, returned by the renderer as the liaison asked; which language a
   lyric is in is the craft's rule, which the package does not fix.
4. **A request on a published working.** Taken: `circle-opening` comes to
   admit the request for a cover and a package there, and no cast.
5. **The face's name, the tags' keeping, the slug, the drift.** Taken: the
   package waits for `face`; the renderer's return is kept in
   `[song.youtube]`; the slug's rule is stated; the package is written
   again when what it rests on changes; the job holds it to the live entry;
   the act's reading of the two renderings reads the tags; a cover not
   kept is named among what waits.
6. **The in-doubt rule.** Taken: the ledger says in doubt before a byte is
   sent, every write atomic; the upload's session is asked first; two
   unresolved attempts park a song; the closing line is matched whole; the
   liaison is told once of each song.
7. **The operator's act and `authorize`.** Taken: the client's id and
   secret are pasted at a prompt, the buttons named, the unverified screen
   and the two ticks given, offline access, consent, PKCE, a fixed port,
   the scopes checked, the channel confirmed, the file's modes.
8. **The uploads playlist's id.** Taken: `authorize` keeps it.
9. **A rotated refresh token, the job's own state, transient errors,
   secrets in logs.** Taken.
10. **Runs that are not idle when a song is parked.** Taken: step 2 keeps
    only the songs due, and step 5 lists only for one.
11. **Failures of every step, `gh`'s sign-in, YouTube's reasons.** Taken:
    [When it fails](#the-job) is a table; the page check of step 4 is
    dropped, since the site publishes its pages and its feed in one commit.
12. **Unpublished workings in the job's scratch.** Taken in part: the job
    reads only the workings whose song is due, and removes what it took. The
    take tool still checks out every working's `working.toml` and
    `release/`, since it cannot know which are due before it reads them;
    neither file holds a private note, and both stay in the operator's
    account for the run alone.
13. **An optional credit; the documents left out.** Taken.
14. **The keeper's hosts, its ceiling, the pixel size.** Taken: a list of
    hosts for each tool, every hop of a redirect held to it, a ceiling of
    10 MiB, and no pixel size returned, since nothing reads it.
15. **YouTube's limits.** Taken, as the Video resource gives them; the
    description is counted in bytes, the stricter measure.
16. **The service's build and ffmpeg, the video's settings, the feed's
    order, the mails, the fill, `unpark`.** Taken.

## Non-goals

- escapewheel.org's pages, entries, and player: the site does not change
  for this, beyond its routine's documents.
- The channel's name, handle, and look, which face the public and are the
  operator's.
- Any other platform or distributor, and playlists unless the operator
  asks for one.
- Casting songs, or changing how a song or a face is crafted beyond the
  cover and the package.
- Bringing a video level with a later correction of its entry. A
  correction changes the entry; the video keeps the description it went up
  with.

## Limits

- **YouTube shows its own upload day.** For the backlog it is later than
  the entry's published day, and YouTube cannot backdate it.
- **The AI declaration is recorded only in the package.** YouTube returns
  it on no later read of the video.
- **A song can go up out of Publication's order,** where one waits and
  those after it do not.
- **An unverified app.** Google shows its unverified-app screen at the
  grant, and the app is capped at 100 users for its lifetime; one user,
  the operator, is all it has.
- **A grant left unused six months expires.** The weekly renewal keeps it
  in use; if the job stops for that long, the grant is given again.
- **A new channel's own upload cap** is not published. A large backlog may
  take more than a day.
- **YouTube's limits as read on 6 December 2026.** The quota, the scopes,
  and the publishing status are Google's to change; the job's checks name
  the call that failed, and its operations page names where to read them
  again.

## The parts a plan should have

1. The keeper: `keep_cover`, its hosts, its ceiling, and its tests
   (sigil-workings, outside circle hours).
2. The craft: `suno-sigils`, `archetypal-invocation`, `circle-opening`,
   `circle-closing`, and `workflows.md` (sigil-craft); the folder's
   documents and the song's renderer (sigil-workings).
3. The job: the take tool, the run, the ledger, the frame, the upload, the
   failures, `authorize` and `unpark`, with its tests first.
4. Its build, its pinned ffmpeg, its unit, and its timer in Babbie's
   configuration.
5. The documents: `docs/song-release.md`, `docs/new-entry.md`, ADR 0019,
   and the README's index.
6. The review by a model of another family, the checks, the patches, and
   the merges.
7. The operator's one act, put to them through the liaison, as its list
   then stands.
8. The deploy: the backlog's request, run by the city; the job's first run;
   the live check; and the evidence.
