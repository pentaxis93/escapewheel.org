// Prints the names a font file gives itself, for a kept face's license
// record: its copyright (name 0), full name (4), version (5), and license
// (13), from the font's own name table, in its Windows English records.
//
// Usage: node tools/frames/font-names.mjs <font.ttf>...

import { readFile } from "node:fs/promises";

const wanted = { 0: "copyright", 4: "full name", 5: "version", 13: "license" };

for (const path of process.argv.slice(2)) {
  const b = await readFile(path);
  const tables = b.readUInt16BE(4);
  let name = -1;
  for (let i = 0; i < tables; i++) {
    const rec = 12 + 16 * i;
    if (b.toString("latin1", rec, rec + 4) === "name") name = b.readUInt32BE(rec + 8);
  }
  if (name < 0) {
    console.error(`${path}: no name table`);
    process.exitCode = 1;
    continue;
  }
  console.log(path);
  const count = b.readUInt16BE(name + 2);
  const strings = name + b.readUInt16BE(name + 4);
  for (let i = 0; i < count; i++) {
    const r = name + 6 + 12 * i;
    const [platform, , language, id, length, offset] = [0, 2, 4, 6, 8, 10].map((o) => b.readUInt16BE(r + o));
    if (platform !== 3 || language !== 0x409 || !(id in wanted)) continue;
    const raw = b.subarray(strings + offset, strings + offset + length);
    let text = "";
    for (let k = 0; k + 1 < raw.length; k += 2) text += String.fromCharCode(raw.readUInt16BE(k));
    console.log(`  ${wanted[id]}: ${text}`);
  }
}
