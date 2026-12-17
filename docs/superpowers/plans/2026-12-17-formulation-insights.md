# Formulation insights implementation plan

[Design](../specs/2026-12-17-formulation-insights-design.md)

- [ ] In `craft/skills/archetypal-correspondences/SKILL.md`, take the returned
  Gemini app thread at the lock.
- [ ] In `craft/skills/circle-closing/SKILL.md`, save the raw insights and
  voice names in `formulation-insights.md` at that closing. Keep earlier
  captures in the working's file and report an unavailable thread in the
  close.
- [ ] In `craft/skills/circle-opening/SKILL.md`, keep reads of the insights
  to the current working. Update `craft/docs/workflows.md` and `craft/README.md`
  to show when the file is written.
- [ ] Read the lock, closing, and workflow map together for the timing,
  source, attribution, and destination. Run `bin/check` from the root and
  have a model of another family review the change.
- [ ] Merge the Radicle patch to `main` outside the circle's hours and
  confirm the merge on the forge.
