# 4. A face is kept as its code, and an entry draws it live from that code

Date: 2026-11-24, 2026-11-25

## Status

Accepted

Recorded on 2026-12-01, after the fact, from the face-code design
([2026-11-24-face-code-design.md](../superpowers/specs/2026-11-24-face-code-design.md)),
the sigil-library design
([2026-11-25-sigil-library-design.md](../superpowers/specs/2026-11-25-sigil-library-design.md)),
and the operator's own record, which the liaison checked.

## Context

Each working of the Wheel takes the form of a watch face, made in Pujie's
app and worn on the operator's watch. A site that shows such faces would
ordinarily show pictures of them: screenshots, or photographs of the watch.
A picture is a still of one instant, though, and a face is a program in
Watch Face Format (WFF) code that moves with the time, answers the wearer,
and has an ambient form at rest.

On 2026-11-24 the operator decided that each face is kept as its WFF code,
and that an entry draws the live face from that code in the browser, with
no still image standing in for it. Their reason: the code is the native
face, and keeping it as code is far better than a picture. On 2026-11-25
they decided that a working's identity is its code: the face's WFF XML is
what is kept and what is turned in the Escape Wheel, and a face must be
drawn well on every surface, but need not be drawn identically across them,
since where the code is the same, small differences in drawing do not
matter.

Keeping a face as code needed a way to get the code out, since Pujie offers
no export of a face as a file, and a way to draw it in a browser as the
watch draws it. face-code built both: a sitting copies the face's package
off the watch, and wff_web, an open-source renderer of WFF, draws it,
proven against the watch on Salt & Void.

## Decision

A face is kept as its Watch Face Format code, and an entry draws the live
face from that code in the browser. No still image stands in for a face
anywhere on the site.

A working's identity is its code. The face's WFF XML is what is kept, what
the site draws, and what is turned in the Escape Wheel. A face must render
well on every surface; small differences between surfaces do not matter
when the code is the same.

## Consequences

A kept face is `faces/<face>/`: its package as copied off the watch, its
unpacked tree, its manifest, and its evidence, in the form
[docs/face-code.md](../face-code.md) sets. The package and the tree change
only by a new copy from the watch, and `face-unpack check` proves the tree
faithful to the package.

The renderer is wff_web, pinned to one commit in `vendor/wff_web/`. Moving
it is one deliberate change, which compares the drawing again.

The site serves a face's tree, lighter but drawing the same, and one module,
`site/face.js`, draws every face on every page. Without script, or when
drawing fails, the dial well stands empty, with no still fallback. An entry
whose face's code is not kept cannot be rendered for publishing.

The Escape Wheel's prayers are the faces' `watchface.xml` files, byte for
byte, named by their SHA-256; the repository's `.gitattributes` holds
`* -text`, so that no tool rewrites those bytes and changes a face's
identity.

The share cards are stored images, since an app that shows a shared link
runs no script. Each is drawn from the face's kept code at build time and
used only as the link's preview, never on a page.
