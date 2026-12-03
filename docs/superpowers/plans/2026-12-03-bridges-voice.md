# bridges-voice: implementation plan

Slug: `bridges-voice`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository and a rig of the city, default branch `main`; and `sigil-craft`
(private), also a rig, for one matching change, Part 6, which is specified
and planned there.

**Spec:** `docs/superpowers/specs/2026-12-03-bridges-voice-design.md`,
cited as "the spec". Where this plan and the spec differ, the spec governs,
and the difference is a fault of this plan to be raised on the part's bead.

Written on 2026-12-03 by the hand bridges-voice, from the spec as approved
at `97b4588`, in the form `gc weforge-method derive` reads: each part is
headed with its repository, each task names its `Verify:` paragraph, and
each part carries its base in its first and last tasks. Reviewed that day
by an outside reviewer, a model of another family (Codex), three times:
eleven findings, then four, each taken, and then none. Approved by that
review at `a3249e0`. Brought onto `main` at `79fc829` the same day, where
bridges-structure's Song part had landed meanwhile: what this plan says
of that part, in Decision 2 and in Part 2, was changed to what `main`
holds, and Part 2 was read again against it by the same reviewer, who
found three kept tests to name and then approved it at `9b4045f`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> are plain list items, since derive leaves a checkbox's line out of a
> task's bead; a convoy tracks a task by its bead.
>
> **Each part is a patch of its own that lands on `main` and goes live by
> the next `site publish`.** That is the operator's decision of 2 December
> 2026 (02:14Z): each part goes live as it lands, with no separate
> approval, since the site is pre-release, and the operator judges it on
> the live site. A part's patch is merged only after its review passes.
>
> The code is the authority on what is built. Each task names its intent,
> its files, the code that fixes its interfaces, the words that are fixed,
> and its checks; the files themselves hold the rest. A task cites a
> function by its name and never by its line, and applies its change to
> the text it finds.

**Goal:** escapewheel.org's voice is written down once, as a reference
every text of the site and every skill that writes for it is held to, with
a check for the rules a machine can hold; an entry's page proceeds from
what can be checked to what was only observed, with nothing folded; the
door says what the Wheel is and gives the routes in; the colophon opens
with a dedication; the glossary says, under the site's own term, that the
site is a prayer wheel; four Functions and one sentence of the Method page
are reworded to the reference; and two decisions of architecture are
recorded.

**Architecture:** the work is in the program `site` (Rust, `tools/site`),
the site's sources (`site/`), the design system (`design/`), the browser
tests (`tools/frames/`), four entries' Functions, and the documents. The
reference is one file, `site/voice.md`, which the render serves as written
at `/voice.md`. A new module, `voice`, holds the check's reading of prose:
it takes the words a Markdown text shows, passes over quotations, and
refuses four enumerable things. `site check` runs it over every text a page
shows, and over the reference's own block of cases, so the two are tested
together. The entry's page takes its order from the list of its files
again, and the machinery of the two folds, the regions of links, and the
script that opened a disclosure are removed. The door and the dedication
are copy the render sets without linking a term.

**Tech Stack:**

- **Rust:** edition 2024, the toolchain `rust-toolchain.toml` pins, the
  crate `site` (`tools/site`), with `pulldown-cmark` as it is already used.
  No new crate.
- **CSS:** components in `design/components/`, on the tokens' custom
  properties alone.
- **Node 24 and the pinned Playwright,** for `tools/frames/test-site.mjs`
  and the review stills.

---

## Global constraints

Every part of this plan holds to these, and each task's brief is read with
them.

- **Every part starts from `main` as it stands** when the part is begun,
  with this plan and its spec merged there. This plan was written against
  `main` at `4c7101d`, and brought onto it at `79fc829`. Other changes
  are landing on `main` beside it, so a
  task applies its change to the text it finds, and a conflict at a rebase
  is resolved with both changes kept.
- **Every commit passes `bin/check`.** A task's own commands are its quick
  loop; run `bin/check` whole before each commit. On Babbie `cargo` builds
  on the compute host; build the tool with `sh tools/build-tool.sh site`
  and run it from `target/bin/site`. One test runs as
  `cargo test -p site --test render <name>` (or `--test check`, `--lib`).
- **The check is never weakened to pass.** Where `site check` refuses a
  text of the site that this plan does not change, the task stops and says
  so on its bead, with the line refused: it is either a finding for the
  liaison or a fault in a rule of this plan, and neither is the builder's
  to settle by loosening the rule. A made-up source of an existing test
  that the check now refuses is reworded in that test, with its assertion
  unchanged.
- **An entry written to today's standard builds and renders at every
  commit.** No part requires a new file or field of an entry.
- **Every section keeps its heading's `id`,** named by its file, as
  `#crafting`, so that existing links to a section keep arriving.
- **Every feed item's `<id>`, `<published>`, and `<updated>` stay exactly
  as they are on `main`.** An item's content follows its entry, by the
  spec's [An entry's page](../specs/2026-12-03-bridges-voice-design.md#an-entrys-page).
- **The words this change sets are the spec's, word for word:** the door's
  text and its line of links, the home page's paragraph and its block of
  lines, the dedication, Escape Wheel's definition, and the four
  Functions. The Method page's one sentence is this plan's
  ([Decision 9](#decisions-this-plan-makes)). No other published sentence
  is reworded: not a Field note, not a Reflection, not the Method's
  imperatives, and nothing the audit will list.
- **No field note leaves its frame.** No part sets a sentence of an
  entry's Field notes on any other page or part of a page. The one place a
  note stands outside its entry is `site/voice.md`, as a specimen marked
  passing or failing.
- **The dynamics of ceremony stay off the site** (the operator's decisions
  of 26 November and 2 December 2026): nothing of a wear's protocol or
  duration, the sittings, or their timing, in any page, record, or
  example.
- **No public text names an audience** (the operator's decision of
  2 December 2026, 01:50Z): no commit message, document, record, or page
  says whom a change is for.
- **No public text names a book of the operator's library** (the
  operator's decision of 3 December 2026, 15:22Z): which books are on the
  operator's shelves is private.
- **Public text names `sigil-craft` and a file's path, and nothing of what
  its files hold.** Nothing of the operator's own record, no work-store
  identifier, no credential, and no private host's address in a file, a
  commit message, or a patch.
- **Nothing loads from another host, and no cookie is set,** as the
  colophon promises.
- **No bare `git stash`.** The stash is shared with other worktrees; set
  work aside as a commit.
- **The site's English** is American, with the serial comma, in the
  register of ADR 0006. **A commit's subject** is one imperative sentence
  with no prefix; its body gives the reason where the subject cannot.
- **A document that holds a decision of the operator's gives its date and
  reason beside the rule it sets;** a later decision stands beside the
  earlier, saying which it supersedes, and the earlier is kept.

## Decisions this plan makes

1. **Six parts, as the spec gives them.** Parts 1 to 5 are each one patch
   to escapewheel.org's `main`. Part 6 is `sigil-craft`'s, specified and
   planned inside that repository, since its text is private; this plan
   holds none of it ([Part 6](#part-6-in-sigil-craft)).
2. **The order of building.** The spec orders one pair: Part 6 follows
   Part 1's going live. This plan adds two, both for Part 2 alone.
   - **Part 2 follows the merge of bridges-structure's Song part.** The
     spec leaves the choice to this plan, "by what `main` holds then".
     The Song part landed on `main` on 2026-12-03, at `79fc829`, while
     this plan was written. So Part 2 is one patch on top of it, and sets
     the section's place and opens its lyrics as it rewrites the page's
     order; no second patch follows it.
   - **Part 2 follows the merge of Part 1.** Its check of a Song's title
     and credit is built on Part 1's check (Decision 5), and both rewrite
     the same passages of `docs/site.md` and `docs/new-entry.md`.

   This narrows, for Part 2 alone, the spec's leave that the patches land
   in any order, and the plan's mail to the Mayor names it. Parts 1, 3, 4,
   and 5 may be built at once; whichever lands later rebases onto the
   earlier.
3. **Convoy or hand, per part** (see
   [How each part is built](#how-each-part-is-built)): every part by
   convoy, and the audit by a hand.
4. **A record takes the next number free on `main` when its part lands.**
   A part that writes a new record names it `NNNN-<slug>.md` with the next
   number free on `main` at its last rebase, and its README row with it;
   if another change's record took that number first, the rebase renumbers
   the later one: its file, its title line, and its row.
5. **The check reads a Song's title and credit in Part 2.** The spec has
   the check read them and pass the lyrics unread. An entry can name a
   song only once bridges-structure's Song part has landed, and of this
   change's parts only Part 2 is ordered after it. So Part 1 builds the
   check for every other text, and Part 2 adds the Song's two fields.
6. **The check's reading of prose is a module of its own,
   `tools/site/src/voice.rs`,** with three functions that touch no file:

   ```rust
   /// Where a text stands, for the one rule that depends on it.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Place {
       /// An entry's Field notes or Reflections, where a first person stands.
       Witness,
       /// Any other text of the site.
       Elsewhere,
   }

   /// A word the voice refuses, with the clause of `site/voice.md` it breaks.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct Refusal {
       pub clause: u8,
       pub word: String,
   }

   /// The words `markdown` shows, one string to each block of its text: a
   /// link's label and never its address, and neither code nor a block quote.
   #[must_use]
   pub fn prose(markdown: &str) -> Vec<String>;

   /// What `line`, one block of prose, holds that the voice refuses.
   #[must_use]
   pub fn refusals(line: &str, place: Place) -> Vec<Refusal>;

   /// One of the reference's cases: a text, where it stands, and how it is
   /// marked, as passing or as refused by one clause.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct Case {
       pub refused_by: Option<u8>,
       pub place: Place,
       pub text: String,
   }

   /// The cases of the reference's one block of cases.
   ///
   /// # Errors
   ///
   /// A reference with no such block, or more than one, or a line of the
   /// block that is not a case.
   pub fn cases(reference: &str) -> Result<Vec<Case>, String>;
   ```

   `check.rs` reads the sources and names each problem's place; `voice.rs`
   judges a text. The split follows the tests (Decision 8).
7. **How the check tells one thing from another.** The spec leaves this to
   the plan. The rules below were tried on 2026-12-03, in a prototype kept
   outside the repository, on every text the check reads as `main` holds
   it at `4c7101d` and again at `79fc829`: nothing in the second person or the first person
   plural stands outside a quotation, every first person outside an
   entry's Field notes and Reflections is one of the cases the spec names,
   and no exclamation mark stands outside a quotation. The site passes
   under these rules with none of them loosened.
   - **A block.** `prose` gives one string to each paragraph, heading, and
     item of a list. Inside a block the text is joined as the parser gives
     it: emphasis adds nothing, so `(*you*)` reads `(you)`; a soft or hard
     break is a space; an inline code span is a single space; a link gives
     its label alone. A block quote and a code block give nothing.
   - **A quotation.** Within one block, text between quotation marks is
     passed over. A double mark opens and closes a quotation: the straight
     `"` does either, `“` opens, and `”` closes. A single mark, the
     straight `'` or the curly `‘` or `’`, opens a quotation only where no
     letter or digit stands before it, and closes one only where none
     stands after it. Inside a double quotation a single mark is nothing,
     and inside a single quotation a double mark is nothing. A quotation
     left open runs to its block's end and no further.
   - **A possessive.** By that rule a possessive's mark never opens a
     quotation, a letter standing before it, and outside a single
     quotation it closes none, none being open. Inside a single quotation
     a singular possessive closes nothing, a letter standing after its
     mark; a plural possessive there has no letter after its mark, and
     closes the quotation. This is the spec's rule taken to the letter,
     and it is the one place where the rule gives less than the spec's
     sentence on possessives says of it; the limit is named below and in
     the reference, and reported with the plan.
   - **A stretch** is the text of one block between its quotations. A
     word's neighbors are the words next before it and next after it in
     its stretch, whatever punctuation stands between.
   - **A word** is a run of letters; an apostrophe with a letter on each
     side joins them, so `you're` and `one's` are each one word. A word's
     head is what stands before its first apostrophe.
   - **What is refused.** Clause 1: a head that is `you`, `your`, `yours`,
     `yourself`, or `yourselves`. Clause 2: a head that is `we`, `us`,
     `our`, `ours`, or `ourselves`, and the word `let's`. Clause 3, where
     the place is `Elsewhere`: a head that is `me`, `my`, `mine`, or
     `myself`, and a head that is `I`. Each matches in lowercase, with its
     first letter capital, or all in capitals; `I` is the capital alone.
     Clause 12: an exclamation mark.
   - **A statement's words.** A refused word of two or more letters that
     is all in capitals passes where one of its neighbors is also all in
     capitals and of two or more letters: it is a word of a statement, as
     `MY` in THIS MY WISH. An `I` passes so only where it has a neighbor
     and every neighbor it has is such a word; an `I` alone in its
     stretch is refused.
   - **A letter among letters.** An `I` passes where the word next
     before it or next after it is a single capital letter, with nothing
     between the two but spaces and commas, as in `T H I S M Y W` and
     `(I, A, E, U)`; and where that word is `and` or `or` and the word
     beyond it, on the same side, is a single capital letter, with
     nothing between the `I` and that letter but spaces, commas, and that
     one word, as in `(A, E, O, and I)`. This rule looks past one word;
     the rule for a statement's words does not.
   - **A Roman numeral.** An `I` passes after the word `Quarter` and one
     space; where a colon and a digit follow it at once, as `I:2`; and
     where a comma and a space stand before it and a closing parenthesis
     or bracket follows it at once, as the last member of a citation,
     `Introduction, I)`.
   - **`(i)`** is no pronoun, the capital alone being one.

   What these rules cannot tell is in the spec's Limits, and two more
   limits are theirs. An inch mark written `"` opens a quotation, which
   hides a pronoun after it in its block: that one errs toward a pass. And
   a plural possessive inside a single quotation closes it early, so that
   a pronoun after it in that quotation is refused: that one errs toward
   a refusal a writer can see, and mend by setting the quotation in
   double marks. No rule of marks alone can tell that possessive from a
   closing mark, and one that guesses, by the letter before it or the
   word after, passes an unquoted pronoun in other sentences, which is
   the worse error for a tripwire. A prototype of such a guess was tried
   and set aside for that reason.
8. **Where the tests of the check stand** (library record, 1 and 2). The
   check's edge cases are many and belong to one function with no file
   behind it, so they are tested at that function: the reference's block
   of cases, read from the file and judged case by case, and a few unit
   tests of `prose`. Each kind of source the check reads is then tested
   through `site check` on a made-up site, with each of the four refusals,
   as the spec asks: that proves the source is read, with the right place,
   and reported, and the edge cases are not repeated there. The facets'
   notes are written in the program and no made-up site can change them,
   so the check's reading is in two functions a test can call, one that
   gathers every text and one that judges a text, and the notes are proven
   through them. The repository's own text is one test of its own. The order of
   an entry's page is tested through `site render` on made-up sources and
   never on the list that sets it.
9. **The Method page's sentence, as this plan sets it.** The spec has the
   plan find the passage of Spare's own text before it sets the words. The
   passage is the one the glossary's entry for Sigil already rests on,
   read by the glossary pass and sealed there: *The Book of Pleasure*
   (1913), "Sigils. Belief with Protection", in the transcription that
   entry cites. Read again on 2026-12-03, it says of a sigil that it is "a
   mathematical means of symbolising desire and giving it form that has
   the virtue of preventing any thought and association on that particular
   desire (at the magical time), escaping the detection of the Ego, so
   that it does not restrain or attach such desire to its own transitory
   images, memories and worries, but allows it free passage to the
   sub-consciousness." The sentences "The conscious mind sees a watch. The
   subconscious receives the signal." become:

   > By Spare's account in *The Book of Pleasure*, a sigil's form escapes
   > "the detection of the Ego" and so allows the desire "free passage to
   > the sub-consciousness"; here that form is a watch dial.

   The two quoted phrases are the passage's own. The clause after the
   semicolon is the site's, and says only what form the Wheel uses.
10. **The words this plan adds that are copy** are drafts for the operator
    to change on the live site: the Method page's sentence (Decision 9),
    and the reference's line in `llms.txt` (Task 1.4). The reference's own
    text is given whole in Task 1.2: its clauses and their examples are
    the spec's, and what the spec leaves unsaid, a made-up example or a
    clause's reason, is marked there as this plan's.
11. **The reference's block of cases** is one fenced block whose info
    string is `cases`, in the reference's last section. Each line is a
    case: a mark, a bar, and a line of Markdown. The mark is `pass` or
    `refuse` with a clause's number, and after it `witness` where the case
    stands in an entry's Field notes or Reflections. A case marked `pass`
    must draw no refusal; a case marked `refuse` must draw at least one,
    and every refusal it draws must be of the clause it names.
12. **A block of lines is a paragraph whose lines end in a hard break,**
    written in the copy with a backslash at each line's end but the last.
    The backslash is CommonMark's own and survives an editor that strips
    the two spaces of the other form. The home page's text sets such a
    paragraph as `<p class="lines">`, each line in a
    `<span class="line">`, by one component of the design system. The twin
    carries the paragraph as written.
13. **The dedication is a file of its own, `site/copy/dedication.md`:**
    one paragraph, which the render sets with no term linked, as it sets
    the door. Kept in the colophon's own copy it would be linked as that
    copy is, and set apart only by its position. A site with no such file
    has no dedication.
14. **The door's text is rendered with no term linked,** by
    `markdown::render`, as the head's statement is. The text beneath it is
    then the first to use a term, and links it.
15. **The home card's words are read from the door's first paragraph,**
    and from the home copy's first paragraph where a site has no door, as
    a made-up site of the tests has none.
16. **With the folds gone, the names of the Morphology's groups are
    kept.** `site check` pairs an entry's Sonic Transmutation with its
    song, and the routine names the Horological Transmutation exactly, so
    Part 2 keeps the two names and the function that finds them, under
    names that no longer say "fold": `markdown::GROUPS` and
    `markdown::grouped`. What sets a `<details>` is removed.
17. **The audit is a hand's, and no part** (see
    [What follows the parts](#what-follows-the-parts)). It makes no patch
    and commits nothing, so it has no beads for derive to make.

## How each part is built

The Mayor's facts: escapewheel.org and `sigil-craft` are both rigs, each
with the pool's implement route on Sonnet and its review on Opus.

| Part | Built by | Why |
|---|---|---|
| 1. The voice | convoy | The rules, the cases, the reference's text, and every reworded sentence are fixed here, and the check's proofs are tests the review reads. It goes live as it lands. |
| 2. The entry | convoy, after Part 1 is merged; bridges-structure's Song part is on `main` | A removal with its tests named: the order, the folds, the script, and the regions. Each step keeps `bin/check` passing, and the feed's ids and dates are proven unchanged. |
| 3. The door | convoy | Its words are the spec's, and the shape the check holds is fixed here. The look is judged on the live site. |
| 4. The colophon | convoy | One line of the operator's own, one component, and its twin. |
| 5. The glossary | convoy | One definition, word for word. A convoy of one task costs less than a hand's start, and needs no person. |
| 6. The matching change | convoy, in `sigil-craft`, after Part 1 is live | Planned there. Its texts are fixed in that plan, and the pool's review is the fresh reader its proof asks for. |
| The audit | hand, once Parts 1 to 5 have landed | A reading by judgment against the clauses no machine holds, returned as a list by mail. It is no patch. |

A convoy's patch merges to `main` after its review passes; then
`site publish` runs from a clean checkout of the seed's canonical `main`
([docs/site.md](../../site.md#publishing)), and the part is live. The daily
entry goes up between parts as it does now.

## File structure

| File | Part | What changes |
|---|---|---|
| `site/voice.md` | 1 | create: the reference, with its block of cases |
| `tools/site/src/voice.rs` | 1 | create: `Place`, `Refusal`, `prose`, `refusals`, `Case`, `cases` |
| `tools/site/src/lib.rs` | 1 | the module's line |
| `tools/site/src/check.rs` | 1, 2, 4 | the voice over every text, and the reference's cases (1); a Song's title and credit (2); the dedication (4) |
| `tools/site/src/render.rs` | 1, 2, 3, 4 | `voice.md` served and listed (1); the entry's page, twin, feed, and search text (2); the door, the lead, and the card's words (3); the colophon's dedication (4) |
| `tools/site/tests/check.rs`, `tools/site/tests/render.rs` | 1–4 | the tests of each part |
| `entries/0-salt-and-void/function.md`, `entries/1-panthera/function.md`, `entries/6-cupel/function.md`, `entries/10-diaphane/function.md` | 1 | one sentence each |
| `site/copy/method.md` | 1 | one sentence |
| `docs/adr/NNNN-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md` | 1 | create |
| `tools/site/src/source.rs` | 2, 3, 4 | `OPEN`, `PROVENANCE`, `Entry::open`, and `Entry::provenance` removed (2); `opening` (3); `dedication` (4) |
| `tools/site/src/markdown.rs` | 2, 3 | the fold and the regions removed, `GROUPS` and `grouped` kept (2); `lines` (3) |
| `site/unfold.js` | 2 | delete |
| `tools/frames/test-site.mjs` | 2, 3 | the disclosure's tests removed, and each section reached with script off (2); the door's line of links (3) |
| `design/components/40-entry.css`, `42-song.css` | 2 | the disclosure's, the fold's, and the lyrics' rules removed |
| `docs/adr/NNNN-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md`, `docs/adr/0010-…` | 2 | create; the status of 0010 |
| `site/glossary.toml` | 2, 5 | the opening comment's words on a fold (2); Escape Wheel's definition (5) |
| `site/copy/door.md`, `site/copy/home.md` | 3 | the door's text and links; the text beneath |
| `design/components/60-home.css`, `design/components/25-lines.css` | 3 | the door's three paragraphs and its line; create: the block of lines |
| `site/copy/dedication.md`, `design/components/62-dedication.css` | 4 | create |
| `design/README.md`, `design/specimen/specimen.html` | 2, 3, 4 | the disclosure and the fold removed (2); the block of lines (3); the dedication (4) |
| `docs/site.md`, `docs/new-entry.md`, `AGENTS.md`, `README.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `docs/superpowers/specs/2026-12-02-bridges-structure-design.md` | 1–4 | each in the part that changes what it describes |

## The base of every part

Each part's first task opens with these two steps, and its last task
closes with the third, so that a convoy's first step holds the stop.

- **Fetch and branch.** `git fetch rad`, then branch from `rad/main` as
  `voice-<n>-<word>` (as `voice-1-reference`). Where the part names
  something `main` must hold first, see that it does; without it, stop:
  the part waits, and its bead says so.
- **Check, and keep the base's rendering.** Run `bin/check`; expected,
  `bin/check: everything passes`. Then keep the base's rendering, which
  later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`. Where another change landed first, resolve with both kept,
  renumber a record by Decision 4, and run `bin/check` once more.

---

### Part 1: escapewheel.org, the voice

**Built by:** convoy. **Depends on:** this plan and its spec merged on
`main`.

The site's voice is written down as one reference, `site/voice.md`, and
`site check` gains its one check of prose, which holds the four rules a
machine can enumerate and is tested against the reference's own block of
cases. The render serves the reference as written at `/voice.md`, and
`llms.txt` lists it. Four Functions and one
sentence of the Method page are reworded to the reference, the decision is
recorded, and the documents that held rules of voice point to the
reference in their place.

A task's brief is read with this plan's Global constraints and its
Decisions, in `docs/superpowers/plans/2026-12-03-bridges-voice.md`.

**Requirements**

1. `site/voice.md` holds the reference in the spec's form and order: what
   the file is, who reads it, and how a clause is added; the stance and its
   reason; the thirteen general clauses, numbered; a section for each
   surface, with the Field notes' four clauses; and what the check holds.
   Each clause gives its rule, its reason with the date of the decision
   behind it, one passing example, and one failing example, by the spec's
   [Its form and home](../specs/2026-12-03-bridges-voice-design.md#its-form-and-home).
2. `site check` reads every text a page shows and refuses a second-person
   pronoun, a first-person plural pronoun, a first-person singular pronoun
   outside an entry's Field notes and Reflections, and an exclamation
   mark, reading text as the spec's
   [The check](../specs/2026-12-03-bridges-voice-design.md#the-check) says
   and telling one thing from another by Decision 7.
3. The reference's last section carries one block of cases. The check
   reads that block and no other part of the file, and a case judged
   otherwise than it is marked is a problem `site check` reports.
4. The site as it stands passes, with no rule loosened.
5. The site serves the reference byte for byte at `/voice.md`, and
   `llms.txt` lists it. It has no page, no link in the header or the
   footer, no place in the sitemap, and no record in the search index.
6. The four Functions read as the spec's
   [Text reworded by this change](../specs/2026-12-03-bridges-voice-design.md#text-reworded-by-this-change)
   gives them, each sentence's remainder untouched.
7. The Method page's sentence on the conscious and the subconscious mind
   is attributed to Spare, in the words of Decision 9.
8. A record, by ADR 0001's form, holds the decision that the site speaks
   as an observer and that its voice is held to one reference, by the
   spec's [The records](../specs/2026-12-03-bridges-voice-design.md#the-records),
   item 1, and the README's index gains its row.
9. `docs/new-entry.md`, `AGENTS.md`, `docs/site.md`, and the README's
   layout are brought into line: the rules of voice give way to a pointer
   to the reference, and the routine's own rules stay where they are.

#### Task 1.1: what the voice refuses in one text

**Covers:** 2

Verify: `cargo test -p site --lib voice` passes, with Step 1's tests, and
`bin/check` passes.

**Files:**
- Create: `tools/site/src/voice.rs`
- Modify: `tools/site/src/lib.rs`

- **Before Step 1, the base.** `git fetch rad`, then branch from
  `rad/main` as `voice-1-reference`. See that this plan is there:

  ```sh
  git cat-file -e rad/main:docs/superpowers/plans/2026-12-03-bridges-voice.md && echo plan-landed
  ```

  Expected: `plan-landed`. Without it, stop: the part waits, and its bead
  says so. Run `bin/check`; expected, `bin/check: everything passes`. Then
  keep the base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the failing tests,** in `voice.rs`'s own `mod tests`,
  over the interfaces of Decision 6. They prove the reading and one case
  of each rule; the whole table of edge cases is the reference's, in
  Task 1.2.

  ```rust
  fn clauses(line: &str, place: Place) -> Vec<u8> {
      refusals(line, place).iter().map(|r| r.clause).collect()
  }

  #[test]
  fn prose_is_the_words_a_page_shows() {
      assert_eq!(
          prose("## A heading\n\nA *plain* line\nof two.\n\n> A quotation.\n\n- An item with `code` in it.\n- [A label](/an/address/)\n\n```\ncode\n```\n"),
          ["A heading", "A plain line of two.", "An item with   in it.", "A label"]
      );
      // Emphasis adds nothing, so a word in it keeps the marks beside it.
      assert_eq!(prose("Being (*you*) is born of *wu*.\n"), ["Being (you) is born of wu."]);
      // A block of marks alone is still a block; one of nothing is none.
      assert_eq!(prose("!\n\n`code`\n"), ["!"]);
  }

  #[test]
  fn each_rule_refuses_its_word_in_the_texts_order() {
      for (line, place, want) in [
          ("The route to your watch.", Place::Elsewhere, vec![1]),
          ("We keep the faces, and they are ours.", Place::Elsewhere, vec![2, 2]),
          ("I kept my notes.", Place::Elsewhere, vec![3, 3]),
          ("I kept my notes.", Place::Witness, vec![]),
          ("You would have seen it, as we did.", Place::Witness, vec![1, 2]),
          ("The face is live!", Place::Witness, vec![12]),
          ("A watch of one's own.", Place::Elsewhere, vec![]),
      ] {
          assert_eq!(clauses(line, place), want, "{line}");
      }
      assert_eq!(
          refusals("It is yours.", Place::Elsewhere),
          [Refusal { clause: 1, word: "yours".to_owned() }]
      );
  }

  #[test]
  fn a_quotation_is_passed_over_and_a_possessive_is_no_quotation() {
      for (line, want) in [
          ("The source says \"you turn it\" and no more.", vec![]),
          ("The source says “you turn it” and no more.", vec![]),
          ("It reads 'being (you) is born' there.", vec![]),
          ("It reads 'the cauldron's space, yours to hold' there.", vec![]),
          ("The faces' code is your code, and the entries' text.", vec![1]),
          // A plural possessive inside a single quotation closes it, by the
          // rule taken to the letter; double marks hold such a quotation.
          ("It reads 'the faces' code is yours' there.", vec![1]),
          ("It reads \"the faces' code is yours\" there.", vec![]),
          ("They read 'the gods' and your 'wheels' there.", vec![1]),
          ("An open \"quotation runs to the block's end, you see", vec![]),
      ] {
          assert_eq!(clauses(line, Place::Elsewhere), want, "{line}");
      }
  }

  #[test]
  fn capitals_letters_and_numerals_are_taken_for_what_they_are() {
      for line in [
          "The line is THIS MY WISH, then the state.",
          "Clauses: THIS MY WISH (T H I S M Y W, 7).",
          "It holds 4 vowels (I, A, E, U).",
          "It holds the vowels (A, E, O, and I).",
          "Quarter I",
          "It is given in The Equinox I:2 (1909).",
          "It is cited there (The Sublime Attitudes, Introduction, I).",
          "The transform is defined in §1.14(i).",
      ] {
          assert_eq!(clauses(line, Place::Elsewhere), Vec::<u8>::new(), "{line}");
      }
      for line in ["It is MY wish.", "The LBRP I performed.", "Then I, alone, turned it.", "I"] {
          assert_eq!(clauses(line, Place::Elsewhere), [3], "{line}");
      }
  }
  ```

- **Step 2: Run them.** `cargo test -p site --lib voice`. Expected: FAIL,
  `voice` not found.
- **Step 3: Implement** `Place`, `Refusal`, `prose`, and `refusals`, by
  Decisions 6 and 7, and add `pub mod voice;` to `lib.rs`. `prose` reads
  with `Parser::new_ext(text, Options::empty())`, the parser and options
  that render the text. `refusals` gives its refusals in the text's order,
  each word as the text writes it, and `!` as the word of clause 12. A
  block whose text is empty, or spaces alone, gives no string; a block of
  marks alone, as a paragraph that is one exclamation mark, gives its
  marks. `Case` and `cases` are
  Task 1.2's.
- **Step 4: Check.** `cargo test -p site --lib voice`, then `bin/check`.
  Expected: pass.
- **Step 5: Commit.**
  `git add tools/site/src && git commit -m "Read a text's prose, and refuse the four things the voice's check holds"`

#### Task 1.2: the reference, and its block of cases

**Covers:** 1, 3

Verify: `cargo test -p site --lib voice` passes, with Step 1's tests on the
reference's own block, and `bin/check` passes.

**Files:**
- Create: `site/voice.md`
- Modify: `tools/site/src/voice.rs`

- **Step 1: Write the failing tests,** in `voice.rs`'s `mod tests`.

  ```rust
  /// The repository's own reference.
  fn reference() -> String {
      let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/voice.md");
      std::fs::read_to_string(path).unwrap()
  }

  #[test]
  fn the_references_cases_are_read_from_its_one_block() {
      let found = cases(&reference()).unwrap();
      assert!(found.len() >= 40, "{}", found.len());
      assert!(found.contains(&Case {
          refused_by: Some(3),
          place: Place::Elsewhere,
          text: "I chose copper for the hands.".to_owned(),
      }));
      assert!(found.contains(&Case {
          refused_by: None,
          place: Place::Witness,
          text: "I chose copper for the hands.".to_owned(),
      }));
      // No block, two blocks, and a line that is no case are each refused.
      assert!(cases("# A reference\n\nNo block.\n").is_err());
      let block = "```cases\npass | A line.\n```\n";
      assert!(cases(&format!("{block}\n{block}")).is_err());
      for line in ["A line with no mark.", "maybe | A line.", "refuse | A line.", "refuse 4 | A line.", "pass 3 | A line."] {
          assert!(cases(&format!("```cases\n{line}\n```\n")).is_err(), "{line}");
      }
  }

  #[test]
  fn the_references_cases_are_judged_as_they_are_marked() {
      assert_eq!(misjudged(&reference()), Ok(Vec::<String>::new()));
      // A case marked wrongly is named, with what it drew.
      let wrong = "```cases\npass | It is your watch.\nrefuse 2 | A watch of one's own.\nrefuse 1 | We turn it for you.\n```\n";
      assert_eq!(misjudged(wrong).unwrap().len(), 3);
  }
  ```

- **Step 2: Run them.** Expected: FAIL, no `site/voice.md` and no `cases`.
- **Step 3: Write `site/voice.md`.** The file, whole, is below. Its
  clauses, their rules, and the examples the spec names are the spec's.
  Where the spec names no example for a clause, the example here is this
  plan's, drawn from the site's text as `main` holds it or made up and
  marked so; a clause's reason is the spec's where the spec gives one and
  otherwise says which decision it follows from. It links no page of the
  site, since the render's own check reads every `.md` it serves as a twin,
  takes whatever follows `](` in it for a link, a case of the block
  included, and holds an address within the site to resolve and to lead to
  a twin; so the one case of a link's address names another host. Check each quoted sentence against its
  place on `main` before the commit, and where a sentence there differs,
  stop and say so on the bead.

````markdown
# The site's voice

This file is the reference for the voice of escapewheel.org. Every text of
the site is held to it: the pages' copy, the Wheel's own tellings, the
glossary's definitions, and each section of each entry. So is every session
and every skill that writes for the site, which reads it here, in the
repository, or as the site serves it, at `/voice.md`. The decision that the
voice has one reference is recorded in the repository, under `docs/adr/`.

A clause gives its rule, its reason with the date of the decision behind
it, one example that passes, and one that fails. An example is drawn from
the site's own text wherever the site has one, and its place is named. A
failing example that the site has since mended keeps its place and says
that it was mended. Where the site has no failing example, one is made up
and marked as made up.

The reference grows by observed failure. A drift that is caught becomes a
clause, with the sentence that showed it as its failing example. A clause
is never added in anticipation of a failure nobody has seen.

## The stance

The site speaks as an observer, one step back from the work. That distance
is respect: the work is real, it affects people, it is complex and
sometimes dangerous, and it needs method and objectivity. The observer's
own experience is a risk, which procedure corrects. This is the operator's
decision of 3 December 2026.

## The general clauses

These hold on every surface. All thirteen are the operator's decision of
3 December 2026; where a clause rests on an earlier decision as well, its
reason names it.

### 1. No address

The text never speaks to its reader: no "you", no instruction, no
invitation, and no question put to them. *Checked in part: the pronoun.*

- Reason: an observer reports what is, and directs no one.
- Passes: Approaches, "On a watch": "Installation gives the route to a
  watch of one's own".
- Fails, made up: "Install the face on your watch."

### 2. No collective maker

No "we" and no "our". The subject of a sentence is the Wheel, a working, a
face, or a tradition. *Checked.*

- Reason: the stance stands one step back from the work, and a maker's
  "we" stands inside it.
- Passes: the home page: "The Wheel claims no place in either chain".
- Fails, made up: "We keep each face as its code."

### 3. First person only where the observer witnesses

"I" stands in the Field notes, where it acts in the life around a working,
and in a Reflection as a witness. It never makes the face: a choice of form
is told with the form as its subject. *Checked in part: by section.*

- Reason: the observer's own experience is recorded where it is the
  record, and nowhere else; a Reflection keeps the witness's "I" and never
  the maker's.
- Passes: Meniscus, Reflections: "I caught the urge to re-forge the face".
- Fails, made up: "I chose copper for the hands."

### 4. No claim of effect

The site never says what a face does for its wearer, never claims a cause,
and never judges whether a working helped. An impression is told as felt.

- Reason: there is no data for a cause or for an effect (the operator's
  decision of 30 November 2026, on the Field notes, which this clause
  carries to every surface).
- Passes: the colophon: "The faces are not medical devices."
- Fails: Salt & Void, Function and role, as it stood before this
  reference: "It clears the vessel, dissolves stale mental residue, and
  establishes baseline vacuity." It was mended in the change that wrote
  the reference.

### 5. What a tradition says is the tradition's

A claim about a practice is attributed, in its source's words where
possible.

- Reason: the site has no standing to assert what a tradition teaches; it
  can say that the tradition teaches it, and where.
- Passes: Approaches, "As a prayer wheel": "The prayer wheel is a form of
  the Tibetan tradition, which says of its own wheels:", and then the
  tradition's sentence, with its source.
- Fails: the Method page, as it stood before this reference: "The
  conscious mind sees a watch. The subconscious receives the signal." It
  was mended in the change that wrote the reference, by attribution to the
  text whose account it is.

### 6. Neither advocate nor skeptic

The subject is named in its own terms, such as grimoire, sigil, and
working, without apology and without persuasion.

- Reason: method and objectivity ask for the subject's own names, and for
  no verdict on it.
- Passes: the site's description of itself: "A horological grimoire".
- Fails, made up: "The faces are only a playful design exercise, whatever
  the old books say."

### 7. What is not known is said

The untested is called untested, and a nil result is recorded as one.

- Reason: a record that hides what it does not know cannot be corrected by
  procedure.
- Passes: Installation: "Whether one can be put on a watch by hand has not
  been tested". Datum Zero, Field notes: "The working produced no single
  dramatic peak."
- Fails, made up: "A package installs by hand without trouble."

### 8. Everything rests on something

A term of a lineage rests on its source, a fact of form on the face's code,
and a quotation on its text, word for word. A coinage of the site's own
rests on nothing outside it, and is marked as the site's.

- Reason: a reader can check what rests on something (for a lineage's
  term, the repository's record of 30 November 2026 on the glossary's
  sources).
- Passes: the glossary, Sigil: the term is given in the words of its
  source, with the passage's place.
- Fails, made up: "A sigil is a charged symbol, as is well known."

### 9. Borrowing is declared

The tradition is named, a crossing between traditions is named where it is
made, and no belonging is claimed.

- Reason: the Wheel borrows from traditions without belonging to them, as
  the colophon says.
- Passes: Tide Basin, Operational synthesis: "a reach that is the
  working's and not the vāyu's".
- Fails, made up: "The Wheel stands in the lineage of the five vāyus."

### 10. The topology of the Wheel, never the dynamics of ceremony

Nothing of the wear's protocol or duration, the sittings, or their timing.
That a face was worn, and what was observed then, is the Field notes' to
record.

- Reason: the dynamics of ceremony stay off the site (the operator's
  decisions of 26 November and 2 December 2026). The clause's ground is
  the ceremony and never the wearing, which the Field notes exist to
  record.
- Passes: the Hub's page, of its first station: "The clearing of the
  vessel and the dissolving of its residue."
- Fails, described and not written out, since a specimen of it would be
  what the clause keeps off the site: a sentence that gives how long a
  face is worn, or when a sitting begins.

### 11. No field note leaves its frame

No sentence of the Field notes is set on any other page or part of a page.
This reference is the one exception: it quotes notes as specimens of form.
It is no page of the site, and a specimen marked passing or failing is not
testimony.

- Reason: a field note set outside its frame reads as testimony.
- Passes: Tide Basin's description, where its page is shared: "Clean
  intake: breath, and vitality restored.", its station's line and no
  sentence of its notes.
- Fails, made up: the home page setting a sentence of Salt & Void's Field
  notes beside that entry's face.

### 12. No promotion

No superlative, no urgency, no promise, and no exclamation. Warmth comes
from what is shown. *Checked in part: the exclamation mark.*

- Reason: promotion speaks to a reader and claims an effect, which
  clauses 1 and 4 already refuse; a face shown live needs none.
- Passes: the colophon: "No image stands in for a face."
- Fails, made up: "The most beautiful watch faces ever made. Get yours
  today!"

### 13. Cadence varies by surface, and the stance does not

- Reason: a first page may be brief and a record may be long, and each is
  still an observer's.
- Passes: "Three ancient ideas. One escape wheel." where the home page
  opens, beside the colophon's "Each face is kept in this site's
  repository as Watch Face Format code.": two cadences, one stance.
- Fails, made up: "Three ancient ideas. One escape wheel. Yours."

The site's register stands beside these clauses: the exact term, glossed
and linked, in American English with the serial comma. It is recorded in
the repository, under `docs/adr/`, in the record on the site's prose, and
is not restated here.

## The surfaces

Each surface has its cadence, and some have clauses of their own.

### The door and the home page: aphoristic

Short declaratives that state what is, as a working's own statement does.
The door's text links no term.

- Reason: the door shows the live face, says what the Wheel is, and gives
  the routes in, and its links are only those routes (the operator's
  decision of 3 December 2026).
- Passes: where the home page opens: "Three ancient ideas. One escape
  wheel."
- Fails, made up: "Welcome to a site that sets out, at some length, to
  explain what the Wheel is and why it was made."

### The pages of copy: expository

The Method, the colophon, Approaches, and Installation. A page of copy
says what is so, in full sentences, and gives its reasons.

- Passes: the colophon: "Where a face's code reads a heart rate, a step
  count, or a battery level, fixed and neutral values are supplied, since
  a browser has none."
- Fails, made up: "Heart rate? Steps? Battery? All simulated."

### An entry

An entry's sections, in the order of their files, proceed from what can be
checked to what was only observed.

**Function and role.** A working names a state, and does not perform one.
A Function says what the working names in its tradition, and what its place
is in the Wheel's scheme. The second paragraph says where the working
stands in the scheme: what it opens, follows, completes, or is braided
against. It says nothing there, either, of what the working does to anyone.

- Reason: the site never says what a face does for its wearer (the
  operator's decision of 3 December 2026).
- Passes: Datum Zero: "Datum Zero names the discharge of excess
  inflammatory heat".
- Fails: Salt & Void, as it stood before this reference: "It clears the
  vessel". It was mended in the change that wrote the reference.

**Operational synthesis.** The tradition's account. Where the working
reaches past its tradition, the sentence says so.

- Passes: Tide Basin: "Its attention is diffused, a reach that is the
  working's and not the vāyu's."
- Fails, made up: "Prāṇa diffuses the attention across the whole field."

**Formulation.** An entry holds its own working. What every working shares
is stated once, on the Method page: the verbless statement, the opening
formula, and the state named without negative or avoidant framing. No
section of an entry restates it; each holds only what is unique to its
working. This is the operator's decision of 27 November 2026: the shared
method belongs where the method is taught.

- Passes: Salt & Void: "The qualifiers are postpositive."
- Fails, made up: "The statement is verbless, as every statement of the
  Wheel is."

**Morphology.** A specification, true to the face's code in every fact of
form.

- Reason: a fact of form rests on the face's code, by clause 8.
- Passes: Datum Zero: "Full unique consonants (10): T, H, S, M, Y, W, N,
  D, G, R."
- Fails, made up: "The hands are of brushed steel", of a face whose code
  draws no such finish.

**Reflections.** A Reflection names a real change in the craft from the
workings before it, in material, motion, polarity, layout, or the craft's
own habits, and reads it as the archetypal movement that asked for it;
continuity carried forward is movement too. It does not describe the face
alone, which is the Morphology's place, nor the wear, which is the Field
notes'. A Reflection with no real shift to name is left out, and a formula
repeated across entries is the decay to avoid. This is the operator's
decision of 30 November 2026: the early Reflections did exactly this and
added what no other section does, the transitions that make the Wheel one
movement, and the later ones had decayed into commentary on design. The
form is the subject of a sentence. An "I" is a witness's, never a maker's.

- Passes: Meniscus: "Meniscus exposed the hardening of a house style."
- Fails, made up: "The dial is handsome, and its palette is warm."

**Field notes** have a section of their own, below.

### The glossary: lexicographic

A definition says only what its source says, and a sentence of the site's
own says that it is the site's. The rule is recorded in the repository,
under `docs/adr/`, in the record on the glossary's sources.

- Passes: Psychic censor: "The account is the site's own."
- Fails, made up: "The psychic censor screens what reaches the
  subconscious.", with no word on whose account it is.

## The Field notes

The notes are a participant-observer's, in the first person: what was
seen, felt, and done.

- **An episode opens on its occasion.**
- **No line is about the notes themselves.** No sentence says whether an
  observation is contemporaneous or retrospective; where the time of an
  observation matters, the prose carries it, as Cupel's "Going in" does.
  This is the operator's decision of 27 November 2026: the marking was
  meant for the first few notes, which were made in retrospect, and
  repeated on every paragraph it ruins the notes.
- **No cause is claimed.** The notes record impressions and the events of
  a wear, and never claim a cause or judge whether a working was helped or
  hindered, since there is no data for that. This is the operator's
  decision of 30 November 2026.
- **No private detail, ceremony, or timing enters them.**

Four clauses more, each for a failing found in published notes (the
operator's decision of 3 December 2026).

### A. An observation, never a verdict

A note gives the occasion, what was noticed, and what it was noticed
against: a baseline, an expectation, or an earlier working. A summary of
how the wear felt is not a note.

- Fails: Salt & Void: "I felt noticeably lighter, more energized, and in
  less pain."
- Passes: Perfusion: "My first impression of Perfusion's deep carmine
  palette was guarded—expecting blood-red shades to feel
  unattractive—before the face reversed that judgment altogether."

### B. A feeling is reported as an event

It is not withheld. It is told as something that arose, on its occasion,
and was watched.

- Passes: Diaphane: "As the mismatch dawned, upset rose alongside an
  impulse to defend the original plan and a sense that the working was
  broken for departing from it. At the same time, I watched myself feeling
  upset from a distance".
- Fails, made up: "The wear was upsetting."

### C. Each note bears on its station

A note says what of the working it was observed against: its archetype,
its statement, its face, or its place in the Wheel. The link is the
observer's, told as noticed and never as cause. An episode with no such
link is left out, and none is made for it.

- Fails: Perfusion's last paragraph, which opens: "In an unrelated stretch
  of work".
- Passes: Cupel: "I found myself performing the exact operation of the
  archetype". Nadir: "The coincidence of that opening with this working
  stood out to me as a synchronicity."

This clause stands beside the rule against claiming a cause. The line
between them: the observer may say that a thing stood out against the
working, and may not say that the working produced it.

### D. Substance over count

A note that says only that the face pleased, or repeats what the Morphology
holds, is left out. A wear with little to observe gets a short section, and
a nil result is recorded as one.

- Fails: Athanor's second paragraph: "I found myself pausing to admire
  Athanor more as wear went on, drawn to the light-mode ivory chapter ring
  and the cloisonné dial work".
- Passes: Datum Zero: "The working produced no single dramatic peak."

## What the check holds

`site check` holds what a machine can enumerate, and nothing else.

It reads every text a page shows, where it is written: the pages' copy,
the Wheel's tellings and the lines of its domains and layers, the site's
description and summary, the facets' notes, each glossary term's
definition, and each section of each entry. A song's title and credit are
read; its lyrics are verse, and pass unread.

It reads text as the page shows it: a link's label and never its address,
and neither code nor a block quote. Words between double quotation marks
are quoted and passed over. A single mark opens a quotation only where no
letter or digit stands before it, and closes one only where none stands
after it, so that a possessive is no quotation. One limit follows: inside
a single quotation a plural possessive closes it, so a quotation that
holds one is set in double marks.

It refuses four things:

- a second-person pronoun or its contraction, anywhere (clause 1);
- a first-person plural pronoun or its contraction, anywhere (clause 2);
- a first-person singular pronoun or its contraction, in any text but an
  entry's Field notes and Reflections (clause 3);
- an exclamation mark, anywhere (clause 12).

It takes for something else the words of a statement set in capitals, as
THIS MY WISH; a capital standing among letters set apart by spaces or
commas, as a reduction lists them and as a name is spelled out; a Roman
numeral in a citation and after "Quarter"; and "(i)".

Clauses 1, 3, and 12 are checked in part. An instruction with no pronoun,
a maker's "I" in a Reflection, a superlative, and every clause not listed
here are held by the examples and by a reader. The check does not judge
tone, and it cannot tell a witness's "I" from a maker's.

The cases below are the check's own test: it reads this block and no other
part of this file, and must judge every case as it is marked. A case is a
mark, a bar, and a line of text. The mark is `pass`, or `refuse` with the
clause's number; `witness` after it sets the case in an entry's Field notes
or Reflections. A rule of the check is changed here and in the check
together.

```cases
pass              | Installation gives the route to a watch of one's own.
refuse 1          | Installation gives the route to your own watch.
refuse 1          | You're shown the face at once.
refuse 1          | The dial is for YOU alone.
pass              | The tradition says of its wheels: "you turn the wheel, and it blesses you."
pass              | The gloss reads “you yourself are seated” in its source.
pass              | Its chapter 40 says 'being (*you*) is born of *wu*' of the term.
pass              | Here the Hub takes it as 'the cauldron's space that holds the current'.
refuse 1          | The faces' code is your code, and the entries' text.
refuse 1          | The gloss reads 'the faces' code is yours' in its source.
pass              | The gloss reads "the faces' code is yours" in its source.
refuse 1          | The glosses read 'the gods' and your 'wheels' there.
pass              | [The first entry](https://example.org/your-own/) opens the Wheel.
pass              | The field is named `your_name` in the face's code.
pass              | > You are the wheel.
refuse 2          | We keep each face as its code.
refuse 2          | The faces are our record.
refuse 2          | Let's turn to the dial.
pass              | A working names one state in a single verbless line: *THIS MY WISH*, then the state.
pass              | Statement of intent: THIS MY WISH A BANISHING DEEP AND TRUE.
pass              | Its clauses are THIS MY WISH, FIVE SHEATHS, and ONE BELL.
refuse 3          | It is MY wish.
refuse 3          | I chose copper for the hands.
pass witness      | I chose copper for the hands.
refuse 3          | I
refuse 3          | The coincidence stood out to me as a synchronicity.
pass witness      | The coincidence stood out to me as a synchronicity.
refuse 3          | The palette carries my own habit.
refuse 3          | I'm drawn to the ivory chapter ring.
pass              | Clauses: THIS MY WISH (T H I S M Y W, 7) · A BANISHING (A B N I S H G, 7).
pass              | The set holds 4 vowels (I, A, E, U).
pass              | It holds all five English vowels (A, E, O, and I).
pass              | The core payload spans ten consonants and four vowels (A, E, O, and I).
pass              | The magician vibrates I H V H, A D N I, A H I H, and A G L A.
pass              | Quarter I
pass              | The ritual is given in *Liber O* (*The Equinox* I:2, 1909).
pass              | The four are named there ([*The Sublime Attitudes*](https://example.org/), Introduction, I).
pass              | The transform is defined in §1.14(i) of its source.
refuse 12         | The face is live!
refuse 12         | !
pass              | The source's own line reads "Behold!" and no more.
refuse 2 witness  | We watched the second hand turn.
refuse 1 witness  | You would have seen the glow.
refuse 12 witness | The glow came back!
```
````

- **Step 4: Implement `Case`, `cases`, and `misjudged`.** `cases` finds
  the fenced code blocks whose info string is `cases`, by the parser, and
  takes exactly one. Each line of it that is not empty is split at its
  first bar; the mark's words are `pass` or `refuse` with one of `1`, `2`,
  `3`, `12`, then `witness` or nothing; the text is the rest, trimmed. A
  `pass` carries no number. And:

  ```rust
  /// Each of the reference's cases that is judged otherwise than it is
  /// marked, one line to a case: its text, its mark, and what it drew.
  ///
  /// # Errors
  ///
  /// What `cases` refuses.
  pub fn misjudged(reference: &str) -> Result<Vec<String>, String>;
  ```

  A case is judged by `refusals` over each block `prose` gives of its
  text, in the case's place, by Decision 11.
- **Step 5: Check.** `cargo test -p site --lib voice`, then `bin/check`.
  Expected: pass. Where a case of the block is misjudged, the rule in
  `voice.rs` is mended to Decision 7, and the case is left as it is
  marked; where the two cannot agree, stop and say so on the bead.
- **Step 6: Commit.**
  `git add site/voice.md tools/site/src/voice.rs && git commit -m "Write the site's voice down as one reference, and test the check against its own cases"`

#### Task 1.3: the check over every text of the site

**Covers:** 2, 3, 4

Verify: `cargo test -p site --test check` passes, with Step 1's tests, and
`target/bin/site check` and `bin/check` pass on the repository as it
stands.

**Files:**
- Modify: `tools/site/src/check.rs`
- Test: `tools/site/tests/check.rs`

- **Step 1: Write the failing tests,** each on `common::site()` with one
  entry (`entry(s.path(), 0, "salt-and-void", "Salt & Void")`), in the
  file's own manner (`has`, `lacks`, `problems`).
  - `each_refusal_is_held_in_every_kind_of_source`: for each row of the
    table, and for each of the four refusals, the test writes the row's
    source with a made-up sentence that holds the refusal's word, asserts
    with `has` that a problem holds the row's place and the refusal's
    clause, as `clause 1 of site/voice.md`, and restores the source. The
    four words are `yours` (clause 1), `ours` (clause 2), `mine` (clause
    3), and an exclamation mark (clause 12), each in a sentence of its
    own, as "The face is yours.", "The face is ours.", "The face is
    mine.", and "The face is live!".

    | The source written | The problem's place |
    |---|---|
    | `site/copy/install.md`, with the sentence added as a paragraph | `site/copy/install.md` |
    | `site/copy/door.md`, the sentence, then "[The first entry](/entries/0-salt-and-void/)" | `site/copy/door.md` |
    | `site/wheel/0-hub.md`, with the sentence added as a paragraph | `site/wheel/0-hub.md` |
    | `site/wheel/0-hub.toml`, its `theme` set to the sentence | `site/wheel/0-hub.toml: its theme` |
    | `site/wheel/0-hub.toml`, its first station's `line` set to the sentence | `site/wheel/0-hub.toml:` and that station's name |
    | `site/wheel/layers.toml`, its `title` set to the sentence | `site/wheel/layers.toml: its title` |
    | `site/site.toml`, its `summary` set to the sentence | `site/site.toml: its summary` |
    | `site/glossary.toml`, by `common::glossary`, one term of the site's own whose definition is the sentence | `site/glossary.toml:` and the term's name |
    | `entries/0-salt-and-void/function.md`, the sentence | `entries/0-salt-and-void/function.md` |
  - `the_facets_notes_are_read_and_judged_as_any_text`: the facets'
    notes are written in the program, so they are proven through the two
    functions of Step 3. `texts(root)` holds one text for each of
    `source::FACETS`, at `tools/site/src/source.rs: the note of <key>`,
    whose words are that facet's note; and `voiced` of a text at that
    place whose words are each of the four sentences above gives one
    problem, with that place and the sentence's clause.
  - `a_first_person_stands_in_the_notes_and_the_reflections_alone`: "I
    watched the second hand.\n" passes as `field-notes.md` and as
    `reflections.md` (`lacks(…, &["site/voice.md"])`), and is refused, with
    `clause 3`, as each of `function.md`, `synthesis.md`, `formulation.md`,
    and `crafting.md`; "The face is yours.", "The face is ours.", and "The
    face is live!" are each refused in `field-notes.md` and in
    `reflections.md` as well.
  - `what_a_page_does_not_show_as_prose_is_not_read`: in `synthesis.md`,
    each of a block quote ("> You turn it.\n"), a code span, a link whose
    address holds `/your-own/`, a double quotation, and a single quotation
    passes; a glossary term's source whose `cite` and `at` hold "you"
    passes.
  - `the_references_cases_are_held_by_the_check`: with one case of
    `site/voice.md` remarked (the line that begins `refuse 3` and ends
    `| I chose copper for the hands.` rewritten as
    `pass | I chose copper for the hands.`), `has` finds
    `site/voice.md: its case`; with the block removed, `has` finds
    `site/voice.md:`; and with the file removed, `has` finds
    `site/voice.md: cannot be read`.
  - `the_repositorys_own_text_keeps_the_voice`:
    `assert_eq!(site::check::voice(&common::repo()), Vec::<String>::new());`
- **Step 2: Run them.** Expected: FAIL, no `voice` in `check`.
- **Step 3: Implement.**

  ```rust
  /// One text a page shows, as the voice's check reads it.
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct Text {
      /// Where it is written, as a problem names it.
      pub at: String,
      pub words: String,
      /// Whether its words are Markdown, or one plain line.
      pub markdown: bool,
      pub place: voice::Place,
  }

  /// Every text a page shows, where it is written. A source that cannot be
  /// read is another rule's to report, and is passed over here.
  #[must_use]
  pub fn texts(root: &Path) -> Vec<Text>;

  /// What the voice refuses in `text`, one problem's line to each word.
  #[must_use]
  pub fn voiced(text: &Text) -> Vec<String>;

  /// The site's voice (`site/voice.md`), where a machine can hold it: what
  /// `voiced` finds in each of `texts`, and each of the reference's own
  /// cases that is judged otherwise than it is marked.
  #[must_use]
  pub fn voice(root: &Path) -> Vec<String>;
  ```

  `check` adds what `voice` returns to its problems. `texts` gathers, each
  with the place the tests give:
  - every `.md` in `site/copy/`, by `source::listing`, as Markdown;
  - from `source::parts`: each part's telling, as Markdown, at
    `site/wheel/<stem>.md`; and at `site/wheel/<stem>.toml`, its `label`
    and `theme`, each set's `heading`, each set's `text` as Markdown, and
    each station's and each seed's `line`;
  - from `source::layers`: its `title`, its `pending`, its `text` as
    Markdown, and each layer's `line`;
  - `site/site.toml`'s `description` and `summary`;
  - each of `source::FACETS`' `note`, at
    `tools/site/src/source.rs: the note of <key>`;
  - each glossary term's `definition`, as Markdown, and never its sources'
    `cite` or `at`;
  - each section of each entry `source::entries` reads, as Markdown, at
    `entries/<slug>/<file>`, in `Place::Witness` for `field-notes.md` and
    `reflections.md` and `Place::Elsewhere` for the rest.

  `voiced` reads a text that is Markdown through `voice::prose`, and any
  other as one block, as written. A problem's line is

  ```text
  <place>: "<word>" breaks clause <n> of site/voice.md: <rule>
  ```

  with the rule, for clauses 1, 2, 3, and 12 in turn: `the text never
  speaks to its reader`; `no "we" and no "our"`; `a first person stands
  only in an entry's Field notes and Reflections`; and `no exclamation
  mark`. The reference's cases come from `voice::misjudged`, each as
  `site/voice.md: its case <line>`, and what `cases` refuses as
  `site/voice.md: <error>`; a reference that cannot be read is
  `site/voice.md: cannot be read: <error>`.
- **Step 4: Check.** `cargo test -p site`, `sh tools/build-tool.sh site`,
  `target/bin/site check`, then `bin/check`. Expected: pass, the
  repository's own text among it. Where the check refuses a text of the
  repository, stop, by the Global Constraint. An existing test whose
  made-up text the check refuses has that text reworded, its assertion
  unchanged.
- **Step 5: Commit.**
  `git commit -am "Hold every text the site shows to the voice's check, and the check to the reference's cases"`

#### Task 1.4: the reference, served as written

**Covers:** 5

Verify: `cargo test -p site --test render the_voice_reference_is_served_as_written_and_listed_in_llms_txt`
passes, and `bin/check` passes.

**Files:**
- Modify: `tools/site/src/render.rs`
- Test: `tools/site/tests/render.rs`

That a file ending `.md` at the site's root reaches the tool the craft's
circle reads the site with was settled before this part, on 2026-12-03:
the live site serves the home page's twin, `/index.md`, a root file of that
kind, with status 200 as `text/markdown; charset=utf-8`, and that tool
takes any body the site's own host answers with status 200. So the
reference's address is `/voice.md`, as the spec has it.

- **Step 1: Write the failing test,**
  `the_voice_reference_is_served_as_written_and_listed_in_llms_txt`, on
  `site()` with two entries, rendered not as a preview:
  - `out/voice.md` is byte for byte `site/voice.md`
    (`fs::read` of each, compared);
  - `llms.txt` holds the line
    `- [Voice](https://escapewheel.org/voice.md): the reference the site's text is held to: its stance, its clauses, and what its check holds`
    under `## Optional`;
  - `sitemap.xml` does not hold `voice`; no record of
    `assets/search.json` has a path that holds `voice`; `out/voice/` does
    not exist; and no `.html` file under `out` holds `voice.md`;
  - `site::preview::content_type(Path::new("voice.md"))` is
    `text/markdown; charset=utf-8`.
- **Step 2: Run it.** Expected: FAIL, no `out/voice.md`.
- **Step 3: Implement.** In `render`, beside `llms.txt`, write
  `voice.md` from the bytes of `site/voice.md` (`fs::read`, so that
  nothing is decoded and written again). In `twin::llms`, under
  `## Optional`, after the line for Approaches and before the tags' line,
  add the line the test gives; its words are a draft for the operator
  (Decision 10). Nothing else names the file: `Frame::twins`, the sitemap,
  the search records, and the page template are unchanged.
- **Step 4: See it in the preview.**
  `target/bin/site render --preview --out target/voice && cmp site/voice.md target/voice/voice.md`.
  Expected: no output.
- **Step 5: Check and commit.** `bin/check`, then
  `git commit -am "Serve the voice reference as written, and list it in llms.txt"`

#### Task 1.5: the four Functions, and the Method's sentence

**Covers:** 6, 7

Verify: `target/bin/site check` and `bin/check` pass; the four files and
`site/copy/method.md` differ from `rad/main` in exactly the sentences
below; and every feed item's `<id>`, `<published>`, and `<updated>` are the
base's.

**Files:**
- Modify: `entries/0-salt-and-void/function.md`, `entries/1-panthera/function.md`, `entries/6-cupel/function.md`, `entries/10-diaphane/function.md`, `site/copy/method.md`

- **Step 1: Reword the four Functions,** each in its first paragraph, the
  rest of the sentence and the file untouched (the operator's approval of
  3 December 2026, 15:22Z).

  | File | As it stands | As it becomes |
  |---|---|---|
  | `entries/0-salt-and-void/function.md` | It clears the vessel, dissolves stale mental residue, and establishes baseline vacuity. | It names the clearing of the vessel, the dissolving of stale mental residue, and baseline vacuity. |
  | `entries/6-cupel/function.md` | It discriminates clean biological and mental signal from residual noise and stagnation. | It names the discrimination of clean biological and mental signal from residual noise and stagnation. |
  | `entries/10-diaphane/function.md` | It establishes ontological transparency: the dissolution of… | It names ontological transparency: the dissolution of… |
  | `entries/1-panthera/function.md` | Panthera locks Spare's canonical archetype: embodied, predatory vitality… | Panthera holds Spare's canonical archetype: embodied, predatory vitality… |

- **Step 2: Reword the Method's sentence.** In `site/copy/method.md`,
  under "A common intent, a private cipher.", the two sentences "The
  conscious mind sees a watch. The subconscious receives the signal."
  become, by Decision 9:

  ```markdown
  By Spare's account in *The Book of Pleasure*, a sigil's form escapes
  "the detection of the Ego" and so allows the desire "free passage to
  the sub-consciousness"; here that form is a watch dial.
  ```

  The item's first two sentences stand, and the lines are wrapped as the
  file wraps its list. Before the commit, open the transcription the
  glossary's entry for Sigil cites, at "Sigils. Belief with Protection",
  and see that the two quoted phrases stand there word for word; where
  either does not, stop and say so on the bead.
- **Step 3: Compare with the base.**

  ```sh
  git diff --stat rad/main -- entries site/copy
  sh tools/build-tool.sh site && target/bin/site render --preview --out target/voice
  for f in target/base/feed.xml target/voice/feed.xml; do grep -o '<id>[^<]*</id>\|<published>[^<]*</published>\|<updated>[^<]*</updated>' "$f" > "$f.ids"; done
  cmp target/base/feed.xml.ids target/voice/feed.xml.ids && echo ids-and-dates-unchanged
  ```

  Expected: five files changed, one line each but for the Method's three;
  and `ids-and-dates-unchanged`.
- **Step 4: Check and commit.** `bin/check`, then
  `git commit -am "Have four Functions name what their workings name, and give the Method's account of the sigil to Spare"`.
  The body says that the Functions are the operator's of 3 December 2026
  and that a claim of effect and an unattributed account are what the
  voice's fourth and fifth clauses refuse.

#### Task 1.6: the record and the documents

**Covers:** 8, 9

Verify: `bin/check` passes; the record's row stands at the top of the
README's index; and `docs/new-entry.md` holds no rule of voice that
`site/voice.md` holds.

**Files:**
- Create: `docs/adr/NNNN-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md`
- Modify: `README.md`, `docs/new-entry.md`, `AGENTS.md`, `docs/site.md`

- **Step 1: Write the record,** in the form of `docs/adr/0010-…`, with the
  next number free (Decision 4): the title "The site speaks as an observer,
  and its voice is held to one reference"; Date 2026-12-03; Status
  Accepted, recorded from the spec. **Context:** no document said what the
  site's voice is; "the field-observer voice" was cited and nowhere
  written, the rules that existed stood partly in `docs/new-entry.md` and
  partly in the craft's skills, and `site check` held no rule of prose.
  **Decision,** the operator's, of 3 December 2026, each with its reason as
  the spec's [The operator's decisions](../specs/2026-12-03-bridges-voice-design.md#the-operators-decisions)
  gives it: the stance and its reason (13:19Z); that the stance is written
  down as one reference, kept apart from this record as configuration
  (13:44Z); that its form is numbered clauses, each with its reason and
  examples (14:01Z); that `site check` holds what can be enumerated and a
  reader the rest; that the site serves the file, at `/voice.md`, and the
  craft's skills read it there, so that both repositories have one source
  and no copy; and that the reference grows by observed failure. It
  records that ADR 0006's register stands beside the reference.
  **Consequences:** a text of the site and a skill that writes for it are
  held to `site/voice.md`; a rule of voice is changed there and nowhere
  else; a rule of the check is changed with the reference's cases; and the
  check is a tripwire, by the spec's Limits. The record names no audience.
- **Step 2: Add its row** at the top of the README's table, with the date
  2026-12-03 and status Accepted. In the README's layout, the line for
  `site/` gains the voice reference, `site/voice.md`, which the site
  serves as written.
- **Step 3: `docs/new-entry.md`, "What holds for every entry".** The three
  rules of voice leave it, since the reference now holds them with their
  dates and reasons: "Field notes are the observations.", "Reflections are
  the shift in the craft.", and "An entry holds its own working.". In
  their place stands one item:

  ```markdown
  - **The voice is the site's.** Every section is written and read against
    [the voice reference](../site/voice.md): the stance, the general
    clauses, and the section's own clauses, the Field notes' among them
    (the operator's decision of 3 December 2026: the voice has one
    reference, and every text of the site is held to it). `site check`
    holds the part of it a machine can; the rest is held by a reading of
    the draft against the reference, clause by clause.
  ```

  "The site's English." keeps its words and gains a pointer to the
  reference for the register. The routine's own rules stay as they are:
  the wear first, the sealing, the public history, the code that settles
  form, that only `entry/` is read, that every term is defined, and that
  `sigil-workings` stays private. Where a later step of the routine says
  to read a draft, it says that the reading is against the reference.
- **Step 4: `AGENTS.md`, "Writing here".** The first item's second
  sentence becomes: "The site's prose follows
  [the voice reference](site/voice.md), and the further rules of
  [docs/new-entry.md](docs/new-entry.md#what-holds-for-every-entry)."
- **Step 5: `docs/site.md`.** A new section, "The voice", after "The
  glossary" and before "Drafting an entry", says: what `site/voice.md` is
  and who is held to it; that `site check` reads every text a page shows
  and refuses four things, naming them and what is taken for something
  else, with the problem's line as Task 1.3 gives it; that the check reads
  the reference's block of cases and how a case is written; that a rule of
  the check and its cases change together; and that the render serves the
  file as written at `/voice.md`, lists it in `llms.txt`, and gives it no
  page, no link, no place in the sitemap, and no record in search.
- **Step 6: Check and commit.** `bin/check`, then
  `git add docs README.md AGENTS.md && git commit -m "Record that the site speaks as an observer, and point the routine and the reference at its voice"`

- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`. Where another change landed first, resolve with both kept,
  renumber the record by Decision 4, its file, title line, and README row,
  and run `bin/check` once more.

**Part 1 is complete when** its patch is merged to `main`, `site publish`
has run from canonical `main`, `https://escapewheel.org/voice.md` answers
with the reference, and the record is in the README's index.

---

### Part 2: escapewheel.org, the entry

**Built by:** convoy. **Depends on:** Part 1 merged (Decision 2).
bridges-structure's Song part, which it also follows, is on `main`.

An entry's page takes its order from the list of its files again, and
proceeds from what can be checked to what was only observed: Function and
role, the Song where the entry has one, Operational synthesis, Formulation,
Morphology, Reflections, and Field notes, each open under its heading and
its anchor. Provenance's disclosure, the folds over the Morphology's lists,
the Song's closed lyrics, the regions of links, and the script that opened
a disclosure for a link are removed, so that no page of the site renders a
`<details>` element. The twin, the feed, and the search text follow the
page, with every feed item's id and dates as before. The decision is
recorded, and ADR 0010 is marked superseded in part.

The Song part landed on `main` at `79fc829`, and this part names its
functions and tests as `main` has them there: `song_section`,
`song_path`, `Entry::lyrics`, `Facts::song`, `markdown::FOLDS`,
`markdown::folded`, `markdown::SONIC`, and the tests' `common::song` and
`songful`.

Each task of this part removes something that kept tests still hold. A
task names each such test this plan found, and the list may not be
whole: before a task's commit, `cargo test -p site` and the browser tests
are run, and a kept test that fails because it holds what the task
removes is brought to what is so, with every assertion kept that does
not rest on the thing removed. A test that fails for any other reason is
a fault to mend in the code, or to raise on the bead.

A task's brief is read with this plan's Global constraints and its
Decisions, in `docs/superpowers/plans/2026-12-03-bridges-voice.md`.

**Requirements**

1. After the head and the face, which keep what bridges-structure gave
   them, an entry's sections stand in the order of `source::SECTIONS`,
   each open under its heading and its anchor. `SECTIONS` alone sets the
   order, and `OPEN` and `PROVENANCE` are removed.
2. Nothing is folded. Provenance's disclosure is removed with its line;
   the folds over the Morphology's lists are removed, and the lists under
   "Horological Transmutation" and "Sonic Transmutation" stand open, as
   the list under "Symbolic Reduction" does; and no page of the site
   renders a `<details>` element.
3. The Song's section stands after Function and role, on the page, in the
   twin, and in the feed's item, with its lyrics open under it.
4. `site/unfold.js` is removed, with the line that loads it, the asset the
   render wrote, and the tests that drove it. A link to a section arrives
   by the browser alone.
5. A term or a name links at its first use on a page, there being no
   region to count apart.
6. An entry's search text holds every section's words, in the page's
   order; the head's statement is left out of it, as before.
7. The twin and the feed's item take the page's order, whole; the line
   that named Provenance's sections is removed from both; and every feed
   item's `<id>`, `<published>`, and `<updated>` are as before.
8. `site check` reads a Song's title and credit as it reads every other
   text a page shows, and passes its lyrics unread (Decision 5).
9. In the browser, wide and at a phone's width, a link to each section of
   an entry arrives at it with script turned off, and no page scrolls
   sideways at 360 or 390 px with the Morphology's lists open.
10. A record, by ADR 0001's form, holds the decision that an entry
    proceeds from what can be checked to what was observed and that
    nothing on the site is folded, by the spec's
    [The records](../specs/2026-12-03-bridges-voice-design.md#the-records),
    item 2; ADR 0010's status becomes "Superseded in part" and names it;
    and the README's index holds both.
11. `docs/site.md`, `docs/new-entry.md`, `design/README.md`, the specimen,
    the glossary's opening comment, and the two earlier designs are
    brought into line, by the spec's
    [The documents that change](../specs/2026-12-03-bridges-voice-design.md#the-documents-that-change).

#### Task 2.1: the page's order, with the Song after the Function

**Covers:** 1, 3, 5

Verify: `cargo test -p site --test render` passes, with Step 1's tests, and
`bin/check` passes.

**Files:**
- Modify: `tools/site/src/render.rs`, `design/components/40-entry.css`
- Test: `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

- **Before Step 1, the base.** `git fetch rad`, then branch from
  `rad/main` as `voice-2-entry`. See that Part 1 and the Song part are
  there:

  ```sh
  git grep -q 'pub fn refusals' rad/main -- tools/site/src/voice.rs && echo voice-landed
  git grep -q 'pub struct Song' rad/main -- tools/site/src/source.rs && git grep -q 'fn song_section' rad/main -- tools/site/src/render.rs && echo song-landed
  ```

  Expected: `voice-landed` and `song-landed`. Without either, stop: the
  part waits, and its bead says so. Run `bin/check`; expected,
  `bin/check: everything passes`. Then keep the base's rendering, which
  later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Rewrite the tests of the page's order.**
  - `the_experience_comes_first_and_provenance_is_folded` becomes
    `an_entrys_sections_stand_in_their_files_order_each_open`: with the six
    sections it writes today, the page holds `id="function"`,
    `id="synthesis"`, `id="formulation"`, `id="crafting"`,
    `id="reflections"`, and `id="field-notes"`, in that order; it holds no
    `class="provenance"`; and each section's markup is whole, as the test
    asserts it today.
  - `provenance_names_only_what_it_holds`,
    `the_morphologys_fold_stays_within_provenance`, and
    `provenance_links_its_own_first_uses` are removed.
  - New, `an_entry_leaves_no_gap_for_a_section_it_does_not_hold`: with
    `function.md` and `field-notes.md` alone beside the default
    Formulation, the order is `id="function"`, `id="formulation"`,
    `id="field-notes"`.
  - New, `a_term_links_once_on_an_entrys_page`: with a glossary of one
    term of the site's own, used in `function.md`, in `crafting.md`, and
    in `field-notes.md`, the page links it in the Function and in neither
    of the others: its `href` stands once in the entry's body.
  - The Song part's `a_song_stands_after_the_function_and_before_provenance`
    becomes `a_song_stands_after_the_function`: its order is
    `id="function"`, `id="song"`, then `id="synthesis"`. And new,
    `a_song_opens_an_entry_that_has_no_function`: with no `function.md`,
    `id="song"` stands before the first section's `id`.
  - The search record takes its text from the page as it is rendered, so
    its order moves in this commit.
    `an_entrys_search_text_keeps_every_word_but_the_lines_and_the_statement`
    asserts the words in the page's new order: `Betafunction.`,
    `Gammasynthesis.`, `Deltaderivation.`, `Epsilonmorphology.`,
    `zetafold.`, `Etareflections.`, `Alphanotes.`. Its other assertions
    stand until Task 2.3.
  - `a_term_links_once_on_a_page_and_in_each_definition` holds
    Provenance's second count of a term: it expects the Hub linked twice
    on the entry's page, once at the standfirst and once more in the
    Operational synthesis. It becomes one link, at the standfirst; the
    Synthesis's sentence stands with `Hub` unlinked and `zero point`
    linked; and its assertions on the domain's page and the glossary
    stand.
  - Each other kept test that places a section inside
    `class="provenance"` loses that placing and keeps the rest of what it
    asserts: `a_songs_making_folds_beside_the_faces`, which has its
    Morphology stand inside Provenance, and
    `an_entry_without_a_song_is_unchanged` are two. Find them with
    `grep -n -i 'provenance' tools/site/tests/render.rs`; those that hold
    the twin's or the feed's line of Provenance are Task 2.3's.
  - In `tools/frames/test-site.mjs`, the block that drives Provenance is
    removed in this commit, since the disclosure goes in it: the links
    that leave it open or closed, its summary reached by Tab and opened
    by Enter, and the script's opening of it and of the inner fold for a
    link and for a `hashchange`. Of the Song's tests there, the two that
    read Provenance go with it: that the Morphology holds two closed
    folds, which the test finds inside it, and that a link into the Sonic
    fold opens it. The file's opening comment loses the words that name
    them. What replaces the block is Task 2.4's.
- **Step 2: Run them.** Expected: FAIL, the page still leads with the
  Field notes.
- **Step 3: Implement,** in `entry_page`. The sections are rendered in the
  order `entry.sections` holds them, which is `SECTIONS`' order, each by
  `section`, on the page's own `links`: no region is begun, so a term
  links at its first use on the page. The Song's section is set after the
  section labelled "Function and role", and before the first section
  where the entry has no Function. Nothing wraps the sections: the
  `<details class="provenance">`, `links.region()`, and `links.close` go
  from `entry_page`, with the comment that explained them. In
  `40-entry.css` the `.provenance` rules go, with their comment.
  `source::OPEN`, `source::PROVENANCE`, and `provenance_line` stay for
  this commit, since the twin and the feed still read them (Task 2.3).
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Set an entry's sections in their files' order, each open, from what can be checked to what was observed"`.
  The body gives the operator's two decisions of 3 December 2026 and
  their reasons, as the spec has them.

#### Task 2.2: nothing folds

**Covers:** 2, 3, 5

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests,
`no_page_of_the_site_renders_a_details_element` among them.

**Files:**
- Modify: `tools/site/src/markdown.rs`, `tools/site/src/render.rs`, `tools/site/src/check.rs`, `design/components/40-entry.css`, `design/components/42-song.css`
- Test: `tools/site/tests/render.rs`, `markdown.rs`'s own tests, `tools/frames/test-site.mjs`

- **Step 1: Rewrite the tests.**
  - `the_morphologys_transmutation_folds_and_its_reduction_stays_open`
    becomes `the_morphologys_lists_stand_open`: the Morphology's section
    holds the items of the Symbolic Reduction and of the Horological
    Transmutation, each in a plain `<ul>`, and no `<details` and no
    `<summary`.
  - `a_fold_links_its_own_first_uses_and_the_open_prose_its_own` is
    removed; Task 2.1's `a_term_links_once_on_an_entrys_page` holds what
    replaces it.
  - `an_entry_without_a_song_is_unchanged` asserts the Morphology's
    `<details class="fold">` with its summary. In its place it asserts
    the Horological Transmutation's list open, its item "Palette and
    material: black (#000000)." in a plain `<ul>`; its checks that the
    page, the twin, the feed, and the output hold nothing of a song
    stand.
  - The Song part's `a_songs_making_folds_beside_the_faces` becomes
    `a_songs_making_stands_open_beside_the_faces`: the Morphology holds
    the three groups' lists open; with a term in each group's list, the
    term links in the first and in neither of the others; and the entry's
    record in `search.json` holds the Sonic group's words.
  - The Song part's test of the Song's section asserts the lyrics open:
    after the credit stands `<div class="lyrics">`, then each stanza as a
    `<p>`, its lines ended by `<br />`, then `</div>`; the page holds no
    `<details class="lyrics">` and no `<summary>Lyrics</summary>`; a term
    in the lyrics is not linked.
  - New, `no_page_of_the_site_renders_a_details_element`: a site with two
    entries, the first with all six sections, a `crafting.md` of the three
    groups, and `common::song` with lyrics, is rendered not as a preview;
    no file under `out` whose name ends `.html` holds `<details` or
    `<summary`.
  - In `markdown.rs`: the tests of `render_linked_folding` and of the
    fold's summary are removed:
    `the_list_under_the_named_item_folds_under_a_line_of_its_leads`,
    `a_leads_markup_and_a_loose_list_keep_it_whole_in_the_summary`,
    `a_fold_links_its_own_first_uses_and_counts_for_none_outside_it`,
    `a_fold_links_a_name_at_its_own_first_use_but_never_the_page_itself`,
    `a_term_only_a_fold_links_is_the_pages_use`, and
    `two_sibling_makings_fold_each_under_its_own_line`. The test that holds every published
    entry's `crafting.md` to its fold,
    `every_entrys_morphology_folds_its_transmutation`, becomes
    `every_published_morphology_names_its_horological_transmutation`:
    `grouped(&text, &GROUPS)` holds `GROUPS[0]` for each entry's
    `crafting.md`. A new test holds `grouped` itself: a group is a
    top-level item of the Morphology's list, named exactly, with a list
    under it; a name in a paragraph, or an item with no list under it, is
    none. `a_region_links_on_its_own_and_counts_for_no_first_use_outside_it`
    is removed with `Links::region` and `Links::close`, and so is any
    other test of the file that calls either.
  - In `tools/frames/test-site.mjs`, the Song's test of what this commit
    removes goes with it: the Lyrics disclosure reached by Tab and opened
    by Enter. Its tests that the song's audio plays, and that nothing
    scrolls sideways at 360 px, stand.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement,** by Decision 16.
  - `markdown.rs`: `fold`, `fold_summary`, `FOLD_OPENS`, `FOLD_CLOSES`,
    and `render_linked_folding` are removed, and `render_events` loses the
    parameter that named the folds and the links it began afresh inside
    one. `FOLDS` becomes `GROUPS`, with the same two names, and `folded`
    becomes `grouped`, with the same answer: which of the names `text`
    holds as a top-level item with a list under it. `SONIC` stays.
    `Links::region` and `Links::close` are removed, nothing being left to
    call them, and the sentences of `Links`' own comment on a fold go with
    them.
  - `render.rs`: `section` renders the Morphology with `render_linked`, as
    every other section. `song_section` sets the lyrics in
    `<div class="lyrics">`, open, in place of its `<details>`.
  - `check.rs`: the pairing of a Sonic Transmutation with a song calls
    `grouped` and `GROUPS`.
  - `40-entry.css`: the `.section .fold` rules go, with their comment.
    `42-song.css`: the lyrics' rules for a disclosure and its summary go;
    the stanzas keep the measure and the space the fold's list had.
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Set the Morphology's lists and a song's lyrics open, and remove the folds and the regions of links"`.
  The body gives the operator's reasons of 3 December 2026 (14:21Z): the
  folds were easy to miss altogether; a grimoire and a field report may be
  as complex and detailed as they have to be; and content is edited until
  it is fit to show, never folded away.

#### Task 2.3: the twin, the feed, and the search text

**Covers:** 6, 7

Verify: `cargo test -p site` passes, with Step 1's tests, and Step 4's
comparison prints `ids-and-dates-unchanged`.

**Files:**
- Modify: `tools/site/src/render.rs`, `tools/site/src/source.rs`
- Test: `tools/site/tests/render.rs`

- **Step 1: Rewrite the tests.**
  - `the_twin_takes_the_pages_order_whole`: the twin holds, in order,
    `- Code: `, `\n> THIS MY WISH ONE BELL\n`, `\n## Function and role\n`,
    `\n## Operational synthesis\n`, `\n## Formulation\n`,
    `\n## Morphology\n`, `\n## Reflections\n`, and `\n## Field notes\n`;
    it holds neither `Provenance` nor `details`.
  - `the_feed_takes_the_same_order_and_keeps_each_items_id_and_dates`: the
    item's content holds, in order, `<blockquote>`,
    `<h2>Function and role</h2>`, `<h2>Operational synthesis</h2>`,
    `<h2>Formulation</h2>`, `<h2>Morphology</h2>`, `<h2>Reflections</h2>`,
    and `<h2>Field notes</h2>`; it holds no `Provenance`; and its `id`,
    `published`, and `updated` are asserted as they are today. The
    constant `PROVENANCE_LINE` is removed.
  - `an_entrys_search_text_keeps_every_word_but_the_lines_and_the_statement`
    becomes `an_entrys_search_text_keeps_every_word_but_the_statement`:
    the words stand in the order Task 2.1 gave them; "Palette and
    material" stands once, as its item's lead; and the statement's words
    stand once.
  - In `source.rs`'s own tests, `the_page_order_is_open_then_provenance`
    is removed;
    `an_entrys_page_takes_its_sections_in_the_pages_order_not_the_files`
    becomes `an_entry_holds_its_sections_in_their_files_order`, asserting
    the order of `entry.sections` and, as today, its statement; and
    `an_entry_has_a_statement_only_where_its_formulation_opens_with_a_quote`
    keeps every assertion on `statement()` and loses its one on
    `provenance()`.
  - `a_songs_twin_and_feed_item_carry_it` finds the Song in the twin
    between its heading and the word Provenance. It asserts `## Song`
    after `## Function and role` and before `## Operational synthesis`,
    with what the Song holds between `## Song` and that next heading, and
    the feed's Song after the Function's heading and before the
    Synthesis's.
  - `the_feed_says_what_each_entry_is_and_keeps_one_days_entries_in_order`
    and `the_feed_carries_each_entrys_sections_in_full` each hold the
    paragraph of Provenance's line in an item's expected content. The
    paragraph leaves both expectations, and the sections stand in the
    page's order; their checks of the item's facts, its order among the
    items, its whole content, and its links' whole addresses stand.
  - Any other kept test that holds the twin's or the feed's line of
    Provenance loses it:
    `grep -n -i 'provenance' tools/site/tests/render.rs` finds them.
  - `an_entrys_twin_holds_every_section_it_holds` stands unchanged, and
    passes.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.** `twin::entry` and `feed_content` each write the
  statement, then the sections in the order `entry.sections` holds them,
  the Song after the Function as on the page, and no line of Provenance.
  Then nothing reads them, and these are removed: `source::OPEN`,
  `source::PROVENANCE`, `Entry::of`, `Entry::open`, `Entry::provenance`,
  and in `render.rs` the constant `PROVENANCE` and `provenance_line`, with
  its name in `twin`'s `use`. What `text_of` did to leave a disclosure's
  line out of the search text is removed with the disclosures. The
  comment on `SECTIONS` says that it sets the page's order, the twin's,
  and the feed's.
- **Step 4: Compare the feed with the base.**

  ```sh
  sh tools/build-tool.sh site && target/bin/site render --preview --out target/voice
  for f in target/base/feed.xml target/voice/feed.xml; do grep -o '<id>[^<]*</id>\|<published>[^<]*</published>\|<updated>[^<]*</updated>' "$f" > "$f.ids"; done
  cmp target/base/feed.xml.ids target/voice/feed.xml.ids && echo ids-and-dates-unchanged
  ```

  Expected: `ids-and-dates-unchanged`. Each item's content differs from
  the base's in its order and in the line it no longer holds, which the
  spec's rule for the feed allows.
- **Step 5: Check and commit.** `cargo test -p site`, `bin/check`, then
  `git commit -am "Give the twin, the feed, and the search text the page's order, with no line of Provenance"`

#### Task 2.4: a link arrives by the browser alone

**Covers:** 4, 9

Verify: `bin/check` passes whole, with Step 1's browser tests, with script
and without, wide and at a phone's width.

**Files:**
- Delete: `site/unfold.js`
- Modify: `tools/site/src/render.rs`, `tools/frames/test-site.mjs`, `tools/test/chord-site.sh`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the tests.**
  - In `tools/site/tests/render.rs`,
    `an_entrys_page_loads_no_script_to_open_a_disclosure`: the entry's
    page does not hold `unfold.js`, and `out/assets/unfold.js` does not
    exist.
  - `tools/test/chord-site.sh` gives the made-up Wheel's first entry all
    six sections, each a line made up for the tests, beside the song and
    the Morphology of three groups the Song part gave it.
  - In `tools/frames/test-site.mjs`, in place of the tests of the
    disclosures that Tasks 2.1 and 2.2 removed: on `target/check-chord`'s
    first entry, at
    1280 px and at 390 px, with `javaScriptEnabled` false and then true:
    for each of `function`, `song`, `synthesis`, `formulation`,
    `crafting`, `reflections`, and `field-notes`, the page is opened at
    `/entries/<slug>/#<id>` and the element with that `id` stands within
    the viewport; the page holds no `details` element; and at 360 px and
    at 390 px the page does not scroll sideways
    (`document.documentElement.scrollWidth <= document.documentElement.clientWidth`).
    The same absence of `details` is asserted on the home page, the
    colophon, a domain's page, and the glossary. The file's opening
    comment, which lists what it tests, is brought into line.
- **Step 2: Run them.** Expected: the render test FAILS, and the browser
  tests of the sections pass already where the browser scrolls to a
  fragment.
- **Step 3: Implement.** `site/unfold.js` is deleted. In `render`, the
  list of scripts written to `assets/` loses it, and `entry_page`'s
  closing `<script type="module" src="/assets/unfold.js"></script>` goes.
- **Step 4: Check.** `bin/check`, whole. Expected:
  `bin/check: everything passes`.
- **Step 5: Commit.**
  `git commit -am "Remove the script that opened a disclosure, and reach every section of an entry by the browser alone"`

#### Task 2.5: the check reads a Song's title and credit

**Covers:** 8

Verify: `cargo test -p site --test check a_songs_title_and_credit_keep_the_voice_and_its_lyrics_pass`
passes, and `bin/check` passes.

**Files:**
- Modify: `tools/site/src/check.rs`
- Test: `tools/site/tests/check.rs`

- **Step 1: Write the failing test,**
  `a_songs_title_and_credit_keep_the_voice_and_its_lyrics_pass`, on
  `common::site()` with one entry and `common::song(root, entry, Some(…))`:
  - with the lyrics "You are the wheel!\nI turn you\n\nWe turn\n", the
    check finds no problem that names `site/voice.md`;
  - for the song's `title` and then for its `credit`, and for each of
    the four sentences of Task 1.3's table ("The face is yours.", "The
    face is ours.", "The face is mine.", and "The face is live!"), the
    field is rewritten in `entry.toml` as the sentence, `has` finds its
    place, `entries/0-salt-and-void/entry.toml: its song's title` or
    `entries/0-salt-and-void/entry.toml: its song's credit`, with the
    sentence's clause, as `clause 1 of site/voice.md`, and the field is
    restored.
- **Step 2: Run it.** Expected: FAIL, the title and the credit are not
  read.
- **Step 3: Implement.** `check::voice` reads, for each entry with a song,
  its `title` and, where given, its `credit`, each one block as written,
  in `Place::Elsewhere`, at the places the test names. It does not read
  `Entry::lyrics`.
- **Step 4: Check and commit.** `cargo test -p site`, `bin/check`, then
  `git commit -am "Hold a song's title and credit to the voice, and pass its lyrics as verse"`

#### Task 2.6: the records, the documents, and the specimen

**Covers:** 10, 11

Verify: `bin/check` passes; both records' rows stand in the README's index,
ADR 0010's as "Superseded in part"; `grep -rn 'unfold\|Provenance' docs/site.md docs/new-entry.md design/README.md design/specimen/specimen.html`
finds only sentences that say what was removed and when; and the stills of
Step 7 have been read and what they showed fixed.

**Files:**
- Create: `docs/adr/NNNN-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md`
- Modify: `docs/adr/0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md`, `README.md`, `docs/site.md`, `docs/new-entry.md`, `design/README.md`, `design/specimen/specimen.html`, `site/glossary.toml`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the record,** in the form of `docs/adr/0010-…`, with the
  next number free (Decision 4): the title "An entry proceeds from what
  can be checked to what was observed, and nothing on the site is folded";
  Date 2026-12-03; Status Accepted, recorded from the spec, and saying
  that it supersedes ADR 0010 as to the order and the disclosure, and the
  decision of 1 December 2026 as to the Morphology's fold. **Context:**
  what ADR 0010 set, and what the operator found on testing the site: an
  entry that opens on its one first-person section and compresses its
  technical sections reads softer and more subjective than before, and
  the folds were easy to miss altogether. **Decision,** the operator's, of
  3 December 2026, each with its reason as the spec gives it: the order
  of an entry's sections comes into this change (13:44Z); the order is
  the one most fitting to an anthropologist and to the stance, which is
  the order of 25 November 2026, an entry proceeding from what can be
  checked to what was only observed (14:12Z), with the spec's table of
  what each section rests on; and no section of the site is folded
  (14:12Z, reasons at 14:21Z). **What stands of ADR 0010:** the statement
  in the head, linking no term and left out of the search text; that
  nothing is removed; that links and search reach every section; and that
  the twin and the feed take the page's order whole. **Consequences:**
  `SECTIONS` alone sets the order of the page, the twin, and the feed; no
  page renders a `<details>` element; a term links at its first use on a
  page; a feed item's content follows its entry while its id and dates
  never change; and a list that reads badly on a small screen is mended by
  editing it. The record names no audience.
- **Step 2: ADR 0010.** Its Status's first line becomes "Superseded in
  part", and a paragraph under it names the new record and says what it
  supersedes and what stands. Its text is kept. The README's index gains
  the new record's row at its top, with the date 2026-12-03 and status
  Accepted, and ADR 0010's row reads "Superseded in part".
- **Step 3: `docs/site.md`, "An entry".** The paragraphs that give the
  page's order, the statement, Provenance, the regions of links, the twin
  and the feed, the Morphology's fold, and the three regions in the
  paragraph on links are rewritten to what is so: the page's order is the
  order of the entry's files, from what can be checked to what was only
  observed, with the decision's date and reason and the new record
  linked; the statement's place is unchanged; nothing is folded, and the
  Morphology's lists stand open; a link to a section arrives by the
  browser alone; a term or a name links at its first use on the page; the
  twin and the feed take the page's order whole; and the search record
  holds every word of every section, the head's statement left out. Where
  the page describes the Song's section, it stands after Function and
  role with its lyrics open. Beside each rule that is replaced stands one
  sentence saying that it was the operator's decision of its date, and
  that the decision of 3 December 2026 supersedes it.
- **Step 4: `docs/new-entry.md`.** Its note on the Morphology's form keeps
  the two group names, written exactly, "Horological Transmutation" and,
  beside a song, "Sonic Transmutation", and loses every word on a fold:
  the lists stand open, and `site check` and the unit tests hold the
  names.
- **Step 5: The design system.** In `design/README.md`, the section "An
  entry's head and its disclosure" becomes "An entry's head": the
  statement stands as it does, and the disclosure, the fold, and the
  Lyrics disclosure are gone, with the date and the decision. In
  `design/specimen/specimen.html`, the two examples of Provenance, closed
  and open, and any example of a fold or of closed lyrics are removed; the
  section's example shows a Morphology's list open. In
  `tools/site/tests/render.rs`,
  `the_specimen_shows_the_heads_statement_and_provenance_closed_and_open`
  becomes `the_specimen_shows_the_heads_statement_and_no_disclosure`: its
  assertions on the statement stand, and in place of those on Provenance
  it asserts that the specimen holds no `<details`. And
  `the_specimen_shows_the_song_and_the_morphologys_two_folds_closed`
  becomes `the_specimen_shows_the_song_and_the_morphologys_lists_open`:
  its assertions on the Song's title and its control stand, the lyrics
  are asserted open in `<div class="lyrics">`, and both makings' lists
  are asserted open, with no `<details` and no `<summary`.
- **Step 6: The glossary's comment, and the two earlier designs.** In
  `site/glossary.toml`, the opening comment's words on "each fold of a
  page" go: each definition links its own first uses, and a page links a
  term once. In `docs/superpowers/specs/2026-11-25-sigil-library-design.md`
  and `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`, no
  rule is rewritten. Beside each rule this change supersedes stands the
  later decision, with its date and reason, saying which it supersedes:
  the Morphology's fold of 1 December 2026, of which the reason's last
  clause, that no field note becomes testimony, stands; experience first
  and the closed disclosure of 2 December 2026; links into Provenance and
  the script that opened it; the regions of links; the Song's place
  "before Provenance" and its lyrics in a closed disclosure; the line of
  Provenance in the twin and the feed; and, in the design of 25 November,
  the feed's rule that an item's content is held "as it went out", beside
  which stands the spec's reading: an item's id and dates never change,
  and its content follows its entry. Find them with
  `grep -n 'fold\|Provenance\|disclosure\|unfold\|region\|as they went out\|went out' docs/superpowers/specs/2026-11-25-sigil-library-design.md docs/superpowers/specs/2026-12-02-bridges-structure-design.md`.
- **Step 7: The stills.** `bin/check`, then
  `node tools/frames/pack.mjs target/check-a <a folder outside the repository>`.
  Read the stills of an entry, wide and narrow, light and dark, Salt &
  Void's and one whose Morphology is long; note a list that collides, a
  heading that wraps badly, or a page that scrolls sideways, and fix it in
  the component before going on. The folder is named in the patch's
  description, for the review.
- **Step 8: Commit.** `bin/check`, then
  `git add -A docs design site/glossary.toml README.md tools/site/tests && git commit -m "Record that an entry proceeds from what can be checked to what was observed, and bring the reference, the routine, and the designs into line"`

- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`. Where another change landed first, resolve with both kept,
  renumber the record by Decision 4, its file, title line, and README row,
  and run `bin/check` once more.

**Part 2 is complete when** its patch is merged to `main` after its
review, which has read the stills; `site publish` has run from canonical
`main`; and a live entry's page opens on Function and role, ends on Field
notes, and holds no disclosure.

---

### Part 3: escapewheel.org, the door

**Built by:** convoy. **Depends on:** this plan and its spec merged on
`main`.

The door says what the Wheel is in the site's own cadence, in three short
paragraphs beside the live face, and its line of links gives the three
routes in. Its text links no term. The home page's text beneath it opens
on Chora, Zoe, and the Braid, no longer repeats the door, and sets the
five domains as a block of lines. The home card keeps its words, now read
from the door.

A task's brief is read with this plan's Global constraints and its
Decisions, in `docs/superpowers/plans/2026-12-03-bridges-voice.md`.

**Requirements**

1. `site/copy/door.md` holds the door's text as the spec's
   [The door](../specs/2026-12-03-bridges-voice-design.md#the-door) gives
   it, word for word, in three paragraphs, and then its line of links:
   "The first entry · The method · Approaches".
2. The door's text links no glossary term, and its three routes are its
   only links. Its face stays the newest published, live, and keeps its
   link to that face's entry.
3. `site/copy/home.md` opens on Chora, Zoe, and the Braid; the paragraph
   after them reads as the spec gives it, with wu wei as its one example;
   the sentences on the paramparā and the silsila stand as prose and end
   "in play and for use."; the five domains follow as the spec's block of
   lines; and the last paragraph stands as it is.
4. The shape `site check` holds for the home page's text is three
   paragraphs that each open in bold, and a paragraph after them, with no
   other paragraph opening in bold.
5. The home page's share card keeps its text, read from the door's first
   paragraph.
6. A block of lines is set by one component of the design system, which
   the specimen shows.
7. The home page's twin carries the door and the text beneath it as they
   are written.
8. In the browser, wide and at a phone's width, the door's line of three
   links holds its row or breaks between links, and the home page does not
   scroll sideways at 360 or 390 px.
9. `docs/site.md` and `design/README.md` say what is so.

#### Task 3.1: the door, and the text beneath it

**Covers:** 1, 2, 3, 4, 5, 7

Verify: `cargo test -p site` passes, with Step 1's tests, and
`target/bin/site check` and `bin/check` pass.

**Files:**
- Modify: `site/copy/door.md`, `site/copy/home.md`, `tools/site/src/source.rs`, `tools/site/src/render.rs`, `design/components/60-home.css`, `tools/test/chord-site.sh` where its door needs it
- Test: `tools/site/tests/check.rs`, `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

- **Before Step 1, the base.** `git fetch rad`, then branch from
  `rad/main` as `voice-3-door`. See that this plan is there:

  ```sh
  git cat-file -e rad/main:docs/superpowers/plans/2026-12-03-bridges-voice.md && echo plan-landed
  ```

  Expected: `plan-landed`. Without it, stop: the part waits, and its bead
  says so. Run `bin/check`; expected, `bin/check: everything passes`. Then
  keep the base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Rewrite the tests.**
  - In `tools/site/tests/check.rs`,
    `the_home_copy_names_its_ideas_in_the_figures_form`: the refused
    copies are two ideas, four ideas, three with no paragraph after them,
    three with one more named later, and a plain first line before the
    three (`"First.\n\n**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n"`);
    the passing ones are
    `"**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\nMore.\n"` and
    `"First.\n\nAfter.\n"`. The refusal's words are Step 3's.
  - In `tools/site/tests/render.rs`,
    `the_door_says_what_the_wheel_is_beside_its_newest_entrys_face` writes
    the repository's own door, Step 3's text, in place of its made-up one,
    with a glossary that defines `wu wei`, and asserts: the door stands
    under the heading and before `<section class="lead">`, which opens
    with `<div class="genesis">`; the door's copy holds the three
    paragraphs, word for word, and then
    `<p><a href="/entries/0-salt-and-void/">The first entry</a> · <a href="/method/">The method</a> · <a href="/approaches/">Approaches</a></p>`;
    it holds exactly three `<a ` and no `class="term"`; the newest
    entry's face leads to its entry, as today; the text beneath holds
    `of which <a class="term" href="/glossary/#wu-wei">wu wei</a> is one`;
    the twin opens
    `# The Wheel\n\nThree ancient ideas. One escape wheel.\n\nA sequence of watch faces.`
    and holds `[The method](/method/index.md)`; the card's hook is
    `Three ancient ideas. One escape wheel.`; and the glossary's entry
    for wu wei lists the home page among its locators.
  - `the_home_card_carries_the_home_copys_hook_and_says_what_it_shows`
    becomes `the_home_card_carries_the_doors_first_paragraph`: with the
    repository's door written, the hook and the card's `og:image:alt` are
    as the test asserts them today; with no door, the hook is the home
    copy's first paragraph.
  - Each other test that holds the home copy's first line, as
    `<p>Three ancient ideas. One escape wheel.</p>\n<div class="genesis">`
    or a twin that starts `# The Wheel\n\nThree ancient ideas.`, holds
    what is so on a site with no door: the lead opens
    `<section class="lead">\n<div class="genesis">`, and the twin's copy
    opens `**Chora** is the receptacle`.
  - In `tools/frames/test-site.mjs`, the assertion that the door's last
    paragraph leads to the first entry and then to Approaches holds the
    three routes, in this commit, since the door changes in it:
    `["/entries/0-salt-and-void/", "/method/", "/approaches/"]`, with its
    message and the comment above it brought into line. Its other checks
    of Approaches stand. Task 3.3 adds the proofs of the line's layout.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: The copy.** `site/copy/door.md`, whole:

  ```markdown
  Three ancient ideas. One escape wheel.

  A sequence of watch faces. Each holds one state, innate and timeless: the
  strength of a tiger, wu wei, the stillness of equanimity.

  No image stands in for a face. The one shown here is its own code, drawn
  live, keeping this screen's time.

  [The first entry](/entries/0-salt-and-void/) · [The method](/method/) · [Approaches](/approaches/)
  ```

  `site/copy/home.md`, whole. Its three ideas and its last paragraph are
  as they stand; the first line is gone; the paragraph after the ideas,
  the end of the paragraph on the chains, and the block of lines are the
  spec's. A line of the block ends in a backslash, CommonMark's hard
  break (Decision 12).

  ```markdown
  **Chora** is the receptacle of Plato's *Timaeus*: that in which whatever
  comes to be comes to be, itself without character, and retaining nothing of
  what passes through it.

  **Zoe** is the Greek *zōē*: the fact of living common to all that lives, as
  against *bios*, a life of some particular form.

  **The Braid** is their alternation, as of exhalation and inhalation. The
  vessel is cleared, then charged. Neither state persists without the other.

  Out of these three turns the Wheel, a sequence of workings. Each holds one
  archetype, of which wu wei is one. Each masks itself as a watch dial.

  Its order is borrowed. The paramparā and the silsila, each a chain of
  transmission from master to successor, labored for centuries to perfect a
  technology for doing this work without harm. The Wheel claims no place in
  either chain: it takes their forms and weaves them anew, in play and for
  use.

  A mandala of five domains.\
  The Hub, at the center: the vessel is cleared, and the body is charged.\
  Four Quarters stand round it on the compass, and take up that strength clockwise.\
  The East, in Air and at dawn: lucidity, craft, and discernment.\
  The South, in Fire and at noon: will, sovereignty, and threshold severance.\
  The West, in Water and at dusk: flow, yield, and relational resonance.\
  The North, in Earth and at midnight: structure, containment, and grounded stillness.\
  And the Wheel returns to its zero point.

  The whole architecture stands below, though only part of it is yet
  elaborated and few of its faces exist. More are on their way, and
  [the feed](/feed.xml) follows the unfolding.
  ```

- **Step 4: Implement.**
  - `source::opening`: the ideas are the copy's first three blocks, and a
    paragraph follows them: `named[..4] == [true, true, true, false]`,
    with no later block opening in bold. Its refusal reads
    `site/copy/home.md: its ideas are its first three paragraphs, each opening with its name in bold, and a paragraph follows them on what comes of them; no other paragraph opens in bold`,
    and its comment says that the first line stands at the door.
  - `lead`: the figure takes blocks 0 to 2 as the ideas and block 3 as
    what comes of them, and the rest follow it; nothing stands before the
    figure.
  - `door`: its copy is rendered by `markdown::render`, with no term
    linked (Decision 14), and its comment says so and why: the door's
    links are only the routes in.
  - `hook`: the card's words are the first paragraph of the door's copy,
    and of the home copy where a site has no door (Decision 15); its
    refusal names the file it read.
  - `60-home.css`: in the door's copy, the first paragraph takes the
    opening's size and leading, which `.lead > p:first-child` gave the
    same line; the paragraphs after it take the lead's, with the lead's
    space between; and the last paragraph, where it is not the only one,
    is set as the line of links is set today. The rule
    `.lead > p:first-child` goes, the lead opening now with its figure.
  - `tools/test/chord-site.sh` writes its own door; it stands, unless the
    check or a browser test needs it otherwise.
- **Step 5: Check.** `cargo test -p site`, `sh tools/build-tool.sh site`,
  `target/bin/site check`, `bin/check`. Expected: pass. Where the voice's
  check is on `main` and refuses a word of this copy, stop, by the Global
  Constraint.
- **Step 6: Commit.**
  `git commit -am "Have the door say what the Wheel is and give the three routes in, and open the text beneath it on the three ideas"`.
  The body gives the operator's decisions of 3 December 2026: the door's
  text (14:26Z), that it draws nothing from the Field notes and links only
  the routes in (13:44Z), and that the paragraph beneath drops its repeat
  of the door (15:22Z).

#### Task 3.2: the block of lines

**Covers:** 3, 6

Verify: `cargo test -p site` passes, with Step 1's tests, and `bin/check`
passes.

**Files:**
- Create: `design/components/25-lines.css`
- Modify: `tools/site/src/markdown.rs`, `tools/site/src/render.rs`, `design/specimen/specimen.html`
- Test: `markdown.rs`'s own tests, `tools/site/tests/render.rs`

- **Step 1: Write the failing tests.**
  - In `markdown.rs`:

    ```rust
    #[test]
    fn a_paragraph_of_hard_breaks_is_set_as_lines() {
        let html = render("First line.\\\nSecond *line*.\\\nThird line.\n").unwrap();
        assert_eq!(
            lines(&html),
            "<p class=\"lines\"><span class=\"line\">First line.</span><br />\n<span class=\"line\">Second <em>line</em>.</span><br />\n<span class=\"line\">Third line.</span></p>\n"
        );
        // A paragraph with no hard break, and a block that is no paragraph,
        // are returned as they are.
        for plain in ["<p>One line\nand its turn.</p>\n", "<ul>\n<li>An item<br />\nof two</li>\n</ul>\n"] {
            assert_eq!(lines(plain), plain);
        }
    }
    ```

  - In `tools/site/tests/render.rs`,
    `the_home_pages_block_of_lines_is_set_line_by_line`: with `home.md`
    written as
    `"**A** one.\n\n**B** two.\n\n**C** three.\n\nAfter.\n\nFirst line.\\\nSecond line.\n\nLast.\n"`,
    the home page holds
    `<p class="lines"><span class="line">First line.</span><br />\n<span class="line">Second line.</span></p>`
    and `<p>Last.</p>`, and the twin holds `First line.\\\nSecond line.`
    as written; and with the repository's own `home.md`, the home page
    holds eight `<span class="line">`.
- **Step 2: Run them.** Expected: FAIL, no `lines`.
- **Step 3: Implement.**

  ```rust
  /// A rendered block set as a block of lines, where it is a paragraph
  /// whose lines end in a hard break: `<p class="lines">`, each line in a
  /// `<span class="line">`, with the breaks kept for a reader that has no
  /// stylesheet. Any other block is returned as it is. A line holds its own
  /// markup whole: emphasis or a link that runs across a break is not
  /// written in a block of lines.
  #[must_use]
  pub fn lines(block: &str) -> String;
  ```

  `lead` sets each block after the figure through `lines`. The component,
  `design/components/25-lines.css`:

  ```css
  /* A block of lines: a paragraph whose lines each stand as a line of
     their own, as verse is set. A line too long for its measure turns
     under itself, indented, so that a turn is never read as a new line. */
  .lines .line { display: block; padding-left: var(--space-6); text-indent: calc(-1 * var(--space-6)); }
  .lines br { display: none; }
  ```

  The specimen shows one block of three lines, in words made up for it,
  one of them long enough to turn at a phone's width.
- **Step 4: Check and commit.** `cargo test -p site`, `bin/check`, then
  `git add -A design tools/site && git commit -m "Set a paragraph of hard breaks as a block of lines, and the five domains as one"`

#### Task 3.3: the browser's test, the documents, and the stills

**Covers:** 8, 9

Verify: `bin/check` passes, with Step 1's browser test; and Step 3's stills
have been read and what they showed fixed.

**Files:**
- Modify: `tools/frames/test-site.mjs`, `docs/site.md`, `design/README.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`

- **Step 1: Write the browser test,** in `tools/frames/test-site.mjs`, on
  the rendered repository (`target/check-a`), at 1280, 390, and 360 px:
  the door's line holds its three links, as Task 3.1's assertion has
  them; each link is whole on one row
  (`link.getClientRects().length === 1`), so that the line holds its row
  or breaks between links; the door holds no `a.term`; the lead's block of
  lines holds eight lines, each beginning at the block's own left edge and
  none overlapping the next; and at 390 and 360 px the page does not
  scroll sideways. The file's opening comment gains the door's line.
- **Step 2: The documents.** In `docs/site.md`, where the home page and
  its door are described, and a short passage is added where they are
  not: the door is `site/copy/door.md`, three paragraphs and a line of
  links, the routes in; its text links no term (the operator's decision
  of 3 December 2026, 13:44Z, with its reason: the door shows the live
  face, says what the Wheel is, and gives the routes in); the card's
  words are its first paragraph; the home page's text is three paragraphs
  that each open in bold and a paragraph after them, which `site check`
  holds; and a paragraph whose lines end in a backslash is set as a block
  of lines. The sentence in "The Approaches page" that places it on the
  door's line stands, and names the three routes. In `design/README.md`,
  a short section names the block of lines, its markup, and what its
  component sets. The two earlier designs keep their rules: in
  `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, beside the
  door's one plain sentence and beside the home page's first line, and in
  `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`, beside
  the door's line of two links, stands the later decision, with its date
  and reason, saying which it supersedes: the door's text of 3 December
  2026 (14:26Z), behind which stands the operator's wish for more of a
  copywriter's cadence on the first page, provided the anthropological
  tone holds (13:44Z). Find them with
  `grep -n "door\|Three ancient" docs/superpowers/specs/2026-11-25-sigil-library-design.md docs/superpowers/specs/2026-12-02-bridges-structure-design.md`.
- **Step 3: The stills.** `bin/check`, then
  `node tools/frames/pack.mjs target/check-a <a folder outside the repository>`.
  Read the stills of the home page, wide and narrow, light and dark: the
  door's three paragraphs beside its face, its line of links, the figure
  of the three ideas, and the block of lines. Note a line that turns
  badly, a link that breaks within itself, or a door that crowds its
  face, and fix it in the component before going on. The folder is named
  in the patch's description, for the review.
- **Step 4: Commit.** `bin/check`, then
  `git commit -am "Test the door's line of routes in the browser, and say in the reference what the door and the home page's text are"`

- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`. Where another change landed first, resolve with both kept,
  and run `bin/check` once more.

**Part 3 is complete when** its patch is merged to `main` after its
review, which has read the stills; `site publish` has run from canonical
`main`; and the live home page's door shows its three paragraphs and its
three routes.

---

### Part 4: escapewheel.org, the colophon

**Built by:** convoy. **Depends on:** this plan and its spec merged on
`main`.

The colophon opens with a dedication, the operator's own line, set apart
from the text beneath it as a book's dedication page is, and appearing
once on the site. It links nothing. The rest of the colophon stands as it
is.

A task's brief is read with this plan's Global constraints and its
Decisions, in `docs/superpowers/plans/2026-12-03-bridges-voice.md`.

**Requirements**

1. The colophon's page opens, under its title, with the line "For E.J.
   Gold, who planted the seeds that grew into this work.", word for word,
   set apart from the copy beneath it.
2. The line links nothing, whatever the glossary defines, and stands on no
   other page of the site.
3. It is kept in `site/copy/dedication.md` (Decision 13), which `site
   check` holds to one paragraph with no heading and no link. A site with
   no such file has no dedication.
4. The colophon's twin carries the line first, under its title.
5. It is set by a component of the design system, which the specimen
   shows.
6. `docs/site.md` and `design/README.md` say what is so.

#### Task 4.1: the dedication, on the page and in the twin

**Covers:** 1, 2, 3, 4

Verify: `cargo test -p site` passes, with Step 1's tests, and
`target/bin/site check` and `bin/check` pass.

**Files:**
- Create: `site/copy/dedication.md`
- Modify: `tools/site/src/source.rs`, `tools/site/src/check.rs`, `tools/site/src/render.rs`
- Test: `tools/site/tests/check.rs`, `tools/site/tests/render.rs`

- **Before Step 1, the base.** `git fetch rad`, then branch from
  `rad/main` as `voice-4-colophon`. See that this plan is there:

  ```sh
  git cat-file -e rad/main:docs/superpowers/plans/2026-12-03-bridges-voice.md && echo plan-landed
  ```

  Expected: `plan-landed`. Without it, stop: the part waits, and its bead
  says so. Run `bin/check`; expected, `bin/check: everything passes`. Then
  keep the base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the failing tests.**
  - In `tools/site/tests/check.rs`,
    `the_dedication_is_one_paragraph_that_links_nothing`: the
    repository's own passes; a second paragraph, a heading, a link, and
    raw HTML are each refused, with `site/copy/dedication.md`; and a site
    with no such file passes.
  - In `tools/site/tests/render.rs`,
    `the_colophon_opens_with_its_dedication`: on `site()` with two
    entries and a glossary that defines `work` as a term, the colophon's
    page holds
    `<h1>Colophon</h1>\n<p class="dedication">For E.J. Gold, who planted the seeds that grew into this work.</p>\n<p>Each face is kept`;
    the dedication holds no `<a`; the twin opens
    `# Colophon\n\nFor E.J. Gold, who planted the seeds that grew into this work.\n\nEach face is kept`;
    among the `.html` files under `out`, the words `who planted the
    seeds` stand in `colophon/index.html` alone, and there once; and with
    `site/copy/dedication.md` removed, the colophon opens
    `<h1>Colophon</h1>\n<p>Each face is kept` and its twin
    `# Colophon\n\nEach face is kept`.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.** `site/copy/dedication.md` is one line:

  ```markdown
  For E.J. Gold, who planted the seeds that grew into this work.
  ```

  ```rust
  /// Reads `site/copy/dedication.md`, the colophon's dedication: one line,
  /// set apart at the colophon's head as a book's dedication page is. A
  /// site with no such file, or with no word in it, has none.
  ///
  /// # Errors
  ///
  /// Why it cannot be read.
  pub fn dedication(root: &Path) -> Result<Option<String>, String>;
  ```

  `check` holds it, where there is one, to text alone, one top-level
  block that is a paragraph, no heading, and no link:
  `site/copy/dedication.md: a dedication is one paragraph, with no heading and no link`.
  `render` sets it under the colophon's title and before its copy, by
  `markdown::render`, which links no term, its `<p>` given the class
  `dedication`; and the colophon's twin is the dedication, a blank line,
  and then the copy, under the title. The text is the operator's
  (3 December 2026, 14:38Z), and spells the name as his own books print
  it (15:22Z); the comment on `dedication` gives both.
- **Step 4: Check and commit.** `cargo test -p site`, `bin/check`, then
  `git add -A site/copy tools/site && git commit -m "Open the colophon with its dedication"`

#### Task 4.2: its component, the specimen, the documents, and the stills

**Covers:** 5, 6

Verify: `bin/check` passes; and Step 3's stills have been read and what
they showed fixed.

**Files:**
- Create: `design/components/62-dedication.css`
- Modify: `design/specimen/specimen.html`, `design/README.md`, `docs/site.md`

- **Step 1: The component,** `design/components/62-dedication.css`:

  ```css
  /* The colophon's dedication: set apart from the text beneath it, as a
     book's dedication stands on a page of its own. */
  .colophon .dedication { margin: var(--space-12) 0; font-style: italic; text-align: center; text-wrap: balance; }
  ```

  The selector names the colophon, since `60-home.css` sets every
  paragraph of the colophon's margin by `.colophon p`, which a class
  alone would not outweigh. The specimen shows the dedication, in a line
  made up for it, above a paragraph of text.
- **Step 2: The documents.** In `docs/site.md`, where the pages' copy is
  described, and in a short passage added where it is not: the colophon
  opens with its dedication, `site/copy/dedication.md`, one paragraph
  that links nothing and stands on no other page; the operator's decision
  of 3 December 2026 that the homage is one line of gratitude, in the
  manner of a book's dedication, with its reason as the spec gives it,
  and that the dedication stands alone. In `design/README.md`, a sentence
  names the component.
- **Step 3: The stills.** `bin/check`, then
  `node tools/frames/pack.mjs target/check-a <a folder outside the repository>`.
  Read the stills of the colophon, wide and narrow, light and dark: the
  dedication stands apart from the title above it and the text beneath,
  and reads as one line or breaks evenly. Fix what they show in the
  component before going on, and name the folder in the patch's
  description.
- **Step 4: Commit.** `bin/check`, then
  `git add -A design docs && git commit -m "Set the dedication apart, and show it in the specimen"`

- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`. Where another change landed first, resolve with both kept,
  and run `bin/check` once more.

**Part 4 is complete when** its patch is merged to `main` after its
review, which has read the stills; `site publish` has run from canonical
`main`; and the live colophon opens with the dedication.

---

### Part 5: escapewheel.org, the glossary

**Built by:** convoy. **Depends on:** this plan and its spec merged on
`main`.

The glossary says, under the site's own term Escape Wheel, that the site
is a prayer wheel as well. No other page says so.

A task's brief is read with this plan's Global constraints and its
Decisions, in `docs/superpowers/plans/2026-12-03-bridges-voice.md`.

**Requirements**

1. Escape Wheel's definition reads, word for word: "The Wheel's own prayer
   wheel, kept in this site's repository. Its prayers are the faces' code,
   one for each face. The site is that wheel as well: a page that draws a
   face passes its prayer through the reader's browser once, as a visitor
   to a temple turns a wheel once in passing."
2. The term stays the site's own coinage, with no source and no seal, and
   what turning a wheel does stays in the entry for Prayer wheel,
   attributed to its tradition.
3. No other page says that the site is a wheel: the door, Approaches, and
   the colophon are unchanged on the point.

#### Task 5.1: Escape Wheel's definition

**Covers:** 1, 2, 3

Verify: `target/bin/site check` and `bin/check` pass; the rendered
glossary holds the definition's third sentence under `id="escape-wheel"`;
and Step 3's search finds the sentence nowhere else.

**Files:**
- Modify: `site/glossary.toml`

- **Before Step 1, the base.** `git fetch rad`, then branch from
  `rad/main` as `voice-5-glossary`. See that this plan is there:

  ```sh
  git cat-file -e rad/main:docs/superpowers/plans/2026-12-03-bridges-voice.md && echo plan-landed
  ```

  Expected: `plan-landed`. Without it, stop: the part waits, and its bead
  says so. Run `bin/check`; expected, `bin/check: everything passes`.
- **Step 1: Set the definition.** In `site/glossary.toml`, the term whose
  `name` is "Escape Wheel" keeps its `name`, its `forms`, and
  `own = true`, and its `definition` becomes:

  ```toml
  definition = "The Wheel's own prayer wheel, kept in this site's repository. Its prayers are the faces' code, one for each face. The site is that wheel as well: a page that draws a face passes its prayer through the reader's browser once, as a visitor to a temple turns a wheel once in passing."
  ```

  The term gains no `lineage`, no `sealed`, and no source: it is the
  site's own coinage, and the sentence added is the site's own account of
  itself (the operator's decisions of 3 December 2026: the front page
  does not say that the site is a prayer wheel, since that is left for a
  visitor to find, 13:44Z; the glossary says it under Escape Wheel,
  14:30Z).
- **Step 2: Check.** `sh tools/build-tool.sh site`,
  `target/bin/site check`, then `bin/check`. Expected: pass, the
  glossary's own rules for a term of the site's own among them.
- **Step 3: See that it stands once.**

  ```sh
  target/bin/site render --preview --out target/voice
  grep -rl 'The site is that wheel as well' target/voice --include='*.html'
  grep -rn 'site is a prayer wheel\|site is that wheel\|site is a wheel' site/copy
  ```

  Expected: the first names `target/voice/glossary/index.html` alone; the
  second finds nothing.
- **Step 4: Commit.**
  `git commit -am "Say under Escape Wheel that the site is that wheel as well"`

- **Before the patch lands,** rebase onto `rad/main` again and run
  `bin/check`.

**Part 5 is complete when** its patch is merged to `main`,
`site publish` has run from canonical `main`, and the live glossary's
entry for Escape Wheel holds the three sentences.

---

## Part 6, in sigil-craft

**Built by:** convoy, in the `sigil-craft` rig. **Depends on:** Part 1
live.

The craft's skills that write an entry's sections are held to the same
reference, read from the site as served. That change is specified and
planned inside `sigil-craft`, since the repository is private:

- its spec, `docs/superpowers/specs/2026-12-03-bridges-voice-craft-design.md`;
- its plan, `docs/superpowers/plans/2026-12-03-bridges-voice-craft.md`.

`gc weforge-method derive` is run on that plan with `--part 6`, from that
repository. This plan holds none of its text, and no public text of the
change names more of it than those two paths and the files the spec's
[The craft's matching change](../specs/2026-12-03-bridges-voice-design.md#the-crafts-matching-change)
lists. It includes the edit that bridges-structure's design named as its
seventh part, which closed as superseded.

**Part 6 is complete when** its patch is merged in `sigil-craft`.

## What follows the parts

Two things follow that are no patch, and so are no part for derive.

**The audit, once Parts 1 to 5 have landed.** A hand, charged by the
Mayor, reads the site's text against the clauses the check does not hold,
and returns a list. It is a reading by judgment, so it is no convoy's
work, and it commits nothing.

- **What it reads,** on `main`: `site/voice.md`, whole, first; then every
  page of copy in `site/copy/`, the Wheel's tellings and lines in
  `site/wheel/`, the facets' notes in `tools/site/src/source.rs`, and
  every section of every entry.
- **Against what:** general clauses 4 to 11 and 13; the parts of clauses
  1, 3, and 12 that the check does not hold (an instruction with no
  pronoun, a maker's "I" in a Reflection, a superlative); each surface's
  own clauses; and the Field notes' clauses A to D.
- **What it returns:** a list of the sentences that fail, each with its
  place, the sentence, and its clause, in two groups: those in the
  entries, which are the re-pass's, and those in the site's copy, which
  are the operator's to decide. It rewords none of them.
- **How it opens,** with what is already known: the Method's procedural
  imperatives, such as "Formulate the statement of intent"; the second
  paragraphs of Datum Zero's and Meniscus's Functions; the facets' notes,
  which say how a face works and what it cultivates; and the name in Tide
  Basin's Field notes, which is spelled otherwise than the dedication
  spells it.
- **Where it goes:** to the liaison, by mail or as a note on the change's
  bead, as the Mayor chooses. It is never committed, and it quotes only
  what the site already publishes.

**The re-pass, once Part 6 is merged.** The published entries' Field notes
are written again by the reference, one working at a time, Salt & Void
first. It is the craft's circle's work with the operator, since the notes
are written from sources no session of this repository has. It also takes
the audit's findings in the entries, and one known correction, a page
number in Tide Basin's Field notes. A changed entry lands as any change to
a published entry does, by a patch to this repository, and this plan
builds nothing for it.

## The spec's proofs, by task

| The spec's proof | Where |
|---|---|
| `site check`: each of the four refusals, in each kind of source the check reads | 1.3 |
| a quotation in double marks and in single, a block quote, code, a link's address, a statement in capitals, a list of letters, a Roman numeral, "(i)", and a possessive before and after a pronoun | 1.1, 1.2 (the reference's cases) |
| a first person passes in the Field notes and Reflections and is refused in each other section | 1.3 |
| lyrics pass | 2.5 |
| the reference's block of cases is read from the file and judged as it marks them | 1.2, 1.3 |
| the site as it stands passes | 1.3, and `bin/check` at every commit |
| `site render`: the sections' order | 2.1 |
| no rendered page holds a `<details>` element; the Morphology's list open | 2.2 |
| a term linked once on a page | 2.1, 2.2 |
| the search text with every section's words | 2.3 |
| the twin and the feed in the order, with every id, `<published>`, and `<updated>` as before | 2.3, and 1.5 for the four Functions |
| the door's three paragraphs, its three links, and no term linked in it | 3.1 |
| the home page's text opening on the three ideas; the share card's text | 3.1 |
| the colophon's dedication first, on the page and in the twin | 4.1 |
| `voice.md` served byte for byte and listed in `llms.txt`, and absent from the sitemap and the search index | 1.4 |
| two renders of one commit byte for byte the same | `bin/check`, every commit |
| browser: a link to each section arrives with script turned off; no page scrolls sideways at 360 or 390 px with the Morphology's list open | 2.4 |
| browser: the door's line of three links holds its row or breaks cleanly | 3.3 |
| the served file, before the first part lands | settled on 2026-12-03, as Task 1.4 records; seen again in Task 1.4's preview and at Part 1's completion |
| the look: the review stills of the home page, an entry, and the colophon | 3.3, 2.6, 4.2 |
| `bin/check` passes at every commit | Global constraints |

## What this plan could not settle

- **Whether a feed item's `<updated>` should move** when an entry is
  revised in substance after the site's release. The spec names it as
  left, and no part decides it.
- **A plural possessive inside a single quotation.** The spec's rule for
  a single mark, taken to the letter, has such a possessive close its
  quotation, while the spec's sentence says that a possessive, singular
  or plural, never closes one. The plan follows the rule, names the limit
  in Decision 7 and in the reference, and marks a case of it in the
  reference's block as refused. No text of the site holds such a
  quotation today. Whether the spec's sentence is to be narrowed, or a
  better rule found, is the liaison's to say.
- **The reference's words where the spec is silent.** A clause's reason
  where the spec gives none, each made-up failing example, and the
  passing examples for clauses 6, 8, 10, 11, 12, and 13 are this plan's.
  They go live with Part 1, and the operator judges them in the served
  file. So do the Method page's sentence and the reference's line in
  `llms.txt` (Decisions 9 and 10).
- **Another change is planned on the same files.** The plan of
  station-faces is written against `main` as it stood before this change,
  and its base step tests for bridges-structure's entry part by a constant,
  `PROVENANCE` in `tools/site/src/source.rs`, that Part 2 removes. A part
  of that change begun after Part 2 lands stops at that step, though
  nothing is wrong. Its plan needs that one line changed, or its parts
  begun first.
- **How the block of lines and the dedication should look** is the design
  system's, and this plan's components are a first setting. The operator
  judges both on the live site.

## Library

The need: at what level the rules of a deterministic check are tested, the
function that judges a text or the whole command on made-up sources, and
what kind of check each of this change's proofs is, as a trade-off across
books, to settle where this plan's tests stand.

**Citations.** The library was read on 2026-12-03, and the record holds
the passages cited:
`pentaxis93-library: citations/escapewheel.org/2026-12-03-bridges-voice.md`.

The plan's own judgment, and the passages of the record it rests on:

- The check's many edge cases are tested at the one function that judges
  a line of text, through the reference's block of cases, and each kind
  of source is then tested once through the whole command, to prove that
  it is read and reported. Tests at the lower level are kept few and
  are those of a problem with many cases; the rest stand at the level a
  caller uses, so that the code beneath them stays free to change
  (library record, 1).
- An entry's order is tested through the render, on made-up sources, and
  never on the list that sets it, for the same reason (library record, 1).
- Each refusal of the check is one rule with a fixed, binary outcome, run
  whenever the repository's checks run. The repository's own text passing
  is one test of all four together. The audit is the check's counterpart
  for what resists automation: a named step, done by a reader, with a
  list as its outcome (library record, 2).

The questions of the reference's form, of examples beside rules, and of
keeping the check's cases with the reference were answered by the spec's
reading; its [Library](../specs/2026-12-03-bridges-voice-design.md#library)
section gives them, and this plan read nothing more on them.

The record lists no corrections to the catalogue.
