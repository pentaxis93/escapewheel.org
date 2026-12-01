# 2. Machinery built for escapewheel.org is written in Rust

Date: 2026-12-01

## Status

Accepted, amended 2026-12-01.

Amended 2026-12-01 by the operator: the decision governs the machinery that
runs on our side, and code that runs in a reader's browser stays JavaScript.
As first written, this record left that question open.

## Context

weforge-commons
[ADR 0014](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0014-weforge-writes-its-programs-in-rust.md)
decided on 2026-11-03 that every program WeForge writes is written in Rust.
It defines a program as any code that decides something, a script, a
check, a test, or a hook among them; shell is fine for gluing tools
together; and any other language is raised with the operator before its
code is written.

escapewheel.org's designs cited that record, and most of its machinery
follows it: `tools/site` (check, render, preview, and publish),
`tools/tokens`, and face-code's `face-check`, `face-unpack`, and
`face-measure` are Rust. Some of it is not. The browser drivers under
`tools/frames/`, which draw the cards and the icons, shoot the review
stills, measure the faces, and run the site's and the proof page's browser
tests, are Node. The sitting script, `tools/sitting.sh`, is POSIX shell,
because it runs on the operator's side computer with nothing but `adb` and
common utilities, and the other scripts under `tools/` and `bin/check` are
shell. Nothing in this repository stated the rule as its own.

On 2026-12-01 the operator decided that machinery built for escapewheel.org
is written in Rust, like the rest of WeForge's work.

## Decision

Machinery built for escapewheel.org is written in Rust.

The decision governs what is built from now on. It orders no rewrite: the
Node and shell already in the repository stay until a change of its own
takes them up.

The terms are weforge-commons ADR 0014's: what counts as a program, that
shell may glue tools together while logic of its own belongs in Rust, and
that any other language is raised with the operator before its code is
written, with the operator's decision, the language, and the reason
recorded in the design that uses it.

The rule governs the machinery that runs on our side, such as what builds,
checks, renders, measures, tests, and publishes the site. Code that runs in a
reader's browser is outside it and stays JavaScript. The operator decided
this on 2026-12-01, the same day as the rule, and said it is what they had
always meant. Their reason, put to them by the liaison and accepted:
JavaScript is the browser's own language, and compiling these small scripts
from Rust would add a build step and weight with no gain a reader would see.

Code WeForge does not write is outside the rule, as ADR 0014 says: wff_web,
the renderer kept in `vendor/wff_web/`, is TypeScript built by its own
authors.

## Consequences

A plan for escapewheel.org names Rust in its Tech Stack and cites this
record and weforge-commons ADR 0014.

A change that would extend the Node drivers or a shell script with logic of
its own raises the language first, as ADR 0014 requires, or moves that
logic into Rust.

The scripts the site serves to a reader's browser, `site/face.js`,
`site/search.js`, and `site/share.js`, and the proof page's `proof/proof.js`,
stay JavaScript, and a new script for the reader's browser is written in
JavaScript. The Node drivers under `tools/frames/` run on our side, though
they drive a browser, so the rule reaches them.
