# A new entry, from sealing to the site

Each of the Wheel's workings that the operator completes gets an entry on
escapewheel.org. The entry brings together the face drawn from its kept
code, any song, and the account of the working.
This page is the routine a session follows to carry one entry from the
operator's sealing to the published site. Nothing in it is designed
anew for each entry: the working's folder in
`sigil-workings`, the operator's private workshop, gives the entry's text
and tags in the site's form, the watch gives the face's code, and the session
joins the two, checks them against each other, and publishes the result.

The operator runs `seal` on Oreb, the maintainer's side computer. The
command copies the face's code off the watch and sends it to Babbie,
the maintainer's main computer. The sealing ends the wear, and it is also
the operator's word to publish. Once the city (the sessions Gas City runs
on Babbie) sees it and a close of the public Field Notes, it starts the
entry hand, the session for that entry. The hand keeps the face, checks
the finished entry, and carries it to publication. A fix found afterward
is made as a quick revision. This is the operator's decision of
27 November 2026: they reviewed a preview while the site was unpublished
and its form, content, and style were unsettled. Once those were
established, the sealing became their word to publish.

[site.md](site.md) is the reference for what an entry is; this page is the
order of work. No 6 Cupel was the first entry carried this way. A song cast
later for a closed face has no sealing;
[A working that answers a face](#a-working-that-answers-a-face) gives what
its entry's routine does instead.

## What holds for every entry

- Finish the 24-hour wear and close the public Field Notes before
  publication. The [intake](#2-read-the-workings-folder) checks the close
  against the exact text. A new sealing closes the wear by the operator's
  decision of December 25, 2026, since a second step added nothing.
- Take only the working's [sparse intake](#2-read-the-workings-folder)
  and its [named MP3](#the-songs-audio). The repository's
  [public-history rules](../AGENTS.md#everything-committed-is-public)
  apply from the first commit.
- Check every fact of form against the [kept code](#6-check-every-fact-of-form-against-the-code).
  Take the prose through the [voice reading](#5-write-the-entry) and
  the terms through the [glossary pass](#7-the-glossary-pass).
- Keep published text true through
  [change-warranted corrections](#correcting-a-published-entry).

## 1. The sealing starts the hand

On 17 December 2026 the operator made the archive's arrival the trigger
for an entry. Their sealing is already their word to publish, and a
separate carry request could be missed. The city's sweep matches the
archive's package to its working, then reads the Field Notes close. It
gives the hand the exact archive and casting. While no close is on record,
the liaison hears the sealing's day and whether a draft waits.

The working's `working.toml` gives both of its places. `station` is the
slug of the station it was cast for, which must be a station of the Map in
`site/wheel/`, and `thread` is its number on the Thread, which it was given
when it was cast and keeps ([site.md](site.md#an-entry)). The station's
`№` number is read from the Map and is written nowhere, since it moves
when a station is placed before it. Use the casting's recorded placement
and the rules in step 5 for a later casting at the same station. The
face's name is `face` in the same file, and its directory is that name in
kebab case. Cupel is `faces/cupel/` and `entries/cupel/`.

The working's folder in `sigil-workings` is named by its station's slug, as
`separation`. A later casting's folder ends in its place among the
station's castings as well, as `separation-2` for the second face cast
there. This routine calls that whole name the casting folder. Take the
station and the Thread number from `working.toml` alone, never from the
folder's name: a slug may itself hold a hyphen.

## 2. Read the working's folder

A working's folder holds private notes beside its entry, and this routine
does not see them. Take the metadata, the Field Notes close, and the
entry draft into the session's scratch space, outside this repository.

Give each intake its own private scratch directory. Keep the revision
beside the sparse clone so another session can verify what was taken.
Use the full casting folder name, including any suffix. Set `scratch`
to the absolute path of that directory and `casting` to that name.

```sh
sh tools/take-entry.sh "$casting" "$scratch/draft" || exit 1
git -C "$scratch/draft" rev-parse --verify HEAD > "$scratch/intake.commit" || exit 1
w=workings/$casting
sh tools/build-tool.sh song-map || exit 1
target/bin/song-map entry-check "$scratch/draft" "$casting" "$(cat "$scratch/intake.commit")" || exit 1
```

The tool makes a clone that holds no file's content and checks out the three
named paths of the working alone, so no private file is ever on this
session's disk. The clone keeps the key or sign-in that read it
([README](../README.md#publishing-and-the-maintainers-services)), and a
session's `GIT_SSH_COMMAND` would take the key's place, so pull and push in
it as `env -u GIT_SSH_COMMAND git`. Do not read `sigil-workings` any other
way during entry work. The city's sweep reads only committed working
metadata, the close marker, and the tree entry ID of the public Field Notes
to decide when to start a hand.

- `working.toml`: `station`, `thread`, `working`, `stage`, `face`, `tags`,
  and, where the working has a song, its `[song]` table and film record where present.
- `field-notes.closed`: the close of the public Field Notes.
- `entry/`: one Markdown file for each section the operator publishes, named
  as this repository names them, and in this site's own form. `crafting.md`
  is the section the operator's craft calls Morphology, which the entry keeps
  in its source and no surface shows
  ([docs/site.md](site.md#the-morphology-stays-in-the-source)). Where the working
  has a song, `entry/` also holds `song.md`, its words or wordless vocalise
  where supplied, and `song-crafting.md`, the song's making, which is not a
  section of its own: section 5 joins it into `crafting.md`.
  The circle makes the working's `entry/placement.toml` by
  [the craft's placement reference](../craft/skills/archetypal-invocation/references/placement.md#the-file):
  a `line`, claims, and candidates.

Check the placement's shape in the scratch copy by that section of the
craft's reference, which gives its keys, and each claim's by
[the claim rules](site.md#claims). Where the draft holds no file or the
file fails its shape, as a file of `summary`, `concepts`, and `images`
does, use the fallback in step 5 and report it in step 10. A fault in a
string's text goes to step 5 for repair in place.

Run the Field Notes check against the sparse copy, from this repository:

```sh
sh tools/check-field-notes-close.sh "$scratch/draft/$w" || exit 1
```

The check compares the close to the Git blob ID of the public Field
Notes, or verifies a close of `none` with no public section. The
operator's [Field Notes close](../craft/skills/field-notes/SKILL.md#the-record)
can be `none` because observations cannot be forced (their decisions of
December 5 and 6, 2026). An entry goes up once and complete, by their
December 17 decision. If the close is absent or out of date, the entry
waits and the liaison hears what it lacks. Step 9 takes a fresh intake
before merge.

## 3. The face's code: the sealing

This section prepares a sealing. A hand that has its archive goes from
the intake in step 2 to step 4.

A face that is not yet under `faces/` is copied off the watch at a
sealing, which the operator runs on Oreb with `seal`, by
[sitting-steps.md](sitting-steps.md). `seal` asks Babbie which face is
due, copies it off the watch with the sitting script, and sends the
archive to Babbie. The session's part is to name the due face before, and
to take the archive after. Both pass through the sealing's exchange on
Babbie:

```sh
d=/var/lib/device-tasks/sealing
```

Babbie writes in `$d/out`, which the sealing's account reads, and that
account writes in `$d/in`, which Babbie reads and clears. The script, its
steps, and the kit keep the older word, sitting: `tools/sitting.sh`,
`docs/sitting-steps.md`, `face-code-sitting-kit.tar`, and the folder
`sitting-<stamp>` inside an archive.

**The kit.** The kit Oreb runs must be the one packed from `main`. It
holds the sitting script, its test with the test's library, stand-in and
fixtures, and the sitting steps, and no other file: each new kit is an act
on the operator's device, so a change to the site's own tests makes none.
The kit left in `~/face-code/outgoing/` is current when those files are
`main`'s:

```sh
k=$(mktemp -d)
tar -xf ~/face-code/outgoing/face-code-sitting-kit.tar -C "$k"
for f in tools/sitting.sh tools/test/test-sitting.sh tools/test/lib.sh \
  tools/test/stand-in tools/test/fixtures docs/sitting-steps.md; do
  git diff --no-index --stat "$k/$f" "$f"
done
```

A file the old kit lacks makes `git diff` report that it could not access
it, which is a difference too.

Where any differs, pack a new one from `main`'s commit, keeping the old as
`face-code-sitting-kit-previous.tar`, and run its tests from the packed tar:

```sh
mv ~/face-code/outgoing/face-code-sitting-kit.tar ~/face-code/outgoing/face-code-sitting-kit-previous.tar
git archive --format=tar <main's commit> tools/sitting.sh tools/test/test-sitting.sh \
  tools/test/lib.sh tools/test/stand-in tools/test/fixtures docs/sitting-steps.md \
  > ~/face-code/outgoing/face-code-sitting-kit.tar
sha256sum ~/face-code/outgoing/face-code-sitting-kit.tar
t=$(mktemp -d); tar -xf ~/face-code/outgoing/face-code-sitting-kit.tar -C "$t"
sh "$t/tools/test/test-sitting.sh"
```

**The due face.** Name it in the exchange, as the face's name of
section 1:

```sh
cat > "$d/out/due.next" <<'NAME'
<the face's name, as the Wheel names it>
NAME
chmod 640 "$d/out/due.next" && mv "$d/out/due.next" "$d/out/due"
```

The name goes in by a quoted here-document, since a name may hold an
apostrophe. The mode is set because the sealing's account reads the file
through its group, and the rename means `seal` never reads half a name.
`seal` asks Babbie for this name and the face is kept under it, so the
spelling written here is the face's name in the repository. A name is
valid when all of these hold, and Babbie refuses one that is not:

- it has 1 to 64 characters;
- each is a Unicode letter or digit, a space, or one of
  `& ' - . , ! ? ( ) : +`;
- at least one is an ASCII letter or digit, since the kit makes the face's
  file name from those;
- it does not start with `-` or a space, does not end with a space, and
  does not contain `..`.

So "Salt & Void" is valid, and a name with a slash, a line break, or a
tab is not.

**The mail for the operator.** Mail the liaison, with `--notify`, that the
face is due: step B's "A new kit" with the kit's SHA-256 where the kit is
new, then the day's act. The operator puts the face on the watch, turns
Wireless debugging on, and runs `seal` on Oreb. Nothing is pasted and no
sum comes back: `seal` prints the name Babbie gave it, and says whether
the archive arrived whole.

## 4. Keep the face

The hand's charge names the archive in `$d/in`. Set `a` to that exact
path. The twelve hex digits before `.tar` begin its SHA-256. `seal`
has already compared the sum it took on Oreb with the one Babbie took.
Copy the assigned archive to private scratch and confirm the filename's
digest prefix before unpacking it.

```sh
c=$(mktemp -d "$scratch/sealing.XXXXXXXX") || exit 1
name=${a##*/}
cp -- "$a" "$c/$name" || exit 1
sum=$(sha256sum -- "$c/$name") || exit 1
sum=${sum%% *}
prefix=${name%.tar}
prefix=${prefix##*-}
case "$sum" in "$prefix"*) ;; *) exit 1 ;; esac
(cd "$c" && tar -xf "$name") || exit 1
s=$(ls -d "$c"/sitting-*)
```

Set `face` to the casting's face slug and check that it is the one
package in the archive. If a replacement is needed, take the exact
replacement for this casting. Leave other inward archives for their
own charges.

```sh
set -- "$s"/packages/*.apk
test "$#" -eq 1 && test -f "$1" && test "$1" = "$s/packages/$face.apk" || exit 1
```

The checks follow [face-code.md](face-code.md) and its design: the
personal-data check first, then the fast gate, then the check that the
face is the working named, and only then is the face kept. From the
repository's root, with the tools built
(`sh tools/build-tool.sh face-check`, then `face-unpack`):

```sh
target/bin/face-check log "$s" <the face's package>
target/bin/face-check certificates "$s/packages/<face>.apk"
u=target/gate/<face>; mkdir -p "$u"; (cd "$u" && unzip -q "$s/packages/<face>.apk")
target/bin/face-check rough-map "$u"
target/bin/face-check face "$u"
target/bin/face-check unresolved "$u"
target/bin/face-check gap "$u" vendor/wff_web/coverage.json
```

- `log` takes the face's Watch Face Push package, the name the log's
  `first face:` line gives, as `com.pujie.watchfaces.watchfacepush.pujieva`,
  not the file's name. Pujie keeps every face in one or two packages, so a
  new face often shares its package with a face already kept. It writes
  `log.masked.txt`, with the watch's address masked, and names any package
  in the log that is not the face's.
- `certificates` lists the names in the package's signing certificates:
  Pujie's, and nothing of the operator's.
- `face` lists each text the face carries: Pujie writes the name of each
  element there, and none may be personal. It names any source of a
  person's own data (a complication's data, unread counts, and
  notifications) and every complication slot. The body's signals, the
  weather, the wrist's motion, and the watch's sensors are not among them
  ([ADR 0046](adr/0046-a-face-evokes-and-never-asks-the-wearer-to-act.md)).
- `unresolved` names nothing, and `gap` exits 0 with no element, source,
  or font listed.

A flag goes to the liaison by its file and line, never by its text, and
the face waits. The first look draws the face awake and always-on at the
watch's size, and probes its Animations:

```sh
t=$(date -d '<a time today>' +%s)000
cat <<JSON | node tools/frames/render.mjs target/gate/<face> 426 426
{"out":"<scratch>/awake.png","t":$t,"elapsed":4000,"ambient":0,"tz":"<the log's time zone>","h24":0,"locale":"en-US","atd":-1}
{"out":"<scratch>/ambient.png","t":$t,"elapsed":4000,"ambient":1,"tz":"<the log's time zone>","h24":0,"locale":"en-US","atd":-1}
{"out":"<scratch>/probe.json","t":$t,"probe":true}
JSON
```

The gate clears when both frames draw the face and the probe finds every
Animation driven (an empty list where the face moves by Transforms alone,
as Cupel does).

**The face is the working named.** Before anything is kept, check that the
face on the watch was the one the due name names. Read its code where the
gate unzipped it, `target/gate/<face>`, outside the tree git tracks,
against the working's `entry/` in the directory `take-entry.sh` filled
(section 2). Compare each color the draft names with
the colors `watchface.xml` declares and with the images' pixels, each
count it names (segments, marks, hands) with the code, and its motion (a
cadence, a sweep) with the XML's expressions. It is read the way section 6
reads, with the two frames of the first look beside it.

If the code is plainly another face's, keep nothing and commit nothing.
Delete the gate's folder, the copy of the archive, and the archive itself
(`rm -rf "$u" "$c" && rm "$a"`), and leave `$d/out/due` as it is. Tell
the liaison that the face on the watch is not the one named, citing file
and line and never the face's text. The operator then puts the day's face
on the watch and runs `seal` again, and its archive is taken as above.

This check comes before `unpack` because the history is public and cannot
be revised: a face that was never meant to be kept, such as a personal
face that is no Wheel working, must not reach it. `unpack`'s own refusal
of a face already kept stays beside it, for yesterday's face still on the
watch. Section 6 still checks every fact of form, more finely, when the
entry is written.

Then keep the face:

```sh
target/bin/face-unpack unpack "$s/packages/<face>.apk" "$s/log.masked.txt" faces/<face>
node tools/frames/font-names.mjs faces/<face>/face/assets/font/*
```

`unpack` writes the face's tree and manifest and no package: the manifest
records the package's SHA-256, and the package stays in the sitting, outside
the repository, which keeps none
([ADR 0043](adr/0043-the-faces-packages-are-not-published.md)). It refuses a
package of which the Installation page would say something untrue: one that
holds more than a face, declares code or a permission, or bears another
signer than Pujie. Nothing is kept then; tell the liaison, since the page's
design is the operator's.

`unpack` refuses a face whose code is a kept face's, as it is when the
watch still wears yesterday's face: it compares the faces' XML with each
image's name replaced by its content, since Pujie renames a face's images
each time it builds the package. It then keeps nothing and names the face
already kept. Tell the liaison, so that the operator can put the day's face
on the watch and run `seal` again.

Once the face is kept, write the manifest's `[person]` table by hand, as
the other faces' are:

- `name`, the face's, and `thread`, its number on the Thread, as
  `working.toml` gives them;
- `copy = "original"`, for the package the watch held, or `"re-send"`;
- `ambient_transition_ms = -1`;
- `licence_fonts`, one line for each font the face carries, from what
  `font-names.mjs` reads in its name table;
- `licence_pujie`, the same text as the other faces';
- `licence_clear = true`, once each of them is clear.

The site draws a source the watch supplies at `wff_web`'s 0. Only where
the face draws wrongly there does `[person.sample_data]` set a value for
it: a chosen neutral one, never one read from the watch, with a dotted
source's name in quotation marks (`"WEATHER.TEMPERATURE" = 20`), since
TOML reads a bare dot as a nested table. The moon's phase is computed from
the date and takes no sample value.

Then the kept face is checked:

```sh
target/bin/face-check face faces/<face>/face
target/bin/face-unpack check faces/<face> "$s/packages/<face>.apk"
target/bin/face-check gap faces/<face>/face vendor/wff_web/coverage.json
```

The first names nothing personal, the second finds the tree and its
manifest faithful to the package and nothing else in the face's folder, and
the third finds no font the face names without carrying it.
Clear the due name once the face is kept, if it still names this face.
Keep the assigned inward archive through live verification in step 9.
The hand can take it again if the work is interrupted.

## 5. Write the entry

On a branch named for the change, take the following files from the
working's `entry/` into `entries/<face>/`.

Copy the Markdown sections defined in
[the entry schema](site.md#an-entry) under the same filenames. Copy
`song.md` where `[song]` and the lyric are supplied. Join
`song-crafting.md` into `crafting.md` as below, and carry the line and
claims from `entry/placement.toml` into `entry.toml`. Take placement
candidates to step 7.

For a face with a station, check that the station its `working.toml`
names is on the Map and that its line gives the working's ground. For a
face with no station, take the operator's `apart.toml` record described
below.

The [craft's entry standard](../craft/skills/archetypal-invocation/references/site_entry_standard.md)
and [rule for a rendering](../craft/skills/archetypal-invocation/SKILL.md#a-renderings-rule)
govern the Morphology. Check the kept letters, their order, and positions
against the statement and Method page, then work each stated rule again.
Earlier entries keep their reduction and Engine wording. When a later
song needs a mark outside the face's recorded reduction, check both clauses
in the song's Parametric encoding and keep the face's record as received.

If a copied section needs a format correction, use the site's form and
report it in step 10. Copy only the sections the draft supplies.

Where a working's folder supplies a song, it joins the entry by the format
in [docs/site.md](site.md#a-song). The entry's `entry.toml` takes the
`title`, `credit`, `sha256`, and `bytes` of `working.toml`'s `[song]`, in
that order, after `tags`, and none of its `[song.master]`, `[song.cover]`,
or `[song.youtube]`, since the site serves the MP3 and keeps the master,
cover, and YouTube package out of its sources.
The song's making is the Morphology's Sonic Transmutation, and is joined
into `crafting.md` by the entry's routine and not by the draft, since the
face's and the song's makings are written apart and the face's may be
rewritten until the entry is published. The joined `crafting.md` holds:

- the face's paragraph or paragraphs, as the draft's `entry/crafting.md`
  gives them, then the paragraph of `entry/song-crafting.md`, before the
  list;
- the list as `entry/crafting.md` gives it, ending with its last top-level
  item, then the `Sonic Transmutation` item of `entry/song-crafting.md`,
  with the list under it, as the list's last top-level item.

Both are copied word for word, and nothing between them is written or
reworded here. A `song-crafting.md` that is not a paragraph and that one
item, or a `crafting.md` that has no list to set the item after, is a gap
(section 10); the entry waits for it. No check holds the join, since no
surface shows it: read it.

Read the copied prose against the voice reference (`craft/voice/voice.md`),
clause by clause, with its companion (`craft/voice/voice-passages.md`)
beside it. A sentence that fails that reading is left out, or rewritten
without the failure where it also carries the working's own content, and
reported under section 10.

`entry.toml` takes `thread`, `name`, `face`, the day `published`, and
`tags` from `working.toml`, in its order, and `[song]` as above, which
stands last, after every top-level key and claim. From the
placement file that checked out in step 2, take `line` after `name`, and
each `[[claim]]`, whole and in its order, after the top-level keys. Keep the
candidates for step 7.

Read the placement's line, each claim's text, and each candidate against
the voice reference with the rest of the entry. A claim source's `cite` and
`at` stay as the source gives them. Rewrite a string that fails that reading
or the checked form of [site.md](site.md#destination-metadata), keeping its
sense, and report it in step 10. Where the operator sets the face apart
from the Wheel, read the line and claims for a statement that the face
stands at a station, and rewrite and report any such statement.

**Fallback.** Where the draft holds no placement or its file fails its
shape, make the placement here and report it in step 10. This also
carries workings built before the craft placed them.

Give the entry a short `line` in plain text after `name`. It introduces
the working on the welcome. Where the face has a station, distinguish it
from the others there. Then write its claims by
[the craft's placement reference](../craft/skills/archetypal-invocation/references/placement.md#what-a-claim-says),
from what the public draft shows and the sealed face and any song bear out,
with the terms the glossary holds and the lenses `site/lenses.toml` holds.
What they lack is a candidate, kept for step 7. Give the line and the claims
the same reading as a carried placement.

For a song, read the recording-derived *Lineage and voice* in
`entry/song-crafting.md` and the public credit carried by `working.toml`.
Where the finished keeper's genre is clear from those sources, give
`[song]` a `style` of two to four words after `title`. Keep the existing
credit. When the evidence leaves the genre unsettled, omit `style` and
report the gap in step 10. The generation style stays in the working's
private record.

A word of a tag shown otherwise than written gains its line in
`site/tags.toml`.
For a face with a station, update the Wheel in this order in the same
change.

1. Place the face's name in its station's `faces` in `site/wheel/` by
   casting order: after the faces of earlier castings, and before any face
   of a later casting already listed. A station's first face makes the
   list, as `faces = ["first"]`, and a second face, cast there later,
   makes it `faces = ["first", "second"]`.
2. Place its prayer's line in `wheel/manifest` where the Wheel's order puts
   it, as [site.md](site.md#an-entry) gives the commands: a station's first
   face after the lines of every station before it, and a later casting
   after the lines of its station's earlier castings; either goes before
   the lines of the faces with no station, which stand last.

Keep all historical names in the station list when the first sequence is
active. Present occupancy is derived from the permanent Thread number, not
from deleting old faces. A new working keeps its own number, beginning at
#31 for the next sequence; never reuse an earlier number. For #31, bring the
last sentence of the archive introduction back to the liaison for approval
before it becomes stale. [ADR 0051](adr/0051-the-first-sequence-keeps-its-places-while-stations-open.md)
records the distinction.

At a return, the line numbers of the prayers after the one placed move by
one. Nothing reads those numbers but Prayer Wheel's own log.

A new face has a station unless the operator says otherwise. Should the
operator ever say that a new face is of the Wheel with no station yet, add its
record at the end of `site/wheel/apart.toml` in place of a station's `faces`
([site.md](site.md#a-face-with-no-station)), with its `cast_at`, `line`,
`text`, and `note` in the operator's words, and its prayer's line at the
end of the manifest. That is done at the operator's word alone: the
routine never puts a face there by its own judgment.

Run `target/bin/site check` once the face and its prayer are placed. It
checks that the Wheel's records, the entry, and the manifest agree.

### The song's audio

This routine uploads nothing to YouTube. Once an entry is live, a separate
job reads the live site and uploads its song. [docs/song-release.md](song-release.md)
gives that job's operation, grant, and recovery.

The audio of a song is in no repository. The keepers' store holds it on
Babbie, outside every checkout: each song's master, the WAV of its chosen
clip, and the MP3 made from it, each named by the SHA-256 of its own
bytes. The MP3 is the site's, and its hash is the `sha256` of the
working's `[song]`:

```sh
song=~/.local/share/sigil-songs/<sha256>.mp3
```

The routine reads that one file and no other there. Where `working.toml`
has `[song]` and the store holds no file of that name, the entry waits,
and the liaison hears that the audio is lacking, with the hash.

Prove the file against the table, and read what it shows:

```sh
target/bin/site song "$song"
ffprobe -v error -show_entries format=duration -of default=nw=1:nk=1 "$song"
grep -c '^\[' entries/<face>/song.md
```

- `site song` accepts the file as [docs/site.md](site.md#what-site-check-and-the-commands-prove)
  gives, and the `sha256` and `bytes` it prints are the table's own. A
  difference is not mended here: the entry waits, and the liaison hears
  which differs.
- The duration is read without an error and is above zero. Give it in the
  patch description. On a host without `ffprobe` on PATH, run it through
  the pinned media tools.

  ```sh
  pin=$(cat tools/song-release/ffmpeg-pin)
  nix shell "github:NixOS/nixpkgs/$pin#ffmpeg-headless" --command \
    ffprobe -v error -show_entries format=duration -of default=nw=1:nk=1 "$song"
  ```
- The lyric holds no tag, which is a line that begins with a square
  bracket, as `[Verse]`: a direction for the singing and no word of it. The
  last command prints 0 (it also exits 1, as `grep` does with no match).
  This applies to vowel lines too. An earlier song with no `song.md`
  has nothing to count; skip the last command in that case.

Of the song, the routine checks what the file itself shows, its duration
and its size, and that the lyric holds no tag. The check of form against
the face's code stays the face's.

The audio stays out of the repository and is served at the site's own
address, `/audio/<sha256>.mp3`. This is the operator's decision of
2 December 2026, with its reason (that WeForge hosts a song itself, with
no new service, and no other provider's account, bill, or host), recorded
with its date in
[ADR 0011](adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md).
It sets the order: the file is placed before the entry is published, and
`site publish` refuses to publish an entry whose song the live site does
not serve with the entry's size.

**Placing.** The way is weforge-infra's: its `bin/place-song`, run from a
checkout of that repository on Babbie, and its `docs/operations.md`,
section "A site's audio", which gives the placing, its key, its lines, and
its bounds. Run it on the file `song`:

```sh
(cd ~/src/weforge-infra && bin/place-song "$song")
```

It ends in one of its lines. `done:` and `unchanged:` leave the song
placed. `refused:` and `failed:` leave it not placed: the entry waits, and
the line is passed on to the Mayor, the session that coordinates the
city's work, and
the liaison hears what it lacks. A `warning:` line, which a placing prints after
`done:` or `unchanged:` once the store is at or past eight tenths of
either of its bounds, is passed on to the Mayor as a refusal would be: the
warning has no check of its own, so the Mayor hears it from here. A
warning does not stop the entry.

Place the file once the patch has passed its review and is merged, and
just before publishing (section 9), not as the draft is taken: the draft
may be revised until then, a revised song is a new address, and only
weforge-infra's written procedure takes a placed song out. The placing
does not prove the song served: `target/bin/site song --served
<face>` fetches it whole from the live site and compares its
hash and size with the entry's, and `site publish` asks for it again.

To hear a draft's song before it is placed, `site preview --audio
~/.local/share/sigil-songs` serves the store's files at the audio path
([docs/site.md](site.md#the-preview)); the store holds the file by the
same name.

## 6. Check every fact of form against the code

A fact of form is anything the entry says the face looks like or does: a
color, a count of segments or marks, a cadence, a font, a position, an
offset, what the always-on look keeps. Each is checked in
`crafting.md`, `reflections.md`, and any other section that states one.
Check the placement's line and claims the same way, and each `figures` claim
marked `form = true` against the face or the recording.

The face's code is two things. `faces/<face>/face/watchface.xml` holds the
drawn shapes, the text, the motion, and the always-on Variants; read the
cadence from its expressions (Cupel's `[SECOND] % 15.0`), a font from its
`Font family`, and a position from its groups' `x`, `y`, `width`, and
`height` on the 426-pixel screen. Pujie also bakes much of a dial into
images under `assets/drawable/`: there, a color is read from the image's
pixels and a count from its marks, by sampling the image with a short
script and by looking at it at full size beside the first look.

Where the draft and the code differ, write the account to the code
and keep the difference for the gaps' mail (step 10). Leave out a
figure marked `form = true` that neither the code nor the recording bears
out, and report it in the same mail. For Cupel every fact held.

## 7. The glossary pass

Find the first use of each glossary term in the published account.

Run the glossary pass on the entry, now that its facts of form stand: it
finds the terms of art the entry uses and the render leaves bare, defines
them, and confirms from the rendered entry what now links. The craft keeps
it at
[craft/glossary/glossary-pass/SKILL.md](../craft/glossary/glossary-pass/SKILL.md)
([site.md](site.md#the-glossary-pass)). The gathering and the
research may begin as soon as the draft is taken from the working's
folder. The entry goes up when it is finished, with
every term that is read by then; a term still unread follows as a quick
revision, and the closing mail names it. The pass's report goes into the
patch's description and into that mail.

The pass also reads each `takes` claim of the entry against the terms it
names, by
[the `takes` claims](../craft/glossary/glossary-pass/SKILL.md#the-takes-claims).
Such a claim enters `entry.toml` once it has passed that reading. One still
unread stays out and follows as a quick revision, named in the closing mail.
A sentence the reader refuses is cut, or moves to an `extends` claim.

After the pass, take up the candidates from step 5. Apply the
[glossary ignore](../site/glossary.ignore) to the `concept` candidates. A
candidate is resolved when the files now hold what it asked for: the term,
the lens, or the member's own term. Attach a resolved candidate where the
pass can say which claim it was meant for and that claim stays valid with
it. Check the changed claim again by [the claim rules](site.md#claims), with
a `takes` claim's lenses against its new term after a split, and have a
`takes` claim whose terms changed read again. Where the pass cannot say,
leave the claims as they are: the candidate waits for the population's
Attach step, and no routine guesses.

Record each candidate that waits, unresolved or unattached, once, as a
`[[gap]]` in `site/concept-gaps.toml` with its `kind`, the entry's `path`,
`/entries/<face>/`, and its `candidate`, by the
[gap format](site.md#operations-gaps-and-notices). One that an earlier
intake queued stands as it is, since the check refuses a gap written twice,
and the gap of a candidate now attached is removed. Carry the entry through
publication while a gap waits.

## 8. Check, look, and patch

```sh
target/bin/site check
bin/check
```

Use `bin/check --compare-renders` for a change that affects rendering.

When the [served-font check](site.md#what-a-face-is-served-as) stops, it
names the text whose strings the render could not determine. For a date
or time source with a known range, add its values to `known` in
`tools/site/src/served.rs` as wff_web gives them. The module lists the expressions and templates it
understands. Resolve the refusal and rerun the checks before publishing.

The check also proves that [the Installation page](site.md#the-installation-page)
can state the new face truly: what its package declares, as `unpack`
recorded it in the face's manifest, and what its code reads. Where it refuses the face, that section says what each refusal asks.
The page lists the face from the entry alone, with no step of its own.

In the preview, check that Formulation's opening block quote supplies the
Statement of intent. If the draft opens otherwise, report the gap in step
10 and leave the page without a statement. Read the entry wide and narrow,
in light and dark, with its tags' pages. For a face with a station, read its station's turn on its
domain's page. For a face with no station, read its record in the Wheel's
section for those faces and follow the entry's head link back there
([site.md](site.md#a-face-with-no-station)). Where its station holds a
chord, read the chord on the entry's page and on the pages of its station's
other faces: every face of the station there, in casting order, at one size,
and the page's own face no link. Commit, push the branch, and open the
patch (the radicle skill).

## 9. Merge and publish

Take a fresh sparse intake immediately before the merge. Verify the
Field Notes close and the finished entry as in step 2. Run the entry check on
the fresh intake and compare its `working.toml` to the reviewed intake; a
changed record or failed check holds the merge.
If a gate is due, tell the liaison and hold the merge. Set `entry` to
the entry's directory in this repository. Check the patch's Field Notes
against the closed intake before merging its head.

```sh
sh tools/take-entry.sh "$casting" "$scratch/fresh" || exit 1
sh tools/build-tool.sh song-map || exit 1
target/bin/song-map entry-check "$scratch/fresh" "$casting" "$(git -C "$scratch/fresh" rev-parse HEAD)" || exit 1
cmp "$scratch/draft/$w/working.toml" "$scratch/fresh/$w/working.toml" || exit 1
git -C "$scratch/draft" ls-tree HEAD -- "$w/release" > "$scratch/release-before" || exit 1
git -C "$scratch/fresh" ls-tree HEAD -- "$w/release" > "$scratch/release-after" || exit 1
cmp "$scratch/release-before" "$scratch/release-after" || exit 1
git diff --quiet HEAD -- "$entry/field-notes.md" || exit 1
git diff --cached --quiet HEAD -- "$entry/field-notes.md" || exit 1
if test -f "$entry/field-notes.md"; then
    git cat-file -e "HEAD:$entry/field-notes.md" || exit 1
fi
sh tools/check-field-notes-close.sh "$scratch/draft/$w" "$entry" || exit 1
```

The draft taken again gives the placement that goes live. A newer placement file that keeps its shape replaces what
the earlier intake or the fallback gave. Carry it through steps 5 to 8,
with a new reading of any `takes` claim whose text or terms changed.

If publishing the first sequence, follow its [publication procedure](superpowers/plans/2026-12-30-first-sequence-archive-plan.md),
including the real-data and live before-and-after comparisons. The machinery
can merge without its introduction; the introduction and approved editorial
changes go together in the later content patch.

Merge the patch into `main`, then publish from a clean checkout of the
seed's canonical `main` ([site.md](site.md#publishing)). Where the entry
has a song, place it between the two
([The song's audio](#the-songs-audio)): `site publish` stops at a song the
live site does not serve. The entry is live when
`https://escapewheel.org/entries/<face>/` serves it; mail the
liaison with notification that it is live, giving its address and the glossary pass's report,
naming any term still unread (step 7). For a casting, the notice also names
[the insights pass](insights.md) as due. A fix found afterward is a new
patch, merged and published the same way. Once the live notice is sent,
remove the exact inward archive taken for the entry and its scratch copy.

Where the change touched the sitting's files, pack the new kit from `main`
(step 3) and give its SHA-256 to the liaison.

Before retiring the draft, get the liaison's confirmation that the
circle is closed. While a circle is open, keep the draft as it stands.
Before retiring the draft, compare the reviewed intake with the entry
in canonical `main`, accounting for the transformations in steps 5 to 8.
Check that the live entry matches that source's rendered entry. Verify
the source-only files in canonical `main` and the placement, face, and
song against what the live entry serves.

From the root of the same sparse clone, with `w` as in step 2, check
the intake again. If the record or its commit is unavailable, retake
the draft and compare it with the live entry first.

```sh
taken=$(cat ../intake.commit) || exit 1
git rev-parse --verify "${taken}^{commit}" >/dev/null || exit 1
env -u GIT_SSH_COMMAND git pull --ff-only || exit 1
git diff --quiet "$taken" HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry" || exit 1
git diff --quiet HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry" || exit 1
git diff --cached --quiet HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry" || exit 1
```

If a check stops, repeat step 2 on the new state and compare the files
with canonical `main` before selecting anything. If the placement has
been amended since intake, carry it as a revision that enriches the
entry and corrects nothing before retiring the draft.

Once verified, retire every reviewed path taken from `$w/entry/`.
Name each path in `git rm`, such as `git rm -- "$w/entry/function.md"`
for Function. Include `song-crafting.md` when its text was joined into
the Morphology, and `placement.toml` when its data or fallback has been
verified in the live entry and each of its candidates is attached, queued as
a gap, or ignored by the glossary's list. Keep the draft files outside the
reviewed intake and those the entry did not take.

At the first retirement alone, record the published stage and address.
The address goes first so it stays above any table.

    sed -i 's/^stage = .*/stage = "published"/' "$w/working.toml"
    { printf 'entry = "https://escapewheel.org/entries/<face>/"\n'; cat "$w/working.toml"; } > "$w/working.toml.new"
    mv "$w/working.toml.new" "$w/working.toml"
    git add "$w/working.toml"
    git diff --cached --name-status

Check the staged list against the reviewed intake, commit the retirement,
and `env -u GIT_SSH_COMMAND git push`. A rejected push calls for a fresh
intake and comparison. Confirm in a fresh sparse checkout that only the
selected paths were retired and that the stage and entry address stand. Keep
the Field Notes close beside the working's metadata. Retire the scratch
copies after these checks. Retirement is this routine's only write in
`sigil-workings`.

## 10. The gaps

Where the draft did not give what the site needs (a section missing or
unfinished, a file not in the site's form, a fact of form the code
contradicts, a tag outside the ranges, a section that fails its reading
against the voice reference,
a `song-crafting.md` or a `crafting.md` that the join of section 5 cannot
take, a lyric that holds a tag, a Formulation that does not open
with the statement of intent as a block quote, a later casting's draft that
calls itself a revision, correction, fix, or update of an earlier face of
its station), mail the liaison with notification and list each gap.
Hold publication where a gate remains unmet. For a documented fallback,
report what the site took so it can be carried back into the skills that
write the folder.

For the placement, report a draft that held no placement, a file
that failed its shape and the fallback that stood for it, a string
rewritten, a term or a lens renamed or left out, a `takes` claim held for
its reading, cut, or moved to `extends`, a candidate deferred or recorded as
a gap, and a figure rewritten or left out. Include a song genre the keeper's
handoff could not establish.
Describe the missing evidence in public terms.

## A working that answers a face

A working whose `working.toml` holds `answers` is a song cast for a closed
face ([site.md](site.md#a-working-that-answers-a-face)). It has no sealing:
its routine starts on the wear's close and the operator's close of its Field
Notes, which is their word to publish
([ADR 0047](adr/0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md)).
Steps 1, 3, 4, and 6 do not apply. The others run as they are, except:

- **Steps 2 and 9.** The entry also waits without `wear_closed` in
  `working.toml`, since no sealing closes this wear. The draft's sections
  are `song.md`, `song-crafting.md`, `field-notes.md` where there is one,
  and `placement.toml`.
- **Step 5.** The entry is `entries/<name>/`, and its `thread` is the one
  `working.toml` holds. `answers` is the directory under `faces/` of the
  face `working.toml` names, and `name` is the `title` of `[song]`.
  `crafting.md` is `entry/song-crafting.md` alone, copied whole, and a fact
  it states is read against the recording. Nothing changes in
  `site/wheel/`, `wheel/manifest`, or the answered entry.
- **Steps 7 to 9.** The gap's `path` and the address are
  `/entries/<name>/`. Check that the answered entry's page shows as it
  did. There is no archive to remove.

## Correcting a published entry

The site keeps published entries true under
[ADR 0036](adr/0036-published-entries-are-revised-under-change-warrant.md).

- **An approved change carries the warrant.** The change says why it revises
  the entry. Its warrant covers the published sections it reaches,
  including changes for voice, and `site/wheel/apart.toml` where it applies.
- **An observation of a wear is guarded.** What the operator saw, felt, or
  did in a wear changes only to match the raw record, or at the operator's
  word. A session's new reading cannot change what was observed.
- **A second reader reads it before it lands:** a reader other than the
  session that wrote it, with the published text beside the new and the
  voice reference at hand.
- **A place is named, and its number left to the page.** The text names a
  station or a pass. The page gives the numbers, which move with
  the Map.
- **The entry alone is edited.** The change edits `entries/<face>/`,
  the Wheel's sources where the correction is of a station's faces, and
  the insights that name its face. It edits nothing in
  `sigil-workings`: a working's drafts are not the published text, and
  are not brought level with it.
- **The insights are read again.** Each record that names the face is
  read again, and reworded or set aside in the same change
  ([insights.md](insights.md#after-a-change-to-an-entry)).
- **`corrected` is set** in the entry's `entry.toml` to the day the
  correction goes live, which moves its feed item's `<updated>`
  ([site.md](site.md#the-two-orders)). Where the change reaches `main` on a
  later day than planned, the day is moved with it. Its ID and its published
  time stay as they were. Enriched metadata and a change of layout alone set
  no `corrected`.
- **The links are listed.** Run `sh tools/glossary-links.sh diff`
  ([site.md](site.md#the-commands)) and list in the patch's description
  each term link the correction made or unmade.
- **A sealed term is read again.** A change to the definition or a claim of
  a sealed glossary term is read again by the glossary pass
  ([site.md](site.md#the-glossary-pass)) before it is sealed again.
- **A `takes` claim is read again.** A change to a published `takes` claim's
  `text` or `terms` is read by the glossary pass before it lands.
- **A face that leaves a station takes others with it.** Where a face
  leaves a station, each entry whose feed item named it in its chord's line
  takes `corrected` too, since its item changes with it.
- **The feed is compared before it is published.** Where a correction changes a
  station's faces, compare the rendered `feed.xml` with the live one: each item
  keeps its `<id>` and `<published>`, and only the items meant to take the day
  have a new `<updated>`. Any other difference in those fields stops the
  publication: tell the liaison what differs.

Then check, patch, merge, and publish as steps 8 and 9 give them.
