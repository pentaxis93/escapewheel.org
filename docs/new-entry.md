# A new entry, from one mail to the site

Each of the Wheel's workings that the operator completes gets an entry on
escapewheel.org: its face, drawn live from its kept code, and the notes of
the working. This page is the routine a session follows to carry one entry
from the liaison's mail to the published site. Nothing in it is designed
anew for each entry: the operator's own record gives the entry's text and
tags in the site's form, the watch gives the face's code, and the session
joins the two, checks them against each other, and shows the result.

The operator's hands come in twice: at the sitting, which copies the face's
code off the watch, and at the word to publish, after a preview. Everything
else is the session's.

[site.md](site.md) is the reference for what an entry is; this page is the
order of work. No 6 Cupel was the first entry carried this way.

## What holds for every entry

- **The wear first.** An entry goes up only after its working's 24-hour
  wear has closed. The record notes the close in the working's field notes.
- **The operator's word.** An entry goes up only at the operator's word,
  given through the liaison after a preview.
- **The code settles form.** Every fact of form in the entry (a color, a
  count, a cadence, a font, a position, what the always-on look keeps) is
  checked against the face's kept code before the preview.
- **Only the Site entry is published.** An entry's text comes from the
  working's Site entry in the record, and its tags from the working's Tags.
  The working's Crafting Notes are private: their dated Field Notes hold
  people and places that do not go public, and nothing of them is copied
  into an entry, the field notes least of all. This is the operator's
  constraint.
- **The site's English.** American spelling and the serial comma, as the
  rest of the site; the tags by the vocabulary's ranges
  ([site.md](site.md#an-entry)).
- **The record stays private.** Public text (a commit, a patch, a bead, a
  mail) names it only as the operator's own record, and never its tool,
  its ids or its address. The record's key is never printed.

## 1. The mail

The liaison's mail names the working as the Wheel names it, and its
number, the working's `seq` in `site/wheel/`. The face's name is the
watch face's title in the record, and its directory is that name in kebab
case: Cupel is `faces/cupel/` and `entries/6-cupel/`.

## 2. Read the record

On Babbie the record is reached with `~/.local/bin/dfy`, which passes the
operator's key to each call. Find the working's node by its face's name,
then read its subtree:

```sh
~/.local/bin/dfy search --args '{"query":"Cupel","limit":50}'
~/.local/bin/dfy outline --args '{"nodeId":"<the working node id>"}'
```

The working's node holds three children:

- **Crafting Notes** (private): the face's design, its charging and release,
  and the dated Field Notes of the wear. Read them for the wear's close and
  for the design's intent; draft nothing from them.
- **Tags** (dated): one `facet:value` per line.
- **Site entry**: a head line, then one child for each section the operator
  publishes.

Keep a copy of the subtree in the session's scratch space, outside the
repository, so that the facts can be checked line by line.

The record and its readers move: the Site entry may still be changing while
the face is copied. Read it again before the preview, and take any change.

## 3. The face's code: the sitting

A face that is not yet under `faces/` is copied off the watch at a sitting,
which the operator runs on Oreb by [sitting-steps.md](sitting-steps.md).

**The kit.** The kit Oreb runs must be the one packed from `main`. The kit
left in `~/face-code/outgoing/` is current when its files are `main`'s:

```sh
k=$(mktemp -d)
tar -xf ~/face-code/outgoing/face-code-sitting-kit.tar -C "$k"
git diff --no-index --stat "$k/tools/sitting.sh" tools/sitting.sh
git diff --no-index --stat "$k/tools/test" tools/test
git diff --no-index --stat "$k/docs/sitting-steps.md" docs/sitting-steps.md
```

Where any differs, pack a new one from `main`'s commit, keeping the old as
`face-code-sitting-kit-previous.tar`, and run its tests from the packed tar:

```sh
mv ~/face-code/outgoing/face-code-sitting-kit.tar ~/face-code/outgoing/face-code-sitting-kit-previous.tar
git archive --format=tar <main's commit> tools/sitting.sh tools/test docs/sitting-steps.md \
  > ~/face-code/outgoing/face-code-sitting-kit.tar
sha256sum ~/face-code/outgoing/face-code-sitting-kit.tar
t=$(mktemp -d); tar -xf ~/face-code/outgoing/face-code-sitting-kit.tar -C "$t"
sh "$t/tools/test/test-sitting.sh"
```

**The mail for the operator.** Mail the liaison, with `--notify`, the
commands the operator runs: step B's "A new kit" with the kit's SHA-256
where the kit is new, then the one line of "Copying one face", with the
day's face name in it. The operator's daily act is then to turn on
Wireless debugging at the watch, paste that line on Oreb, and give the
liaison the SHA-256 it prints. The liaison mails it back once the archive
reaches `~/face-code/incoming/`.

## 4. Keep the face

Match the archive against the liaison's SHA-256, then unpack it beside
itself. In `~/face-code/incoming/`:

```sh
sha256sum sitting-<stamp>.tar
tar -xf sitting-<stamp>.tar
```

The checks follow [face-code.md](face-code.md) and its design: the
personal-data check first, then the fast gate, and only then is the face
kept. From the repository's root, with the tools built
(`sh tools/build-tool.sh face-check`, then `face-unpack`), and
`s=~/face-code/incoming/sitting-<stamp>`:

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
as Cupel does). Then keep the face:

```sh
target/bin/face-unpack unpack "$s/packages/<face>.apk" "$s/log.masked.txt" faces/<face>
node tools/frames/font-names.mjs faces/<face>/face/assets/font/*
```

`unpack` refuses a face whose code is a kept face's, as it is when the
watch still wears yesterday's face: it compares the faces' XML with each
image's name replaced by its content, since Pujie renames a face's images
each time it builds the package. It then keeps nothing and names the face
already kept. Tell the liaison, so that the operator can put the day's face
on the watch and sit again.

Once the face is kept, write the manifest's `[person]` table by hand, as
the other faces' are:

- `name` and `number`, as the Wheel gives them;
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
Add the face to the table of kept faces in [face-code.md](face-code.md),
and its font to that page's open edges.

## 5. Write the entry

On a branch named for the change, from the Site entry:

| The Site entry's part | The entry's file |
|---|---|
| its head line (№, name, arc, pass, working, line) | none: `site/wheel/` gives the head; check that the working's `line` there is the head line's |
| Function | `function.md` |
| Synthesis | `synthesis.md` |
| Formulation | `formulation.md`, its first line, the statement of intent, as a block quote (`> …`) |
| Morphology | `crafting.md`: the name's line as a paragraph, then a list, its groups named "Symbolic Reduction" and "Horological Transmutation" as on every entry |
| Reflections | `reflections.md` |
| Field notes | `field-notes.md` |

Each child of a part is a paragraph, or in Morphology a list item, and its
words are the record's. A part the Site entry does not hold has no file.

`entry.toml` takes `number`, `name`, `face`, the day `published`, and the
Tags in the record's order. In the same change:

- the working in `site/wheel/` gains `face = "<face>"`;
- a word of a tag shown otherwise than written gains its line in
  `site/tags.toml`;
- the prayer joins the Escape Wheel, as [site.md](site.md#an-entry) gives.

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

Where the record and the code differ, the code is the face: write the
entry to the code, and keep the difference for the gaps' mail (step 9).
For Cupel every fact held.

## 7. Check, patch, and preview

```sh
target/bin/site check
bin/check
```

Commit, push the branch, and open the patch (the radicle skill). Start the
preview ([site.md](site.md#the-preview)) and mail the liaison its address on
Babbie's tailnet, `http://<address>:8460/entries/<n>-<face>/`, with what the
operator is to look at: the entry, its place on its arc's page, and its
tags' pages. Revise in the patch until the operator is content.

## 8. Publish, at the word

At the operator's word, through the liaison, merge the patch into `main`,
then publish from a clean checkout of the seed's canonical `main`
([site.md](site.md#publishing)). Stop the preview. The page is live when
`https://escapewheel.org/entries/<n>-<face>/` serves the entry.

## 9. The gaps

Where the record did not give what the site needs (a section missing or
unfinished, a fact of form the code contradicts, a tag outside the ranges),
mail the liaison once, listing each gap with what the site took instead,
so that it is carried back into the skills that write the record.
