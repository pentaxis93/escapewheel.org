# The first sequence's dormant render

Date: 2026-12-31

The archive machinery is intended to merge before its introduction and the
editorial publication patch. This comparison checks the inactive candidate
against canonical `main` at `744d1080a24d141d2b7efb0cf9d679b00e77b30c`, which
was merged into the candidate. The task candidate was committed as
`e73453e6686a7e933a47c6c64240beb27ce54ddb` after its check; the check
ran against its preceding uncommitted working tree. Neither tree contained
`site/copy/first-sequence.md`.

The base was built with its own `tools/build-tool.sh` for `tokens` and `site`,
then rendered with `target/bin/site render --out target/base-render` under the
site lock. The integrated candidate was rendered with its own site tool under
the same lock and toolchain. A recursive comparison of the two rendered trees
found one changed asset: `assets/site-c64aab5b5c08.css` became
`assets/site-800ba504a06c.css`. After substituting the respective stylesheet
paths with one placeholder, every common output file matched byte for byte,
including the asset map and page links; no other path was added or removed.

The extra stylesheet rules select `.archive-menu`, `.archive-list`,
`.archive-row`, `.archive-song`, or `body:has(.archive-menu)`. These archive
selectors match nothing in the inactive render. A browser comparison measured the
header, navigation, main, welcome, directory, ledger, face links, and footer on
`/`, `/wheel/`, and `/wheel/hub/` at 360, 390, and 1280 CSS pixels in light and
dark themes. All 18 sets of element rectangles matched the base. The separate
browser suite checked the ordinary Wheel, the chord fixture, and the offer
fixture. The live comparison and real thirty remain the publisher's work in
the [publication procedure](../superpowers/plans/2026-12-30-first-sequence-archive-plan.md).

The candidate check was run from its checkout as:

```sh
/var/mnt/scratch/site-lock/site-run.sh first-sequence-archive bin/check
```

It exited 0 with `bin/check: everything passes`. The base tool was built with
`sh tools/build-tool.sh tokens` and `sh tools/build-tool.sh site`; its render
used `target/bin/site render --out target/base-render`. The original shell
transcript for the normalized and rectangle comparisons was not retained;
the reported results above are the implementer's recorded observations.

After the spec review, the same base render was compared with the checked
candidate at `e73453e6686a7e933a47c6c64240beb27ce54ddb` plus the uncommitted
spec-fix changes. From the candidate checkout:

```sh
/var/mnt/scratch/site-lock/site-run.sh first-sequence-archive bin/check
/var/mnt/scratch/site-lock/site-run.sh first-sequence-archive node tools/frames/compare-dormant.mjs /var/mnt/scratch/first-sequence-integration-base/target/base-render target/check-a # one-off script, since removed
```

Both commands exited 0. The comparison found 1,763 matching normalized files,
with the stylesheet filename above the only path change, and all 18 browser
layout comparisons matched. The comparison normalized both
`assets/site-c64aab5b5c08.css` and `assets/site-800ba504a06c.css` to a
placeholder in both trees, so it did not check which stylesheet path each
file referenced. It measured `.frame-head`,
`.frame-head nav a`, `main`, `.latest`, `.home-card`, `.turn`,
`.station-faces a`, and `.frame-foot`. The one-off script verified at
`108e6d07` was removed afterward, leaving `tools/frames/` for permanent tools.
