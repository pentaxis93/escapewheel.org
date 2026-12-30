# Guided Practice Part 1 evidence

Part 1 supplied the private edition tool, member service, and integration
fixture for Part 2 to package. The site defaulted to no public invitation.
Course Statistics rows require a configured origin and row ceiling, and
checkout requires the two checked destinations and reviewed terms. D5 prepares
the live rows, D6 activates a reviewed private edition, and D7 publishes the
opening offer.

## Checks on invented inputs

The existing public counts fixture retains its three committed file digests.
The separate course fixture at
`guided-practice-archive:tools/frames/fixtures/course-counts/` exercises
admitted readings and exclusions using synthetic paths and hosts.
The rendered offer tests cover absent, paused, and open states, with the
welcome and Atom bytes equal across those states. The Wheel manifest matches
the target branch.

The course browser fixture uses the real HTTP handlers and a socket-only
PostgreSQL cluster with an invented seller, mailboxes, and lesson edition.
It checks sign-in and return, explicit completion, no-script writing, stale
writes, isolation, failed media and edition handling, and privacy after logout.
The browser exposed a conflict between `no-referrer` and same-origin form
navigation. Chromium supplied a null Origin. The handler now requires
same-origin Fetch Metadata for that case and retains the bound form-token check.

On December 16, 2026, the loopback Chromium journey and
`sh tools/test/course-db.sh` both passed. The PostgreSQL run also exercised
competing openings, grant and login races, isolation across pooled
connections, retention boundaries, and repeatable removal replay. The
browser scan found no invented private markers in the public rendering,
request URLs, errors, or fixture logs.

The follow-up browser run completed a lesson from its page, changed the
member mailbox with two codes, and resumed the same place. Saving during
active writing renewed idle time even with the browser clock advanced. The
PostgreSQL suite verified the separate owner proof allowance and mailbox
reuse after retention expiry. It also checked that a purchase lookup in
flight during a confirmed revocation cannot restore the invitation, and
that the worker can immediately claim a fresh lookup. The sign-in request
sends no code when the only grant awaits revocation. The author command
prints a private lesson template for a ready casting and leaves the
authoring directory untouched.

At the archived revision, `bin/check` runs the public renders, course
feature builds, and browser checks. `sh tools/test/course-db.sh` runs the
isolated database suite. The release procedure at `guided-practice-archive:docs/course.md` gives
the deployment checks, including live checkout and real member material.
The [decision record](../adr/0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md)
gives the retirement decision and the archived revision.
