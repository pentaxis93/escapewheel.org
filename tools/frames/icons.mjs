// Draws the small mark's two raster images, kept in the design system:
// design/favicon.ico, 32 px, for a browser's tab where the SVG is not read,
// and design/apple-touch-icon.png, 180 px, for a home screen. Each is the
// small mark (design/mark-small.svg) in the light theme's ink on its ground,
// both read from design/tokens.css, drawn by the pinned Chromium. The .ico
// holds the one PNG, as the format allows.
//
// The images are committed; `site render` copies them. Run this again when
// the small mark or either colour changes.
//
// Usage: node tools/frames/icons.mjs            writes both files
//        node tools/frames/icons.mjs --check    draws both and compares them
//                                               with the files kept, byte for byte

import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "./chromium.mjs";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const checking = process.argv[2] === "--check";
if (process.argv.length > 3 || (process.argv[2] && !checking)) {
  console.error("usage: node tools/frames/icons.mjs [--check]");
  process.exit(2);
}

// The light theme's tokens come first.
const tokens = await readFile(join(root, "design/tokens.css"), "utf8");
const color = (name) => tokens.match(new RegExp(`--color-${name}: (#[0-9a-f]{6});`))[1];
const ground = color("ground");
const ink = color("ink");
// The mark's paths alone, so that its own ink, which follows the viewer's
// theme, gives way to the light theme's.
const mark = (await readFile(join(root, "design/mark-small.svg"), "utf8")).replace(/<style>.*?<\/style>/, "");

// The mark on a square of the ground, `size` px, the wheel `wheel` px across.
const page = (size, wheel) => `<!doctype html><meta charset="utf-8"><style>
  html, body { margin: 0; width: ${size}px; height: ${size}px; overflow: hidden; background: ${ground}; }
  body { display: grid; place-items: center; color: ${ink}; }
  svg { width: ${wheel}px; height: ${wheel}px; display: block; }
</style><body>${mark}`;

// An .ico of one image: the directory, one entry, and the PNG itself.
function ico(png, size) {
  const head = Buffer.alloc(22);
  head.writeUInt16LE(1, 2); // an icon
  head.writeUInt16LE(1, 4); // one image
  head.writeUInt8(size, 6);
  head.writeUInt8(size, 7);
  head.writeUInt16LE(1, 10); // colour planes
  head.writeUInt16LE(32, 12); // bits a pixel
  head.writeUInt32LE(png.length, 14);
  head.writeUInt32LE(22, 18); // where the PNG begins
  return Buffer.concat([head, png]);
}

const browser = await chromium.launch({ channel: "chromium" });
async function draw(size, wheel) {
  const p = await browser.newPage({ viewport: { width: size, height: size }, deviceScaleFactor: 1, colorScheme: "light" });
  await p.setContent(page(size, wheel));
  const png = await p.screenshot({ clip: { x: 0, y: 0, width: size, height: size } });
  await p.close();
  return png;
}
const files = [
  ["design/favicon.ico", ico(await draw(32, 28), 32)],
  ["design/apple-touch-icon.png", await draw(180, 128)],
];
await browser.close();

let failed = false;
for (const [rel, bytes] of files) {
  if (!checking) {
    await writeFile(join(root, rel), bytes);
    console.log(rel);
  } else if (!bytes.equals(await readFile(join(root, rel)).catch(() => Buffer.alloc(0)))) {
    console.error(`${rel}: not what tools/frames/icons.mjs draws from design/mark-small.svg; run it again`);
    failed = true;
  }
}
process.exit(failed ? 1 : 0);
