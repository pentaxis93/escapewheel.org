// The proof page's test: it draws three of wff_web's own fixtures (copied into
// proof/test/) and one of this repository's, for the kept moon patch, at their
// scenarios' instants, in UTC, through the frames driver, and compares each
// frame byte for byte with the read-back a person checked once,
// proof/test/<fixture>/expected-<scenario>.png.
//
//   node tools/frames/test-proof.mjs            compare
//   node tools/frames/test-proof.mjs --accept   write the expected files, for
//                                               a person to check by eye

import { createHash } from "node:crypto";
import { strict as assert } from "node:assert";
import { proofAssets } from "./proof-assets.mjs";

import { spawn } from "node:child_process";
import { readFile, writeFile, mkdtemp, rm } from "node:fs/promises";
import { createInterface } from "node:readline";
import { join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const accept = process.argv.includes("--accept");
const fixtures = ["07-shape-primitives", "12-analog-clock", "15-ambient-mode", "moon-phase"];
// The proof's script and its renderer have content addresses that resolve
// in the local driver's output, and their names match their final bytes.
const proof = await proofAssets(root);
for (const [path, body] of proof) {
  if (path.endsWith(".js")) {
    const hash = createHash("sha256").update(body).digest("hex").slice(0, 12);
    assert.ok(path.endsWith(`-${hash}.js`), path);
  }
  for (const match of body.toString().matchAll(/(?:src=|from )"(\/assets\/[^" ]+)"/g)) {
    assert.ok(proof.has(match[1]), match[1]);
  }
}

const scratch = await mkdtemp(join(tmpdir(), "face-code-proof-"));
let failed = 0;

for (const fixture of fixtures) {
  const dir = join(root, "proof/test", fixture);
  const { scenarios } = JSON.parse(await readFile(join(dir, "fixture.json"), "utf8"));
  const child = spawn("node", [join(root, "tools/frames/render.mjs"), `proof/test/${fixture}`, "450", "450"], { cwd: root, stdio: ["pipe", "pipe", "inherit"] });
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const ready = JSON.parse((await lines.next()).value);
  if (!ready.ready) throw new Error(`${fixture}: the renderer did not start: ${ready.error}`);
  for (const s of scenarios) {
    const name = s.name.replace(/[^A-Za-z0-9-]/g, "-");
    const out = join(scratch, `${fixture}-${name}.png`);
    const req = { out, t: Date.parse(s.time + "Z"), tz: "UTC", h24: 1, locale: "en-US", ambient: s.ambient ? 1 : 0, elapsed: 0, remove: [] };
    child.stdin.write(JSON.stringify(req) + "\n");
    const answer = JSON.parse((await lines.next()).value);
    if (!answer.ok) throw new Error(`${fixture}/${s.name}: ${answer.error}`);
    const expected = join(dir, `expected-${name}.png`);
    const got = await readFile(out);
    if (accept) {
      await writeFile(expected, got);
      console.log(`wrote ${expected}`);
    } else if (!got.equals(await readFile(expected))) {
      console.log(`FAIL ${fixture}/${s.name}: the frame differs from ${expected}`);
      failed++;
    } else {
      console.log(`ok ${fixture}/${s.name}`);
    }
  }
  child.stdin.end();
  await new Promise(done => child.on("exit", done));
}
await rm(scratch, { recursive: true, force: true });
if (failed) process.exit(1);
console.log(accept ? "Check each expected frame by eye before committing it." : "The proof page's test passes.");
