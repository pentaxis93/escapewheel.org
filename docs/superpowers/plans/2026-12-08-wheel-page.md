# The Wheel's map, station numbering, entry pages, Morphology, and the welcome: implementation plan

Date: 2026-12-08. Status: planned by the plan hand `wheel-page` on
2026-12-08, on the design the operator approved at 17:12Z and its outside
review's triage. Parts 1 and 2 are merged. Parts 3 to 5 were planned again
on 2026-12-16 by the hand `wheel-page-replan`, by the Mayor's charge, on
`main` at `021708aa`; [Revision of 2026-12-16](#revision-of-2026-12-16)
gives what changed and why. Slug: `wheel-page`. Home: escapewheel.org
(`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

> **For agentic workers:** Parts 1 to 5 are rig parts of escapewheel.org,
> each built by the dispatched path over one convoy, slung by the Mayor. A task's bead carries its brief and
> nothing else of this plan, so every brief names what it needs from
> [Global Constraints](#global-constraints) and the spec, which the builder
> reads before the task. Steps use checkbox (`- [ ]`) syntax.
> REQUIRED SUB-SKILL for a session that works a part by hand:
> superpowers:subagent-driven-development or superpowers:executing-plans.

**Goal:** `/wheel/` becomes a compact map of the five domains; each domain's
page sets every station in one layout, numbered as the station's and read
as one column on a phone; an entry's head names its station, number first,
above the face, and its Formulation stops repeating the statement; every
entry's Morphology is short prose with heart, and the craft writes it so
from now on. (The welcome's paragraph, planned on 2026-12-08, is withdrawn:
[Parts, in order](#parts-in-order).)

**Architecture:** all of the site's change is in `tools/site` (the Rust
renderer and checker), `design/components/` (the stylesheet), the sources
under `site/` and `entries/`, the documents, and the decision records. One
function names an entry station-first everywhere. A cell function sets a
station the same way on every domain page, and the ledger's place on
`/wheel/` gives way to a directory of the five zones. The Morphology changes
by expand and contract: Part 3 makes the flat form the rule in the check,
the voice reference under `craft/voice/`, and the craft's skills under
`craft/skills/`, in one merge, while the check still accepts the nested
form; Part 4 rewrites every published entry in the nested form; Part 5
refuses it.

**Tech Stack:** Rust (the workspace's toolchain, `rust-toolchain.toml`) with
`pulldown-cmark` as `tools/site` uses it; CSS by the design system's tokens;
Node 24 with the Playwright that `tools/frames/` pins for the browser tests;
Markdown for the sources and the craft's skills; Python 3 for the craft's
own check (`craft/bin/check`, which `bin/check` runs); Radicle for delivery.

**Spec:** `docs/superpowers/specs/2026-12-08-wheel-page-design.md`
(escapewheel.org), approved by the operator on 2026-12-08 at 17:12Z and
corrected by its outside review the same day. This plan restates none of its
reasons.

## Global Constraints

Every task's brief rests on these.

- **Everything committed here is public** (`AGENTS.md`), the craft under
  `craft/` with it. sigil-workings is private: public text, meaning this
  plan, a commit, a patch, a bead, or a mail, names its files by path and
  states only the change, never what a file holds. A working's private
  notes are not read for an entry's rewrite; the published text, the kept
  code, and the recording are.
- **The craft's own rules** (`craft/AGENTS.md`; this constraint added on
  2026-12-16) bind every change under `craft/`: one home for each rule (the
  voice reference holds the Morphology's form, and a skill names its clause
  and restates none); a skill encourages; `craft/docs/workflows.md` moves in
  the same commit as a change to what a skill writes; `python3
  craft/bin/check` passes. A patch that changes `craft/` is merged outside
  the crafting circle's hours, which the Mayor keeps.
- **Checks.** `bin/check` from the repository's root is the whole of the
  checks, and it passes at the end of every task. Narrower runs while
  working: `cargo test -p site`, one test by `cargo test -p site --test
  render <name>` or `--lib <name>`, `sh tools/build-tool.sh site` then
  `target/bin/site check`, and `node tools/frames/test-site.mjs` after
  `target/bin/site render --out target/check-a` (the browser tests read
  the render and the made-up Wheel of `tools/test/chord-site.sh`; `bin/check`
  gives the whole sequence they need). After a change to `tools/site`'s
  code, `sh tools/build-tool.sh site` comes before a `target/bin/site`
  command, which otherwise runs the earlier build.
- **A test that holds today's layout is rewritten to hold the new one,
  never deleted to pass.** The spec's Verification names them.
- **Kept bytes do not change:** `faces/<face>/` and `vendor/wff_web/`.
- **Writing:** American English with the serial comma. The site's prose
  follows `craft/voice/voice.md` and `craft/voice/voice-passages.md` (the
  plan's text of 2026-12-08 named them `site/voice.md` and
  `site/voice-passages.md`, where they stood then). A document that
  records an operator's decision gives its date and reason, and a later
  decision is recorded beside the first, saying what it supersedes, with
  the first kept. An amended ADR's Status reads `Accepted, amended <date>`
  and gains an `Amended <date>` paragraph, and the README's index row
  follows (`tools/test/test-adr-index.sh` holds this).
- **Text the circle reads is written to encourage, never to forbid,** with
  every guard keeping its whole line (the operator's word of 2026-12-08
  16:40Z), and by the craft's own rule that a skill encourages (the
  operator's decision of 2026-12-08, `craft/AGENTS.md`). That covers
  `craft/voice/voice.md`, `craft/voice/voice-passages.md`,
  `docs/new-entry.md`'s account of the Morphology, and the craft's skills:
  each states what to write.
- **Commits:** one imperative sentence as subject, no prefix, a body for the
  reason, no `Co-Authored-By`, no session link. Under zsh, a refspec's
  variable is braced: `"${HEAD}:refs/heads/<branch>"`.

## Decisions this plan makes

These settle what the spec leaves to the build. A builder follows them, and
a reviewer holds the part to them.

### The station-first name

One function in `tools/site/src/render.rs` names an entry wherever a
surface names it by number, and `titled`, `numbered`, and `numbered_at` go:

```rust
/// An entry's name as a listing gives it: its station's number and name,
/// then the face, as `№ 1 Strength · Marrow`; a face with no station by its
/// name alone, as `Unison`. As HTML, the number in its own span, and as
/// Markdown.
fn named(entry: &Entry, parts: &[Part]) -> (String, String) {
    match (number(entry), place(parts, &entry.facts.face)) {
        (Some(n), Some(p)) => (
            format!(
                "<span class=\"number\">{}</span> {} · {}",
                escape(&n),
                escape(&p.station.name),
                escape(&entry.facts.name)
            ),
            format!("{n} {} · {}", p.station.name, entry.facts.name),
        ),
        _ => (escape(&entry.facts.name), entry.facts.name.clone()),
    }
}
```

`number(entry)` stays as it is. Where a row already names its station (a
tag page's row, a domain's cell), the number joins the station's name,
`<span class="name"><span class="number">№ 1</span> Strength</span>`, and
the face's link carries the face's name alone. A plain-text surface (a
`<title>`, an `aria-label`, the feed's `<title>`, `llms.txt`) takes the
Markdown form, which holds no markup.

### Coming soon

```rust
/// The station the marker stands beside: the one whose sequence number is
/// one more than the frontier's, wherever the sources list it. None when
/// the Wheel has no face at a station, or when no station carries that
/// number.
fn soon_station<'a>(parts: &'a [Part], entries: &[Kept]) -> Option<&'a Station> {
    let (place, _) = stands(parts, entries)?;
    let next = place.station.seq? + 1;
    parts
        .iter()
        .flat_map(|p| &p.facts.sets)
        .flat_map(|s| &s.stations)
        .find(|s| s.seq == Some(next))
}
```

`seq` is `Option<u32>` on `Station` (`source.rs`). A builder who finds it
otherwise adapts the comparison and keeps the rule. `Soon`, its `after` and
`here`, and the `SOON` marker's uses on `/wheel/` go with the map. The
domain page compares each station to `soon_station` by address
(`std::ptr::eq`).

### The station cell

On a domain's page, every station of a braided pass is:

```html
<li class="turn a made chord" id="banishing"><span class="breath a" aria-hidden="true"></span><div class="what"><div class="station-head"><span class="station-num">№ 0</span> <span class="name">Banishing</span><span class="strand-of">Clearing</span></div><span class="line">…</span><ul class="station-faces"><li><a class="face-link" href="/entries/0-salt-and-void/" tabindex="-1" aria-hidden="true">…dial…</a><a class="face-name" href="/entries/0-salt-and-void/">Salt &amp; Void</a></li><li>…Isobar…</li></ul></div></li>
```

- `made` where the station holds a face, `chord` where it holds two or more.
- An unmade station has no `.station-num` and no `.station-faces`. The
  station that `soon_station` names carries
  `<span class="soon">Coming soon</span>` after its name.
- `.strand-of` holds the strand's heading with no trailing colon. At
  `≥ 721 px` it is visually hidden (the existing rule, which keeps it for a
  screen reader). Below 721 px it shows at the row's right in quiet mono.
- A plain list's station is the same, with `class="station"` for
  `class="turn a"`, no breath, and no `.strand-of`.
- `.station-faces` is `display: flex; flex-wrap: wrap; gap: var(--space-4)
  var(--space-6)`, and each `li` a column with its name centered under its
  dial. The dial is `--geometry-face-small` (112 px wide screens, 88 px
  phones), by the liaison's answer to the review's second question, recorded
  in the spec's [Review and triage](../specs/2026-12-08-wheel-page-design.md#review-and-triage).

### The Formulation's commentary

```rust
impl Entry {
    /// The Formulation as it is set below the statement: its text with its
    /// opening quote cut, where it opens with one, and trimmed. Empty where
    /// the Formulation holds the quote alone; None where the entry has no
    /// Formulation.
    #[must_use]
    pub fn commentary(&self) -> Option<&str>
}
```

It cuts `markdown::opening_quote(text)`'s range from the text's start and
trims the leading blank lines. The page's sections, the twin, and the feed
set the Formulation from `commentary()`, and set no Formulation where it is
empty.

### The flat Morphology item

Rewritten 2026-12-16 by the re-plan, in place of this section's text of
2026-12-08. Reason: the Morphology now changes in three parts, by expand and
contract (library record, 1), so the nested form is accepted until Part 5
rather than until a task of one part; the check's messages say what to
write; and the Horological rule is held by `site check` for each entry that
has a Morphology, and for every published entry by the unit test over
`entries/`, which also asks that each published entry has a Morphology.
`docs/site.md` gives an entry only the sections the operator chooses to
publish, a render test holds an entry without one, and most made-up entries
of the tests have no `crafting.md`; requiring a Morphology of every entry in
`site check` would change that rule of the site, which is the operator's.
An entry with a song and no Morphology stays refused, as it is today, and
`bin/check`, which runs the unit test, passes before every merge.

`tools/site/src/markdown.rs` gains a reader of a Morphology's top-level
items, which `check.rs` uses and which replaces `grouped`, `GROUPS`, and
`SONIC` in Part 5:

```rust
/// A top-level item of a Morphology's list: the words of its first line up
/// to the first colon, the prose after the colon, and whether a list stands
/// under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub prose: String,
    pub nested: bool,
}

/// The items of `text`'s top-level lists, in order. An item's words are its
/// text at list depth 1, outside a block quote and a code block, so that a
/// bold name and a plain one read alike. Its name is on its first line of
/// the source: the words before that line's first colon, with no code span
/// among them. Its prose is what follows the colon, to the item's end; a
/// code span is no prose. An item whose first line holds no colon is named
/// by that line, with no prose.
#[must_use]
pub fn items(text: &str) -> Vec<Item> {
    /// A top-level item as it is read: where its first line ends in the
    /// source, the words on that line and after it, whether a code span
    /// stands before the first line's colon, and whether a list opened in
    /// it.
    struct Open {
        line: usize,
        first: String,
        rest: String,
        coded: bool,
        nested: bool,
    }
    if checked(text).is_err() {
        return Vec::new();
    }
    let (mut lists, mut quotes, mut code) = (0usize, 0usize, 0usize);
    let mut open: Option<Open> = None;
    let mut out = Vec::new();
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        let top = lists == 1 && quotes == 0 && code == 0;
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes = quotes.saturating_sub(1),
            Event::Start(Tag::CodeBlock(_)) => code += 1,
            Event::End(TagEnd::CodeBlock) => code = code.saturating_sub(1),
            Event::Start(Tag::List(_)) => {
                lists += 1;
                if lists == 2
                    && let Some(item) = open.as_mut()
                {
                    item.nested = true;
                }
            }
            Event::End(TagEnd::List(_)) => lists = lists.saturating_sub(1),
            Event::Start(Tag::Item) if top => {
                let line = text[range.start..]
                    .find('\n')
                    .map_or(text.len(), |at| range.start + at);
                open = Some(Open {
                    line,
                    first: String::new(),
                    rest: String::new(),
                    coded: false,
                    nested: false,
                });
            }
            Event::Text(more) if top => {
                if let Some(item) = open.as_mut() {
                    if range.start < item.line {
                        item.first.push_str(&more);
                    } else {
                        item.rest.push_str(&more);
                    }
                }
            }
            Event::Code(_) if top => {
                if let Some(item) = open.as_mut() {
                    if range.start < item.line {
                        item.coded |= !item.first.contains(':');
                        item.first.push(' ');
                    } else {
                        item.rest.push(' ');
                    }
                }
            }
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph) if top => {
                if let Some(item) = open.as_mut() {
                    item.rest.push(' ');
                }
            }
            Event::End(TagEnd::Item) if top => {
                if let Some(item) = open.take() {
                    let (name, prose) = match item.first.split_once(':') {
                        Some((name, after)) if !item.coded => {
                            (name, format!("{after}{}", item.rest))
                        }
                        _ => (item.first.as_str(), String::new()),
                    };
                    out.push(Item {
                        name: name.trim().to_owned(),
                        prose: prose.trim().to_owned(),
                        nested: item.nested,
                    });
                }
            }
            _ => {}
        }
    }
    out
}
```

The first line is bounded by the source, as `method.rs`'s `engines` reads
an Engine item by its offsets, since the parser's events alone do not say
where a line ends: a tight item's paragraph has no events, a code span run
over two lines is one event, and a thematic break gives no break.

`check.rs` takes the Morphology's rules out of `song` into a function of
their own, called where `song` is:

```rust
/// The Morphology's two makings, each a top-level item named exactly so.
const HOROLOGICAL: &str = "Horological Transmutation";
const SONIC: &str = "Sonic Transmutation";

/// What an entry's Morphology holds of its makings: the Horological
/// Transmutation once, the Sonic Transmutation once exactly when the entry
/// has a song, each a line of prose after its name. An entry with no
/// Morphology is held to no Horological Transmutation, and a song's making
/// is asked of it all the same.
fn morphology(at: &str, entry: &Entry) -> Vec<String> {
    let crafting = entry
        .sections
        .iter()
        .find(|(label, _)| *label == "Morphology")
        .map(|(_, text)| text.as_str());
    let items = markdown::items(crafting.unwrap_or(""));
    let named = |name: &str| items.iter().filter(|item| item.name == name).collect::<Vec<_>>();
    let (horological, sonic) = (named(HOROLOGICAL), named(SONIC));
    let mut out = Vec::new();
    if crafting.is_some() && horological.len() != 1 {
        out.push(format!(
            "{at}/crafting.md: its Morphology holds one Horological Transmutation, a line of prose after its name"
        ));
    }
    match (&entry.facts.song, sonic.len()) {
        (Some(_), 1) | (None, 0) => {}
        (Some(_), _) => out.push(format!(
            "{at}/crafting.md: an entry with a song says how it was made, once, in its Morphology's Sonic Transmutation"
        )),
        (None, _) => out.push(format!(
            "{at}/crafting.md: a Sonic Transmutation stands beside a [song] in entry.toml, and this entry has none"
        )),
    }
    for item in horological.into_iter().chain(sonic) {
        // Until Part 5: the nested form, an item whose list stands for its
        // prose, as the entries published before Part 3's merge hold it.
        if item.prose.is_empty() && !item.nested {
            out.push(format!("{at}/crafting.md: its {} gives its prose after the colon", item.name));
        }
    }
    out
}
```

From Part 5 the loop refuses the nested form, with its own message:

```rust
    for item in horological.into_iter().chain(sonic) {
        if item.nested {
            out.push(format!(
                "{at}/crafting.md: its {} is a line of prose, with no list under it",
                item.name
            ));
        } else if item.prose.is_empty() {
            out.push(format!("{at}/crafting.md: its {} gives its prose after the colon", item.name));
        }
    }
```

`render` checks the sources before it writes (`check::check(root)?`), so
every made-up Morphology in a test that renders or checks is held to these
rules: Task 3.1 gives each one a Horological Transmutation, and Task 5.1
makes each one flat.

A builder who finds a type or a name otherwise in the code adapts the code
and keeps the rule and the messages.

### The rendering's rule in the prose

Decided 2026-12-16 by the re-plan; the spec is silent here. The Method page
(`site/copy/method.md`, "The rendering's rule") says that the face and the
song each carry the mark by a rule stated in their own *Parametric encoding*
item, and that the entry states enough to work the rule again from the mark
and find its values in the face or the song. The spec's flat form leaves no
item under a Transmutation, and it names, among the Horological
Transmutation's sentences, "how the sigil's numbers or letter-wheel rule
live in its geometry", and among the Sonic's, how the rule lives in the
music, with any departure the recording makes. So:

- In each Transmutation, one of its sentences (two where the rule has a
  clause for the formula and one for the wish) states the rule in plain
  words: its reading, its carrier, its origin, which way forward runs, its
  scale, and how the formula enters; for the song, also any departure of
  the recording, by line. For a Spare Direct face it says which count
  enters which feature. The sentence counts among the Transmutation's two
  to four (the song's two to three). Where a song's rule reads the letter
  wheel's mark and its entry's Symbolic Reduction holds none, as where the
  face was built before the mark, the Sonic Transmutation gives both
  clauses directly before its rule, as the routine has it today. A song
  made from counts keeps its rule by counts and gains no mark.
- The rule's constants stand as the rule needs them, in words or numerals,
  and a unit is spelled out ("a tenth of a point per position"), never
  abbreviated. What the rule does not need, a color's hex code, a stroke's
  width, an angle to a decimal, a timing, is left to the kept code.
- Part 3 brings the Method page's sentence on where the rule stands, the
  glossary's definitions that place it in a *Parametric encoding* item, and
  the routine's and `docs/site.md`'s accounts of it true for both forms.

Reason: the Method page's promise is published, and the spec keeps the
Method page true for the Symbolic Reduction in the same way; the flat form
keeps the rule as one of its sentences, and nothing else of the spec's form
changes.

### The genre's handoff

Decided 2026-12-16 by the re-plan; the spec predates the handoff.
destination-metadata-schema (merged) has the entry routine read the genre
of a song from the *Lineage and voice* item of `song-crafting.md`, to give
`[song]` its `style` (`docs/new-entry.md`; `craft/docs/workflows.md`;
`suno-sigils`). In the flat form that item is gone: the Sonic
Transmutation opens on the song's genre or form and its feel, which the
spec puts first among its contents, and the routine reads the genre there.
The rest of the handoff holds as it is: the skill names the genre where the
audited keeper makes it clear, the routine reads it with the keeper's
credit, and where the two leave the genre unsettled `style` is left out and
the gap reported. Part 3 moves the routine, the skill, and the map
together. Reason: the handoff keeps its source and its caution, and one
sentence holds it.

### The entries the rewrite covers

Decided 2026-12-16 by the re-plan, for the operator's word. The spec names
fifteen entries. Six more were published after it, each in the nested form:
Diastole (`entries/3-diastole`), Lamina (`entries/4-lamina`), Efflux
(`entries/5-efflux`), Interval (`entries/6-interval`), Tincture
(`entries/7-tincture`), and Tryst (`entries/7-tryst`), each with a song, so
that nine of the twenty-one have one. The operator's decision of 2026-12-08
is that every published entry is rewritten, and the spec applied it to
Calx, published after the design was written. The rule for a re-pass of voice (`docs/new-entry.md`, "Passing
a published entry again against the voice") is that it runs under a design
the operator approved which names the entries it covers, and that no design
is called on again for other entries. So the plan lists the six with the
fifteen for Part 4, and **Part 4 is slung only after the operator's word
naming them**, which the Mayor asks for and records on the change's epic;
Task 4.1 records it beside the spec's list, and stops if the epic holds
none. An entry published in the nested form after this plan and before
Part 3 merges is named the same way, and Task 4.3 rewrites it. Once Part 3
merges, the craft writes the flat form, and a draft in the nested form is
brought to it by the entry routine at publication.

Reason: the plan keeps the operator's intent, every published entry, and
the re-pass's rule, that the operator names what a re-pass covers; neither
is the plan's to set aside.

**A reduction's missing field** goes to the operator with the list, and
Part 4 waits for that word too. The spec's flat Symbolic Reduction gives,
under Spare Direct, each clause's kept letters and count, the core
payload's count, and the full unique set with its count. Some early entries
publish only part of this (Datum Zero no clauses; Panthera no full unique
set and no core payload's count), and one may not say which count enters
which feature of its dial. A re-pass supplies nothing the published entry
lacks. The plan proposes, and Part 4's briefs are written to: a field the
Method page's rule gives from the published statement alone (each letter
kept once, then counted) is worked and given, since it restates the
published statement and adds no fact; a field or a correspondence that
needs a choice the published entry does not record, such as where a clause
divides, is left out of the item, listed by the writing task, and read by
the second reader, whose report the Mayor brings to the operator. If the
operator's word differs, the Mayor has Part 4's briefs changed to it
before the part is slung. Reason: the first restates and the second would
invent, and which of the spec's fields an old entry may go without is the
operator's to say.

## Review Focus

What the spec implies that no one task's tests show by themselves. Each
line's test is added to the task that owns it.

1. **No anchor lost.** After Part 2, every station anchor that a published
   entry's head links (`/wheel/<name>/#<anchor>`) resolves on its page
   (Task 2.5's browser test walks every entry's station link).
2. **The strand said once.** No page holds a strand's heading twice for one
   station, on a phone or wide (Task 2.2).
3. **The statement searched once.** In `search.json`, an entry's record
   holds its statement's words exactly once (Task 1.3).
4. **Unison stays apart.** No surface gives Unison a number or a station
   (Tasks 1.1, 2.3).
5. **The rewrite adds nothing.** A second reader holds each rewritten
   Morphology beside the published one for any fact the code or the
   recording does not bear out, and for anything of a wear (Task 4.4).
6. **Every page is whole at every merge.** Each part leaves `bin/check`
   passing and every published page coherent when it merges, though a
   later part may change that page again.
7. **No circle reads a contradiction.** After Part 3, the voice reference's
   clause, the craft's skills, the routine, and the check all give the flat
   form, and none asks for a list under a Transmutation (Task 3.3's
   reading).
8. **The Method page stays true.** Each rewritten Transmutation states its
   rule enough to work again, from the counts or from the mark, and the
   second reader works it again (Tasks 4.1 to 4.4).
9. **No nested Morphology is left when the check refuses it.** Part 5's
   check passes on `main` because Task 4.3 found no entry in the nested
   form; a newly published entry arrives flat after Part 3.

## Parts, in order

Rewritten 2026-12-16 by the re-plan, in place of this section's text of
2026-12-08; [Revision of 2026-12-16](#revision-of-2026-12-16) gives what
moved under it.

Five parts, all escapewheel.org's. Parts 1 and 2 are merged (Part 1 as
`a6c12e6`, Part 2 as `c74d432e`) and published. Parts 3 to 5 carry the
Morphology, each merged before the next begins, by expand and contract
(library record, 1): Part 3 sets the new form as the rule, in the site's
check, the voice reference, the craft's skills, and the routine, while the
check still accepts the nested form; Part 4 rewrites every published entry
that holds the nested form; Part 5 refuses the nested form and records the
change. The operator's order of 2026-12-08 put the Morphology after the
pages that show the Wheel, which holds.

Why the rule moves before the entries: the crafting circle reads the craft
and the voice reference from a checkout that follows this repository's
`main`, brought to it at each circle's opening (`craft/README.md`, "Loading
the skills"). Six entries were published in the nested form while this
change waited. Once Part 3 merges, each new draft is written in the flat
form, so the rewrite's list closes, and no circle reads a voice reference
that its skill contradicts, since the two change in one merge.

Parts 3 and 5 change `craft/`, so their patches are merged outside the
crafting circle's hours, which the Mayor keeps (`craft/AGENTS.md`). Part 4
changes no file under `craft/`. Part 4 is slung only after the operator's
word naming the entries beyond the spec's fifteen, and their word on a
reduction's missing field
([The entries the rewrite covers](#the-entries-the-rewrite-covers)).

**The welcome, Part 4 of 2026-12-08, is withdrawn.** It replaced the second
paragraph of `site/copy/door.md`, the paragraph on the guard the mind keeps.
The operator's decision of 2026-12-13 (16:29Z) published a new welcome
that supersedes the text of 2026-12-07, including how it described the
guard, and home-page-cards built on it; `docs/site.md` and ADR 0019's
amendment of 2026-12-13 record it. The paragraph no longer stands, and the
Mayor's note of 2026-12-13 on the epic is that no part overwrites the
operator's published words. Nothing of it is built. Its decision of
2026-12-08 is the operator's, on a text the operator has since replaced,
and this plan records it nowhere else.

**Carried from the change's epic.** The operator decided on 2026-12-13
(07:42Z) that escapewheel.org gains station pages, and that any work on how
a page shows a station's several faces is taken over by that layer. Parts 3
to 5 change no page's layout, so none of it falls to them.

**What this plan no longer covers:** the craft's pin in sigil-workings.
The circle's checkout follows `main`, so a merge of Part 3 or Part 5 is
live at the next circle's opening, and no deploy step in sigil-workings
remains. Each part's site change reaches escapewheel.org by
`target/bin/site publish` from the seed's canonical `main`, as for Parts 1
and 2.

### Part 1: escapewheel.org, the entry pages: station-first names, the head, and the Formulation said once

Repository escapewheel.org, `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, public,
default branch `main`, rig `escapewheel.org`. Built by the dispatched path
over one convoy of Tasks 1.1 to 1.4 in order, with `bin/check` at publish's
preflight. The part changes how every surface names an entry by number, the
entry's head, and the Formulation's text, and nothing of the Wheel's pages'
layout. The ledger's own station links (`unit`, `faces_linked`) keep
today's form until Part 2 rewrites them. The part is done when the four
tasks are on `main` and `bin/check` passes there.

**Requirements**

1. One function names an entry station-first, `№ <n> <Station> · <Face>`,
   or by its name alone for a face with no station, on the tag pages,
   `/install/`, `/approaches/`, an entry's `<title>`, the alone page, the
   door's label, the feed's entry titles, and `llms.txt`, as HTML and as
   Markdown.
2. An entry's head shows its breadcrumb ending at its strand, the line
   `№ <n> · <Station>` linked to the station's anchor, and the face's name
   as its `<h1>`; the twin opens with `# <Face>` and keeps the strand before
   the station in its place line.
3. The Formulation is set without its opening quote on the page, in the
   twin, and in the feed; an empty one is not set; the statement enters the
   search text once.
4. ADRs 0008 and 0018 and `docs/site.md` say what the site now does, with
   the operator's decision of 2026-12-08 beside the earlier ones.

#### Task 1.1: the station-first name, on every surface that numbers an entry

**Covers:** 1

**Files:**
- Modify: `tools/site/src/render.rs` (`titled`, `numbered`, `numbered_at` replaced by `named`; their callers in `alone_page`, `tag_page`, `install_page`, `approaches_page`, `door`, `describe`, `feed`, `twin::tag`, `twin::install`, `twin::approaches`, `twin::llms`, and the entry `<title>` in `render`)
- Modify: `design/components/85-tags.css` only if the tag row's number needs a style it lacks
- Test: `tools/site/tests/render.rs`

**Brief:**

Read this plan's Global Constraints and "The station-first name", and the
spec's "Station-first numbering across twins and listings". Write `named` as
given. Replace each call of `titled`, `numbered`, and `numbered_at` outside
the Wheel's map and ledger with
`named`. Those callers (`map_faces`, `unit`, `faces_linked`,
`faces_linked_md`, `twin::wheel_page`, and `twin::part`) keep `titled` and
`numbered` as they are, and Part 2 removes both with them. Replace each
other call with
`named(entry, parts).0` for HTML and `.1` for text. An entry's `<title>`
becomes `№ 1 Strength · Marrow · escapewheel.org`, and Unison's stays
`Unison · escapewheel.org`. The tag page's row sets the number with its
station's name and the face's name alone as the link, as "The station-first
name" gives it. `describe`'s fallback for an entry with no place gives the
face's name.

Tests, in `tools/site/tests/render.rs`, over `common::chords` and a face
with no station (`common::apart`): `an_entry_is_named_by_its_station_first_wherever_it_is_numbered`
(the tag page, `/install/`, `/approaches/`, the entry's `<title>`, the alone
page's `<title>` and `<h1>`, the door's `aria-label`, the feed's `<title>`,
and `llms.txt`, each holding `№ <n> <Station> · <Face>` for a single face
and for each face of a chord), and
`a_face_with_no_station_is_named_alone_everywhere` (the same surfaces,
Unison's name with no `№`). Rewrite the existing assertions that hold the
old forms, as the spec's Verification lists them, to the new ones.

Verify: `cargo test -p site`, `cargo clippy --all-targets -- -D warnings`,
and `cargo fmt --check` pass; `bin/check` passes.

Commit: `Name every numbered entry by its station first, as № 1 Strength · Marrow`.

- [ ] **Step 1: the two tests**, run; expected: fail on the old forms.
- [ ] **Step 2: `named`, and each caller moved to it.**
- [ ] **Step 3: the old assertions brought to the new forms**, the tests run; expected: pass.
- [ ] **Step 4: `bin/check`**; expected: `bin/check: everything passes`.
- [ ] **Step 5: commit.**

#### Task 1.2: the entry's head

**Covers:** 2

**Files:**
- Modify: `tools/site/src/render.rs` (`entry_page`'s head, `text_of`'s list, `twin::entry`'s opening and place line)
- Modify: `design/components/40-entry.css` (`.entry-head .number` gives way to `.station-id`)
- Test: `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read the spec's "Entry head (upper left)". The head is the breadcrumb, then
`<div class="station-id"><span class="number">№ 1</span> · <a href="/wheel/hub/#strength">Strength</a></div>`,
then `<h1>Marrow</h1>`. The breadcrumb keeps its links to the domain and
the pass, and ends with the strand as plain text (`Charging`, or
`Charging, by the five vāyus`). Where the part has no braid it ends at the
pass, or at the domain. A face with no station keeps its breadcrumb to
`/wheel/#station-not-yet-known` and has no `.station-id`. `text_of` strips
`<div class="station-id"` to `</div>` in place of `<div class="number"`.
`.station-id`'s number is mono tabular figures at `--type-number` in quiet
ink, and its name bold Source Serif 4 at `--type-lead`, as the spec gives.
The twin opens `# Marrow` and its place line keeps the strand before the
station with `№ 1 Strength` in it (ADR 0017).

Tests: `an_entry_head_names_its_station_by_number_above_the_face` (HTML: the
breadcrumb ends at the strand with no station link in it; `.station-id`
links `/wheel/hub/#strength`; the `<h1>` is the face's name),
`an_entry_twin_opens_on_the_face_with_its_station_in_the_place_line`,
`a_face_with_no_station_has_no_station_line` (Unison), and
`a_station_name_does_not_enter_its_faces_search_text`. In
`tools/frames/test-site.mjs`, the entry head's measures read `.station-id`
where they read `.number`.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Set an entry's station above its face, number first, and end the breadcrumb at the strand`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the head, the twin, `text_of`, and the style.**
- [ ] **Step 3: the tests and the browser test brought to the head**; expected: pass.
- [ ] **Step 4: `bin/check`**, then commit.

#### Task 1.3: the Formulation said once

**Covers:** 3

**Files:**
- Modify: `tools/site/src/source.rs` (`Entry::commentary`)
- Modify: `tools/site/src/render.rs` (`entry_page`'s sections, `twin::entry`, `feed_content`, `text_of`'s list and its comment)
- Test: `tools/site/src/source.rs` (unit), `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read this plan's "The Formulation's commentary" and the spec's "Formulation
without repeated Statement of intent". Add `Entry::commentary`. In each of
the three renderers, the Formulation's text is `commentary()`, and no
Formulation is set where it is empty. The page's loop over
`entry.sections` substitutes it for the `Formulation` label alone. Remove
`("<blockquote class=\"statement\"", "</blockquote>")` from `text_of` and
the sentence of its comment that says the Formulation holds the statement's
words.

Tests. In `source.rs`:
`the_commentary_is_the_formulation_without_its_opening_quote`,
`a_formulation_of_a_quote_alone_has_empty_commentary`,
`a_later_quote_stays_in_the_commentary`. In `tests/render.rs`:
`the_formulation_does_not_repeat_the_statement` (page, twin, feed: the
statement's words stand under `Statement of intent` and not under
`Formulation`), `a_formulation_of_a_quote_alone_is_not_set` (no
`id="formulation"` on the page, no `## Formulation` in the twin, no
`<h2>Formulation</h2>` in the feed), and
`an_entry_search_record_holds_its_statement_once`. In
`tools/frames/test-site.mjs`, the list of an entry's section anchors that
holds `#formulation` stays as it is for the published entries, all of
whose Formulations hold commentary; add the assertion that
`/entries/1-marrow/`'s `#formulation` section does not contain
`THIS MY WISH ANIMAL VITALITY` and its Statement of intent does.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Set the Formulation without the statement the entry already shows, and search the statement once`.

- [ ] **Step 1: the unit and render tests**, run; expected: fail.
- [ ] **Step 2: `commentary`, the three renderers, `text_of`.**
- [ ] **Step 3: the tests**; expected: pass. Then `bin/check`, and commit.

#### Task 1.4: the records and the site's account

**Covers:** 4

**Files:**
- Modify: `docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md`, `docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md`, `README.md` (their index rows), `docs/site.md`

**Brief:**

Read the spec's "Operator decisions" and "Architectural Decision Records",
and `docs/site.md` whole. ADR 0008 gains `Amended 2026-12-08`: the number
belongs to the station wherever an entry is named by it, with the
operator's decision of 2026-12-08 and its reason as the spec gives it (Part
2 adds the layout to the same amendment). ADR 0018 gains `Amended
2026-12-08`: the head's station line and the breadcrumb ending at the
strand, the Formulation set without its opening quote everywhere, and the
statement now searched from under the art, with the operator's reason, and
the sentence that the head's statement is left out of search recorded as
superseded. `docs/site.md`'s account of an entry's head, its Formulation,
the search text, and the numbering of listings is brought true, each change
beside the decision it supersedes.

Verify: `sh tools/test/test-adr-index.sh` passes; `bin/check` passes; a
reading of the two records and `docs/site.md` finds no sentence the site no
longer bears out about the head, the Formulation, search, or numbering.

Commit: `Record the station-first name, the entry's head, and the Formulation said once`.

- [ ] **Step 1: the two records and the index.**
- [ ] **Step 2: `docs/site.md`.**
- [ ] **Step 3: `bin/check`**, then commit.

### Part 2: escapewheel.org, the Wheel's map and its domain pages

Repository escapewheel.org, rig `escapewheel.org`, as Part 1. Built over
one convoy of Tasks 2.1 to 2.5 in order, after Part 1 is merged. It
replaces `/wheel/`'s map of passes and faces with the five zones'
directory, and sets every station on a domain's page by one cell, read as
one column on a phone. Between Tasks 2.1 and 2.3 the marker `Coming soon`
may stand on both `/wheel/` and a domain's page. The part is merged whole,
so no published page shows it twice. The part is done when the five tasks
are on `main` and `bin/check` passes there.

**Requirements**

1. Every station on a domain's page, made or not, single or chord, stands in
   the one cell this plan gives, its number on the station, each face named
   under its own dial, its anchor kept.
2. Below 721 px a braided pass is one column in the Wheel's sequence, its
   two strands' headings a legend above it, and each station's strand shown
   by its `.strand-of`, said once.
3. `Coming soon` stands beside the station after the frontier by sequence,
   on its domain's page alone.
4. `/wheel/` is the head, the dial with its key, the five zones' directory,
   and `Station not yet known`; its twin, description, `llms.txt` line, and
   search record say so.
5. A domain's twin names each made station `№ <n> **<Station>** (<strand>): <faces> — <line>`.
6. The specimen shows the directory and the cell; ADRs 0008 and 0019 and
   `docs/site.md` are brought true; the browser tests hold the new layout
   in light and dark, at 390 px and 1280 px.

#### Task 2.1: the station cell on a domain's page, and Coming soon by sequence

**Covers:** 1, 3

**Files:**
- Modify: `tools/site/src/render.rs` (`ledger`'s `Page` mode, `station_item`, `stations`, `part_page`, `soon_station`)
- Modify: `design/components/70-wheel.css`, `design/components/72-chord.css`
- Test: `tools/site/tests/render.rs`

**Brief:**

Read this plan's "The station cell" and "Coming soon", and the spec's
"Unified station cell", "The cell's markup contract", and "Coming soon".
Write one function `cell(station, strand, entries, soon, links) -> String`
that both `ledger`'s `Page` mode and `station_item` call, setting the
markup given. `part_page` computes `soon_station(parts, entries)` once and
passes it down, so `part_page` takes `parts`. The styles: the outer grid
`9px minmax(0, 1fr)` with `column-gap: var(--space-3)`, the breath at
`margin-top: calc((1lh - 9px) / 2)`, `.station-head` on one line,
`.station-num` mono tabular figures at `--type-note` in quiet ink with an
8 px gap, `.station-faces` as given. Retire `.ledger.faced`, the `.faces`
grid's rules, and the station's `.entry-link` rules where only the domain
pages used them. `.map-faces` and `Ledger::Map` stay until Task 2.3.

Tests: `a_station_is_one_cell_whether_it_holds_no_face_one_or_a_chord`
(over `common::chords`: the three forms, each `li` keeping its `id`, the
number on the station, each face named under its dial with no number),
`an_unmade_station_has_no_number`,
`coming_soon_stands_beside_the_station_after_the_frontier_by_sequence`
(frontier in the Hub; the marker on the next `seq`'s station, once across
all five pages), `no_station_is_marked_when_none_carries_the_next_sequence`.
Rewrite the domain-page assertions of `tests/render.rs` that hold the old
`turn` markup.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes but for the
browser tests that Task 2.2 rewrites. Run `node tools/frames/test-site.mjs`
and note which fail, in the commit's body.

Commit: `Set every station of a domain's page in one cell, numbered as the station's`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `soon_station`, `cell`, and the two callers.**
- [ ] **Step 3: the styles.**
- [ ] **Step 4: the tests**; expected: pass. Then commit.

#### Task 2.2: a pass as one column on a phone

**Covers:** 2

**Files:**
- Modify: `design/components/70-wheel.css`
- Test: `tools/frames/test-site.mjs`

**Brief:**

Read the spec's "Responsive ledger (desktop vs. phone)" and this plan's
"The station cell". At `≥ 721 px` the ledger keeps its two columns and its
center hairline. Below, `.turns` is one column in source order, which is
the Wheel's sequence; the two `.strand-head`s stand stacked above it as a
legend; `.strand-of` shows at the station head's right in quiet uppercase
mono, with no second copy of the strand written anywhere. Rewrite the
ledger's browser tests (`test-site.mjs`, the ledger's measures near
`turns`, `columns`, `across`, `paired`): wide, each strand is one column
and a clearing and the charging after it share a row; at a phone's width,
every station stands in one column, left edges equal, tops increasing in
the Wheel's sequence, each `.strand-of` visible once, and no strand's
heading appears twice in one station's text. Rewrite the chord's measures
(`.faces`, `#calcination .faces .well`) to `.station-faces`: a chord's
dials are one size, at `--geometry-face-small`, and two stand in one row
at 390 px.

Verify: `node tools/frames/test-site.mjs` passes against a fresh render;
`bin/check` passes.

Commit: `Read a pass as one column on a phone, each station's strand shown once`.

- [ ] **Step 1: the browser tests rewritten**, run; expected: fail at a phone's width.
- [ ] **Step 2: the styles.**
- [ ] **Step 3: the browser tests**; expected: pass. `bin/check`, then commit.

#### Task 2.3: `/wheel/` as the five zones' directory

**Covers:** 4

**Files:**
- Modify: `tools/site/src/render.rs` (`domains` replaced by `zones`; `figure`'s frontier line; `map_faces`, `Soon`, `SOON`'s map uses, `Ledger::Map`, `in_rows`, `unit`'s map form removed; `twin::wheel_page`; the `/wheel/` page's description; `twin::llms`'s line; `text_of`'s comment)
- Modify: `design/components/70-wheel.css` (the directory; the map's rules removed)
- Modify: `tools/test/chord-site.sh`, `tools/test/chord/` (only where they set what the map showed)
- Test: `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read the spec's section 1 whole. The page is `<header class="part-head
wheel-head">`, then the figure, then `<section class="zones">` with the Hub
row (`.zone-hub`) and `<div class="quarters">` of four cells, then
`.apart`. Each zone's heading is a link to its page holding the kicker
(`The Hub · Spirit`, `Quarter I · Air · Dawn`), the name, and `→`; then
its italic theme; then, where the frontier stands in it, one status line
`Standing at <a href="…#sunnata">№ 10 Suññatā</a> · <a href="/wheel/hub/#pass-2-the-mind">Pass 2 · The mind</a>`
(the group's full name; for a group with no pass number, its name); then,
for a Quarter that still lists anchor seeds, its seeds as today. The key's
frontier line reads `Where the Wheel stands: <a>№ 10 Suññatā</a>, in The
Hub · Pass 2 · <a>Diaphane</a>` (each face of the station linked, joined by
` · `). The styles: the directory below a `1px solid var(--color-ink-quiet)`
rule; the Hub full width with a hairline below; the Quarters a 2×2 grid at
`≥ 721 px` with a center hairline, one column below; the arrow takes
`--color-accent` on hover with the name. The twin lists the five domains
with links, aspects, themes, and seeds, where the Wheel stands as
`№ 10 **Suññatā**`, and `Station not yet known`. The page's description and
`llms.txt` line describe the map of the five domains and say that each
domain's page holds its stations and faces.

Tests: `the_wheel_page_is_the_five_zones_directory_with_no_ledger` (no
`.ledger`, no `.turn`, no `.map-faces`, five zone links in canonical
order, `.apart` after `.zones`), `the_frontier_is_named_station_first_in_the_key_and_its_zone`,
`a_quarter_shows_its_seeds_until_its_toml_drops_them`, and
`the_wheel_twin_mirrors_the_directory`. Rewrite the `/wheel/` assertions
that hold the map. In `test-site.mjs`, replace the map's dial measures with
the directory's: at 1280 px the Quarters are two columns, at 390 px one,
and every zone link reaches its page.

Verify: `cargo test -p site`, clippy, fmt; `node tools/frames/test-site.mjs`;
`sh tools/glossary-links.sh diff` read (term links move from `/wheel/` to
the domain pages, and each first use on a page still links once);
`bin/check` passes.

Commit: `Make the Wheel's page a map of its five domains, leading to each`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `zones`, the key's line, and the map's code removed.**
- [ ] **Step 3: the twin, the description, `llms.txt`.**
- [ ] **Step 4: the styles, the fixtures.**
- [ ] **Step 5: the tests and the glossary diff**; expected: pass, and every moved link read. `bin/check`, then commit.

#### Task 2.4: a domain's twin, station first

**Covers:** 5

**Files:**
- Modify: `tools/site/src/render.rs` (`twin::part`'s station line)
- Test: `tools/site/tests/render.rs`

**Brief:**

Read the spec's "Station-first numbering across twins and listings". A made
station's line is
`- № 4 **Dissolution** (Clearing, by solve): [Meniscus](/entries/4-meniscus/index.md) — <line>`,
a chord's faces joined by `, `, the links unnumbered, and the line after
` — ` where the station has one. An unmade station's line keeps today's form.

Tests: `a_domain_twin_names_its_made_stations_number_first_with_their_faces`
(a single face and a chord), `an_unmade_station_keeps_its_line_in_the_twin`.
Rewrite the twin assertions that hold the old form (the spec's Verification
names them).

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Write a domain's twin station first, each face linked by its name`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the line**, the tests; expected: pass. `bin/check`, then commit.

#### Task 2.5: the specimen, the records, and the pages proven whole

**Covers:** 6

**Files:**
- Modify: `design/specimen/specimen.html` (and its stylesheet only if needed), `design/README.md` (where it describes the map)
- Modify: `docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md`, `docs/adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md`, `README.md`, `docs/site.md`
- Test: `tools/frames/test-site.mjs`

**Brief:**

Add the directory and the cell to the specimen beside what it shows, every
pair in `design/contrast.json` still valid. ADR 0008's amendment of
2026-12-08 gains the layout: one cell for every station, each face named
under its dial, one column below 721 px, `Coming soon` on the domain's page.
ADR 0019 gains `Amended 2026-12-08`: `/wheel/` is the map of the five
domains, and the passes and stations stand on their domains' pages alone.
`docs/site.md`'s account of the Wheel's page, the domain pages, the marker,
and the map's rows is brought true. Add to `test-site.mjs`, at 390 px and
1280 px, in light and dark: no horizontal overflow on `/`, `/wheel/`,
`/wheel/hub/`, `/wheel/west/`, and `/entries/1-marrow/`; and every entry's
`.station-id` link resolves to an element with that `id` on its domain's
page.

Verify: `target/bin/tokens check design/tokens.json --dark
design/tokens.dark.json --pairs design/contrast.json` passes;
`sh tools/test/test-adr-index.sh` passes; `bin/check` passes. Take the
review pack's screenshots of `/`, `/wheel/`, `/wheel/hub/`, `/wheel/west/`,
`/entries/1-marrow/`, `/entries/2-calx/`, and `/entries/9-unison/` at both
widths in both themes, for the patch's review.

Commit: `Show the directory and the cell in the specimen, and record the Wheel's pages`.

- [ ] **Step 1: the specimen, the tokens check.**
- [ ] **Step 2: the records, the index, `docs/site.md`.**
- [ ] **Step 3: the browser tests**, run; expected: pass.
- [ ] **Step 4: `bin/check`, the screenshots**, then commit.

### Part 3: escapewheel.org, the Morphology's short form made the rule, in the check, the voice, and the craft

Repository escapewheel.org, `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, public,
default branch `main`, rig `escapewheel.org`. Built by the dispatched path
over one convoy of Tasks 3.1 to 3.4 in order, with `bin/check` at publish's
preflight. The part sets the Morphology's flat form as what a new entry
holds: the check reads it and still accepts the nested form, and the voice
reference, its companion, the craft's skills, the entry routine, the Method
page, and the glossary give it. It rewrites no entry. It changes `craft/`,
so its patch is merged outside the crafting circle's hours. The part is
done when the four tasks are on `main` and `bin/check` passes there.

**Requirements**

1. `site check` reads a Morphology's top-level items: one Horological
   Transmutation in every entry that has a Morphology, a Sonic
   Transmutation once exactly when the entry has a song, each with prose
   after its colon; an item in the nested form still passes; the unit test
   over `entries/` holds every published entry to a Morphology with one
   Horological Transmutation; the tests' made-up Morphologies hold one.
2. The voice reference's Morphology clause states the flat form as what to
   write, with the operator's decision of 2026-12-08 and its reason beside
   the earlier decisions it supersedes, and its Song paragraph places a
   recording's departure in the Sonic Transmutation; the companion holds a
   Morphology pair for Gnomon, which `site check` reads.
3. The craft's skills write the face's Morphology and `song-crafting.md` by
   the voice reference's clause, which each names and none restates, and
   read an earlier working's rule from its Transmutation in either form;
   the map moves with them.
4. The entry routine, the Method page, the glossary, `docs/site.md`, and
   ADR 0011 say what the site now holds, true of both forms while both
   stand: the flat form as the rule, the nested form on the entries
   published before this part's merge until they are rewritten, the
   rendering's rule in the Transmutation's prose, and the genre read from
   the Sonic Transmutation.

#### Task 3.1: the check reads the Morphology's flat items, and still the nested ones

**Covers:** 1

**Files:**
- Modify: `tools/site/src/markdown.rs` (`Item`, `items`; the unit test over `entries/`), `tools/site/src/check.rs` (`morphology`, called beside `song`; the Sonic count leaves `song`)
- Modify: `tools/site/tests/common/mod.rs` (`unkept_entry`'s and `song`'s made-up Morphology), `tools/test/chord-site.sh` (its made-up `crafting.md`)
- Test: unit tests in `markdown.rs`; `tools/site/tests/check.rs`; `tools/site/tests/render.rs`

**Brief:**

Read this plan's Global Constraints and "The flat Morphology item", and the
spec's "Morphology: new style and structure", whose "How the check reads the
list" this task builds. Write `Item` and `items` in `markdown.rs` and
`morphology` in `check.rs` as that section gives them, with the loop that
still passes the nested form. Remove the Sonic Transmutation's count from
`song` and the last clause of its doc comment; `morphology` holds it now,
and still refuses an entry with a song and no `crafting.md`.

Rewrite `markdown.rs`'s
`every_published_morphology_names_its_horological_transmutation` over
`items`: every directory of `entries/` has a readable `crafting.md`, which
holds exactly one item named `Horological Transmutation`, with prose or
with a list under it. (`grouped` finds only the nested form, so the test as
it stands would fail at Part 4's first rewritten entry, and it passes over
an entry with no `crafting.md`.) Leave `grouped`, `GROUPS`, `SONIC`, and
`a_group_is_a_top_level_item_named_exactly_with_a_list_under_it` as they
are: Part 5 removes them.

`render` checks before it writes, so every made-up Morphology in a test
that checks or renders now needs one Horological Transmutation. Give each
one that lacks it the item `- Horological Transmutation: made up.`, or in
`tests/common/mod.rs`'s `song` and in `tools/test/chord-site.sh` the flat
form whole (`- Symbolic Reduction: made up.`, `- Horological
Transmutation: made up.`, `- Sonic Transmutation: made up, for the
tests.`). They stand at least in `tests/common/mod.rs` (`unkept_entry`,
`song`), `tests/check.rs` (the Engine tests near
`an_engine_names_a_method_with_a_section_and_no_authored_link`, which write
a Morphology of an Engine item alone, and the song's tests near
`a_songs_making_stands_beside_its_song_alone`), and `tests/render.rs` (the
Morphologies written near `Epsilonmorphology`, `Palette and material:
black`, and `Made up: for the tests`); `cargo test -p site` names any other.
Bring each assertion that reads those words, the Morphology's HTML, twin,
and feed item, to what the fixture now holds. A fixture that sets a nested
Transmutation to show how a list renders keeps it in this part.

Tests. In `markdown.rs`: `items_are_named_by_their_words_up_to_the_colon`
(plain and bold names, a code span within the prose, a prose that wraps
onto a second line, a tight item and a loose one),
`an_item_with_a_list_under_it_is_nested`,
`an_item_with_no_colon_on_its_first_line_has_no_prose` (each asserting the
`name` and the `prose`: a bare name; a name split across two lines; a colon
only in a later paragraph; a colon only after a heading, or after a
thematic break, that interrupts a tight item),
`a_code_span_is_no_part_of_a_name` (a name inside a code span that runs
onto a second line; a code span that runs onto the second line between the
name and its colon), `code_is_no_prose` (`Name:` followed only by a fenced
block, and only by a code span), and
`a_quote_and_a_nested_item_are_not_top_level_items`. In `tests/check.rs`:
`a_flat_horological_transmutation_passes`,
`a_morphology_without_a_horological_transmutation_is_refused`,
`an_entry_with_no_morphology_and_no_song_is_not_held_to_one`,
`an_empty_transmutation_is_refused` (Horological and Sonic, each `Name:`
with nothing after it, and each a bare name with no list, with the message
`gives its prose after the colon`),
`a_flat_sonic_transmutation_passes_beside_a_song`,
`a_sonic_transmutation_without_a_song_is_refused`,
`a_song_without_a_sonic_transmutation_is_refused` (with a Morphology that
lacks it, and with no `crafting.md`), and
`the_nested_form_passes_until_the_entries_are_rewritten`. In
`a_songs_making_stands_beside_its_song_alone`, the expected message loses
"with its list", and its case of a Sonic Transmutation's bare name moves to
`an_empty_transmutation_is_refused`, since the reader now counts a bare
name as the item and refuses it for its prose.

Verify: `cargo test -p site`, `cargo clippy --all-targets -- -D warnings`,
and `cargo fmt --check` pass; `sh tools/build-tool.sh site` then
`target/bin/site check` passes on the published entries, all still nested;
`bin/check` passes.

Commit: `Read the Morphology's Transmutations as flat items of prose, the nested form still accepted`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `items`, `morphology`, and the Sonic count moved out of `song`.**
- [ ] **Step 3: the unit test over `entries/`, the made-up Morphologies, and the assertions that read them.**
- [ ] **Step 4: the tests**; expected: pass. Build, `site check`, `bin/check`, then commit.

#### Task 3.2: the voice reference's Morphology clause and its model passage

**Covers:** 2

**Files:**
- Modify: `craft/voice/voice.md` (the Morphology clause under "An entry"; the Song paragraph's sentence on a departure), `craft/voice/voice-passages.md` (Gnomon's Morphology pair; "How a pair is read"), `tools/site/src/voice.rs` (`MODELED`, and its unit tests' made-up companions and counts)
- Modify: `tools/site/tests/common/mod.rs` (`COMPANION`), `tools/site/tests/check.rs` (the tests that read `COMPANION` by line)
- Test: `voice.rs`'s unit tests; `tools/site/tests/check.rs`; `target/bin/site check`

**Brief:**

Read this plan's Global Constraints (on `craft/` and on text the circle
reads), "The rendering's rule in the prose", and "The genre's handoff"; the
spec's "Morphology: new style and structure" and "Meta-level updates"; and
`craft/voice/voice.md` and `craft/voice/voice-passages.md` whole.

The Morphology clause is the one home of the Morphology's form
(`craft/AGENTS.md`, "One home for each rule"), and states it as what to
write: a sentence or two on what the face's name honors, then, for a song,
a paragraph on what its title names; then a flat list of `Engine:`,
`Symbolic Reduction:`, `Horological Transmutation:`, and, with a song,
`Sonic Transmutation:`, each a line of prose after its name. The Symbolic
Reduction gives, for Spare Direct, each clause's kept letters and count,
the core payload's count, and the full unique set with its count, and, for
the letter wheel, the two clauses with their kept letters and positions;
the statement stands under the art and is not repeated. The Horological
Transmutation gives in two to four sentences what the eye meets, how it
moves, the rule, and what stays in ambient mode. The Sonic Transmutation
gives in two or three sentences the song's genre or form and its feel
first, then the voice and what accompanies it, tempo in whole beats per
minute and key in plain terms, the arc in words, and the rule with any
departure. The rule's sentence is as "The rendering's rule in the prose"
gives it, one sentence or, where the formula and the wish each have a
clause, two; where a song's rule reads the letter wheel's mark and the
entry's Symbolic Reduction holds none, the Sonic Transmutation gives both
clauses directly before its rule, and a song made from counts keeps its
rule by counts. The exact values
are left to the kept code, which the page draws live and links as
`watchface.xml`; warmth comes from what is shown (clause 12), and an
impression is told as felt (clause 4). The clause keeps "true to the face's
code in every fact of form" and "true to the recording in every fact of
sound", keeps its reason of 2026-12-02 and 2026-12-06 whole, and records
beside it the operator's decision of 2026-12-08 and its reason as the spec
gives it, saying that it supersedes the nested form and that entries
published before it are rewritten to it. Its passing example becomes a
made-up sentence in the flat form, marked "made up" as other clauses mark
theirs, and Datum Zero's sentence is kept beside it as the earlier form's
example, still published until the rewrite; Part 5 replaces the made-up
sentence with a published one. Its failing example stays. In the Song
paragraph, "named in its Parametric encoding" becomes "named in its Sonic
Transmutation".

Gnomon's pair stands after its Formulation: a `fails` block that is a
spec-sheet dump of the made-up face, and a `crafting` block in the flat
form for the same face, which holds nothing the dump lacks and keeps its
rule's sentence. "How a pair is read" says that for a Morphology the
`fails` block is a specification and the block after it is the passage,
and the pair's notes (Kept, Reworded, Cut) follow it as the Reflections'
do. `MODELED` gains `"crafting"` after `"formulation"`, in the order of
`SECTIONS` (an array of six); a `crafting` passage is read as the
Formulation's is, by the clauses that hold elsewhere and not as a witness's
(the Reflections and the Field notes stay the witness's). `voice.rs`'s unit
tests and `tests/common/mod.rs`'s `COMPANION` gain a `crafting` block after
their `formulation` block, and each count of passages, each passage's
position, and each line number a test asserts moves with it.

This changes neither the reference's section on the Field notes nor
`field-notes-voice`, so the book is not rendered again
(`craft/AGENTS.md`).

Tests: `voice.rs`'s companion tests pass with six labels;
`a_crafting_passage_is_read_by_the_check` (a made-up companion whose
`crafting` block breaks clause 2 is refused, at its line).

Verify: `cargo test -p site`, clippy, fmt; `sh tools/build-tool.sh site`
then `target/bin/site check` passes; `python3 craft/bin/check` passes;
`bin/check` passes.

Commit: `State the Morphology as short prose with heart in the voice reference, with a model passage`.

- [ ] **Step 1: the test**, run; expected: fail.
- [ ] **Step 2: the clause, its examples, and the Song paragraph's sentence.**
- [ ] **Step 3: the pair, "How a pair is read", `MODELED`, the made-up companions.**
- [ ] **Step 4: the tests, the build, `site check`, `bin/check`**; expected: pass. Commit.

#### Task 3.3: the craft writes the Morphology by the voice reference's clause

**Covers:** 3

**Files:**
- Modify: `craft/skills/pujie-sigils/SKILL.md` (its section "Morphology"; Step 7's line on the public draft; the seventh Expressive Dimension's reading of earlier faces), `craft/skills/suno-sigils/SKILL.md` (its rule for `entry/song-crafting.md`; the seventh Expressive Dimension's reading of earlier songs), `craft/skills/archetypal-invocation/references/site_entry_standard.md` (the Morphology's and the song's lines; "The whole entry true to the code"), `craft/skills/archetypal-invocation/references/cognitive-instructions.md` (its "group in Morphology"), `craft/docs/workflows.md` (the table's two Morphology rows, the routine's sentence after it, the genre's handoff)

**Brief:**

Read this plan's Global Constraints on `craft/` and on text the circle
reads, "The rendering's rule in the prose", "The genre's handoff",
`craft/AGENTS.md` whole, the voice reference's Morphology clause as Task
3.2 left it, and each file below whole before changing it. The clause is
the form's one home: a skill names it and says what its own act does with
it, and restates neither its items' contents nor its sentence counts.

In `pujie-sigils`, the section "Morphology" has the renderer write
`entry/crafting.md` by the voice reference's Morphology clause, and keeps
what is the skill's own: the names `Engine`, `Symbolic Reduction`, and
`Horological Transmutation` in exact title case; the Engine line's rule;
that the rule's sentence states the mark's rule as the validated face holds
it, so that a reader holding the mark can work it again and find it on the
dial; and that the fourth item, `Sonic Transmutation`, is the song's,
written by `suno-sigils`. Its line on the statement in the Symbolic
Reduction goes, since the statement stands under the art. The skill's rules
for `crafting-notes.md` are unchanged. The seventh Expressive Dimension
reads the form each recent face gave the formula from that face's
Horological Transmutation, its rule's sentence or, in an entry published
in the earlier form, its *Parametric encoding*.

In `suno-sigils`, the rule for `entry/song-crafting.md` is the paragraph on
what the title names, then a list of one item, `- Sonic Transmutation: …`,
written by the voice reference's clause, which sets what the item holds
and in what order. The skill keeps what is its own act: it establishes the
genre or form from the audited keeper where that is clear, since the
entry's assembler reads it with the credit for the recording's short genre
label; it states the rule in the terms of the published lyric, so that a
reader holding the mark can count it in the Song; it names a departure of
the keeper by its row, the rule staying as planned; and it supplies both
clauses of the mark where its rule reads the mark and the entry's Symbolic
Reduction holds none, as it does now. The four sub-items leave the public
item. The skill's rules for `song-notes.md` are unchanged. The
seventh Expressive Dimension reads each recent song's rule from its Sonic
Transmutation, in either form. The Transmutation Gate's principle named
*Parametric encoding* is the craft's own and stays.

In `site_entry_standard.md`, "group" for the song's part of the Morphology
becomes "item", and "The whole entry true to the code" keeps its guard
whole, that every fact of form is read back from the validated face's
layers alone and the whole entry held to it, while its list of what a
description gives (hex codes, segment counts, geometry, periods, phases)
becomes what the reference's clause asks of the public draft, with the
exact values read back all the same. In `cognitive-instructions.md`,
"group" becomes "item". In `workflows.md`, the rows read "Morphology: the
name's sentence and the face's items" and "Morphology: the `Sonic
Transmutation` item", the routine "sets the song's item after the face's",
and the genre's handoff names the Sonic Transmutation in place of *Lineage
and voice*.

Every changed line says what to write; a guard keeps its whole line. A
skill's description changes only if what calls it does.

Verify: `python3 craft/bin/check` passes; `bin/check` passes;
`grep -rn -E 'Palette and material|Stealth ambient mode|Lineage and voice|Tempo, meter, and key|Arc and ending|group' craft/skills/pujie-sigils/SKILL.md craft/skills/suno-sigils/SKILL.md craft/skills/archetypal-invocation/references craft/docs/workflows.md`
prints no line that asks the public draft for one of those sub-items or
calls a Morphology item a group; each remaining *Parametric encoding* names
the Gate's principle or the earlier form; a reading of the five files beside
the clause finds no line that restates the clause, asks the public draft
for a list under a Transmutation, or asks it for an exact value the rule
does not need.

Commit: `Write the face's and the song's Morphology by the voice reference's short form`.

- [ ] **Step 1: each file, read whole first, then changed.**
- [ ] **Step 2: the craft's check, the grep, the reading beside the clause; `bin/check`**, then commit.

#### Task 3.4: the routine, the Method page, the glossary, and the site's account

**Covers:** 4

**Files:**
- Modify: `docs/new-entry.md` (the copy's form after the table of drafts; the letter wheel's paragraph; the join of `song-crafting.md`; the genre's handoff), `site/copy/method.md` ("The rendering's rule"'s first paragraph), `site/glossary.toml` (`Morphology`, `Parametric encoding`, `Sonic transmutation`), `docs/site.md` (the Morphology's open lists; "The song's making"; the check's list beneath it; the letter wheel's paragraph near "Under the letter wheel"), `docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md`, `README.md` (its index row), `design/README.md` (its sentence on the lists under the Transmutations)

**Brief:**

Read this plan's "The rendering's rule in the prose", "The genre's
handoff", and "The entries the rewrite covers", the spec's "Meta-level
updates", items 3 and 4, and each file's section whole. Each account is
written true of both forms while both stand: an entry published before
this part's merge holds lists under its Transmutations until Part 4
rewrites it, and every later entry holds the flat form.

`docs/new-entry.md`: the draft's `crafting.md` is the name's paragraph,
then a flat list of `Engine:`, `Symbolic Reduction:`, and `Horological
Transmutation:`, each a line of prose, as the voice reference's Morphology
clause gives them. A draft whose `crafting.md` or `song-crafting.md` is in
the nested form is first brought to the flat form, each file by itself,
its facts kept and none added, and reported under section 10; the join
then copies the two flat files word for word. A draft that cannot be
brought to it without a fact it lacks is a gap, as before. The letter
wheel's paragraph says the Symbolic Reduction gives the two clauses with
their letters and positions, and that each Transmutation states its rule
in its prose, enough to work again; its decisions of 2026-12-07 stay
whole. The join gives the song's paragraph after the face's and its one
item, `- Sonic Transmutation: …`, after the face's last item; `site check`
holds that item once, with prose after its colon. The genre's handoff reads
the Sonic Transmutation's opening with the keeper's credit, as it read
*Lineage and voice* with it: where the genre is clear from them, `[song]`
takes a `style`; where it is unsettled, `style` is left out and the gap
reported in step 10. Beside each changed account, the operator's decision
of 2026-12-08 is recorded with its reason, saying what it supersedes (the
decisions of 2026-12-02 and 2026-12-03 on the Morphology's lists).

`site/copy/method.md`: the face and the song each carry the mark by a rule
that its Transmutation states, the Horological for the face and the Sonic
for the song. Nothing else of the page changes. It is site copy: it keeps
the voice reference's clauses.

`site/glossary.toml`: the three definitions say where the rule and the
making stand without placing them in an item under a Transmutation, true
of both forms. They are the site's own (`own = true`), so they take no
seal, and the glossary pass's rule for a changed definition applies
(`craft/glossary/glossary-pass/SKILL.md`).

`docs/site.md`: the account of the Morphology's open lists says that an
entry in the earlier form holds a list under each Transmutation, which
stands open, and that an entry in the flat form holds none; "The song's
making" gives the Sonic Transmutation as a top-level item, of prose in the
flat form, its decision of 2026-12-02 (05:39Z) and its reason kept, the
decision of 2026-12-08 beside it; the check's list says what `morphology`
refuses; the letter wheel's paragraph matches the routine's. That nothing
is folded stays. `design/README.md` says that the specimen's Morphology
shows the earlier form, a list open under each Transmutation, and that an
entry in the flat form holds none; Part 5 brings the specimen to the flat
form.

ADR 0011 gains `Amended 2026-12-08`: the Sonic Transmutation stays the
song's making, once, exactly when the entry has a song, now as a flat item
of prose, with the operator's decision of 2026-12-02 (05:39Z) and its
reason standing beside it, and the entries published before this part's
merge in the nested form until they are rewritten. Its Status and the
README's row follow, as `tools/test/test-adr-index.sh` holds.

Verify: `sh tools/build-tool.sh site` then `target/bin/site check` passes
(the Method page's copy and the definitions against the voice);
`sh tools/glossary-links.sh diff` is read, and each link it names is
right; `sh tools/test/test-adr-index.sh` passes; `bin/check` passes; a
reading of the four documents finds no sentence that gives the nested form
as what a new entry holds, and none that is untrue of an entry in either
form.

Commit: `Give the routine, the Method page, and the records the Morphology's short form`.

- [ ] **Step 1: the routine.**
- [ ] **Step 2: the Method page and the glossary; `site check`, the glossary diff.**
- [ ] **Step 3: `docs/site.md`, ADR 0011, the index.**
- [ ] **Step 4: `bin/check`**, then commit.

### Part 4: escapewheel.org, every published Morphology rewritten short and with heart

Repository escapewheel.org, rig `escapewheel.org`. Built over one convoy of
Tasks 4.1 to 4.4 in order, after Part 3 is merged and once the operator has
named the entries beyond the spec's fifteen and given their word on a
reduction's missing field
([The entries the rewrite covers](#the-entries-the-rewrite-covers)). Tasks
4.1 to 4.3 are a re-pass of voice under ADR 0014, by the operator's
decision that every published entry is rewritten, and Task 4.4 is its
second reading by a session other than the one that wrote them. The part
changes no file under `craft/`. The part is done when the four tasks are on
`main`, `bin/check` passes there, and the second reader's report is in the
patch.

**Requirements**

1. Every published entry whose Morphology held the nested form holds the
   flat form, by the voice reference's clause: the name's sentence, the
   song's paragraph where there is a song, and three items, `Engine`,
   `Symbolic Reduction`, and `Horological Transmutation`, with `Sonic
   Transmutation` as a fourth where there is a song, each a line of prose;
   every retained fact true to the face's code and the song's recording;
   each one's `corrected` set to the day the part lands; and the unit test
   over `entries/` holds every published Morphology flat.
2. Each Transmutation states its rule enough to work again, from the counts
   under Spare Direct and from the mark under the letter wheel, as the
   Method page says, so far as the published entry and the kept code
   establish it.
3. A reader other than the writing session has read each rewritten
   Morphology beside the published one, and the glossary's links and
   definitions hold.

#### Task 4.1: the apex's and Calcination's faces

**Covers:** 1, 2

**Files:**
- Modify: `entries/0-salt-and-void/crafting.md`, `entries/0-isobar/crafting.md`, `entries/1-panthera/crafting.md`, `entries/1-marrow/crafting.md`, `entries/2-datum-zero/crafting.md`, `entries/2-calx/crafting.md`, and each one's `entry.toml` (`corrected`)
- Modify: `docs/superpowers/specs/2026-12-08-wheel-page-design.md` ("Object-level rewrite": one dated paragraph)
- Test: `tools/site/src/markdown.rs` (`the_flat_form_is_one_list_of_its_items_in_order`, `the_rewritten_morphologies_are_flat`)
- Read: `faces/<face>/face/` for each, its `watchface.xml` and the images it draws; the recordings of Isobar, Marrow, and Calx

**Brief:**

This task rewrites the Morphology of six entries and no other:
`0-salt-and-void`, `0-isobar`, `1-panthera`, `1-marrow`, `2-datum-zero`,
and `2-calx`, of which `0-isobar`, `1-marrow`, and `2-calx` have a song.

Read this plan's Global Constraints, "The rendering's rule in the prose",
and "The entries the rewrite covers"; the spec's "Morphology: new style and
structure" and "Object-level rewrite"; `craft/voice/voice.md`'s Morphology
clause and Gnomon's Morphology pair in `craft/voice/voice-passages.md`; and
`docs/new-entry.md`'s "Passing a published entry again against the voice".

First, in the spec's "Object-level rewrite", after its list, add one
paragraph: the operator's word that the rewrite also covers the entries
published after the list was written, each named by its path, and their
word on a reduction's missing field, with each word's date, time, and
reason as the change's epic records them, saying that the first extends
the list of fifteen, which stands. Where the word extends the decision of
2026-12-08 and gives no reason of its own, the paragraph says so and
carries that decision's reason forward. That is a record of the operator's
decisions, and nothing else of the spec changes. If the epic holds no such
word, on the entries or on the missing field, stop and report it.

Then add to `tools/site/src/markdown.rs`'s tests the flat form's
assertion, which Tasks 4.2 and 4.3 extend:

```rust
/// The entries whose Morphology Part 4 has rewritten so far.
const REWRITTEN: [&str; 6] = [
    "0-salt-and-void",
    "0-isobar",
    "1-panthera",
    "1-marrow",
    "2-datum-zero",
    "2-calx",
];

/// How many lists `text` holds at its top level, outside a block quote.
fn top_lists(text: &str) -> usize {
    let (mut depth, mut count) = (0usize, 0usize);
    for event in checked(text).unwrap_or_default() {
        match event {
            Event::Start(Tag::List(_)) => {
                if depth == 0 {
                    count += 1;
                }
                depth += 1;
            }
            Event::Start(Tag::BlockQuote(_)) => depth += 1,
            Event::End(TagEnd::List(_) | TagEnd::BlockQuote(_)) => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    count
}

/// Whether `text` is a Morphology in the flat form: one list, whose items
/// are Engine, Symbolic Reduction, and Horological Transmutation, in that
/// order, with at most a Sonic Transmutation after them, each a line of
/// prose with no list under it.
fn flat(text: &str) -> bool {
    let items = items(text);
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    let face = ["Engine", "Symbolic Reduction", "Horological Transmutation"];
    top_lists(text) == 1
        && (names == face || names == [face[0], face[1], face[2], "Sonic Transmutation"])
        && items.iter().all(|item| !item.nested && !item.prose.is_empty())
}

#[test]
fn the_flat_form_is_one_list_of_its_items_in_order() {
    let face = "- Engine: a.\n- Symbolic Reduction: b.\n- Horological Transmutation: c.\n";
    assert!(flat(&format!("The name.\n\n{face}")));
    assert!(flat(&format!("{face}- Sonic Transmutation: d.\n")));
    assert!(!flat("- Engine: a.\n\nA paragraph.\n\n- Symbolic Reduction: b.\n- Horological Transmutation: c.\n"));
    assert!(!flat("- Engine: a.\n* Symbolic Reduction: b.\n* Horological Transmutation: c.\n"));
    assert!(!flat("- Engine: a.\n- Horological Transmutation: c.\n- Symbolic Reduction: b.\n"));
    assert!(!flat("- Engine: a.\n- Symbolic Reduction\n  - Clauses: b.\n- Horological Transmutation: c.\n"));
}

#[test]
fn the_rewritten_morphologies_are_flat() {
    let entries = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../entries");
    let nested: Vec<&str> = REWRITTEN
        .into_iter()
        .filter(|entry| {
            let text = std::fs::read_to_string(entries.join(entry).join("crafting.md"));
            !text.is_ok_and(|text| flat(&text))
        })
        .collect();
    assert!(nested.is_empty(), "not in the flat form: {nested:?}");
}
```

Build the tool first, by `sh tools/build-tool.sh site`. For each entry, read
its published `crafting.md` whole, and its face's `watchface.xml` with the
images it draws, since some geometry is in an image
(`docs/new-entry.md`, on a fact of form). For a song, confirm the served
file by `target/bin/site song --served <entry>`, which names the
recording's address; hold each fact of sound to that recording, heard or
measured from the file at that address, and count the rule's rows in the
published lyric (`song.md`). Write the new `crafting.md`:

- the name's sentence as it stands, reworded only where the reference
  asks, and, for a song, the title's paragraph as it stands;
- `- Engine: …` as it stands;
- `- Symbolic Reduction: …`: under Spare Direct, each clause's kept letters
  and count, the core payload's count, and the full unique set with its
  count; under the letter wheel, the two clauses with their kept letters
  and positions; the statement left to the art. By the operator's word on
  a missing field ([The entries the rewrite covers](#the-entries-the-rewrite-covers)),
  which the spec's dated paragraph records: a field the published entry
  lacks is worked from the published statement by the Method page's rule
  (`site/copy/method.md`, "Spare Direct": each letter kept once, then
  counted) where that rule alone gives it, and so worked it is no addition;
  a field that needs a choice the published entry does not record, such as
  where a clause divides, is left out, and the entry and the field are
  listed in the commit's body;
- `- Horological Transmutation: …` in two to four sentences, one of them
  the rule's, or two where the formula and the wish each have a clause;
- for a song, `- Sonic Transmutation: …` in two or three sentences, the
  genre or form and its feel first, and one or two of them the rule's, with
  any departure. A song made from counts keeps its rule by counts.

Every fact kept is one the published text gives and the code or the
recording bears out; but for a reduction's field worked as above, nothing
is added that the published text lacks, and no fact of a wear enters. The rule's sentence says which count or position
enters which feature only as the published text and the code establish it,
and is worked again, from the counts under Spare Direct and from the mark
under the letter wheel, before it is kept; a correspondence they do not
establish is not inferred from numbers that happen to agree, and is listed
in the commit's body. Set each `corrected` to the day the part will land;
if that day moves, Task 4.4 sets it again.

Verify: `cargo test -p site --lib the_rewritten_morphologies_are_flat`
passes, which reads Markdown's own structure; `target/bin/site check`
passes; `bin/check` passes;
`grep -n -E '#[0-9A-Fa-f]{6}|[0-9] ?(pt|px|ms)\b|[0-9]\.[0-9]+ ?°' entries/0-salt-and-void/crafting.md entries/0-isobar/crafting.md entries/1-panthera/crafting.md entries/1-marrow/crafting.md entries/2-datum-zero/crafting.md entries/2-calx/crafting.md`
prints nothing.

Commit: `Rewrite the Morphology of the apex's and Calcination's faces as short prose`.

- [ ] **Step 1: the spec's dated paragraph.**
- [ ] **Step 2: the flat form's test**, run; expected: fail on the six.
- [ ] **Step 3: the six entries, one at a time, each against its code (and recording).**
- [ ] **Step 4: the test, `site check`, the grep, `bin/check`**; expected: pass, nothing printed. Commit, with any gap listed.

#### Task 4.2: Pass 1's middle stations

**Covers:** 1, 2

**Files:**
- Modify: `entries/3-tide-basin/crafting.md`, `entries/3-diastole/crafting.md`, `entries/4-meniscus/crafting.md`, `entries/4-lamina/crafting.md`, `entries/5-nadir/crafting.md`, `entries/5-efflux/crafting.md`, `entries/6-cupel/crafting.md`, `entries/6-interval/crafting.md`, and each one's `entry.toml` (`corrected`)
- Test: `tools/site/src/markdown.rs` (`REWRITTEN`)
- Read: `faces/<face>/face/` for each, its `watchface.xml` and the images it draws; the recordings of Diastole, Lamina, Efflux, and Interval

**Brief:**

This task rewrites the Morphology of eight entries and no other:
`3-tide-basin`, `3-diastole`, `4-meniscus`, `4-lamina`, `5-nadir`,
`5-efflux`, `6-cupel`, and `6-interval`, of which `3-diastole`, `4-lamina`,
`5-efflux`, and `6-interval` have a song.

Read this plan's Global Constraints, "The rendering's rule in the prose",
and "The entries the rewrite covers"; the spec's "Morphology: new style and
structure" and "Object-level rewrite"; `craft/voice/voice.md`'s Morphology
clause and Gnomon's Morphology pair in `craft/voice/voice-passages.md`; and
`docs/new-entry.md`'s "Passing a published entry again against the voice".

Build the tool first, by `sh tools/build-tool.sh site`. For each entry, read
its published `crafting.md` whole, and its face's `watchface.xml` with the
images it draws, since some geometry is in an image
(`docs/new-entry.md`, on a fact of form). For a song, confirm the served
file by `target/bin/site song --served <entry>`, which names the
recording's address; hold each fact of sound to that recording, heard or
measured from the file at that address, and count the rule's rows in the
published lyric (`song.md`). Write the new `crafting.md`:

- the name's sentence as it stands, reworded only where the reference
  asks, and, for a song, the title's paragraph as it stands;
- `- Engine: …` as it stands;
- `- Symbolic Reduction: …`: under Spare Direct, each clause's kept letters
  and count, the core payload's count, and the full unique set with its
  count; under the letter wheel, the two clauses with their kept letters
  and positions; the statement left to the art. By the operator's word on
  a missing field ([The entries the rewrite covers](#the-entries-the-rewrite-covers)),
  which the spec's dated paragraph records: a field the published entry
  lacks is worked from the published statement by the Method page's rule
  (`site/copy/method.md`, "Spare Direct": each letter kept once, then
  counted) where that rule alone gives it, and so worked it is no addition;
  a field that needs a choice the published entry does not record, such as
  where a clause divides, is left out, and the entry and the field are
  listed in the commit's body;
- `- Horological Transmutation: …` in two to four sentences, one of them
  the rule's, or two where the formula and the wish each have a clause;
- for a song, `- Sonic Transmutation: …` in two or three sentences, the
  genre or form and its feel first, and one or two of them the rule's, with
  any departure. A song made from counts keeps its rule by counts.

Every fact kept is one the published text gives and the code or the
recording bears out; but for a reduction's field worked as above, nothing
is added that the published text lacks, and no fact of a wear enters. The rule's sentence says which count or position
enters which feature only as the published text and the code establish it,
and is worked again, from the counts under Spare Direct and from the mark
under the letter wheel, before it is kept; a correspondence they do not
establish is not inferred from numbers that happen to agree, and is listed
in the commit's body. Set each `corrected` to the day the part will land;
if that day moves, Task 4.4 sets it again.

First add these eight to `REWRITTEN` in `tools/site/src/markdown.rs`'s
tests, which Task 4.1 wrote (an array of fourteen), so that
`the_rewritten_morphologies_are_flat` holds them.

Verify: `cargo test -p site --lib the_rewritten_morphologies_are_flat`
passes; `target/bin/site check` passes; `bin/check` passes;
`grep -n -E '#[0-9A-Fa-f]{6}|[0-9] ?(pt|px|ms)\b|[0-9]\.[0-9]+ ?°' entries/3-tide-basin/crafting.md entries/3-diastole/crafting.md entries/4-meniscus/crafting.md entries/4-lamina/crafting.md entries/5-nadir/crafting.md entries/5-efflux/crafting.md entries/6-cupel/crafting.md entries/6-interval/crafting.md`
prints nothing.

Commit: `Rewrite the Morphology of Pass 1's middle faces as short prose`.

- [ ] **Step 1: the eight added to `REWRITTEN`**, the test run; expected: fail on the eight.
- [ ] **Step 2: the eight entries, one at a time, each against its code (and recording).**
- [ ] **Step 3: the test, `site check`, the grep, `bin/check`**; expected: pass, nothing printed. Commit, with any gap listed.

#### Task 4.3: Pass 1's last stations, Pass 2, and Unison

**Covers:** 1, 2

**Files:**
- Modify: `entries/7-athanor/crafting.md`, `entries/7-tincture/crafting.md`, `entries/7-tryst/crafting.md`, `entries/8-thermal/crafting.md`, `entries/9-perfusion/crafting.md`, `entries/9-unison/crafting.md`, `entries/10-diaphane/crafting.md`, any further entry the operator's word named, and each one's `entry.toml` (`corrected`)
- Modify: `tools/site/src/markdown.rs` (the unit test over `entries/`)
- Read: `faces/<face>/face/` for each, its `watchface.xml` and the images it draws; the recordings of Tincture and Tryst

**Brief:**

This task rewrites the Morphology of seven entries: `7-athanor`,
`7-tincture`, `7-tryst`, `8-thermal`, `9-perfusion`, `9-unison`, and
`10-diaphane`, of which `7-tincture` and `7-tryst` have a song. It also
rewrites any entry beyond this plan's twenty-one that the spec's
"Object-level rewrite" names in the dated paragraph Task 4.1 added, and no
other.

Read this plan's Global Constraints, "The rendering's rule in the prose",
and "The entries the rewrite covers"; the spec's "Morphology: new style and
structure" and "Object-level rewrite"; `craft/voice/voice.md`'s Morphology
clause and Gnomon's Morphology pair in `craft/voice/voice-passages.md`; and
`docs/new-entry.md`'s "Passing a published entry again against the voice".

Build the tool first, by `sh tools/build-tool.sh site`. For each entry, read
its published `crafting.md` whole, and its face's `watchface.xml` with the
images it draws, since some geometry is in an image
(`docs/new-entry.md`, on a fact of form). For a song, confirm the served
file by `target/bin/site song --served <entry>`, which names the
recording's address; hold each fact of sound to that recording, heard or
measured from the file at that address, and count the rule's rows in the
published lyric (`song.md`). Write the new `crafting.md`:

- the name's sentence as it stands, reworded only where the reference
  asks, and, for a song, the title's paragraph as it stands;
- `- Engine: …` as it stands;
- `- Symbolic Reduction: …`: under Spare Direct, each clause's kept letters
  and count, the core payload's count, and the full unique set with its
  count; under the letter wheel, the two clauses with their kept letters
  and positions; the statement left to the art. By the operator's word on
  a missing field ([The entries the rewrite covers](#the-entries-the-rewrite-covers)),
  which the spec's dated paragraph records: a field the published entry
  lacks is worked from the published statement by the Method page's rule
  (`site/copy/method.md`, "Spare Direct": each letter kept once, then
  counted) where that rule alone gives it, and so worked it is no addition;
  a field that needs a choice the published entry does not record, such as
  where a clause divides, is left out, and the entry and the field are
  listed in the commit's body;
- `- Horological Transmutation: …` in two to four sentences, one of them
  the rule's, or two where the formula and the wish each have a clause;
- for a song, `- Sonic Transmutation: …` in two or three sentences, the
  genre or form and its feel first, and one or two of them the rule's, with
  any departure. A song made from counts keeps its rule by counts.

Every fact kept is one the published text gives and the code or the
recording bears out; but for a reduction's field worked as above, nothing
is added that the published text lacks, and no fact of a wear enters. The rule's sentence says which count or position
enters which feature only as the published text and the code establish it,
and is worked again, from the counts under Spare Direct and from the mark
under the letter wheel, before it is kept; a correspondence they do not
establish is not inferred from numbers that happen to agree, and is listed
in the commit's body. Set each `corrected` to the day the part will land;
if that day moves, Task 4.4 sets it again.

Then, in `tools/site/src/markdown.rs`'s tests, fold Task 4.1's
`the_rewritten_morphologies_are_flat` and its `REWRITTEN` into
`every_published_morphology_names_its_horological_transmutation`: every
directory of `entries/` has a readable `crafting.md` that `flat` accepts,
so that every published Morphology is one list whose every item is a line
of prose with no list under it; the test names every entry that fails, as
Task 4.1's does. The list `REWRITTEN` goes. If the test names an entry
that neither this plan nor the spec's dated paragraph names, that entry is
a gap: leave it as it is, stop, and report it, and the Mayor asks the
operator.

Verify: `cargo test -p site` passes, the test over `entries/` with it;
`target/bin/site check` passes; `bin/check` passes;
`grep -n -E '#[0-9A-Fa-f]{6}|[0-9] ?(pt|px|ms)\b|[0-9]\.[0-9]+ ?°' entries/7-athanor/crafting.md entries/7-tincture/crafting.md entries/7-tryst/crafting.md entries/8-thermal/crafting.md entries/9-perfusion/crafting.md entries/9-unison/crafting.md entries/10-diaphane/crafting.md`
prints nothing, and the same over any further entry rewritten.

Commit: `Rewrite the Morphology of Pass 1's last faces, Pass 2's, and Unison's as short prose`.

- [ ] **Step 1: the seven entries, and any further one named, each against its code (and recording).**
- [ ] **Step 2: the unit test over `entries/` holds `flat`**, run; expected: pass, every published Morphology flat.
- [ ] **Step 3: `site check`, the grep, `bin/check`**; expected: pass, nothing printed. Commit, with any gap listed.

#### Task 4.4: the second reading, and the glossary

**Covers:** 3

**Files:**
- Modify: only what the reading finds, in the `crafting.md` files Tasks 4.1 to 4.3 rewrote; `site/glossary.toml` and `site/glossary-readings.md` only where a definition is made untrue; the `corrected` of each rewritten entry's `entry.toml` if the landing day moved
- Read: each rewritten entry's `crafting.md` as it stood before the part; `faces/<face>/face/`; the songs' recordings and `song.md`

**Brief:**

A session other than the one that worked Tasks 4.1 to 4.3 reads every
Morphology those tasks rewrote beside its published text. Build the tool
first, by `sh tools/build-tool.sh site`. Find the part's base, `BASE=$(git
merge-base main HEAD)`, and the rewritten entries, by `git diff --name-only
"$BASE" HEAD -- 'entries/*/crafting.md'`; they are the twenty-one this plan
names, with any the spec's dated paragraph in "Object-level rewrite" adds,
and an entry changed that neither names is reported and its change
undone. Read each one's published text by `git show
"$BASE":entries/<entry>/crafting.md`.

Read each new Morphology against `craft/voice/voice.md`'s clauses and
Gnomon's Morphology pair in `craft/voice/voice-passages.md`, and by
`docs/new-entry.md`'s "Passing a published entry again against the voice":
for anything added, other than a reduction's field worked from the
published statement by the Method page's rule alone, as the spec's dated
paragraph allows; for any fact that the face's `watchface.xml`, the images
it draws, or the recording does not bear out; for anything of a wear; and
for a rule's sentence that cannot be worked again, from the counts under
Spare Direct or from the mark under the letter wheel. Work each rule
again. For a song, confirm the served file by `target/bin/site song
--served <entry>`, hold the facts of sound to the recording at the address
it names, heard or measured from that file, and count the rule's rows in
`song.md`. Mend what the reading finds.

Then the glossary. First `sh tools/glossary-links.sh diff --against
"$BASE"` is read, for the terms whose links the part makes or unmakes.
Each definition the Morphologies bear on (Morphology, Symbolic reduction,
Horological transmutation, Sonic transmutation, Parametric encoding,
Kinetic choreography, and any term that diff names) is read for whether it
is still true. A definition made untrue is mended by
the glossary pass's rule (`craft/glossary/glossary-pass/SKILL.md`): for a
sourced term, a fresh reading, its record in `site/glossary-readings.md`
under the heading the new seal gives, and the seal that `target/bin/site
seal <name>` prints written as the term's `sealed`. After every mend, and
where nothing was mended, the same diff is read once more, as it finally
stands: each term link the part makes or unmakes is right. A term left with no link on the site
stays, and is named in the report for the glossary pass.

Shoot the review pack (`docs/site.md`, "The preview") and read the stills
of `/entries/1-marrow/`, `/entries/2-calx/`, and `/entries/9-unison/`, wide
and narrow, light and dark, as a reader meets them. If the part's landing
day has moved, set the `corrected` of each rewritten entry, and of no
other, to it.

The report is the commit's body, and the patch's description carries it:
each rewritten entry with what was mended or that nothing was found, each
field or correspondence Tasks 4.1 to 4.3 listed as left out and whether
the reading bears that out, and each term link made or unmade. Where the
reading changes no file, the commit is made empty (`git commit
--allow-empty`) so that the report stands in the part's history. The
fields left out are the Mayor's to bring to the operator.

Verify: `bin/check` passes; the commit's body lists every rewritten entry
and every changed term link.

Commit: `Read the rewritten Morphologies against the published text, the code, and the recordings`.

- [ ] **Step 1: the base and the rewritten entries found; each reading, mended where found.**
- [ ] **Step 2: the glossary diff, the definitions, then the diff as it finally stands.**
- [ ] **Step 3: the review pack's stills.**
- [ ] **Step 4: `bin/check`**, then commit with the report.

### Part 5: escapewheel.org, the nested form refused, and the change recorded

Repository escapewheel.org, rig `escapewheel.org`. Built over one convoy of
Tasks 5.1 and 5.2 in order, after Part 4 is merged. The check refuses a
list under a Transmutation, the code that read the nested form goes, and
the records and examples that still describe it are brought true. It
changes `craft/` (the voice reference's examples and the glossary pass's
sentence), so its patch is merged outside the crafting circle's hours. The
part is done when both tasks are on `main` and `bin/check` passes there.

**Requirements**

1. `site check` refuses a list under either Transmutation;
   `markdown::grouped`, `markdown::GROUPS`, and `markdown::SONIC` are gone;
   every made-up Transmutation the tests check or render is flat.
2. The voice reference's Morphology examples, `docs/new-entry.md`,
   `docs/site.md`, ADRs 0011 and 0016, the design specimen and its README,
   and the glossary pass say what the site now holds, each change beside
   the decision it supersedes, and that nothing is folded still holds.

#### Task 5.1: a list under a Transmutation refused

**Covers:** 1

**Files:**
- Modify: `tools/site/src/check.rs` (`morphology`'s loop), `tools/site/src/markdown.rs` (`grouped`, `GROUPS`, and `SONIC` removed, with `grouped`'s test)
- Test: `tools/site/tests/check.rs`, `tools/site/tests/render.rs`, `markdown.rs`'s unit tests

**Brief:**

Read this plan's "The flat Morphology item". Set `morphology`'s loop to the
form that section gives for Part 5. Remove `grouped`, `GROUPS`, `SONIC`, and
`a_group_is_a_top_level_item_named_exactly_with_a_list_under_it`, all of
`markdown.rs`; `check.rs`'s own `SONIC` and `HOROLOGICAL` stay, and so does
`markdown::merged`, which the block reader still calls. The unit test over
`entries/` already holds every published Morphology flat (Task 4.3). Rewrite Task
3.1's `the_nested_form_passes_until_the_entries_are_rewritten` as
`a_list_under_a_transmutation_is_refused` (Horological and Sonic, each with
the message). `render` checks before it writes, so every test in
`tests/render.rs` and `tests/check.rs` that still sets a list under a
Transmutation (near `Palette and material: black`, `Epsilonmorphology`,
`Palette: the Hub`, and `Parametric encoding: the wish gives one station`)
now fails: make each such Transmutation a flat item of prose that keeps the
words the test reads, and bring its assertions to the HTML, twin, and feed
that gives. Where such a test's point is how a nested list renders, the
list moves under an item of another name (`Symbolic Reduction`, or a
made-up one), which the check does not refuse, so the rendering stays
tested.

Verify: `cargo test -p site`, clippy, fmt; `sh tools/build-tool.sh site`
then `target/bin/site check` passes; `bin/check` passes.

Commit: `Refuse a list under a Transmutation, now that every entry holds the short form`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the loop, and the nested form's code removed.**
- [ ] **Step 3: the made-up Transmutations flat, the nested list's rendering kept under another item.**
- [ ] **Step 4: the tests, the build, `site check`, `bin/check`**; expected: pass. Commit.

#### Task 5.2: the records, the examples, and the specimen

**Covers:** 2

**Files:**
- Modify: `craft/voice/voice.md` (the Morphology clause's examples), `craft/glossary/glossary-pass/SKILL.md` (its sentence that every Morphology list stands open), `docs/new-entry.md`, `docs/site.md`, `docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md`, `docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md`, `README.md` (index rows), `design/specimen/specimen.html` (its Morphology), `design/README.md` (its sentence on the lists under the Transmutations)
- Test: `tools/site/tests/render.rs` (`the_specimen_shows_the_song_and_the_morphologys_lists_open`, which reads the rendered specimen)

**Brief:**

Read the spec's "Meta-level updates", item 1, and "Architectural Decision
Records" (ADRs 0011 and 0016), this plan's Global Constraints on `craft/`,
and each file's section whole.

In `craft/voice/voice.md`, the Morphology clause's passing example, made up
since Part 3, becomes a sentence of a rewritten entry, quoted as it now
stands on `main`, and Datum Zero's earlier example ("Full unique consonants
(10): …") is recorded as mended. A failing example is added beside the
made-up one: a spec-sheet sentence of a published entry from before Part 4,
quoted from that entry's history and marked as mended. In the glossary
pass, the sentence on open lists says that the Morphology's lists stand
open, as every list on the site does, with no list under a Transmutation.

`docs/new-entry.md` and `docs/site.md` drop their sentences on the earlier
form still standing on published entries; the routine keeps its rule for a
draft in the nested form. `docs/site.md`'s account of the open lists says
that no Transmutation holds a list, beside the decisions of 2026-12-01,
2026-12-02, and 2026-12-03 it supersedes in part, keeping that nothing is
folded; the check's list says a list under a Transmutation is refused.
ADR 0011's amendment of 2026-12-08 drops its sentence on the entries in
the nested form. ADR 0016 keeps its Status, `Superseded in part`, and its
row in the README, since ADR 0018 supersedes it in part; it gains a
paragraph dated 2026-12-08, after its account of that supersession: its
consequence that the lists under the two Transmutations stand open gives
way, since a Transmutation holds no list; nothing is folded, as before.
(The spec gives every amended record the Status `Accepted, amended`; this
record's Status says more, and is kept.) The specimen's Morphology shows
the flat form, its label for the block says what it shows, and
`design/README.md` says so; every pair in `design/contrast.json` stays
valid. The render test that holds the specimen's lists open under each
Transmutation is rewritten, not deleted, to hold that each Transmutation
is an item of prose with no list under it, and nothing folded; its name
follows what it now holds.

Verify: `sh tools/build-tool.sh site` then `target/bin/site check` passes;
`python3 craft/bin/check` passes; `sh tools/build-tool.sh tokens` then
`target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json`
passes; `sh tools/test/test-adr-index.sh` passes; `bin/check` passes; a
reading of these files finds no sentence that gives the nested form as what
an entry holds, other than as a superseded decision.

Commit: `Record the Morphology's short form in the voice's examples, the routine, the records, and the specimen`.

- [ ] **Step 1: the voice reference's examples and the glossary pass.**
- [ ] **Step 2: the routine, `docs/site.md`, ADRs 0011 and 0016, the index.**
- [ ] **Step 3: the specimen, its README, and its render test; the tokens check.**
- [ ] **Step 4: `bin/check`**, then commit.

## Library

Need, of the re-plan of 2026-12-16: how to order a change of a document
form across a corpus that keeps growing while it changes, with a check that
must hold both forms for a time, so as to settle the order of Parts 3 to 5
and what each part's check accepts.

Citations: the library was read, and the record holds the passage cited.
The parts' order, the rule first with the check accepting both forms, then
the corpus, then the refusal, rests on it (library record, 1); the judgment
of what each part holds is the plan's own. The plan of 2026-12-08 consulted
no library, since its charge was not a `phase:plan` bead, and the spec has
no Library section, since the design was the operator's own session.

Record: `pentaxis93-library: citations/escapewheel.org/2026-12-08-wheel-page.md`.
It lists one correction to the catalog.

## Revision of 2026-12-16

The Mayor charged the hand `wheel-page-replan` with planning Parts 3, 4,
and 5 again on `main` as it stood (`021708aa`), keeping the spec's intent.
`main` had moved under them: field-notes-voice and cognitive-instructions
merged; craft-public moved the craft, the voice reference with it, from the
private sigil-craft into `craft/` of this repository (ADR 0025); the
operator's new welcome went live (home-door, 2026-12-13) and home-page-cards
built on it; destination-metadata-schema added a validation pass in
`tools/site/src/check.rs` and a genre label in the song's handoff; and
wheel-statistics part 4 added the Statistics page and the footer's counts.
Of these, destination-metadata-schema's pass and wheel-statistics touch no
line these parts change; field-notes-voice's sections of the voice
reference and the companion are not the ones Part 3 changes.

What changed in the plan, each with its reason in its section:

- The parts' order: the Morphology's rule, in the check, the voice
  reference, and the craft, now merges first (Part 3), the entries'
  rewrite second (Part 4), and the refusal of the nested form last (Part 5)
  ([Parts, in order](#parts-in-order)). Part 5 is no longer sigil-craft's:
  the craft's skills change in Part 3, in this repository.
- The welcome's part is withdrawn ([Parts, in order](#parts-in-order)).
- "The flat Morphology item" is rewritten, and three decisions are added:
  "The rendering's rule in the prose", "The genre's handoff", and "The
  entries the rewrite covers".
- Review Focus gains items 7 to 9; item 5 names Task 4.4.

### Where the spec no longer fits main

Said here and in the hand's mail to the Mayor. The plan changes none of the
spec's intent; where a part depends on the operator's word, it says so.

1. **The rewrite's list.** The spec names fifteen entries; `main` holds
   twenty-one, the six later ones in the nested form. The operator's
   decision covers every published entry, and the re-pass rule asks the
   operator to name each: Part 4 waits for that word
   ([The entries the rewrite covers](#the-entries-the-rewrite-covers)).
2. **The welcome.** The paragraph the spec's section 4 replaces no longer
   stands; the operator's decision of 2026-12-13 superseded it. Part 4 of
   2026-12-08 is withdrawn, and nothing of the spec's section 4 is built.
3. **ADR 0015.** The spec amends it for the Morphology's voice rule. It was
   removed on 2026-12-08, when the craft went private (ADR 0024), and ADR
   0025, which brought the craft back, did not restore it. The voice
   reference records its own decisions beside its clauses, so the decision
   of 2026-12-08 is recorded in the Morphology clause, and no ADR 0015 is
   amended or written again.
4. **Where the craft and the voice live.** The spec names `site/voice.md`,
   `site/voice-passages.md`, and a part in sigil-craft; they are now
   `craft/voice/voice.md`, `craft/voice/voice-passages.md`, and
   `craft/skills/`, read by the circle from `main`, with no pin to move.
   The skills' changes join Part 3, and the spec's "the craft's own rules
   move by a part in sigil-craft" becomes "by Part 3's Task 3.3". The
   spec's count of the companion's sections in `docs/site.md` has nothing
   to change: `docs/site.md` no longer counts them.
5. **The rendering's rule.** The spec leaves no list under a Transmutation,
   while the Method page places each rendering's rule in a *Parametric
   encoding* item under it. The plan keeps the rule as one of the
   Transmutation's sentences and brings the Method page true
   ([The rendering's rule in the prose](#the-renderings-rule-in-the-prose)).
6. **The genre's handoff** reads the *Lineage and voice* item the spec
   retires; it moves to the Sonic Transmutation's first sentence
   ([The genre's handoff](#the-genres-handoff)).
7. **The check's Horological rule.** The spec has `site check` hold one
   Horological Transmutation in every entry, which asks a Morphology of
   every entry. `docs/site.md` gives an entry only the sections the
   operator chooses to publish, and a render test holds an entry without
   one. The plan has `site check` hold the rule for each entry that has a
   Morphology, and the unit test over `entries/`, which `bin/check` runs
   before every merge, ask a Morphology of every published entry
   ([The flat Morphology item](#the-flat-morphology-item)). Whether the
   site's rule changes, so that `site check` itself refuses an entry with
   no Morphology, is the operator's.
8. **The Symbolic Reduction's fields.** The spec's flat item gives, under
   Spare Direct, each clause's kept letters and count, the core payload's
   count, and the full unique set. Several early entries do not publish
   all of these, and a re-pass supplies nothing. The plan proposes what is
   worked and what is left out, and Part 4 waits for the operator's word on
   it ([The entries the rewrite covers](#the-entries-the-rewrite-covers)).
9. **ADR 0016's Status.** The spec gives each amended record the Status
   `Accepted, amended`. ADR 0016's is `Superseded in part`, by ADR 0018,
   and Part 5 keeps it, adding its dated paragraph.

### Outside review and triage

The revision was reviewed whole on 2026-12-16 (01:05Z to 01:11Z) by a model
of another family than its author's: `gpt-6.3-astra`, at high reasoning
effort, by `codex exec` in its read-only sandbox from this checkout, its
input from `/dev/null`. The run's own header names that model, effort, and
sandbox. It read the plan at `3477ded6` against `main` at `021708aa`, with
the code and documents the plan names, and returned twenty-five findings:
six blocking, fourteen to fix, five minor. Its verdict was to request
changes. Each was checked against the code before it was taken.

Taken, as the plan now stands:

1. `morphology` no longer returns early: an entry with a song and no
   `crafting.md` stays refused, as `main` refuses it (blocking).
2. Task 3.1 gives every made-up Morphology that a test checks or renders a
   Horological Transmutation, names where they stand, and moves the case of
   a bare Sonic name to the test of an empty item (blocking).
3. Task 3.2 takes in the made-up companions of `voice.rs`'s tests and of
   `tests/common/mod.rs`, with the counts and lines that move (blocking).
4. Task 5.1 makes every checked made-up Transmutation flat, since `render`
   checks before it writes, and keeps a nested list's rendering tested
   under an item of another name (blocking).
5. Part 4's briefs say how a reduction's missing field is worked or left
   out, and that no correspondence is inferred; the gap is named among the
   spec's misfits (blocking).
6. The plan no longer says what a working's private notes hold; it says
   that the skills' rules for them are unchanged (blocking).
7. The unit test over `entries/` asks a readable Morphology of every
   published entry.
8. `items` names an item from its first line alone and reads no code
   block as prose, with tests for a split name, a later colon, and a code
   block.
9. Task 3.3 changes the skills' reading of earlier workings' rules, keeps
   the Gate's principle of the same name, and narrows its grep.
10. The skills name the clause and restate none of it; the entry's common
    standard's list of what a description gives is brought to it.
11. The genre's handoff keeps the credit, the optional `style`, and the
    gap; the clause asks for the song's feel; a missing mark stands before
    the rule, after the opening.
12. A build comes before each standalone `target/bin/site` command.
13. Part 3 gives the voice clause a made-up passing example in the flat
    form, and its documents are true of both forms while both stand.
14. The routine brings a nested draft to the flat form before the join,
    and the cutoff is Part 3's merge.
15. Part 4 confirms a song's served file, holds facts of sound to the
    recording and the rule's rows to the lyric, and reads the face's
    images with its code.
16. Part 4's first requirement counts three items, four with a song; the
    rule is worked from counts or from the mark by method; the briefs
    carry the two-sentence allowance.
17. Part 4's greps name their paths, and Task 4.3 tightens the unit test,
    which reads Markdown's structure, so flatness is proved by it.
18. Task 4.4 may change `site/glossary-readings.md`, reports in the
    commit's body and the patch's description, commits empty on a clean
    reading, and sets `corrected` only on rewritten entries.
19. ADR 0016 keeps its Status, `Superseded in part`.
20. Each of Part 4's briefs names its entries.
21. All six later entries have a song. 22. The browser tests' note points
    to `bin/check`. 23. The Sonic Transmutation is the fourth item. 24. The
    spec's dated paragraph carries the word's reason and what it extends.
    25. "Catalog" is spelled so, and the derive dates are given apart from
    the merges.

Not taken as proposed: the review preferred that `site check` itself ask a
Horological Transmutation of every entry, with the tests' made-up entries
adapted (its finding 7). The plan keeps the check's rule to entries that
have a Morphology and holds every published entry by the unit test; the
seventh misfit above gives the reason and leaves the site's rule to the
operator.

The same model read the revision again at `15871e91` on 2026-12-16 (01:18Z
to 01:25Z), by the same run, its header naming the same model, effort, and
sandbox. It found fifteen of its findings resolved and ten resolved in
part, and added five. It found no Rust that would not compile, and no
further failure of `bin/check` at a part's merge. Taken from the second
pass:

- (5) A reduction's worked field is an explicit exception in each writing
  brief and in the reader's, and what an old entry may go without is put to
  the operator before Part 4 is slung, not settled by a commit's body.
- (8) `items` reads no code span as a name or as prose, and a block that
  interrupts a tight item completes no name; the third pass bounded the
  first line by the source, below.
- (10, 11) `suno-sigils` keeps its own acts and leaves the item's order to
  the clause; both clauses of the mark are asked only of a song whose rule
  reads the mark, and a song made from counts keeps its rule by counts.
- (13) `design/README.md` says in Part 3 that the specimen shows the
  earlier form.
- (15, 28) The reader's brief holds its own procedure: the part's base, the
  rewritten entries from the diff, the published text by `git show`, and
  the served recording.
- (17) Task 4.1 writes a test of the flat form over the entries rewritten
  so far, which Task 4.2 extends and Task 4.3 folds into the test over
  `entries/`; it holds every item of the list, in order, with no list under
  it.
- (18) The glossary diff is read against the part's own base, after every
  mend, and a sourced definition's seal and reading are written as the
  glossary pass gives them.
- (24) The spec's dated paragraph carries the decision's reason forward
  where the word gives none of its own.
- (27) Each brief builds a tool before it runs it.
- (29) Task 4.4 shoots the review pack and reads the rewritten entries'
  stills.
- (30) Task 5.1 names what it removes by module, and keeps `check.rs`'s
  constants and `markdown::merged`.

Not taken from the second pass:

- (7) As above; the reason given the first time claimed that the spec does
  not ask it, which was wrong, and the seventh misfit now says what the
  spec asks and what rule of the site it meets.
- (26) The review read the Library section's two sentences on the record,
  that it holds the passage cited and how many corrections it lists, as a
  description of a private file's contents. They are the form the
  `weforge-internal.library` skill gives a plan's Library section, which
  sets what public text may say of the record, and the plans on `main`
  carry the same two sentences. They name no book. The third pass read
  those plans and withdrew the finding.

The same model read the plan a third time at `bdd26525` on 2026-12-16
(01:26Z to 01:33Z), by the same run and header, for what its second pass
left open. It found thirteen of those fifteen resolved, no blocking item,
and both earlier blocking items resolved; it type-checked `items` and the
flat form's test apart from the crate and found the three tasks' lists of
entries and songs true of all twenty-one entries. Its verdict stayed to
request changes, for three items to fix and two minor. Taken:

- (8) `items` bounds an item's first line by the source's own line, by
  offsets as `engines` does, so that a code span run over two lines before
  the colon, or a thematic break, completes no name. The code as it stands
  here was then compiled and run by the hand, on the repository's
  toolchain and its pinned parser, over those cases and the others the
  tests name.
- (31) The flat form's test asks one top-level list, with cases of two
  lists and of items out of order.
- (32) Task 4.4 reads the glossary's link diff before it chooses the
  definitions to read, and again as it finally stands.
- (33) The flat form's test names every entry that fails.

Not taken: (7), a third time. The review accepts the reason as accurate and
holds that Part 3 should wait for the operator's word on whether an entry
may go without a Morphology. The plan does not make Part 3 wait. Its check
leaves the site's present rule as it is, so it settles nothing the
operator has not settled; the spec's sentence on this is one its own
review's triage added as the check's rule, not one of the operator's
decisions it lists; every published entry is held by the unit test before
each merge; and Part 3 is what stops entries arriving in the nested form.
The question is named to the Mayor for the operator, and a stricter check
is one line of `morphology` if they choose it.

## Derive's dry run

Each of Parts 3, 4, and 5 was run through
`gc weforge-method derive docs/superpowers/plans/2026-12-08-wheel-page.md --part <n> --dry-run`
on 2026-12-16, before this revision was called done. The hand's closing
mail to the Mayor gives each result. Part 1 was derived on 2026-12-10 and
Part 2 on 2026-12-11; [Parts, in order](#parts-in-order) gives their
merges.
