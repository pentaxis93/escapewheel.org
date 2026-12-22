# 39. The code is under MIT, the content under CC BY 4.0, and a face is content

Date: 2026-12-18

## Status

Accepted, amended twice on 2026-12-19, once on 2026-12-20, and once on
2026-12-22.

Amended 2026-12-22 by
[ADR 0044](0044-the-wheel-keeps-a-library-of-its-source-texts.md): a text of
the Wheel's library and its figures keep their own standing, in the public
domain or under the open license the text's record names, as a part that
others made. CC BY 4.0 covers the site's own words and records around them,
the shelves' and texts' records among them. The reason: a kept text is its
author's and translator's and not the Wheel's, and CC BY 4.0 grants rights
that pentaxis93 holds, so it cannot state the terms of another's text. The
decision that a shelf takes CC BY and CC BY-SA texts under their own
licenses is the liaison's of 2026-12-22, in the operator's part, recorded in
ADR 0044.

Amended 2026-12-20 by the operator's decision of 17:05Z, recorded in
[ADR 0043](0043-the-faces-packages-are-not-published.md): the repository
keeps no face's package, since Pujie's app built each and signed it with
Pujie's key, and the site publishes none. A face is still content whole,
now its unpacked tree, its manifest, which records the package's SHA-256,
and its evidence. The Decision's paragraph on a face below says what held
until this amendment, and the Consequences' "the bytes copied off the
watch" are now the tree unpacked from them.

Amended again on 2026-12-19 by the operator's decision of 16:21Z, recorded
in [ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md):
the footer holds nothing as a requirement of the operator's, so the
footer's license line below is no longer one. The decision it served
stands, that every visitor is told the content is theirs to use, and the
project chooses where. The line stays in the footer, now its last line
beside the feed, because convention states an open-source site's license
there.

Amended 2026-12-19 by the operator's decision of that day. The colophon
of escapewheel.org says that the faces, the entries, and the craft are
anyone's to use under CC BY 4.0, and gives the places of the skill that
builds the faces and of its style atlas. A line in every page's footer
names the license and links to the colophon. The operator's reason was
that the content is every visitor's to use under the license, and
nowhere on the site was that said. The last sentence of Consequences
below says what held of the site's pages until this amendment. The
[README's License section](../../README.md#license) remains the rule
for which license covers each path.

## Context

Until 18 December 2026 the repository held no license of its own, so a
reader might do nothing with a face, an entry, or the craft beyond what
copyright allows without one. The parts others made carried their own: the
site's fonts and the fonts the faces carry, under the SIL Open Font License
1.1 or, for Roboto, the Apache License 2.0, and the pinned renderer,
wff_web, under the ISC License.

The repository holds two kinds of work. Its software builds, checks, and
publishes the site. Its content is the entries, the faces, the Escape
Wheel, the craft, the site's copy, and the documents. A face holds both
kinds of file: its Watch Face Format XML is code in kind, and its images
are art. A maker of watch-face apps who reads the repository has to be able
to tell what they may ship without asking.

## Decision

On 18 December 2026 pentaxis93, the copyright holder, decided that the
content is under Creative Commons Attribution 4.0 International (CC BY 4.0)
and the code under the MIT License. The reason, theirs: CC BY 4.0 is the
standard open license for creative work, so that anyone, the maker of a
watch-face app included, may use, adapt, and ship the faces, the entries,
and the craft with credit to their author; and MIT covers the software and
matches the license of tesserine-commons.

`LICENSE` holds CC BY 4.0's legal code and `LICENSE-CODE` the MIT License,
the layout of documentation repositories that license their prose under CC
BY 4.0 and their code under MIT. The README's License section is the rule
for each file. It divides the repository by path, in three rules taken in
order: a part made by others keeps its maker's license; the code, named
by path, is under MIT; and everything else is content, under CC BY 4.0.
Content is the remainder so that a file no rule names is never left
without a license.

A face is content whole: its package, its unpacked tree, its manifest, and
its evidence. Its XML is licensed with the face it draws, and the fonts it
carries keep their own licenses, which its manifest names. One license for
the whole face lets a reader answer the question for a face without
sorting its files. The license grants pentaxis93's rights alone: a face's
package was built and signed by Pujie, the app the face was made in, and
carries its name, in which CC BY 4.0 grants no right.

## Consequences

A new file under a code path, such as `tools/`, is MIT, and a new entry,
face, or document is CC BY 4.0, with no further step. A change that adds a
kind of code outside the paths the README names adds the path to its second
rule, and one that brings in a part made by others names it, with its
license, in the first.

Roboto's license asks that its text go with the font, and no file held it,
so `docs/licenses/Apache-2.0.txt` holds it now, outside the face, whose
folder holds only the bytes copied off the watch and their record. The
Rust crates and the frames driver's package name MIT in their manifests. The craft's plugin manifests name no license, and the site's
pages do not state one; the README is where a reader finds the licenses.
