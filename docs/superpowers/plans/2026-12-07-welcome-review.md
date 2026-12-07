# Hold the welcome to review at the door

Date: 2026-12-07

The [design](../specs/2026-12-07-welcome-review-design.md) records the
operator's decision and reason. This change stays in the working tree,
without a commit, at the operator's request.

1. Add the door's place to the voice check and its case reader. Gather
   the welcome at that place, permitting clauses 1 and 3 there and
   keeping every other judgment.
2. Replace the test that excludes the welcome with tests of its place,
   its permissions, and its refusals. Extend the reference's cases and
   the unit tests for their reading and judgment.
3. Amend the voice reference and the site's documentation. Keep the
   earlier aphoristic clause, mark the superseded hold, and record the
   date and reason of the new rule. Amend ADRs 0019 and 0015 beside the
   earlier decisions, correcting the reason attributed to the operator.
   Read the source and render comments and amend any that state a false
   rule under this decision.
4. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, `sh tools/build-tool.sh site`, `target/bin/site check`,
   and `sh tools/test/test-adr-index.sh`. Report a network or sandbox
   failure and continue the other checks. If the voice check finds
   something in the unchanged welcome, stop and report it verbatim.
