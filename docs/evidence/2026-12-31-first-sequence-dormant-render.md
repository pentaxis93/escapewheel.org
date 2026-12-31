# The first sequence's dormant render

Date: 2026-12-31

The archive machinery is intended to merge before its introduction and the
editorial publication patch. This comparison checks the inactive candidate
against canonical `main` at `744d1080a24d141d2b7efb0cf9d679b00e77b30c`, which
was merged into the candidate. Neither tree contained
`site/copy/first-sequence.md`.

The base was built with its own `tools/build-tool.sh` for `tokens` and `site`,
then rendered with `target/bin/site render --out target/base-render` under the
site lock. The integrated candidate was rendered with its own site tool under
the same lock and toolchain. A recursive comparison of the two rendered trees
found one changed asset: `assets/site-c64aab5b5c08.css` became
`assets/site-800ba504a06c.css`. After substituting the respective stylesheet
paths with one placeholder, every common output file matched byte for byte,
including the asset map and page links; no other path was added or removed.

The extra stylesheet rules are scoped to `.archive-menu` or `.archive-list`,
which are absent in the inactive render. A browser comparison measured the
header, navigation, main, welcome, directory, ledger, face links, and footer on
`/`, `/wheel/`, and `/wheel/hub/` at 360, 390, and 1280 CSS pixels in light and
dark themes. All 18 sets of element rectangles matched the base. The separate
browser suite checked the ordinary Wheel, the chord fixture, and the offer
fixture. The live comparison and real thirty remain the publisher's work in
the [publication procedure](../superpowers/plans/2026-12-30-first-sequence-archive-plan.md).
