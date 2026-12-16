# Working Placement Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for the tasks
> in order, or superpowers:subagent-driven-development for the readings
> a task gives a fresh context. Steps use checkbox (`- [ ]`) syntax. Read
> this plan on escapewheel.org's `main` with the approved design. A task
> brief can travel alone, so the paragraphs under each step carry its
> instructions.

**Goal:** Make the placing of each working part of its crafting, so that
a working reaches the site with its line, summary, concepts, and images
already made by the circle.

**Architecture:** One new reference of `archetypal-invocation` holds the
rule. The formulation finds the placement's ground from a listing of the
graph and writes it to the working's private notes. The build's act
completes the placement at gathering and saves `entry/placement.toml`,
which the intake already carries. The entry routine carries the file into
`entry.toml`, checks it, and makes the placement only where a draft holds
none. The site's program does not change.

**Tech Stack:** Markdown for the craft and the documents. The listing is
a stdlib Python 3.11+ script, `craft/bin/graph`, beside the craft's own
Python check, since the circle runs it from its checkout of this
repository and builds nothing. Its test is POSIX shell with the existing
`target/bin/site`. The trial runs on the city's Gemini harness, `agy`.

---

Slug: `working-placement`

Home: escapewheel.org

Date: 2026-12-16

**Spec:** `docs/superpowers/specs/2026-12-16-working-placement-design.md`

## Order and time

The [design](../specs/2026-12-16-working-placement-design.md) approved on
December 16 governs both parts. Each part lands outside the circle's
hours, which run from 05:30 UTC until the liaison's mail that the day's
circle has closed. The Mayor keeps the hours and confirms the close.

| Stage | Part | Start and finish |
| --- | --- | --- |
| 1 | 1, sigil-workings | A hand works privately in a scratch clone and merges outside the circle's hours. |
| 2 | 2, escapewheel.org | Start once the plan is merged. Rebase onto morphology-off-pages before Task 2.4. Hold the merge until Part 1 has merged, the trial has passed, and the circle has closed. Merge once. The next opening takes the craft. |
| 3 | D1, D2 | D1 follows the first build after the merge. D2 follows the first working both formulated and built after it, through its publication. |

**morphology-off-pages lands first.** On December 16 its build had not
yet changed `docs/new-entry.md` or `docs/site.md`. Tasks 2.1 to 2.3 touch
neither file and can start at once. Task 2.4 starts from a rebase onto
it. Each routine step in Task 2.4 is named by its heading and its
number on December 16. Read each one as it stands after the rebase.

**wheel-architecture can land before or after this change.** Neither
change touches the other's sentences or table rows (the design's
[Which text each change touches](../specs/2026-12-16-working-placement-design.md#which-text-each-change-touches)).
The listing reads the files under `site/wheel/`. If wheel-architecture
has landed when Part 2 rebases, run `sh tools/test/test-craft-graph.sh`
on the rebased tree. A failure there means the files have a new form.
Bring `craft/bin/graph` level with that form before the merge. If this
change lands first, the same test fails in wheel-architecture's own
`bin/check` when it changes the form, and that change brings the
listing level.

Budget **about 5–8 hours of elapsed work for Part 2**: 30–45 minutes
for the listing, 90–150 for the craft, 45–75 for the routine and the
records, 120–180 for the trial and its revisions, and 45–60 for the
walks, the checks, the review, and the merge. Part 1 takes 20–40 minutes.
These are planning estimates. A revision round, a review queue, or a
wait for the circle's close adds time.

## The trial's draw on the city's Gemini

This count is stated before any run is spent. The design's
[Reading the craft outside the circle](../specs/2026-12-16-working-placement-design.md#reading-the-craft-outside-the-circle)
names six fixtures, each placed three times in separate sessions. One
fixture crosses the lock and the gathering and runs in two stages.

- **First pass: 21 print-mode runs.** Five fixtures run three times each,
  one run per placement, for 15 runs. The crossing fixture runs three
  times in two stages, for 6 runs.
- **Each revision round: at most 21 runs.** Every case the revision
  targets runs three times again, and every other fixture once, counting
  the crossing fixture's two stages each time.
- **At most two revision rounds, for a ceiling of 63 runs.** If a third
  round is needed, stop and mail the Mayor with the evidence so far.
  Spend nothing more until the Mayor answers.

Under the operator's standing decision of 10 December 2026 the trial is
ordinary city work, routed by the meter. Read the Gemini quota with the
harness's `/usage` form before the first pass and before each round.
Wait for a window to reset rather than start a round the quota cannot
finish. Fixing the known answers and the other readings in the trial
are done by a model of another family than the writer, so they draw
nothing from Gemini. The outside review of the patch is a separate
Gemini run and is not counted here.

## Where the work lives

| Responsibility | Files |
| --- | --- |
| The private layout | `sigil-workings/AGENTS.md`, by path alone |
| The listing and its test | `craft/bin/graph`, `tools/test/test-craft-graph.sh`, `bin/check`, `craft/AGENTS.md` (its Checks paragraph) |
| The rule's one home | `craft/skills/archetypal-invocation/references/placement.md` |
| The acts that place | `craft/skills/archetypal-invocation/SKILL.md`, `craft/skills/archetypal-correspondences/SKILL.md` |
| The circle and its map | `craft/skills/circle-opening/SKILL.md`, `craft/skills/circle-closing/SKILL.md`, `craft/skills/archetypal-invocation/references/site_entry_standard.md`, `craft/docs/workflows.md`, `craft/AGENTS.md`, `craft/README.md` |
| From the draft to the site | `docs/new-entry.md`, `docs/site.md` |
| The records | `docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md`, `README.md` (its index), `docs/evidence/2026-12-working-placement.md` |

## Parts in order

### Part 1: sigil-workings, the layout names the two new files

A hand takes this private part in a scratch clone of `sigil-workings`,
never in the circle's shared checkout. The repository's `AGENTS.md` lays
out a working's folder and lists its files, so it gains the two paths
this change adds. Done when the change has merged outside the circle's
hours. The public record of this part names `sigil-workings/AGENTS.md`,
the part's state, and nothing of the file's text. The craft works
without this part, since the skills say what is written. This part lands
first, so that the layout never omits a file the craft writes.

**Requirements**

1. The layout of a working's folder in `sigil-workings/AGENTS.md` names
   `placement-notes.md`, private, written by the formulation and finished
   at gathering. It names `entry/placement.toml`, public-bound, written by
   the build's act at gathering. Each entry takes the form the layout
   already gives its neighbors.
2. Nothing else in the repository changes. The merge falls outside the
   circle's hours.

#### Task 1.1: add the two paths and land them

**Covers:** 1, 2

- [ ] Make the change in a scratch clone.

Clone `sigil-workings` into a scratch directory of this change's own
under `/var/mnt/scratch/working-placement/`. Work on a branch there.
Read `AGENTS.md` whole. Find the layout of a working's folder. Add the
two files beside `crafting-notes.md` and `song-notes.md` and beside the
other `entry/` files, in the layout's own form. Name each file's writer
and say whether it stays private or goes to the site, as the design's
[The files](../specs/2026-12-16-working-placement-design.md#the-files)
says. Run whatever checks the repository's own `AGENTS.md` names. Commit
with the subject "Name the placement's two files in a working's layout".

- [ ] Land it outside the circle's hours.

After the Mayor confirms the day's circle has closed and before 05:30
UTC, merge onto `main` and push from the scratch clone. Never commit in
the circle's shared checkout. Confirm that the pushed `main` holds the
commit. Write on the part's bead that it has merged, naming the path
and nothing of the text.

Verify: `git log origin/main -1 -- AGENTS.md` in the scratch clone
shows the commit. `git diff` against its parent touches `AGENTS.md`
alone. The push time is outside the circle's hours.

### Part 2: escapewheel.org, the craft places each working and the routine carries it

Give the circle the listing of the graph and the rule for placing a
working. Wire the rule into the formulation, the gathering, the returns,
and the closing. Teach the entry routine to carry a placement and to
make one only where a draft holds none. Record the decision in ADR 0029.
Try the craft on fixtures with the circle's own model family. Done when
the trial and the walks pass, `bin/check` passes on the rebased tree,
and one reviewed patch has merged outside the circle's hours after
Part 1. The site's program, the intake tool, the voice reference, the
renderers' skills, and the glossary pass do not change. Nothing the site
publishes changes, so no publication follows the merge.

**Requirements**

1. The listing prints every destination's name, compact phrase, summary,
   concepts, and images, and each glossary term's canonical name and
   lineage, every list whole. With the circle's workings it also prints
   the placement of each working not yet published. A test proves this
   on a made-up tree and on a copy of the tracked tree in which every
   destination carries metadata, and `site check` accepts that copy.
2. `references/placement.md` is the rule's one home: what the placement
   is, how the graph is read, what earns a concept its place, the
   ground, the completion, the file's form, and the later roads. The
   other texts point to it and restate none of it. It is written in the
   craft's positive form.
3. The formulation reads the graph, says what the working meets inside
   the orientation's three to five lines, weighs the concepts with the
   tag seed, and writes the ground at the lock. A formulation that closes
   before its lock keeps the ground as far as it came.
4. The act completes the placement at the first gathering where the face
   checks out, after the instructions. It saves `entry/placement.toml`
   whole and gives the placement with the ready parts. A later gathering,
   a later song, and a return to place each bring it true. A face that
   waits writes none, and a published casting's placement is left alone.
5. The opening, the closing, the entry standard, the map, the craft's
   `AGENTS.md`, and its README name the act, the files, and the return
   to place. They move together, as the craft's rules require.
6. The entry routine checks the file's shape, carries its four fields,
   reads them for voice and form, resolves the concepts after the
   glossary pass, records an unresolved candidate in
   `site/concept-gaps.toml`, makes the placement where a draft holds none
   or one that fails its shape, and reports each of these by mail.
   `docs/site.md` points to the reference.
7. ADR 0029 gains a dated amendment with the decision's reason, and the
   README's index is level with it.
8. The trial runs on fixtures alone, with the writer from the circle's
   model family, known answers fixed beforehand by another family, and
   the stated run count. The walks of the placement's life and of the
   routine pass. The evidence is committed. `python3 craft/bin/check` and
   `bin/check` pass.

#### Task 2.1: the listing and its test

**Covers:** 1

- [ ] Write the test first and see it fail.

Create `tools/test/test-craft-graph.sh` with the text below. It needs
`target/bin/site`. Build it with `sh tools/build-tool.sh site` if it is
missing. Run `sh tools/test/test-craft-graph.sh` and expect it to stop
at its first call, because `craft/bin/graph` does not exist yet.

```sh
#!/bin/sh
# Checks craft/bin/graph, the listing the placement's reference gives the
# circle, from any directory. On a small made-up tree the listing prints
# every field whole, a list set over several lines included, and the
# placement of each working not yet published. On a copy of this
# repository's tracked tree, every destination is given a summary,
# concepts set over several lines, and images. `site check` must accept
# every one of them, and the listing must print every one. The second
# check is what keeps the listing and the site reading the same
# destinations. A change to the form of the files under site/wheel/ that
# the listing does not follow fails it.
# Needs target/bin/site, which bin/check builds before it runs this.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
graph="$root/craft/bin/graph"
site="$root/target/bin/site"
failed=0
fail() { echo "FAIL $*"; failed=1; }
ok() { echo "ok   $*"; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# 1. A made-up tree.
small="$tmp/small"
mkdir -p "$small/entries/1-alpha" "$small/site/wheel" "$small/site/copy"
cat > "$small/entries/1-alpha/entry.toml" <<'EOF'
number = 1
name = "Alpha"
line = "The first line."
summary = "A summary, with a [bracket] and a | bar."
concepts = [
  "Breath",
  "Ground",   # a comment
]
images = ["A heron.", "A banked wing]"]
tags = [
  "state:poise",
]

[song]
title = "Not a destination"
EOF
for d in 0-hub 1-east 2-south 3-west 4-north; do
	printf 'label = "L %s"\nname = "N %s"\ntheme = "Theme %s"\n' "$d" "$d" "$d" > "$small/site/wheel/$d.toml"
done
cat >> "$small/site/wheel/0-hub.toml" <<'EOF'

[[set]]
heading = "A set"

[[set.station]]
seq = 1
name = "First"
caption = "A caption."
line = "A ledger line."
concepts = [
  "Breath",
]
EOF
printf '["one/two"]\nline = "An essay line."\n' > "$small/site/copy/philosophy.toml"
cat > "$small/site/glossary.toml" <<'EOF'
[[term]]
name = "Breath"
lineage = "yoga"

[[term]]
name = "Ground"
own = true
EOF
mkdir -p "$tmp/workings/1-alpha" "$tmp/workings/2-beta/entry" "$tmp/workings/3-gamma"
printf 'number = 1\nworking = "Alpha"\nstage = "published"\n' > "$tmp/workings/1-alpha/working.toml"
printf 'number = 2\nworking = "Beta"\nstage = "built"\n' > "$tmp/workings/2-beta/working.toml"
cat > "$tmp/workings/2-beta/entry/placement.toml" <<'EOF'
line = "Beta's line."
summary = "Beta's summary."
concepts = [
  "Ground",
]
images = []
candidates = ["Poise"]
EOF
printf 'number = 3\nworking = "Gamma"\nstage = "forming"\n' > "$tmp/workings/3-gamma/working.toml"

cat > "$tmp/want" <<'EOF'
working 1-alpha: Alpha (№ 1)
  line: The first line.
  summary: A summary, with a [bracket] and a | bar.
  concept: Breath
  concept: Ground
  image: A heron.
  image: A banked wing]
domain hub: N 0-hub (L 0-hub)
  theme: Theme 0-hub
station 1: First
  caption: A caption.
  line: A ledger line.
  concept: Breath
domain east: N 1-east (L 1-east)
  theme: Theme 1-east
domain south: N 2-south (L 2-south)
  theme: Theme 2-south
domain west: N 3-west (L 3-west)
  theme: Theme 3-west
domain north: N 4-north (L 4-north)
  theme: Theme 4-north
essay one/two
  line: An essay line.
unpublished 2-beta: Beta (№ 2)
  line: Beta's line.
  summary: Beta's summary.
  concept: Ground
unpublished 3-gamma: Gamma (№ 3), no placement yet
EOF
if python3 "$graph" --root "$small" destinations --workings "$tmp/workings" > "$tmp/got" &&
	cmp -s "$tmp/want" "$tmp/got"; then
	ok "destinations: every field whole, lists over several lines included"
else
	fail "destinations: the listing differs from the expected one"
	diff "$tmp/want" "$tmp/got" || true
fi
printf 'Breath (yoga)\nGround (own)\n' > "$tmp/want"
if python3 "$graph" --root "$small" glossary > "$tmp/got" && cmp -s "$tmp/want" "$tmp/got"; then
	ok "glossary: each name with its lineage"
else
	fail "glossary: the listing differs from the expected one"
fi
printf 'line = "unclosed\n' > "$tmp/workings/3-gamma/working.toml"
status=0
python3 "$graph" --root "$small" destinations --workings "$tmp/workings" > /dev/null 2> "$tmp/err" || status=$?
if [ "$status" -eq 1 ] && grep -q '3-gamma/working.toml' "$tmp/err"; then
	ok "an unreadable file stops the listing and is named"
else
	fail "an unreadable file: status $status, $(cat "$tmp/err")"
fi
status=0
python3 "$graph" --root "$small" places > /dev/null 2>&1 || status=$?
[ "$status" -eq 2 ] && ok "an unknown listing is refused" || fail "an unknown listing: status $status"

# 2. This repository's tree, every destination given its metadata.
copy="$tmp/copy"
mkdir "$copy"
(cd "$root" && git ls-files -z | tar --null -T - -cf -) | tar -xf - -C "$copy"
first=$(python3 "$graph" --root "$copy" glossary | sed -n '1s/ ([^)]*)$//p')
second=$(python3 "$graph" --root "$copy" glossary | sed -n '2s/ ([^)]*)$//p')
# After each destination's compact phrase, the first `line` or `caption` of
# its table, give it the three; a domain's seeds are no destinations.
awk -v a="$first" -v b="$second" '
FNR == 1 { out = FILENAME ".new"; header = ""; given = 0 }
/^\[/ { header = $0; given = 0 }
{ print > out }
/^(line|caption) = / && header !~ /seed/ && !given {
	n++
	printf "summary = \"Summary %d.\"\nconcepts = [\n  \"%s\",\n  \"%s\",\n]\nimages = [\"Image %d.\"]\n", n, a, b, n > out
	given = 1
}
END { print n }' "$copy"/entries/*/entry.toml "$copy"/site/wheel/[0-4]-*.toml \
	"$copy"/site/copy/philosophy.toml > "$tmp/count"
for file in "$copy"/entries/*/entry.toml "$copy"/site/wheel/[0-4]-*.toml "$copy"/site/copy/philosophy.toml; do
	mv "$file.new" "$file"
done
N=$(cat "$tmp/count")
if (cd "$copy" && "$site" check > "$tmp/check" 2>&1); then
	ok "site check accepts the $N destinations given metadata"
else
	fail "site check refuses the copy given metadata"
	tail -n 5 "$tmp/check"
fi
python3 "$graph" --root "$copy" destinations > "$tmp/listing"
missing=0
i=1
while [ "$i" -le "$N" ]; do
	grep -qx "  summary: Summary $i." "$tmp/listing" && grep -qx "  image: Image $i." "$tmp/listing" ||
		missing=$((missing + 1))
	i=$((i + 1))
done
heads=$(grep -c '^[a-z]' "$tmp/listing" || true)
concepts=$(grep -cx "  concept: $first" "$tmp/listing" || true)
seconds=$(grep -cx "  concept: $second" "$tmp/listing" || true)
if [ "$missing" -eq 0 ] && [ "$heads" -eq "$N" ] && [ "$concepts" -eq "$N" ] && [ "$seconds" -eq "$N" ]; then
	ok "the listing prints every one of the $N destinations whole"
else
	fail "the listing: $heads destinations of $N, $missing without their summary or image, $concepts and $seconds with their two concepts"
fi

[ "$failed" -eq 0 ] || exit 1
```

- [ ] Write the listing.

Create `craft/bin/graph` with the text below and make it executable
(`chmod +x craft/bin/graph`). It reads files and writes nothing.

```python
#!/usr/bin/env python3
"""Prints the graph of escapewheel.org for the crafting circle, from this
repository's TOML sources, as the placement's reference in
craft/skills/archetypal-invocation/references/placement.md reads it.

  graph destinations [--workings DIR]   each destination's name, compact
                                        phrase, summary, concepts and images;
                                        with --workings, also the placement of
                                        each working there not yet published
  graph glossary                        each term's canonical name and lineage

--root DIR reads another copy of the repository; by default the one this
script stands in. It needs Python 3.11 or later, and it writes nothing."""

import os
import sys
import tomllib

DOMAINS = ("0-hub.toml", "1-east.toml", "2-south.toml", "3-west.toml", "4-north.toml")
USAGE = "usage: graph [--root DIR] destinations [--workings DIR] | graph [--root DIR] glossary"


class Unreadable(Exception):
    pass


def load(path):
    try:
        with open(path, "rb") as f:
            return tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise Unreadable(f"{path}: {e}") from e


def fields(record, keys):
    """The record's text, each list set out one item to a line."""
    lines = [f"  {key}: {record[key]}" for key in (*keys, "summary") if isinstance(record.get(key), str)]
    for key, one in (("concepts", "concept"), ("images", "image")):
        lines += [f"  {one}: {item}" for item in record.get(key, [])]
    return lines


def working(slug, record):
    return [f"working {slug}: {record.get('name', slug)} (№ {record.get('number', '?')})"] + fields(
        record, ("line",)
    )


def destinations(root, workings=None):
    out = []
    entries = os.path.join(root, "entries")
    records = []
    for slug in sorted(os.listdir(entries)):
        path = os.path.join(entries, slug, "entry.toml")
        if os.path.isfile(path):
            records.append((slug, load(path)))
    records.sort(key=lambda r: (r[1].get("number", 0), r[0]))
    for slug, record in records:
        out += working(slug, record)
    for name in DOMAINS:
        domain = load(os.path.join(root, "site", "wheel", name))
        slug = name.split("-", 1)[1].removesuffix(".toml")
        out.append(f"domain {slug}: {domain['name']} ({domain['label']})")
        out += fields(domain, ("line",) if "line" in domain else ("theme",))
        for group in domain.get("set", []):
            for station in group.get("station", []):
                out.append(f"station {station['seq']}: {station['name']}")
                out += fields(station, ("caption", "line"))
    philosophy = load(os.path.join(root, "site", "copy", "philosophy.toml"))
    for essay, record in philosophy.items():
        out.append(f"essay {essay}")
        out += fields(record, ("line",))
    if workings is not None:
        for folder in sorted(os.listdir(workings)):
            toml = os.path.join(workings, folder, "working.toml")
            if not os.path.isfile(toml):
                continue
            state = load(toml)
            if state.get("stage") == "published":
                continue
            head = f"unpublished {folder}: {state.get('working', folder)} (№ {state.get('number', '?')})"
            placement = os.path.join(workings, folder, "entry", "placement.toml")
            if os.path.isfile(placement):
                out.append(head)
                out += fields(load(placement), ("line",))
            else:
                out.append(head + ", no placement yet")
    return out


def glossary(root):
    terms = load(os.path.join(root, "site", "glossary.toml")).get("term", [])
    return [f"{t['name']} ({'own' if t.get('own') else t.get('lineage', '?')})" for t in terms]


def main(argv):
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    args = list(argv)
    if args[:1] == ["--root"] and len(args) > 1:
        root, args = args[1], args[2:]
    try:
        if args == ["glossary"]:
            lines = glossary(root)
        elif args == ["destinations"]:
            lines = destinations(root)
        elif len(args) == 3 and args[:2] == ["destinations", "--workings"]:
            lines = destinations(root, args[2])
        else:
            print(USAGE, file=sys.stderr)
            return 2
    except Unreadable as e:
        print(f"graph: {e}", file=sys.stderr)
        return 1
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
```

- [ ] See it pass, and see it fail when the listing drifts.

Run `sh tools/test/test-craft-graph.sh`. Expect six `ok` lines. On
December 16 the copy gave 93 destinations metadata. Then make two
throwaway mutations to `craft/bin/graph`, one at a time, and restore the
file after each. First skip the stations: put `continue;` before
`out.append(f"station`. Expect both parts to fail. Second, print only
the first item of a list: change `record.get(key, [])]` to
`record.get(key, [])[:1]]`. Expect both parts to fail. Run
`python3 craft/bin/graph destinations | wc -c` and
`python3 craft/bin/graph glossary | wc -c` and note the sizes for the
evidence. On December 16 they were about 10 kB and 3 kB.

- [ ] Run it from the checks.

In `bin/check`, add `sh tools/test/test-craft-graph.sh` on the line after
`target/bin/site check`, where the site tool is built, and add "the
craft's listing of the graph" to the list in the header comment. In
`craft/AGENTS.md`, end the Checks paragraph with one sentence:
"`bin/check` also runs `tools/test/test-craft-graph.sh`, which proves
`craft/bin/graph`, the listing the placement's reference gives the
circle, against the site's own reading of the same files." Commit
`craft/bin/graph`, the test, `bin/check`, and `craft/AGENTS.md` with the
subject "Give the circle a listing of the Wheel's graph".

Verify: `sh tools/test/test-craft-graph.sh` prints six `ok` lines and
exits 0. Each mutation makes it exit 1. `python3 craft/bin/check`
passes.

#### Task 2.2: the rule's home and the acts that place

**Covers:** 2, 3, 4, 5

- [ ] Write the reference.

Read `craft/AGENTS.md` whole, the design's sections from
[Two words](../specs/2026-12-16-working-placement-design.md#two-words)
through [The files](../specs/2026-12-16-working-placement-design.md#the-files),
and `references/cognitive-instructions.md` for the shape of a reference.
Create `craft/skills/archetypal-invocation/references/placement.md`. The
text below is the starting draft. The trial in Task 2.5 revises its
wording. Keep its headings, its commands, and the file's form exact.

````markdown
# Placement

The placement is what this working is about, by the glossary's terms,
with the phrase, the summary, and the touchstones that introduce it.
Through its concepts the working meets every other destination that
names one of them. The working's place on the Wheel, its number, strand,
and neighbors, is the Wheel's own, as published; the placement is the
circle's to find. Its ground is found in the formulation, while the wish
is shaped, and it is completed at the build's gathering from the
finished forms.

## Read the graph

From this repository's root, list the graph:

```bash
python3 .agents/escapewheel.org/craft/bin/graph destinations --workings workings
python3 .agents/escapewheel.org/craft/bin/graph glossary
```

The first prints every destination of escapewheel.org, each working,
station, domain, and essay, with its compact phrase, summary, concepts,
and images, then each working here not yet published with its placement
so far. The second prints each glossary term's canonical name with its
lineage, or `own` for a term of the site's own. Hold both whole. Where a
listing stops on an error, say so in one line, carry the placement to the
closing's `Waits:` line, and go on with the act.

## What earns a concept its place

A concept is a glossary term this working develops, embodies, or depends
on, written by its canonical name as the glossary listing prints it. Take
the terms the wish and its reading stand on: the operation the working
performs, the state it names, the scheme it works within. A term the
working reaches beyond, sets beside itself, or names on the way to its own
point belongs to the prose that names it. Unison is the example: its
synthesis discusses the vāyus in order to reach beyond them, so its
concepts are the terms it reaches.

The shared method and the Wheel's own structure, the sigil, the letter
wheel, the braid, clearing and charging, and the transmutations, are the
ground every working stands on alike. Such a term joins this working's
concepts where this working develops it in particular, where the wish
works on that term itself.

Take up to four concepts. The list may stay empty while the judgment is
unsettled. A term this working rests on that the glossary lacks is a
candidate: name it in plain words, and the city's glossary pass takes it
up.

## Find the ground, in the formulation

After the orientation's reading of the Wheel, read the graph.

1. List the terms the working could stand on, from the wish, the reading,
   and the glossary listing.
2. Take each in turn. Keep it, with one line saying whether the working
   develops, embodies, or depends on it and which destinations name it
   today, or set it aside with why. A term the glossary lacks becomes a
   candidate.
3. In the orientation's three to five lines, say which destinations the
   working meets and through which concept, as part of where it stands.
   Where no destination yet names a concept it stands on, name the
   concept and say that this working is the first to hold it. The lines
   stay as few as they were.
4. Take what the operator says of the place as you take their words on the
   wording: it steers the formulation, and the lock waits on nothing more.
5. With the tag seed, read the concepts' lineages beside the `lineage:`
   tags. Where they differ, weigh both again. The shared method's tags
   normally stand as a difference, since its terms join the concepts only
   by the rule above. Record a difference that stands, with its reason.
6. At the lock, write the ground into `placement-notes.md` in this
   working's folder:

   ```markdown
   # Placement notes

   ## Concepts

   - <canonical name>: develops | embodies | depends on. <one line of reason>. Named today by: <destinations, or none yet>.

   ## Candidates

   - <term>: <what the working takes it to be>

   ## Set aside

   - <term>: <why>

   ## Lineage

   <each difference between the concepts' lineages and the `lineage:` tags that stands, with its reason>

   ## What the operator said of the place

   <their words, as they said them>
   ```

A formulation that closes before its lock writes the notes as far as they
came, with what the operator said of the place, and the next formulation
reads them with `intent.md`. A concept no other destination names yet
stays in the ground; its edge appears when another destination names it.

## Complete it, at the gathering

At the first gathering where the validated face and its rule check out,
once the instructions are made, read `placement-notes.md`, run the
glossary listing again, and read in the destinations listing the lines of
the other workings at this station, published and not. Where no notes
stand, read the whole graph and find the ground first, as above.

1. Read the concepts again against what the face and any kept song
   embody. Keep each that the forms bear out, add one a finished form
   embodies, and let one go that the forms leave behind.
2. Write the images: up to three concrete touchstones, such as a figure,
   a scene, or a mechanism of the dial, each one checked against the
   validated face or the kept song.
3. Write the line: the compact phrase that introduces the working and
   sets it apart from the other workings at its station.
4. Write the summary: one or two concrete sentences, 80 to 240
   characters, for a visitor who has not yet opened the entry.
5. Save `entry/placement.toml` whole, by the form below, and read it back
   against that form.
6. Finish `placement-notes.md` with what in the forms bears out each
   concept and each image.
7. Give the placement in full with the ready parts, with one line on what
   the working meets.

Every string in the file is site prose, written by the voice reference
the opening read, and holds the working's matter alone, as the entry
standard's privacy rule keeps it. The line and the summary speak of the working itself
and leave its station, number, and strand to the site, which draws them
from its own record of the Wheel.

## The file

`entry/placement.toml` holds these five keys and no other:

```toml
line = "…"
summary = "…"
concepts = ["…"]
images = ["…"]
candidates = ["…"]
```

`line` and `summary` are strings, and both stand. `concepts` and `images`
are lists of strings, and both stand, empty where nothing is settled.
`candidates` is a list of strings and may be left out. Each string keeps
the form the site's check holds, which
`.agents/escapewheel.org/docs/site.md` gives under "Destination
metadata": plain text in NFC on one line, each item once, no two concepts
that are one term, and a summary of at most 280 characters. Each concept is a canonical name from the glossary
listing, without its lineage. A draft is placed once this file keeps its
form.

## Bring it true later

- **A later gathering** after a lift or a late return reads the placement
  again against what changed and saves it whole.
- **A song asked for in a later circle** does the same once the song is
  gathered, for a casting not yet published.
- **A return to place**, a request to make a placement that waits or a
  word of the operator's that amends one, takes the act alone for a
  casting not yet published. It reads the notes, any `entry/placement.toml`,
  and the files of the gathering, takes the finished forms from the entry
  files, completes or amends the placement as above, and keeps the stage
  as it stands.
- **A file that does not keep its form**, such as one an interrupted
  gathering left, is made again whole at the next gathering or return.
- **A face that waits** leaves the placement for its gathering; the
  closing's `Waits:` line names it.
- **A published casting's placement** is the site's, and the circle
  leaves it as published.
````

The design's guards stay positive: the notes are named as this working's
own, which its circle reads, and the test for a concept is stated as what
earns a place. Read every line of the draft against "A skill encourages"
in `craft/AGENTS.md`. The craft's check counts a British spelling in the
skills as a failure.

- [ ] Wire the reference into `archetypal-invocation`.

Edit `craft/skills/archetypal-invocation/SKILL.md`. Make each change in
the passage named, in that passage's own voice.

- **Description.** After "writes and delivers the cognitive
  instructions", add "and completes the working's placement in the
  Wheel's graph". Add "a return to place" to the acts `circle-opening`
  loads it for.
- **Reference.** Add one item: "Load `references/placement.md` to read
  the graph and to find, complete, and save the working's placement."
- **Orientation.** Add two sentences after the paragraph on the research
  into the Wheel's structure. The first: a formulation also reads the
  graph by `references/placement.md`. The second goes at the end of the
  paragraph that gives the three to five lines: those lines say, as part
  of where the working stands, which destinations it meets and through
  which concept, by that reference.
- **A build, step 7.** Add one item after the item that makes the
  instructions: "Then **complete the placement** by
  `references/placement.md`, from `placement-notes.md` and the sources
  read for the instructions." In the item that gives the ready parts, add
  a clause: "and the placement in full, with one line on what the working
  meets."
- **A build, step 8.** Add a clause: "Read the placement again against
  what changed, by `references/placement.md`."
- **A song asked for in a later circle.** Add one sentence after the song
  is gathered: "For a casting not yet published, read the placement again
  by `references/placement.md`."
- **A return to place.** Add a short passage beside **The instructions on
  a return**, titled **A return to place**. A request to make a placement
  that waits, or the operator's word amending one, for an unpublished
  casting, calls for the act alone. It loads `references/placement.md`
  and `references/site_entry_standard.md`, follows the reference's
  "Bring it true later", gives the placement in full, commits, and pushes
  as in step 7. The stage stays as it stands.

- [ ] Wire the formulation.

Edit `craft/skills/archetypal-correspondences/SKILL.md`.

- **6. Seed the Tags.** Add one sentence: "Weigh the placement's concepts
  with the tags, by `archetypal-invocation`'s `references/placement.md`."
- **8. Write What a Formulation Writes.** In "While the statement is
  forming", add that `placement-notes.md` holds the placement's ground so
  far and what the operator said of the place. In "At the lock alone",
  add that the formulation writes the ground into `placement-notes.md` by
  that reference.

- [ ] Name the rule's home and the act.

Edit `craft/AGENTS.md`. In "What a line must do to stay", add "placing
the working in the Wheel's graph" to the list of the circle's acts, after
the cognitive instructions. In "One home for each rule", add one
sentence after the cognitive instructions' home: "The rule for placing a
working, from reading the graph to saving its placement, is in
`archetypal-invocation`'s `references/placement.md`."

- [ ] Move the map with the skills, in the same commit.

Edit `craft/docs/workflows.md`.

- **The formulation's row.** Reads gains "the graph, by
  `craft/bin/graph`". Writes gains "`placement-notes.md`".
- **The build's row.** The act's writes gain "`entry/placement.toml`, and
  `placement-notes.md` finished".
- **The row of a request about a song.** Writes gains "the placement
  brought true, for a casting not yet published (the act)".
- **A new row after "a return to finish the instructions":** "a return to
  place" | "a request to make a placement that waits, or a word of the
  operator's that amends one, for an unpublished casting" |
  "`archetypal-invocation`, the act alone" | "`placement-notes.md`, any
  `entry/placement.toml`, and the files read at gathering" |
  "`entry/placement.toml`, `placement-notes.md`" | "unchanged".
- **One paragraph, "The placement."**, after "The instructions.": the
  formulation finds the ground and writes it to `placement-notes.md` at the
  lock. The act completes the placement at the first successful gathering
  and saves `entry/placement.toml`, which the city's entry routine carries
  to the site. Link the reference once, as the paragraph on the
  instructions does.
- **Under the table of the entry's sections**, add one line:
  "`entry/placement.toml` is no section. It holds the working's line,
  summary, concepts, and images, which the act writes at gathering and the
  city's entry routine carries into the entry's record."

Run `python3 craft/bin/check`. Commit the reference, both skills,
`craft/AGENTS.md`, and the map together with the subject "Place each
working in the Wheel's graph as part of its crafting". Give the reason in
the body, in public terms.

Verify: `python3 craft/bin/check` passes. It finds `references/placement.md`
named by its skill and present. `rg -n 'placement' craft/` shows each
text pointing to the reference, and no text other than the reference
states the test for a concept, the file's keys, or the steps.

#### Task 2.3: the circle names the placement's files and its return

**Covers:** 4, 5

- [ ] Edit the opening.

Edit `craft/skills/circle-opening/SKILL.md`.

- **Description.** Add that it also tells a return to place from the
  other returns.
- **What the circle keeps out.** Add `placement-notes.md` to the list of
  this working's own private files that the circle reads.
- **2. Find the working and the act, the table of acts.** Add a row before
  "anything else": "a request to make a placement that waits, or a word
  of the operator's that amends a placement" | "a return to place" | "the
  named unpublished casting".
- **The voice reference.** Add a return to place to the acts that write
  site prose for an entry, and change "any of the four" and "Each of the
  four acts" to five.
- **3. Seal what an earlier circle left unsealed.** Add one sentence after
  the one on `entry/instructions.md`: "Seal any `entry/placement.toml` as
  found; the act reads it against its form."
- **4. Load what the act needs, the table of skills.** Add the row "a
  return to place" | "`archetypal-invocation`, the act alone".
- **The table of the working's own files.** Add the row "a return to
  place" | "`placement-notes.md`, any `entry/placement.toml`, and the
  same files as at gathering". In the build's row, add
  `placement-notes.md` to what the act reads at gathering.
- **"At gathering and on a return".** Add one sentence: "The act
  completes or brings true the placement from `placement-notes.md` and
  the same files, by `archetypal-invocation`'s `references/placement.md`."

- [ ] Edit the closing.

Edit `craft/skills/circle-closing/SKILL.md`. In **1. Write what exists
only here**, add to the item for a formulation: "and `placement-notes.md`
holds the placement's ground as far as it came, with what the operator
said of the place". In **2. Log the circle**, add "placement" to the parts
the `Waits:` line names.

- [ ] Edit the entry standard and the README.

Edit `craft/skills/archetypal-invocation/references/site_entry_standard.md`.
Under "The sections, in order", add one item: "`entry/placement.toml`
holds the working's line, summary, concepts, and images. The act,
`archetypal-invocation`, writes it at gathering by
`references/placement.md`. It is no section; the city carries it into the
entry's record." After "Where the instructions still wait, hand on the
entry", add: "So too where the placement waits; the city's routine makes
it."

Edit `craft/README.md`. In "A working", add one sentence after the one on
the instructions: "At the same gathering it completes the working's
placement in the Wheel's graph, whose ground the formulation found, and
saves it in `entry/placement.toml`." In the table of the craft's skills,
add "places the working in the graph" to the act of
`archetypal-invocation`.

- [ ] Move the map with the skills, in the same commit.

The map's rows for the return to place stand from Task 2.2. Here, add the
return to place to the paragraph "**The opening.**" in
`craft/docs/workflows.md`, beside the other returns.

Run `python3 craft/bin/check`. Commit the opening, the closing, the entry
standard, the README, and the map with the subject "Name the placement's
files and its return in the circle's texts".

Verify: `python3 craft/bin/check` passes. Read the opening's tables, the
closing's `Waits:` list, and the map's rows side by side. Each act,
file, and writer agrees across them and with the reference.

#### Task 2.4: the entry routine carries the placement, and the records

**Covers:** 6, 7

- [ ] Rebase first.

Fetch `main`. Once morphology-off-pages has merged, rebase this branch
onto `main`. If wheel-architecture has merged, take it in the same
rebase and run `sh tools/test/test-craft-graph.sh` (see
[Order and time](#order-and-time)). Read `docs/new-entry.md` and the
section "Destination metadata" of `docs/site.md` as they now stand. Each
step below is named by its heading and its number on December 16. Use
the heading if the number has moved.

- [ ] Edit the entry routine.

Edit `docs/new-entry.md` by the design's
[From the draft to the site](../specs/2026-12-16-working-placement-design.md#from-the-draft-to-the-site).
Point to the craft's reference for the file's contract, and restate none
of it.

- **2. Read the working's folder.** In the list of what `entry/` holds,
  name `entry/placement.toml`: the working's placement, made by the
  circle by
  [the craft's reference](../craft/skills/archetypal-invocation/references/placement.md#the-file).
  Add a paragraph: check its shape in the scratch copy. It parses as
  TOML. It holds `line` and `summary` as strings and `concepts` and
  `images` as lists of strings, and may hold `candidates` as a list of
  strings. It holds no other key. A draft that holds no file, or one that
  fails its shape, takes the fallback below and is reported in step 10.
  A fault in a string's text is no failure of shape. Step 5 mends it in
  place.
- **5. Write the entry.** Replace the composing of `line`, `summary`, and
  `images`, and the keeping of candidate concepts, with carrying. Take
  `line`, `summary`, and `images` from the file into `entry.toml`, in the
  places this step already gives them. Keep `concepts` and `candidates`
  for step 7. Read every string against the voice reference with the rest
  of the entry. A string that fails the reference or the checked form of
  [site.md](site.md#destination-metadata) is rewritten without the
  failure, keeping its sense, and reported. Where the operator sets the
  face apart from the Wheel, read the line and the summary for a claim of
  a station, and rewrite one you find. Keep the Unison example where the
  fallback needs it. Keep the song's `style` paragraph as it stands.
- **The fallback**, a short paragraph in step 5. Where the draft holds
  no placement, or one that fails its shape, make the placement here by
  the steps this routine followed before this change: the line, the
  summary, the images, and the candidate concepts for step 7. Report it
  in step 10. This keeps every working published placed. It also carries
  the workings built before the craft placed them.
- **6. Check every fact of form against the code.** Add the line, the
  summary, and each image to what is checked. A fact the code contradicts
  is written to the code. An image the code does not bear out at all is
  left out. Report both.
- **7. The glossary pass.** After the pass, write the concepts by their
  canonical names. A concept or candidate that is a term's canonical name,
  or a form of exactly one term, is written by that term's name. Two that
  come to one term are written once. A candidate the glossary still lacks
  is a gap. Record it in `site/concept-gaps.toml` as a `[[gap]]` with the
  entry's `path`, `/entries/<n>-<face>/`, and its `candidate`, by the
  [destination metadata format](site.md#destination-metadata), and never
  hold the entry back for it. Add no concept of your own judgment, and
  leave out only one you cannot resolve. The pass itself is unchanged.
- **9. Merge and publish.** A draft taken again before publication gives
  the placement that goes live. A newer file that keeps its shape
  replaces what an earlier intake or the fallback gave. Name
  `"$w/entry/placement.toml"` among the paths retired once the live entry
  is verified. The existing comparison of `$w/entry` already stops a
  retirement after an amendment, which is then carried as a revision that
  enriches and corrects nothing.
- **10. The gaps.** Add to the list: a draft that held no placement, a
  file that failed its shape, a string rewritten, a concept renamed or
  left out, a candidate recorded as a gap, and an image rewritten or left
  out.

- [ ] Point `docs/site.md` to the craft.

In "Destination metadata", replace the sentence "The entry routine gives
the drafting and glossary steps" with two sentences. The first: a new
working's `line`, `summary`, `concepts`, and `images` are made in its
crafting, by the craft's
[placement reference](../craft/skills/archetypal-invocation/references/placement.md).
The second: the [entry routine](new-entry.md#5-write-the-entry) carries
them and gives the glossary step. Keep the anchor the section's link
uses after the rebase.

- [ ] Amend ADR 0029 and its index.

Edit `docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md`
in the form ADR 0004 uses for an amendment. Set the Status line to
"Accepted, amended 2026-12-16." Under it, add a paragraph "Amended
2026-12-16 by the working-placement design" with the link to the spec.
Say that a new working's line, summary, concepts, and images are made in
its crafting and carried by the entry routine, and that the first wording
below is kept. In the Decision, add one paragraph headed "Amended
2026-12-16:". Give the operator's decision of that day, at 11:04Z, that
placing a working is part of its crafting. Give their reason: the
metadata is how a working connects to every other destination, and the
graph of those connections is the heart of the research. For a working
from this change on, this supersedes the schema design's giving of that
composing to the entry routine. In Consequences, add one item: the rule
lives in the craft's `references/placement.md`, the circle reads the
graph by `craft/bin/graph`, and the routine makes a placement only where
a draft holds none. In `README.md`'s index, set 0029's status column to
"Accepted, amended".

Run `sh tools/test/test-adr-index.sh` and `target/bin/site check`.
Commit with the subject "Carry a working's placement from its draft to
its entry".

Verify: `sh tools/test/test-adr-index.sh` passes for 0029.
`rg -n 'placement' docs/new-entry.md docs/site.md` shows the steps
above, each pointing to the reference for the file's contract.
`git diff main -- tools/` shows only the listing's test.

#### Task 2.5: try the craft on fixtures

**Covers:** 8

Run the trial the design gives in
[Reading the craft outside the circle](../specs/2026-12-16-working-placement-design.md#reading-the-craft-outside-the-circle),
within the count stated in
[The trial's draw](#the-trials-draw-on-the-citys-gemini). Keep all of it
under `/var/mnt/scratch/working-placement/trial/`. The live circle, its
checkout, and the working folders stay out of it. Read the harness file
`agy.md` of the WeForge Method `harnesses` skill whole before the first
run. Record each choice and result in `docs/evidence/2026-12-working-placement.md`
as you go, in public terms.

- [ ] Fix the fixtures and the scratch graph.

Use the published entries and invented workings, one fixture for each of
the design's six hard cases.

| Fixture | Case | Source |
| --- | --- | --- |
| F1 | A working that discusses a term at length in order to reach beyond it | A published entry other than Unison, chosen by the known-answer reader |
| F2 | A working that leans on the shared method as every working does | A published entry, chosen by the known-answer reader |
| F3 | A working whose central term the scratch glossary lacks | A published entry, with that term taken out of the scratch glossary |
| F4 | A working with a sibling at its station | `entries/6-cupel`, whose sibling `entries/6-interval` stays in the scratch graph with a line |
| F5 | A face that embodies a concept its wish does not name | A published entry, run in two stages, the formulation without `crafting.md` and the gathering with it |
| F6 | A working that shares a concept with no destination | Invented, with a wish, a reading, and an `intent.md` written for the trial |

A fresh context of another model family than the writer chooses F1, F2,
F3, and F5 among the published entries for how hard they are. It writes
F6 and assigns the scratch graph. A spread of at least twenty other
destinations is given concepts by the design's test: the remaining
entries, a station from each pass, and two essays. Build the scratch
tree from `git archive HEAD` of this branch. Write the scratch graph's
concepts into its TOML. Take each fixture's own entry out of the copy
that fixture's runs read, so that no run reads its own answer. Run
`target/bin/site check` from the scratch tree before any fixture is
removed. Draw a fixture from the repository's history where a later
change has moved its text.

- [ ] Fix the known answers before any run.

In a fresh context, the same reader of another family fixes, for each
fixture, the whole set of concepts the placement must hold and the set it
must leave out. It works from ADR 0029's test and the design's boundary
on the shared method. For F3 it adds the candidate that must come back.
For F4 it adds what the line must set apart. For F6 it adds that the
orientation must name the concept as first held here. Commit the answers
to the evidence file before the first run, so that the record shows they
came first.

- [ ] Run the first pass: 21 runs.

For each run make a workspace like the circle's:
`/var/mnt/scratch/working-placement/trial/<fixture>-<run>/`. Give it
`.agents/escapewheel.org/` as a real copy of that fixture's scratch
tree, and `workings/<n>-<name>/` with the fixture's `working.toml` at the
right stage. At the formulation stage, `intent.md` and the three
lock-time `entry/` files stand. At the gathering, `entry/crafting.md`,
any song files, and `placement-notes.md` from the fixture's formulation
stage stand too. Ask the liaison which model the circle runs on. On
December 16 Babbie's saved setting for the harness was Gemini 4 Hydrogen
(Medium). Name that model on every run and confirm it from the run's
transcript, as `agy.md` says. A run's form:

```sh
cd "$workspace" &&
agy --output-format json --print-timeout 25m \
  --settings "{\"model\":\"$MODEL\",\"trustedWorkspaces\":[\"$workspace\"]}" \
  -p "$(cat "$prompt")" </dev/null > "$workspace.json"
```

The prompt states the act and the stage. At the formulation stage, it
asks the writer to read
`.agents/escapewheel.org/craft/skills/archetypal-invocation/references/placement.md`
and the formulation's steps in
`.agents/escapewheel.org/craft/skills/archetypal-correspondences/SKILL.md`.
It asks the writer to say the orientation's lines and to write
`placement-notes.md` as at the lock. At the gathering stage, it asks the
writer to complete the placement and save `entry/placement.toml` by the
reference. It names no fixture's answer and shows no other fixture. If
the first run shows that print mode does not let the writer run the
listing or write the files, use `--mode plan`. Have the writer return
each file's text in fenced blocks, and save them yourself. Record which
form was used.

- [ ] Read every run against its answers.

For each run record the concepts, the candidates, the line, the
orientation's lines, and the files' shape. Report each fixture's
agreement across its three runs. Report each known concept as held or
missed, and each excluded one as left out or taken. Keep them per item
and never as one score (library record, 6). Carry each run's file into a
copy of the scratch tree's `entry.toml`. For F6 use a copy of any entry.
`target/bin/site check` must pass on it. A second reader of another
family reads each orientation and finds its lines still three to five,
with the connections inside them.

- [ ] Revise where the runs disagree or miss, within two rounds.

Where a fixture's concept sets differ across its runs, or miss its known
answers, revise the reference's wording and add the case to the trial's
standing set (library record, 4). Then run each revised case three times
and every other fixture once (library record, 5), at most 21 runs a
round. Stop after two rounds and mail the Mayor if a case still fails.
Commit each revision of the reference with the evidence that called for
it.

Verify: The evidence file records the model each run's transcript shows,
the answers committed before the first run, every run's result per
fixture and per concept, the revisions, and the runs spent against the
ceiling. Every fixture's three runs agree and hold their known answers on
the final wording. Every carried file passes `site check`.

#### Task 2.6: walk the craft and the routine, and land the patch

**Covers:** 2, 4, 5, 6, 8

- [ ] Walk the life of a placement.

In a fresh context of another family than the writer, walk each case of
the design's "The life of a placement" through the changed texts, from
the opening to the closing. The cases: the ground at a lock; a
formulation that closes before its lock; the completion at a gathering;
a gathering with no ground; a lift that changes a mechanism an image
names; a song cast in a later circle; a return to place, at a request
and at an amending word; a face that waits; a gathering interrupted with
the file half written; a request about a published casting; and the
notes kept from both renderers. For each case, name the passage that
gives the circle its road. Name, too, the files the act reads and
writes. A case with no road, or with two roads that disagree, revises
the craft.

- [ ] Walk the routine on made-up drafts.

In the same way, walk `docs/new-entry.md` on made-up drafts. The drafts:
a placed draft; an unplaced one, where the fallback places it; a file
that fails its shape; a string that fails its text and is mended in
place; a candidate the glossary pass resolves, and one recorded as a gap
(write that gap into a scratch copy and run `target/bin/site check`); a
concept written by a form, and two that come to one term; an image the
code contradicts; a face set apart from the Wheel; a draft taken twice,
the second with an amended placement; and the retirement. Record each
walk's result in the evidence file.

- [ ] Run the checks.

```sh
python3 craft/bin/check
flock /var/mnt/scratch/heavy-run.lock bin/check
```

Both must pass on the rebased tree. `bin/check` runs the listing's
test.

- [ ] Review, land, and hand over.

Open the patch by the radicle skill. Have a model of another family than
the craft's writer review it. Confirm the model from its run record, and
triage its findings. Merge only after Part 1 has merged, outside the
circle's hours, once the Mayor confirms the day's circle has closed. The
next opening takes the craft. Tell the hand on the deploy bead the merge
commit.

Verify: Both checks print that everything passes. The walks' records
name a road for every case. The merged commit is on `main`, and its time
falls outside the circle's hours after Part 1's merge.

## Deploy tasks

Keep both tasks labeled `deploy`. They run apart from the task chains
that make the patches, and each is checked from the city's side alone.

### D1. The first build after the merge saves its placement

**Label:** `deploy`. The deploy bead's hand, after the first circle that
builds a face following the merge.

- [ ] See the placement arrive by the routine's own intake.

When the liaison reports the first build after the merge, take that
working's draft by `docs/new-entry.md`'s step 2 into a scratch
directory, with `tools/take-entry.sh`. Read `entry/placement.toml` there
by path. Check its shape by step 2 alone. Never read the circle's
checkout of `sigil-workings` another way. If the file is absent or fails
its shape, mail the liaison and the Mayor with the working's number and
what was found. Name only the path and the shape.

Done when a build after the merge has saved a placement that keeps its
shape.

### D2. A working formulated and built after the merge is published placed

**Label:** `deploy`. The deploy bead's hand, at the publication of the
first working whose formulation began after the merge.

- [ ] Confirm the change is complete.

A working locked before the merge proves the gathering alone. Wait for
the first working both formulated and built after the merge. At its
publication, compare its live `entry.toml` with its draft's
`entry/placement.toml`. Line, summary, and images must be carried, with
any rewrite the routine reported. Concepts must be resolved as step 7
gives. The routine's mail must report that it made none of the four
fields. Record the result on the epic.

Done when such a working is live with its four fields from the circle's
file and the mail reports that the routine composed none of them.

## Library

What technique keeps a small listing of the site's TOML faithful to the
site's own reading of the same files as their form changes, and how
should a trial of an instruction text bound its runs and rerun what a
revision did not target, to decide the listing's tests and the trial's
count? The library was consulted. The spec's
[Library section](../specs/2026-12-16-working-placement-design.md#library)
already covers the trial's known answers, its repetition, and the
placing in separate steps. The plan's reading adds passages on contract
tests. Its judgment: one set of concrete examples runs through both
readers on every check, and the examples are compared as values, not as
field names (library record, 1, 2). The test of Task 2.1 takes that
shape. A revision reruns the earlier cases and adds each defect found as
a standing case (library record, 3, 4, 5). Per-item results show which
behavior moved (library record, 6). The library holds nothing on
bounding a trial's run count in advance. The count of
[The trial's draw](#the-trials-draw-on-the-citys-gemini) is this plan's
own judgment. The passages, the terms searched without result, and the
limits of the reading are in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-working-placement.md`.
The record lists four corrections.
