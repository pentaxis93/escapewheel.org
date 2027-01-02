# 23. A song goes up on YouTube by a job that reads the live site

Date: 2026-12-05; further decisions on 2026-12-06

## Status

Accepted, amended 2026-12-16, 2026-12-25, 2026-12-30, and 2026-12-31.

Amended 2026-12-31 by
[ADR 0055](0055-a-working-is-complete-by-what-was-made.md):
no wear comes before an entry. Decision 4 stands on its other reason, that the
entry's full address then exists.

Amended 2026-12-31. For a song with a film, the operator chose a
picture from the film as its cover because of the quality of the supplied
pictures. This supersedes decision 3 only for those songs; other songs keep
their Suno covers. The keeper joins and checks the finished film and keeps
it and the chosen still outside Git. The act alone gathers the checked film, cover, and release
package into the working. A film's package is kept as `release/film.json`, never
`release/youtube.json`: the installed job waits for the latter before it
frames or sends, holding an early still upload while the film awaits release.
Before admitting a film, the act and release owner check for an older pending
attempt under its feed identity. The separate package name prevents the
installed reader from starting a new attempt; it cannot cancel one already
pending. The entry may go live while
the film waits. Delivery of the film from kept bytes needs a later release
reader and the operator's word for the first public film.

Amended 2026-12-30. An upload with a lost answer is checked on the
channel once before it goes to the liaison. A pending entry preserves
the identity it had before sending and is checked even when the live
entry changes. This supersedes the earlier design's saved upload
sessions, automatic resume, and new attempt after a missing match.
Reason: the operator needs one video per approved song, and a second
public upload cannot be fully taken back. The job reads its earlier
ledger and carries its settled and pending entries forward. It checks
the kept cover and master by digest before framing. Delivery and
rollback are in the [song release guide](../song-release.md).

Amended 2026-12-25. The job reads the workings with their repository's
deploy key, and with the account's GitHub sign-in until that key is added at
GitHub. This supersedes the design's sign-in as the job's second credential.
Reason: the stored sign-in reaches far more than the one repository the job
reads, and it can leave Babbie only when each of its users holds a credential
of its own size. The pinned build changes nothing here: the job runs the take
tool of the commit it is pinned to, and needs `ssh` on its `PATH`.

Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). The ledger still uses the feed ID. The feed names the Markdown twin separately so due songs can reach their source after an address change.

Amended 2026-12-16 by [ADR 0031](0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md).
The entry no longer shows how the song was made. New video descriptions
name the working the song belongs to. The job recognizes either exact
closing line on the channel, so it can still reconcile earlier releases.
When a kept package uses the former line, only the upload request takes
the new wording.

Recorded on 2026-12-07 from the operator's decisions given through the
liaison on 5 and 6 December 2026, and the liaison's answers as envoy in the
approved design (`docs/superpowers/specs/2026-12-06-song-release-design.md` at commit `f012467843f1`).
Each decision keeps its date and reason below.

## Context

The Escape Wheel's songs can reach listeners on YouTube, where each is met
as a song with its own name, cover, credit, and lyrics. Its depth and the
working it belongs to wait on the site for whoever follows its link. The
site already serves the MP3 itself, under
[ADR 0011](0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md).
YouTube's release must follow the entry being live without becoming a
dependency of publishing the entry.

## Decision

The operator gave the first five decisions on **2026-12-05**:

1. **The site is the songs' home; YouTube carries them for reach.** Each
   video's page links to its entry, and the entry does not link to
   YouTube. Reason: embedding YouTube would bring its scripts, cookies,
   and possible ads onto a practice page. YouTube reaches listeners and
   brings some to the site; the entry needs nothing from it.
2. **The publishing package is a facet of each working.** It holds the
   cover and the data and metadata YouTube takes, in YouTube's own shape.
   Reason: publishing on YouTube makes the package part of the work,
   made with it rather than after it.
3. **The cover is Suno's cover for the song, and the site does not show
   it.** Reason: each song stands on its own; a row of watch faces would
   mean little to a listener unfamiliar with the Wheel. The cover is
   already made in the same act, and another adds work without gain.
   The operator kept it on the condition that it is theirs; the liaison
   put the reading of Suno's terms assigning the subscriber its audio
   and visual output on their plan to them, satisfying that condition.
   A read-only check on **2026-12-06** confirmed that Suno's tool returns
   both large and regular JPEG cover addresses, without pixel sizes.
4. **The song goes up when its entry goes live.** Reason: the working
   stays with the operator for its first day, through its wear. Once
   the entry is live, its full address exists and the upload's link is
   right the first time.
5. **The upload declares YouTube's AI use.** Reason: there is no problem
   saying that the songs are made with AI. The site's subject is the
   Escape Wheel, which governs what it discusses; the package speaks
   for the song, including how it was made.

On **2026-12-05**, the liaison answered as envoy that songs already live
when the upload exists go up automatically in Publication's order.
Reason: their entries already exist, and the operator's hands are kept
for what only they can do.

The operator added two decisions on **2026-12-06**:

6. **The frame's sides are black (17:33 UTC).** Reason: black is quiet
   and neutral beside any cover and adds no unchosen look to the
   channel. The setting has black as its one value.
7. **The entry link is clickable from the first song (19:29 UTC).**
   The channel verifies its phone and identity through YouTube Studio's
   Feature eligibility before its first upload, to obtain Advanced
   features. Reason: the link to the site is the main purpose of YouTube
   here. Verification stays in the operator's Google Account and gives
   the site and city nothing.

### What the envoy derived

The liaison answered these four points from the record on **2026-12-06**,
in the approved design:

- **An independent job reads the live site.** Decisions 1 and 4 require
  both that no hand or session's memory can forget an upload and that
  YouTube cannot hold up publishing the entry. Reading the served feed
  proves the entry is live. A few minutes of delay is acceptable.
- **The video is 16:9, 1920 by 1080, with the cover whole at its center
  and no custom thumbnail.** A song should be met as a song, independently
  of its length. A square or vertical video up to three minutes can be
  classed as a Short; the landscape frame avoids that classification.
- **Only Babbie keeps the job's upload ledger.** Decision 1 makes the
  site's independence binding. The channel itself holds the public
  upload record, so the ledger is the job's working memory, outside
  every repository. Reconciliation against the channel makes this safe
  to rebuild after loss.
- **The package is kept in the working and gathered by the act.**
  Decision 2 rules out authoring the package at upload time, and decision
  1 keeps it out of the site's entry sources. The act gathers what the
  renderers returned and authors nothing.

`song-release` implements the job in this repository. It reads the live
feed, reconciles each due song with the channel, and uploads from the
working's package. It runs from a pinned build on a timer, with its grant,
settings, lock, and ledger outside every checkout. Its operation and
recovery are described in [docs/song-release.md](../song-release.md).

## Consequences

- The job writes into no repository and cannot collide with an entry, a
  circle, or a hand editing one. Its package is read from
  `sigil-workings: workings/<working>/release/youtube.json`; that private
  repository's text is not copied into the site's public sources.
- A lost ledger can be rebuilt from the channel's descriptions, whose
  closing lines identify the entries. Pending uploads and sent notices
  are local state. Keep the ledger when changing the job.
- The site needs no YouTube grant, response, embed, link, or availability.
  A corrected entry does not automatically rewrite a video's description.
- A song that fails a check waits while later songs continue. Songs can
  therefore go up out of Publication's order; this is accepted so one
  song cannot hold the others.
- The operator gives and, if revoked, restores the grant. Routine uploads
  and the backlog need no hand, and failures that need one reach the Mayor.
