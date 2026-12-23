# Guided Practice

The Escape Wheel, its faces, songs, and sequence are open on
escapewheel.org. Guided Practice is a membership that adds a paced course,
activities and demonstrations, each member's place, and an owner-only
journal. The First Turn is a separate one-time purchase. Either purchase can
stand on its own.

The public invitation belongs to the site. The shared `course` service on a
separate origin serves sign-in, lessons, progress, and writing. The merchant
handles purchase and renewal. The service verifies the grant and mailbox before
opening an account. A member begins at lesson 1 in a chosen time zone, completes
a lesson explicitly, and opens the immediate successor on a later local date.
The public site builds without the course service or its database.

Browser writes validate the bound form token and the course's exact origin when
the browser supplies it. With the course's no-referrer policy, browsers can
send a null origin on a normal form navigation. Those requests require
same-origin Fetch Metadata before they reach the form-token check.

## Prepare a lesson privately

Read the seed's canonical `pages` head and take the source commit from
its subject, `Publish main at <commit>`. Check that the commit is
reachable from canonical `main`. Build and run the author tool from a
clean checkout of that source revision. Keep the protected authoring
directory and its lesson text, media, preview, inventory, and approval
outside the public checkout. Use the previous private edition as the
starting point. Keep earlier lesson numbers and their sources when
adding a lesson or correcting its teaching.

```sh
sh tools/build-course.sh course-author
target/bin/course-author new --root "$PRIVATE" --site "$SITE"
target/bin/course-author preview --root "$PRIVATE" --site "$SITE"
target/bin/course-author verify --root "$PRIVATE" --site "$SITE"
target/bin/course-author pack --root "$PRIVATE" --site "$SITE"
```

`new` prints the next number, available castings, and a Markdown template
prefilled with the first ready choice. Copy the fenced Markdown into the
named file under `lessons/`, adjust the casting if needed, and fill in the
activity, journal prompt, teaching, and teaching sources. Its `slug` is the
casting's face, and its `seq` is the station's number in the course's own
order: the numbers the stations had when the course began, which the
`[[station]]` tables of `site/redirects.toml` keep. The Map's numbers do not
enter a lesson. A released lesson keeps the `slug` it was released with, which
may be its entry's old address. Keep equivalent text
with the demonstration. `preview` shows the member page, the changes since the
previous edition, and the digest of the bytes reviewed. Inspect the pages in
order and approve that digest. A later edit requires a fresh preview and
approval. Save the approved preview digest as `approved.sha256` in the
private authoring directory.

`verify` checks the live publication against the source revision, including the
chosen face and song. It fetches the complete
audio to verify its size and digest. `pack` repeats these checks and promotes a
complete edition into a new immutable directory. Its inventory includes the
source revision, the reviewed-file hashes, and the release digest. Keep the
source revision and the two digest checks with the private edition record.

Before each public site publication, compare the affected public sources
against the references in the last private inventory. Review a proposed change
to a referenced face or song before publication and reverify the
edition against the new live revision. A missing or incomplete casting holds
release of its lesson.

## Stage and activate

The deployment owns service configuration, database roles, protected storage,
sender, merchant credentials, session key, and backups. Build the production
service with `sh tools/build-course.sh course`. Apply the migrations with
`course migrate CONFIG` under the database owner. The service and worker have
their own configurations and limited database roles. The web configuration's
optional `sender_budget` sets independent `sign_in` and `account` code request
allowances per ten minutes. The defaults are 20 and 10, respectively. Size them
against the sender's tested limit at deployment so sign-in demand leaves room
for exports, erasure, closure, and mailbox changes.

Follow [the course counts procedure](course-counts.md) before activating a
batch. Confirm the live index anchor and every lesson anchor through the
edition's last number. Stage the edition outside any public tree. Write its
approved inventory digest to a protected file and activate it with the restricted
operator configuration.

```sh
target/bin/course activate "$ACTIVATION_CONFIG" "$BUNDLE" "$APPROVAL"
```

Activation verifies the approved bytes before changing the database pointer.
Keep the previous verified edition available. A failed stage or activation
leaves the previous pointer in place. A recovery edition must preserve the
released prefix and every already opened lesson. Exercise the reading routes,
video, equivalent text, the no-script forms, progress on another device, and a
journal from each of two restricted owners before admitting members.

## Open and pause the public offer

`site/site.toml` takes an optional `[course]` with `origin` and `rows`. Publish
it under D5 before activating an edition. D7 adds `site/copy/practice.md` and a
quiet `/practice/` link in Approaches beside the kit or the free song. Put the
open practice, membership terms, mail, journal, and small-count disclosure in
the reviewed offer copy. Supply the sign-in and help links in `[practice]`.
The current route is `sign_in = "/course/sign-in/"`. The renderer supplies those
outbound links alongside the public site's own links in the copy.

Set `monthly`, `annual`, and `terms` together to the verified public HTTPS
checkout and terms addresses when opening. The renderer publishes the offer
and its twin, with no checkout while those three values are absent. To pause,
remove all three settings together, retain sign-in and help, and coordinate
stopping both products at the merchant. To withdraw the invitation, remove the
copy, `[practice]`, and the Approaches link together. Keep the course rows and
old count keys for readers and historical totals. Publish these site changes
from canonical `main` using [the site's procedure](site.md#publishing).

A stopped sale leaves paid or otherwise entitled members their contracted
access and leaves everyone their recovery rights. Preserve the journal and
progress for one year after confirmed lapse, subject to earlier owner erasure.
Keep automatic notice and expiry ready before their deadlines. Protect the
removal record across recovery and verify replay before restoring service.

## Deployment sequence

The [implementation plan](superpowers/plans/2026-12-12-guided-practice.md#deploy-tasks)
sets the acceptance checks. Keep release and member evidence in the protected
working record. The public evidence may carry safe revisions, test conditions,
and outcomes.

| Step | Evidence before proceeding |
| --- | --- |
| D1 | Both chosen recurring prices and their remedies work in the sandbox, including renewal at zero. |
| D2 | The first seven complete lessons and their supply have been verified. |
| D3 | A sandbox member has enrolled, read, returned on another device, written, and ended renewal. |
| D4 | The isolated, restricted service and its recovery paths are ready with sales closed. |
| D5 | The live origin, Statistics rows and anchors, and shared counts files are verified. |
| D6 | The reviewed opening edition is activated privately with a verified fallback. |
| D7 | The two verified offers open together and the live paths pass checks up to commitment. |
| D8 | The next complete lessons are ready ahead of the earliest possible openings. |
| D9 | An isolated restore honors erasure across the backup and removal record. |
| D10 | The notice and scheduled expiry are ready ahead of the first due date. |
| D11 | The timed worker is activated and proved in its deployed setting. |

## Run the checks

`bin/check` covers the public render, course feature builds, and a loopback
browser fixture. `sh tools/test/course-db.sh` separately exercises the real
PostgreSQL transactions on a disposable socket-only cluster. Both use local
PostgreSQL tools or the repository's Nix pin. The fixture has invented
membership and lesson material, a private database, a fake sender, and a
controllable clock. Its process controls and invented dependencies are
available only in the fixture target.
