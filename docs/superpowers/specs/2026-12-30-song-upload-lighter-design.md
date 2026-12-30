# A smaller song upload job

The timer puts a live song on the channel with the cover and master
approved for its entry. An interrupted upload must never create a second
video. The liaison hears when a song is public or needs a hand.

On 2026-12-30 the Mayor charged this change to make the job small enough
for later contributors to copy. The Mayor reserved deployment on Babbie
and directed that all trials use stand-ins, because an upload cannot be
fully taken back.

## One record for a song

The feed ID stays the song's identity, including after a change to the live
entry. A new song needs a matching approval and verified cover and master.
The job checks the channel before sending any bytes. Immediately before
the media request, it records the entry ID and approved title as pending.
The session address and temporary video are disposable.

The next run looks for each pending entry on the channel before it reads
the feed or gathers an approval. It recognizes both exact description
closings. A single public match settles the song. A nonpublic match, an
ambiguous match, or an unsuccessful lookup leaves it parked for the
liaison. An operator can put a parked entry back into consideration after
inspecting the channel. A recorded video makes this a new lookup only.

The job reads its earlier ledger under the same lock, carrying its settled
and uncertain songs and their sent notices into the new record. It discards
session addresses and attempt history. Its grant and settings can still
be read after an upgrade. The deployment guide covers first-run inspection
and rollback with the newer ledger's knowledge intact.

The channel and media proofs use synthetic inputs. They exercise an accepted
upload whose response is lost, a changed or removed entry, an unresolved
upload, a version 1 record, and a same-size cover or master replacement.
The installed app flow keeps loopback, PKCE, both scopes, and channel
confirmation.
