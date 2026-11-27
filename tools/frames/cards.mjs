// Draws the site's social preview cards, 1200 × 630 px, into a rendered site.
// `site render` runs it; the preview never does. Each entry's card shows its
// face drawn from its code by the pinned wff_web at the job's instant, in UTC,
// with its sample data, beside the site's name, what the site is on a line of
// its own, and the entry's number and name; the mark's card shows the mark.
// Chromium's full build is used, since its headless shell refuses @font-face
// sources.
//
// Usage: node tools/frames/cards.mjs <rendered site> <jobs.json>
//   jobs: [{"kind": "mark", "path": "card.png"},
//          {"kind": "entry", "path": "entries/0-x/card.png", "tree": "faces/x",
//           "width": 426, "height": 426, "number": "№ 0", "name": "…",
//           "instant": "2026-11-26T10:09:15Z", "sample": {…}}]

import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { serve } from "./serve.mjs";

const [site, jobsFile] = process.argv.slice(2);
if (!site || !jobsFile) {
  console.error("usage: node tools/frames/cards.mjs <rendered site> <jobs.json>");
  process.exit(2);
}
const jobs = JSON.parse(await readFile(jobsFile, "utf8"));
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

function card(job) {
  const body = job.kind === "mark"
    ? `<div class="mark"><img src="/assets/mark.svg" alt=""><div><p class="site">escapewheel.org</p><p class="what">A horological grimoire</p></div></div>`
    : `<div class="entry"><canvas width="520" height="520"></canvas><div><p class="site">escapewheel.org<span>a horological grimoire</span></p>
       <p class="number">${esc(job.number)}</p><h1>${esc(job.name)}</h1></div></div>`;
  return `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/assets/site.css">
<style>
  html, body { margin: 0; padding: 0; width: 1200px; height: 630px; overflow: hidden; }
  body { background: ${job.kind === "mark" ? "#f4f1ea" : "#000"}; color: ${job.kind === "mark" ? "#1c1d1f" : "#e8e3d8"}; }
  .mark, .entry { display: flex; align-items: center; gap: 64px; height: 630px; padding: 0 80px; }
  .mark img { width: 360px; height: 360px; }
  .entry canvas { width: 520px; height: 520px; border-radius: 50%; }
  .site { font: 500 22px/1 "IBM Plex Mono"; letter-spacing: .08em; margin: 0 0 28px; }
  .site span { display: block; margin-top: 12px; opacity: .75; }
  .what { font: 400 40px/1.2 "Source Serif 4"; margin: 0; }
  .number { font: 500 26px/1 "IBM Plex Mono"; letter-spacing: .1em; margin: 0; opacity: .75; }
  h1 { font: 600 64px/1.1 "Source Serif 4"; margin: 14px 0 0; }
</style>
<body>${body}
<script type="module">
  import { renderWatchFace } from "/assets/wff_web.js";
  const job = ${JSON.stringify(job).replaceAll("<", "\\u003c")};
  async function draw() {
    await Promise.all([...document.fonts].map(f => f.load()));
    if (job.kind !== "entry") return;
    const get = async p => { const r = await fetch("/" + job.tree + "/" + p); if (!r.ok) throw new Error(p); return r; };
    const map = await (await get("resources.json")).json();
    const xml = await (await get(map.xml)).text();
    const assets = new Map();
    for (const a of map.assets) assets.set(a.key, await (await get(a.path)).arrayBuffer());
    for (const s of map.strings ?? []) assets.set(s, await (await get(s)).arrayBuffer());
    const result = await renderWatchFace(document.querySelector("canvas"), {
      xml, assets, width: 520, height: 520, time: new Date(job.instant), timeZone: "UTC",
      is24Hour: false, locale: "en-US", animate: false, elapsedMs: 0, dataSources: job.sample,
    });
    result.stop();
  }
  draw().then(() => { window.cardReady = true; }, e => { window.cardError = String(e); });
</script>`;
}

const routes = {};
jobs.forEach((job, i) => { routes[`/__card/${i}`] = async () => ["text/html; charset=utf-8", card(job)]; });
const server = await serve(site, { routes });
const browser = await chromium.launch({ channel: "chromium" });
let failed = false;
for (const [i, job] of jobs.entries()) {
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  await page.goto(`${server.origin}/__card/${i}`);
  await page.waitForFunction(() => window.cardReady || window.cardError, null, { timeout: 60000 });
  const error = await page.evaluate(() => window.cardError);
  if (error) {
    console.error(`${job.path}: ${error}`);
    failed = true;
  } else {
    await page.screenshot({ path: join(site, job.path), clip: { x: 0, y: 0, width: 1200, height: 630 } });
  }
  await page.close();
}
await browser.close();
server.close();
process.exit(failed ? 1 : 0);
