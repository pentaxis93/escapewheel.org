# 15. The site speaks as an observer, and its voice is held to one reference

Date: 2026-12-03

## Status

Accepted, amended 2026-12-04, 2026-12-05, 2026-12-06, and 2026-12-07.

Recorded on 2026-12-04 from the voice design
([2026-12-03-bridges-voice-design.md](../superpowers/specs/2026-12-03-bridges-voice-design.md)),
which gives the operator's decisions with their times and reasons.

Amends
[ADR 0006](0006-the-site-s-prose-is-american-english-in-an-erudite-register-with-the-serial-comma.md):
the voice reference holds the further rules of prose, and `site check`
holds their enumerable part. Its decision on register stands.

Amended 2026-12-04: the operator decided (14:46Z) that the reference gains
a clause for an entry's Song section, and that clause C of the Field notes
names the song among what a note may bear on. The reason: a song is crafted
together with its working, so the song belongs to the same voice as the
rest of the entry, and an observation that bears on it is a real one and is
not set aside. The Song's clause was written before the site held a song,
so it is the one clause added since the reference was written that did not
come by an observed failure. The rule below, that the reference grows by
observed failure, stands for every other addition.

Amended 2026-12-05: the operator decided (03:34Z, and in the brainstorm
that followed) that the reference has a companion,
[site/voice-passages.md](../../site/voice-passages.md): made-up model
passages at the length of an entry's section, served beside the reference
at `/voice-passages.md` and listed in `llms.txt`. The reason: the
reference works as a skill for every session that writes for the site,
and examples teach a register better than clauses do. The companion sets
no rule, and names no source of the voice, since the site cites a source
where it supports a claim and names none for its own voice. A model
Reflection or Field note stands beside a made-up recording, because a
recording and a published note do different jobs and the writer's work is
the way from one to the other. `site check` holds the companion's
passages to its four refusals, and the companion grows as the reference
does, by observed failure and with the operator's approval.
[The design](../superpowers/specs/2026-12-05-voice-companion-design.md)
gives the decisions with their times and reasons.

Amended 2026-12-06: the operator decided (16:40Z) that the home page opens
with their own welcome, used as written, and that a voice-check finding on
it comes back to them and is not mended. The reason: it is their own words
for the first thing a visitor reads, revised until settled. The welcome
addresses its reader, which the reference's first clause refuses, so it is
the one text of the site that stands outside the reference, and
`site check` does not read it.
[ADR 0019](0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)
records the decision.

Amended 2026-12-07: the operator decided (00:26Z) that the welcome is
held to the reference, reviewed, read by the checks that apply to it,
and open to improvement. This supersedes the amendment of 2026-12-06
that used it as written, left a voice finding unmended, and placed it
outside the reference and the check. It is the door: it speaks to its
visitor, and there the maker speaks for themselves, so clauses 1 and 3
give way there and every other clause holds. A change to what it says
goes to the operator, since it speaks as them; its wording is improved
like any text. Reason (theirs): the earlier hold kept a false line,
insulting to readers, on the page after their objection, beyond review's
reach. They want their thinking carried, not their words held fixed.
The reason attributed to the operator in the earlier amendment, that
these were their own words, was not given by the operator. That
attribution is corrected here; the earlier amendment is kept.
[ADR 0019](0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)
records the same amendment beside the welcome's decisions.

## Context

No document said what the site's voice is. The "field-observer voice" was
cited and nowhere written; the rules that existed stood partly in
[the entry routine](../new-entry.md) and partly in the skills that wrote
the site's sections. `site check` held no rule of prose. The stance was
hard to calibrate, and the published Field notes showed drift: some were
too subjective, too superficial, or unconnected with their station.

## Decision

The operator decided on 3 December 2026 that the site speaks as an
observer, one step back from the work (13:19Z). That distance is respect:
the work is real, it affects people, it is complex and sometimes
dangerous, and it needs method and objectivity. The observer's own
experience is a risk, which procedure corrects.

The voice has one reference, [site/voice.md](../../site/voice.md), kept
apart from this record as configuration (13:44Z). The operator's reason:
the voice is hard to calibrate, and the sessions that generate the site's
text need guidelines. Every text of the site, and every session and skill
that writes it, is held to that reference.

Its form is numbered clauses, each with its rule, its reason and the date
of the decision behind it, and examples that pass and fail (14:01Z). The
operator took the design's reasons: a prose guide tends toward an essay
and is held by review alone; a structured file suits tone badly; clauses
give each rule its reason and examples, and let a machine hold what can be
enumerated while examples and a reading hold the rest. `site check` holds
that enumerable part, and a draft is read against the rest, clause by
clause.

The site serves the reference as written at `/voice.md`, and `llms.txt`
lists it. The craft's skills read the served file, so both repositories
have one source and no copy: the craft reads the site as published. This
also follows [ADR 0009](0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md).

The reference grows by observed failure. A drift that is caught becomes a
clause, with the sentence that showed it as its failing example; no
clause is added in anticipation of a failure nobody has seen. The register
of [ADR 0006](0006-the-site-s-prose-is-american-english-in-an-erudite-register-with-the-serial-comma.md)
stands beside the reference: American English in an erudite register,
with the serial comma.

## Consequences

A rule of voice is changed in `site/voice.md` and nowhere else. The entry
routine and the agent guidance point to it; the routine's own rules stay
in the routine. This record holds the decision and its reason, while the
reference holds the clauses and their examples.

A rule of the check and the reference's cases change together. The check
reads the reference's one block of cases and must judge each as it is
marked, so that the rule and its executable examples cannot drift apart.

The check is a tripwire. It reads words, not meaning: it cannot tell a
witness's "I" from a maker's, a claim of effect from a report of one, or an
invitation phrased without "you". The reference's examples and a reading
of the draft hold what the check cannot.
