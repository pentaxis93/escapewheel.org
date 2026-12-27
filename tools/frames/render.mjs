// Draws browser frames of a kept face for face-code's measures. It serves the
// repository on 127.0.0.1, opens the proof page in driver mode in Playwright's
// pinned headless Chromium at a device pixel ratio of 1, and then answers one
// request per line on stdin with one line on stdout:
//
//   request:  {"out": "<png path>", "t": <epoch ms>, "elapsed": <ms>, "ambient": 0|1,
//              "tz": "...", "h24": 0|1, "locale": "...", "atd": <ms>,
//              "remove": [<element index>...], "onlyAnimation": <element index>}
//   answer:   {"ok": true} or {"ok": false, "error": "..."}
//
// A request with "probe": true writes, as JSON at "out", whether wff_web's
// elapsedMs drives each of the face's Animations, at the instant "t".
//
// The first line it prints is {"ready": true, "chromium": "<version>"}.
//
// Usage: node tools/frames/render.mjs <tree path from the repository root> <width> <height>

import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { extname, join, normalize, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "./chromium.mjs";
import { proofAssets } from "./proof-assets.mjs";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const [tree, width, height] = process.argv.slice(2);
if (!tree || !width || !height) {
  console.error("usage: node tools/frames/render.mjs <tree> <width> <height>");
  process.exit(2);
}

const types = {
  ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".json": "application/json",
  ".xml": "application/xml", ".png": "image/png", ".webp": "image/webp", ".jpg": "image/jpeg",
  ".gif": "image/gif", ".ttf": "font/ttf", ".otf": "font/otf",
};

const proof = await proofAssets(root);
const server = createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname));
  const file = join(root, path);
  if (!file.startsWith(root)) {
    res.writeHead(403).end();
    return;
  }
  try {
    const body = proof.get(path) ?? await readFile(file);
    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" }).end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise(ok => server.listen(0, "127.0.0.1", ok));
const port = server.address().port;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: Number(width), height: Number(height) }, deviceScaleFactor: 1 });
const errors = [];
page.on("pageerror", e => errors.push(String(e)));
const treeFromProof = "../" + tree.replace(/^\/+/, "");
await page.goto(`http://127.0.0.1:${port}/proof/index.html?mode=driver&w=${width}&h=${height}&tree=${encodeURIComponent(treeFromProof)}`);
try {
  await page.waitForFunction(() => window.faceProof?.ready === true, null, { timeout: 30000 });
} catch {
  console.log(JSON.stringify({ ready: false, error: errors.join("; ") || "the proof page did not become ready" }));
  await browser.close();
  server.close();
  process.exit(1);
}
console.log(JSON.stringify({ ready: true, chromium: browser.version() }));

for await (const line of createInterface({ input: process.stdin })) {
  if (!line.trim()) continue;
  try {
    const req = JSON.parse(line);
    if (req.probe) {
      const result = await page.evaluate(p => window.faceProof.probe(p), req);
      await writeFile(req.out, JSON.stringify(result, null, 2) + "\n");
    } else {
      const url = await page.evaluate(p => window.faceProof.draw(p), req);
      await writeFile(req.out, Buffer.from(url.slice(url.indexOf(",") + 1), "base64"));
    }
    console.log(JSON.stringify({ ok: true }));
  } catch (e) {
    console.log(JSON.stringify({ ok: false, error: String(e?.message ?? e) }));
  }
}
await browser.close();
server.close();
