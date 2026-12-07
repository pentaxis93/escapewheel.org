# Bind each page to its assets

Date: 2026-12-06

The decision and reason are in the
[design](../specs/2026-12-06-asset-versions-design.md).

1. Add a final asset pass to the Rust renderer: hash dependencies first,
   rewrite references, hash their users, and rewrite every emitted text
   file. Record the current map, and check references and hashes.
2. Before building a publish's tree, read the first-parent `pages` history,
   carry the sets still within the replacement window, and check and weigh
   the combined output. Preserve legacy paths during the first handoff.
3. Give the local proof driver content addresses for its script and
   renderer. Adjust browser fixtures to find the rendered stylesheet.
4. Add Rust tests for addressing, dependencies, and retention; update the
   existing rendering assertions, Publishing, and the ADR index.
5. Build the site tool, run its Rust tests, render into a temporary
   directory, inspect its references and files, and run `bin/check` where
   the environment permits. Leave the change uncommitted for review.
