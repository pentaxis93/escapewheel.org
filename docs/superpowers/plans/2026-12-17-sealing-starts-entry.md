# Carry an entry from its sealing

The [design](../specs/2026-12-17-sealing-starts-entry-design.md)
establishes the operator's close and the city's trigger. Rust runs the
city sweep. The Wheel's sparse intake uses shell to pass paths to Git
and compare files, as
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
allows for glue.

1. Add the operator's explicit close to the Field Notes skill and
   record the marker when the circle closes. Test the marker against
   matching, changed, and absent public text.
2. Take the marker with the sparse intake in `tools/take-entry.sh`.
   Make `docs/new-entry.md` start from the assigned archive and casting.
   Have it verify the marker before merge and publication and retain
   the archive through live notice. Require the liaison's circle
   clearance before the push that retires the draft.
3. Run `bin/check` and obtain independent review. Merge the craft only
   outside circle hours. The city enables its sweep after this change
   is in canonical main.
