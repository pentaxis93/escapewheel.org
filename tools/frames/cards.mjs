// Draws the site's social preview cards, 1200 × 630 px, into a rendered site.
// `site render` runs it; the preview never does. Every card is one design, in
// the site's dark theme: what matters stands whole inside the middle 630 px
// square, which is all that some apps show, and the wings beside it carry
// words that the square can lose, the site's name and "A horological grimoire"
// on the left.
//
// - The home card shows the Wheel: the latest faces, twelve at most, stand
//   evenly round the mark in entry order, clockwise from twelve o'clock, and
//   the right wing lists their numbers and names. A lone face stands alone,
//   with its minute track and no mark; with no face yet, the mark does.
// - An entry's card shows its face in a dial well with its minute track, its
//   number and name under it, and in the right wing its place in the Wheel.
//
// Each face is drawn from its code by the pinned wff_web at the job's
// instant, in UTC, with its sample data. The colors are the dark theme's
// tokens, read from the site's own stylesheet, and the type is the site's.
// Chromium's full build is used, since its headless shell refuses @font-face
// sources.
//
// Usage: node tools/frames/cards.mjs <rendered site> <jobs.json>
//   jobs: [{"kind": "home", "path": "card.png", "faces": [<face>, …]},
//          {"kind": "entry", "path": "entries/0-x/card.png", <face>…,
//           "place": ["The Hub", "The apex", "Banishing"]}]
//   face: "tree": "faces/x", "width": 426, "height": 426, "number": "№ 0",
//         "name": "…", "instant": "2026-11-26T10:09:15Z", "sample": {…}
//   The home job's faces are every entry's with a kept face, oldest first.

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
const markSvg = await readFile(join(site, "assets/mark.svg"), "utf8");
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

// The home card shows at most this many faces: the dial's twelve hour stations
// (geometry.hours in design/tokens.json).
const STATIONS = 12;

// The home card's ring: where k faces stand, evenly, clockwise from twelve
// o'clock, and how large each is. The ring and its bezels stay inside the
// middle 630 px square, with a gap between neighbors.
function ring(k) {
  if (k === 1) return { d: 340, R: 0 };
  const s = Math.sin(Math.PI / k);
  const r = Math.min(88, Math.floor((289 * s - 15) / (1 + s)));
  return { d: 2 * r, R: 289 - r };
}

function ticks() {
  let lines = "";
  for (let i = 0; i < 60; i++) {
    const a = (i / 60) * 2 * Math.PI, five = i % 5 === 0, r2 = five ? 95.5 : 97.4;
    lines += `<line x1="${(99 * Math.sin(a)).toFixed(2)}" y1="${(-99 * Math.cos(a)).toFixed(2)}" x2="${(r2 * Math.sin(a)).toFixed(2)}" y2="${(-r2 * Math.cos(a)).toFixed(2)}" stroke="currentColor" stroke-width="${five ? 0.8 : 0.45}"/>`;
  }
  return `<svg class="c-ticks" viewBox="-100 -100 200 200">${lines}</svg>`;
}

const sign = `<div class="c-sign"><p class="c-site">escapewheel.org</p><p class="c-what">A horological grimoire</p></div>`;

function home(job) {
  const faces = job.faces.slice(-STATIONS);
  const k = faces.length, { d, R } = ring(k);
  const dials = faces.map((f, i) => {
    const a = (i / k) * 2 * Math.PI;
    const x = 600 + R * Math.sin(a) - d / 2, y = 315 - R * Math.cos(a) - d / 2;
    return `<div class="c-dial" style="left:${x.toFixed(1)}px;top:${y.toFixed(1)}px;width:${d}px;height:${d}px">${k === 1 ? ticks() : ""}<canvas data-face="${i}" data-size="${d}"></canvas></div>`;
  }).join("");
  const hub = k === 0 ? 340 : Math.min(260, 2 * (R - d / 2) - 56);
  const mark = k !== 1 ? `<div class="c-hub" style="width:${hub}px;height:${hub}px;left:${600 - hub / 2}px;top:${315 - hub / 2}px">${markSvg}</div>` : "";
  const list = faces.map(f => `<li><span>${esc(f.number)}</span> ${esc(f.name)}</li>`).join("");
  return { faces, body: `<div class="c-home">${sign}${dials}${mark}<ol class="c-list">${list}</ol></div>` };
}

function entry(job) {
  const place = (job.place ?? []).map((p, i, all) => `<p${i === all.length - 1 ? ' class="c-working" data-fit="22"' : ""}>${esc(p)}</p>`).join("");
  return { faces: [job], body: `<div class="c-entry">${sign}
    <div class="c-dial">${ticks()}<canvas data-face="0" data-size="380"></canvas></div>
    <div class="c-title"><p class="c-number">${esc(job.number)}</p><p class="c-name" data-fit="36">${esc(job.name)}</p></div>
    <div class="c-place">${place}</div></div>` };
}

function card(job) {
  const { faces, body } = job.kind === "home" ? home(job) : entry(job);
  return `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/assets/site.css">
<style>
  /* Every color is a token of the dark theme, which the page is opened in. */
  html, body { margin: 0; padding: 0; width: 1200px; height: 630px; overflow: hidden; }
  body { background: var(--color-ground); color: var(--color-ink); }
  .c-home, .c-entry { position: relative; width: 1200px; height: 630px; }
  .c-dial { position: absolute; border-radius: 50%; background: var(--color-dial);
    box-shadow: 0 0 0 1px var(--color-bezel), 0 0 0 7px var(--color-raised), 0 0 0 8px var(--color-hairline); }
  .c-dial canvas { display: block; width: 100%; height: 100%; border-radius: 50%; }
  .c-dial .c-ticks { position: absolute; inset: -22px; color: var(--color-ink-quiet); }
  .c-hub { position: absolute; color: var(--color-ink); }
  /* The wings, outside the middle square: the site's sign on the left. */
  .c-sign { position: absolute; left: 56px; width: 224px; top: 50%; transform: translateY(-50%); }
  .c-sign p { margin: 0; }
  .c-site { font: 500 22px/1 "IBM Plex Mono"; letter-spacing: .06em; }
  .c-sign .c-what { font: 400 34px/1.15 "Source Serif 4"; margin-top: 18px; color: var(--color-ink-quiet); }
  .c-list { position: absolute; right: 56px; top: 50%; transform: translateY(-50%); width: 224px; margin: 0; padding: 0; list-style: none;
    font: 400 18px/1.9 "IBM Plex Mono"; color: var(--color-ink); text-align: right; white-space: nowrap; }
  .c-list li { overflow: hidden; text-overflow: ellipsis; }
  .c-list span { color: var(--color-ink-quiet); }
  .c-entry .c-sign, .c-entry .c-place { top: 236px; }
  .c-entry .c-dial { left: 410px; top: 46px; width: 380px; height: 380px; }
  .c-title { position: absolute; left: 310px; width: 580px; bottom: 40px; text-align: center; }
  .c-number { font: 500 24px/1 "IBM Plex Mono"; letter-spacing: .1em; margin: 0; color: var(--color-ink-quiet); }
  .c-name { font: 600 62px/1.1 "Source Serif 4"; margin: 10px 0 0; white-space: nowrap; text-wrap-style: balance; }
  .c-place { position: absolute; right: 56px; top: 50%; transform: translateY(-50%); width: 224px; text-align: right; }
  .c-place p { margin: 0; font: 500 16px/1.7 "IBM Plex Mono"; letter-spacing: .14em; text-transform: uppercase; color: var(--color-ink-quiet); }
  .c-place .c-working { font: 400 34px/1.15 "Source Serif 4"; letter-spacing: 0; text-transform: none; color: var(--color-ink); margin-top: 10px; white-space: nowrap; }
</style>
<body>${body}
<script type="module">
  import { renderWatchFace } from "/assets/wff_web.js";
  const faces = ${JSON.stringify(faces).replaceAll("<", "\\u003c")};
  async function face(canvas) {
    const job = faces[canvas.dataset.face], size = +canvas.dataset.size;
    canvas.width = canvas.height = size;
    const get = async p => { const r = await fetch("/" + job.tree + "/" + p); if (!r.ok) throw new Error(job.tree + "/" + p); return r; };
    const map = await (await get("resources.json")).json();
    const xml = await (await get(map.xml)).text();
    const assets = new Map();
    for (const a of map.assets) assets.set(a.key, await (await get(a.path)).arrayBuffer());
    for (const s of map.strings ?? []) assets.set(s, await (await get(s)).arrayBuffer());
    const result = await renderWatchFace(canvas, {
      xml, assets, width: size, height: size, time: new Date(job.instant), timeZone: "UTC",
      is24Hour: false, locale: "en-US", animate: false, elapsedMs: 0, dataSources: job.sample,
    });
    result.stop();
  }
  async function draw() {
    await Promise.all([...document.fonts].map(f => f.load()));
    // A name too long for its place is set smaller, and at its smallest broken
    // over lines, so no word crosses the middle square's edge.
    for (const el of document.querySelectorAll("[data-fit]")) {
      let size = parseFloat(getComputedStyle(el).fontSize);
      while (el.scrollWidth > el.clientWidth && size > el.dataset.fit) el.style.fontSize = --size + "px";
      if (el.scrollWidth > el.clientWidth) el.style.whiteSpace = "normal";
    }
    for (const canvas of document.querySelectorAll("canvas")) await face(canvas);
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
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1, colorScheme: "dark" });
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
