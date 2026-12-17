# The glossary ignore implementation plan

- [ ] In `tools/site/tests/check.rs`, use the sealed Tonos fixture to show
  that `site/glossary.ignore` accepts a file containing a comment and an
  unrelated lineage, rejects Tonos when `stoicism` is listed, and accepts
  the same fixture if the list is absent. Cover a mistyped key and a
  glossary with two excluded terms and a duplicate form. Run
  `cargo test -p site --test check the_glossary_ignore` and check that the
  tests detect missing exclusion and key validation.
- [ ] Add `site/glossary.ignore` with `computing` on its first line. Read
  it in `tools/site/src/source.rs`, treating `NotFound` as an empty list.
  Trim each line and skip blank lines and comments. In
  `tools/site/src/check.rs`, check the keys against `glossary::LINEAGES` and
  report each term of an excluded lineage alongside other glossary problems.
  Run the same focused tests again.
- [ ] Remove the six `computing` term blocks from `site/glossary.toml` and
  their headings and bodies from `site/glossary-readings.md`. Use a retained
  field in the Installation link fixture in `tools/site/tests/render.rs`.
  Compare the remaining definitions and readings with the base and use
  `sh tools/glossary-links.sh diff --against <base>` to inspect link changes.
- [ ] Update the gathering step in `craft/glossary/glossary-pass/SKILL.md`
  and the glossary reference in `docs/site.md`. Record the operator’s
  decision in `docs/adr/` and index it in `README.md`.
- [ ] Run `bin/check`, with the heavy-run lock on Babbie if the check needs
  Nix. Open the Radicle patch, obtain a review from a model of another
  family, address its findings, and fast-forward canonical `main` once the
  checked revision is current and the crafting circle is outside its hours.
