# Evidence: the voice reference's companion (voice-companion)

## Summary

The change gives [the voice reference](../../site/voice.md) a companion,
[site/voice-passages.md](../../site/voice-passages.md): made-up model
passages at the length of an entry's section, for the five sections in
which the audit of 4 December 2026 found failing sentences. Each naming
section stands beside a telling that fails, and each Reflection and Field
note beside a made-up recording. `site check` holds the passages to the
voice's four refusals, the render serves the file at `/voice-passages.md`
and lists it in `llms.txt`, and the repository's guidance points to it
wherever it points to the reference.

The design is
[2026-12-05-voice-companion-design.md](../superpowers/specs/2026-12-05-voice-companion-design.md),
from a brainstorm the operator sat in, and the plan is
[2026-12-05-voice-companion.md](../superpowers/plans/2026-12-05-voice-companion.md).

## The design's review and approval

- **The outside review of the spec.** Gemini 4 Neon, through agy,
  read-only, on 5 December 2026, of the spec's first writing: twelve
  findings and three it was least sure of. Eleven were taken whole and
  four in part. The weightiest: the first drafts of the passages held
  facts, times, and a doubt that their recordings lacked, against the
  file's own account of how its pairs are built; and the account of a
  sundial was wrong in three places. The spec's section "The outside
  review" holds the triage of all fifteen.
- **The operator's approval.** Given on 5 December 2026 (05:31Z), of the
  revised spec and the companion's text in it.

## What was built, and how each part was proven

| Part | Commit | Proof |
|---|---|---|
| The companion's text | `b4a5f3a` | Cut from the spec by the plan's command: 19 fenced blocks (4 `fails`, 6 `recording`, 9 passages). |
| The check reads the passages | `01f0b32` | Five unit tests of `voice::passages` and `voice::unkept`, and `the_companions_passages_are_held_by_the_check`, each seen failing before the code and passing after. |
| The render serves and lists the file | `c6b31cd` | `the_voice_reference_is_served_as_written_and_listed_in_llms_txt`, extended, and the publishing test's list of names; seen failing, then passing. |
| The pointers and ADR 0015 | `7c31fa9` | `site check` and the index test of the decision records pass. |

- **Dialing's facts, read at their source.** On 5 December 2026 the five
  entries of The BSS Sundial Glossary that the Operational synthesis
  rests on were read as the pages' own text, at
  `https://archive.sundialsoc.org.uk/discussions/glossary-a-z/` and its
  pages 7, 8, 16, and 19. Each stands as the passage gives it: gnomon,
  "the physical structure of a sundial which casts the shadow"; style,
  "the line in space which generates the shadow edge used to indicate the
  time on the dial plate"; hour line, "The line on a dial plate indicating
  the shadow position at a particular time"; polos, "An old term for a
  polar-pointing style"; and axis, "the line running through the true
  North and South poles about which the Earth rotates".
- **The readings.** Each passage was read against the reference clause by
  clause, and each Reflection and Field note against its recording
  sentence by sentence, after the outside review's first finding.
- **The repository's checks.** `bin/check` on the patch's final tree ended
  `bin/check: everything passes`. The rendered `voice-passages.md` is the
  source file byte for byte, and the rendered `llms.txt` lists it directly
  after the reference.

## The patch's review

Gemini 4 Neon, through agy, read-only, on 5 December 2026, read the patch
as first opened: the Rust change, every passage against the reference,
every pair against its recording, the lines under each pair, the
documents, the rule that everything committed is public, and the
spelling. It found no passage that breaks a clause. It gave ten findings
and rejected the patch until five were fixed. All ten were taken.

| Finding | What was done |
|---|---|
| 1. The spec's first writing, kept as a commit, held a sentence that the revised spec had removed for what it let a reader infer | The patch's history was rebuilt from its final tree, so that no commit of it holds the sentence. The first revision of the patch on the forge still holds it. |
| 2. The render's test held the pages and the output's directories to the reference's name alone | It holds them to the companion's name as well. |
| 3. A line under the Operational synthesis said that the reference's examples for that section show a tradition's claim in its source's words | It names the example under clause 5 alone, which does. |
| 4. A line under the Reflection gave the maker's praise to the Morphology | The praise is cut as saying that the face pleased; the brass and the numerals as the face alone. |
| 5. A line under the call's note cited the wrong rule for a judgment of whether the working helped | It cites clause 4. |
| 6. A passage of punctuation alone counted as holding a word; fencing's edge cases had no test | A passage holds a word only where it holds a letter or a digit; one test covers a tilde fence, an info string of several words, a block in a list and in a block quote, carriage returns, and a heading alone. |
| 7. The plan contradicted itself on the order of a list of names, and the evidence on where the merge and the live check are recorded | Both are mended. |
| 8. Fathom's note gave a time, "Before it", that its recording does not | The note says "I had expected". |
| 9. A line under the Operational synthesis listed whom the failing telling acts on, and missed one | It adds the glance. |
| 10. A recording held "afterwards" | It holds "afterward". |

Findings 3, 4, 5, 8, 9, and 10 changed words of the companion after the
operator's approval: lines under four pairs, two words of one passage,
and one word of one recording. The operator was told.

## One departure from the spec's words

The spec named three steps of the entry routine at which the companion is
set beside the reference. Two of them read a draft or an entry against the
reference, and the companion stands there. The third is the routine's list
of gaps, where a section fails its reading against the reference alone,
since the companion sets no rule; it is left as it was, and the spec says
so.

## What follows this file

The merge, the publication, and the check of the live file come after
this file is merged. They are recorded on the change's bead and in the
hand's closing mail.
