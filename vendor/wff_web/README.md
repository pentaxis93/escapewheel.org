# wff_web, pinned

[wff_web](https://github.com/PatrickAuld/wff_web) draws Watch Face Format XML
on a browser's canvas. face-code keeps its built bundle here, at one commit,
so that a kept face is drawn the same way every time.

- `COMMIT`: the commit `dist/` was built from, with `corepack pnpm install
  --frozen-lockfile && corepack pnpm build`.
- `dist/`: the bundle the proof page imports (`dist/index.js`).
- `LICENSE`: wff_web's ISC license, which covers `dist/` and the fixtures
  copied into `proof/test/`.
- `coverage.json`: every name in wff_web's source at `COMMIT`, as
  `face-check coverage <commit> <its src directory>` prints them. `face-check
  gap` finds by it what a face uses and the renderer does not know.
- `patches/`, when a patch is kept: each kept patch (`NNNN-<slug>.patch`) with its upstream report
  beside it (`NNNN-<slug>.md`). Each is a departure, listed in
  `docs/face-code.md`, and is dropped when upstream takes the fix.

Moving to a new commit is one deliberate change: rebuild `dist/`, remake
`coverage.json`, reapply or drop each patch, and draw the kept faces with
`tools/frames/render.mjs` before and after, looking at each that differs.
