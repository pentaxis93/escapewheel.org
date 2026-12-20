# 43. The faces' packages are not published

Date: 2026-12-20

## Status

Accepted

This amends [ADR 0039](0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md)
and [ADR 0004](0004-a-face-is-kept-as-its-code-and-an-entry-draws-it-live-from-that-code.md),
whose face no longer holds its package, and the Consequences of
[ADR 0042](0042-the-faces-are-found-in-pujie-s-library-by-one-search.md),
whose entry no longer gives the package, and it supersedes the Package and
SHA-256 rows of the
[Installation page's design](../superpowers/specs/2026-12-01-install-page-design.md)
and the kept face's `package.apk` in the
[face-code design](../superpowers/specs/2026-11-24-face-code-design.md).

## Context

Each face of the Wheel reaches a watch as a Watch Face Push package, which
Pujie's app builds from the face's design and signs with Pujie's key. Since
2026-11-25 the repository kept each face's package, `faces/<face>/package.apk`,
as copied off the watch, beside the tree unpacked from it. The Installation
page linked each package where the forge serves its bytes, with its
SHA-256, and each entry linked its face's package as the record. ADR 0039
already said that CC BY 4.0 grants no right in Pujie's signature.

Pujie's developer asked that packages signed with Pujie's key not circulate
on their own.

The package did one thing for the repository: it proved that the unpacked
tree is what ran on the watch, since `face-unpack check` made the tree again
from it, byte for byte. It also let `site check` read, from the package
itself, what the Installation page states of every package: the API level
it requires, its Watch Face Format version, that it holds no code and
declares no permission, and that Pujie signed it.

## Decision

On 2026-12-20 (17:05Z) the operator decided that escapewheel.org stops
publishing the faces' packages and keeps publishing every face's design
whole: its unpacked `face/` tree, its rendering in the browser, and its
prayer on the Wheel. The packages leave the site and the repository's tree,
and the entry routine commits none. Their reason: the packages were never
meant to be published, nothing needs them, and they are not the Wheel's;
Pujie's app built them and signed them with Pujie's key, and this answers
that part of Pujie's developer's request. The history is not rewritten: the
commits before this change keep the packages, which the operator knows.

How to keep the package's proof was left to the project. Each face's
manifest keeps it, as it already recorded the package's SHA-256. The
manifest also records what the Installation page states of the package,
`min_sdk` and `signer` beside `wff_version`, which `face-unpack` reads from
the package when it keeps the face. `face-unpack unpack` refuses a package
of which the page would say anything untrue: one that holds more than a
face, declares code or a permission, or bears another signer than Pujie.
The checks that `site check` ran on every package at every build now run
once, on the package itself, before anything is kept, and the page reads
their result from the manifest.

`face-unpack check <face>` compares the tree with the hash its manifest
records of each file, and names anything else in the face's folder, a
package above all. `face-unpack check <face> <package.apk>` makes the tree
and manifest again from a package and compares them byte for byte, which
proves the manifest's SHA-256 and the tree together. The entry routine runs
it with the package from the sitting, before the sitting is let go. A face
kept before this change can be proven the same way with its package from
the history.

The proof was kept rather than dropped because the manifest's hash costs
nothing and keeps the claim checkable: whoever holds a package can show
that a face's tree is what it unpacks to. Keeping the facts in the manifest
keeps the Installation page's rule that it says nothing a check has not
proven.

## Consequences

The 26 kept faces' manifests were written again from their packages, with
the two new fields and a header that says the package is not kept, and each
was proven against its package before the packages were removed. A face's
folder holds `face/`, `manifest.toml`, and, for Salt & Void, `evidence/`.

The Installation page keeps its list of what every package declares and,
for each face, what its code reads. It offers no package, links none, and
names no hash. An entry's Installation line leads to its face's place on
that page. The site's settings lose `raw`, the forge's address for a
file's bytes, which only the packages' links used.

`site check` refuses a file ending in `.apk` anywhere under `faces/`, and a
manifest without the package's SHA-256.

The signer is read as before: the certificates' names in the package must
be Pujie's alone. The APK signature itself is not verified, as it was not
when `site check` read the packages. The rule on what a package may hold
is also the one `site check` held: a face's XML, images and fonts in
`res/raw/`, `res/xml/`, `res/drawable/` and `res/font/`, with no directory
qualified by a configuration, which no package of the Wheel's has held. A
package that holds one is now refused when its face would be kept, where
`site check` refused it before at publication; the question goes to the
operator in either case.

The package-facts reader and the reading of certificates moved from the
site and `face-check` into `face-unpack`, which `face-check` re-exports, so
that the tool that keeps a face is the one that refuses a package the page
would misstate.
