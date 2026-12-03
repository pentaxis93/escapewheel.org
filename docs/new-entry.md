# A new entry, from one mail to the site

Each of the Wheel's workings that the operator completes gets an entry on
escapewheel.org: its face, drawn live from its kept code, and the notes of
the working. This page is the routine a session follows to carry one entry
from the liaison's mail to the published site. Nothing in it is designed
anew for each entry: the working's folder in
`sigil-workings`, the operator's private workshop, gives the entry's text
and tags in the site's form, the watch gives the face's code, and the session
joins the two, checks them against each other, and publishes the result.

The operator's hands come in once: at the sealing, when they run `seal` on
Oreb, which copies the face's code off the watch and sends it to Babbie.
The sealing is also their word to publish. Once its archive is taken and
the face kept, and the working's entry is finished in its folder, the session publishes the entry, with no preview, and a fix found
afterward is made as a quick revision. This is the operator's decision of
27 November 2026: the preview was needed while the site was unpublished
and its form, content, and style were unsettled, and these are now
established. Everything else is the session's.

[site.md](site.md) is the reference for what an entry is; this page is the
order of work. No 6 Cupel was the first entry carried this way.

## What holds for every entry

- **The wear first.** An entry goes up only after its working's 24-hour
  wear has closed. The working's folder records the close: `wear_closed`
  in its `working.toml`.
- **The sealing is the word.** An entry goes up once its face is kept
  from the operator's sealing and its entry is finished: `wear_closed` is
  set, `entry/` holds its sections, `field-notes.md` among them, and no
  placeholder is anywhere in it. An unfinished entry waits, and the
  liaison hears what it lacks.
- **The history is public.** What is committed stays in the repository's
  history, so a private detail cannot be revised away after publishing.
  The Field notes come only from `entry/field-notes.md`, and the
  personal-data check runs on every face.
- **The code settles form.** Every fact of form in the entry (a color, a
  count, a cadence, a font, a position, what the always-on look keeps) is
  checked against the face's kept code before the entry is published.
- **Only `entry/` is read.** An entry's text comes from the files in the
  working's `entry/`, and its tags from its `working.toml`. Everything
  else in the folder is private: its notes and its private field notes
  hold people and places that do not go public. The session never has
  them, and nothing of them is copied into an entry. This is the
  operator's constraint.
- **Field notes are the observations.** They read as an anthropologist's
  notes: what was seen, felt, and done, with no line about the notes
  themselves. No sentence says whether an observation is contemporaneous
  or retrospective; where the time of an observation matters, the prose
  carries it, as Cupel's "going in" does. This is the operator's decision
  of 27 November 2026: the marking was meant for the first few notes,
  which were made retrospectively; repeated on every paragraph, it ruins
  the notes. They record the operator's impressions and the events of the
  wear, and never claim a cause or judge whether the working was helped
  or hindered, since there is no data for that. This is the operator's
  decision of 30 November 2026, made on reading Unison's entry.
- **Reflections are the shift in the craft.** A Reflection names a real
  change in the craft from the workings before it (material, motion,
  polarity, layout, or the craft's own habits, as Meniscus caught a house
  style hardening and Nadir dissolved it) and reads it as the archetypal
  movement that asked for it; continuity carried forward is movement too.
  It does not describe the face alone, which is Morphology's place, nor
  the wear, which is the Field notes'. A Reflection with no real shift to
  name is left out rather than forced, and a formula repeated across
  entries is the decay to avoid (Athanor's and Thermal's "breaking the
  dark-dial gravity of earlier Pass 1 faces"). This is the operator's
  decision of 30 November 2026. Their reason: the early Reflections,
  Panthera to Nadir, did exactly this and added what no other section
  does, the transitions that make the Wheel one flowing movement; from
  Cupel on, the section decayed into design commentary.
- **An entry holds its own working.** What every working shares is
  stated once, on the method page
  ([site/copy/method.md](../site/copy/method.md), "The rule"): the
  verbless statement, Spare's opening formula, the Wheel's verblessness,
  and the state named without negative or avoidant framing. No section
  of an entry restates it, whether Formulation, Morphology, or any
  other; each holds only what is unique to its working, such as Datum
  Zero's physics of ground, Tide Basin's three registers, or Cupel's
  polarity of essence and dross. This is the operator's decision of
  27 November 2026: the shared method belongs where the method is taught.
- **Every term is defined.** Every term of art the entry uses is defined
  in the glossary, sourced in its own lineage and read by a second reader,
  or reported (step 7).
- **The site's English.** American spelling and the serial comma, as the
  rest of the site; the tags by the vocabulary's ranges
  ([site.md](site.md#an-entry)).
- **`sigil-workings` stays private.** Public text (this repository's
  pages, a commit, a patch, a bead, a mail) names the repository and a
  file's name or path, and nothing of what a file holds.

## 1. The mail

The liaison's mail names the station as the Wheel names it, and its
number, the station's `seq` in `site/wheel/`. Where the station already
holds a face, the mail says that this is a later casting there, and which.
The face's name is `face` in the working's `working.toml` (section 2), and
its directory is that name in kebab case: Cupel is `faces/cupel/` and
`entries/6-cupel/`.

The working's folder in `sigil-workings` is named by the station's number
and name, as `<number>-<name>`. A later casting's folder ends in its
casting's number as well, as `<number>-<name>-2` for the second face cast
at a station, and that whole name is the folder's name wherever this
routine writes `<number>-<name>`. The entry's directory is still
`entries/<number>-<face>/`, since a face bears its station's number and no
mark of its casting.

## 2. Read the working's folder

A working's folder holds private notes beside its entry, and this routine
does not see them. Take the two things it needs, and nothing else, into the
session's scratch space, outside this repository:

    sh tools/take-entry.sh <number>-<name> <an empty scratch directory>

The tool makes a clone that holds no file's content and checks out two
paths of the working alone, so no private file is ever on this session's
disk. Do not read `sigil-workings` any other way: not its checkout on
Babbie, and not its repository on GitHub.

- `working.toml`: `number`, `working`, `stage`, `face`, `tags`, and
  `wear_closed`.
- `entry/`: one Markdown file for each section the operator publishes, named
  as this repository names them, and in this site's own form. `crafting.md`
  is the section the operator's craft calls Morphology.

Without `wear_closed`, or without `entry/field-notes.md`, the entry waits;
tell the liaison which is missing. The operator may still be revising the
draft: take it again, into a new empty directory, before publishing, and
take any change.

## 3. The face's code: the sealing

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

The archive arrives as `$d/in/sealing-<stamp>-<12 hex>.tar`, where the
twelve hex digits begin its SHA-256. `seal` has already compared the sum
it took on Oreb with the one Babbie took, so no sum is mailed. Copy the
archive out of the exchange and unpack the copy:

```sh
c=$(mktemp -d)
a=$(ls -t "$d"/in/sealing-*.tar | head -n 1)
cp "$a" "$c/" && (cd "$c" && tar -xf "${a##*/}")
s=$(ls -d "$c"/sitting-*)
```

With more than one archive waiting this takes the newest; say so to the
liaison. The folder inside is still `sitting-<stamp>`, and `s` names it.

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
  person's own data, and every complication slot.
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

`unpack` refuses a face whose code is a kept face's, as it is when the
watch still wears yesterday's face: it compares the faces' XML with each
image's name replaced by its content, since Pujie renames a face's images
each time it builds the package. It then keeps nothing and names the face
already kept. Tell the liaison, so that the operator can put the day's face
on the watch and run `seal` again.

Once the face is kept, write the manifest's `[person]` table by hand, as
the other faces' are:

- `name`, the face's, and `number`, its station's, as the Wheel gives
  them;
- `copy = "original"`, for the package the watch held, or `"re-send"`;
- `ambient_transition_ms = -1`;
- `licence_fonts`, one line for each font the face carries, from what
  `font-names.mjs` reads in its name table;
- `licence_pujie`, the same text as the other faces';
- `licence_clear = true`, once each of them is clear.

Then the kept face is checked:

```sh
target/bin/face-check face faces/<face>/face
target/bin/face-unpack check faces/<face>
target/bin/face-check gap faces/<face>/face vendor/wff_web/coverage.json
```

The first names nothing personal, the second finds the tree faithful to its
package, and the third finds no font the face names without carrying it.
When all three pass, clear the exchange, so that no face is due and the
archive taken no longer waits, and delete the copy:

```sh
rm "$d/out/due" "$a"
rm -rf "$c"
```

Add the face to the table of kept faces in [face-code.md](face-code.md),
and its font to that page's open edges.

## 5. Write the entry

On a branch named for the change, copy the draft: each file of the
working's `entry/` to the file of the same name in `entries/<n>-<face>/`.

| The draft's file | The entry's file |
|---|---|
| none | none: `site/wheel/` gives the head; check that the station's `line` there is the one the liaison's mail names |
| `entry/function.md` | `function.md` |
| `entry/synthesis.md` | `synthesis.md` |
| `entry/formulation.md` | `formulation.md` |
| `entry/crafting.md` | `crafting.md` |
| `entry/reflections.md` | `reflections.md` |
| `entry/field-notes.md` | `field-notes.md` |

The draft is written in this site's own form, so the copy converts
nothing: the Formulation opens with the statement of intent as a block
quote (`> …`), and `crafting.md` is the name's line as a paragraph, then a
list whose groups are named "Symbolic Reduction" and "Horological
Transmutation" and, where the draft has a song, "Sonic Transmutation".
Where a file is not in that form, put it in the form the other entries keep,
and report it under section 10. A file the draft does not hold has no file
here.

Where a working's folder supplies a song, it joins the entry by the format
in [docs/site.md](site.md#a-song), its making as the Morphology's Sonic
Transmutation, and is placed before the entry is published; how the folder
carries it is set with the craft's rule for a song, when that rule is
written.

Two things are still checked, both from
[what holds for every entry](#what-holds-for-every-entry). In the Field
notes, a sentence or a word that marks an observation contemporaneous or
retrospective is left out ("I recalled" becomes "I felt"). In any section,
a sentence that restates the method page's rule is left out, or rewritten
without the restatement where it also carries the working's own content
(Cupel's Statement of intent keeps "Separatio" and loses "a verbless noun
phrase: zero copula, zero infinitive, pure present-state"). Either is
reported under section 10.

`entry.toml` takes `number`, `name`, `face`, the day `published`, and
`tags` from `working.toml`, in its order. A word of a tag shown otherwise
than written gains its line in `site/tags.toml`. Then, in the same change
and in this order, the face joins its station and the Escape Wheel:

1. Place the face's name in its station's `faces` in `site/wheel/` by
   casting order: after the faces of earlier castings, and before any face
   of a later casting already listed. A station's first face makes the
   list, as `faces = ["cupel"]`, and Perfusion, cast at Vyāna after
   Unison, makes it `faces = ["unison", "perfusion"]`.
2. Place its prayer's line in `wheel/manifest` where the Wheel's order puts
   it, as [site.md](site.md#an-entry) gives the commands: a station's first
   face at the end, and a later casting after the lines of its station's
   earlier castings, not at the end.
3. Run `target/bin/site check`, which refuses a list, an entry, or a
   manifest that do not agree.

At a return, the line numbers of the prayers after the one placed move by
one. Nothing reads those numbers but Prayer Wheel's own log.

## 6. Check every fact of form against the code

A fact of form is anything the entry says the face looks like or does: a
color, a count of segments or marks, a cadence, a font, a position, an
offset, what the always-on look keeps. Each is checked in
`crafting.md`, `reflections.md`, and any other section that states one.

The face's code is two things. `faces/<face>/face/watchface.xml` holds the
drawn shapes, the text, the motion, and the always-on Variants; read the
cadence from its expressions (Cupel's `[SECOND] % 15.0`), a font from its
`Font family`, and a position from its groups' `x`, `y`, `width`, and
`height` on the 426-pixel screen. Pujie also bakes much of a dial into
images under `assets/drawable/`: there, a color is read from the image's
pixels and a count from its marks, by sampling the image with a short
script and by looking at it at full size beside the first look.

Where the draft and the code differ, the code is the face: write the
entry to the code, and keep the difference for the gaps' mail (step 10).
For Cupel every fact held.

## 7. The glossary pass

Run [the glossary-pass skill](../skills/glossary-pass/SKILL.md) on the
entry, now that its facts of form stand: find the terms of art the entry
uses and the render leaves bare, source each in its own lineage, have a
second reader check each definition against its source, seal what passes,
and confirm from the rendered entry what now links. The gathering and the
research may begin as soon as the draft is taken from the working's
folder, in the wait for the sealing. The entry goes up at the sealing with
every term that is read by then; a term still unread follows as a quick
revision, and the closing mail names it. The pass's report goes into the
patch's description and into that mail.

## 8. Check, look, and patch

```sh
target/bin/site check
bin/check
```

The render serves each face's fonts cut to the strings its texts can set
(see [docs/site.md](site.md#what-a-face-is-served-as)). Where it cannot
know every string a text in a font the face carries can show, it stops and
names the text: a data source whose values it does not know, such as
`[STEP_COUNT]`, or one the face's sample data sets; a template format
other than `%s` and `%d`, or a pattern wff_web reads as an expression or a
string's name; a text in a time, a clock or a complication; a face with a
`Localization`. For a data source, teach the render its values in `values`
in `tools/site/src/served.rs`, as wff_web gives them; for anything else,
the module's head says what it holds. Then run the checks again; the face
is not published with a font that might lack a letter.

The check also proves that [the Installation page](site.md#the-installation-page)
can state the new face truly: what its package declares and what its code
reads. Where it refuses the face, that section says what each refusal asks.
The page lists the face from the entry alone, with no step of its own.

Read the entry once more against the rules of
[what holds for every entry](#what-holds-for-every-entry): no line in the
Field notes about the notes themselves, and none that claims a cause or
judges whether the working was helped or hindered; Reflections that name
a shift from the published entries before them, read whole, with no
design commentary and no earlier entry's formula; nothing of the
method page's rule restated in any section; and the Formulation opening with
the statement of intent as a block quote, since the entry's head sets that
quote and rests on it. A draft whose Formulation opens otherwise is reported
among [the gaps](#10-the-gaps), and the entry is not held back for it: the
head has no statement, as the site renders it, and no words of the draft are
made into one. Look at the rendered entry yourself, as a reader meets it:
shoot the review pack ([site.md](site.md#the-preview)) and read the entry's stills, wide and
narrow, light and dark, with its station's turn on its domain's page and
its tags' pages. Where its station holds a chord, read the chord on the
entry's page and on the pages of its station's other faces: every face of
the station there, in casting order, at one size, and the page's own face
no link. Commit, push the branch, and open the patch (the radicle skill).

## 9. Merge and publish

Merge the patch into `main`, then publish from a clean checkout of the
seed's canonical `main` ([site.md](site.md#publishing)). The entry is live
when `https://escapewheel.org/entries/<n>-<face>/` serves it; mail the
liaison that it is live, with its address and the glossary pass's report,
naming any term still unread (step 7). A fix found afterward is a new
patch, merged and published the same way.

Until the entry has `library`, the Installation page says "Not linked yet"
of the face's page in the public library, and the entry links none. The
address is the operator's to give, once the face is listed there; it goes
into `entry.toml` in a patch of its own.

Where the change touched the sitting's files, pack the new kit from `main`
(step 3) and mail its SHA-256 with the next sealing's mail.

Once the entry is live, retire its draft, so that this site holds the one
copy. In the scratch directory `take-entry.sh` filled, which holds those
two paths and no other:

    w=workings/<number>-<name>
    git pull --ff-only
    git rm -r -q "$w/entry"
    sed -i 's/^stage = .*/stage = "published"/' "$w/working.toml"
    printf 'entry = "https://escapewheel.org/entries/<n>-<face>/"\n' >> "$w/working.toml"
    git add "$w/working.toml"
    git commit -m "Retire a published entry's draft; the site holds it"
    git push

Then delete that scratch directory. This is the only thing a session of
this routine writes in `sigil-workings`.

## 10. The gaps

Where the draft did not give what the site needs (a section missing or
unfinished, a file not in the site's form, a fact of form the code
contradicts, a tag outside the ranges, a timing line in the Field notes,
a claim of cause or a judgment of help or hindrance in the Field notes,
Reflections that name no shift from the entries before them, or repeat one,
the method's rule restated in any section, a Formulation that does not open
with the statement of intent as a block quote, a later casting's draft that
calls itself a revision, correction, fix, or update of an earlier face of
its station), mail the liaison once, listing
each gap with what the site took instead, so that it is carried back into
the skills that write the folder.
