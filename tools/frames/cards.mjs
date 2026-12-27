// Draws the site's social preview cards, 1200 × 630 px, into a rendered site.
// `site render` runs it; the preview never does. Every card is one design, in
// the site's dark theme, held to the operator's guidelines for share cards:
// one focal point, a dial well with its minute track; under it a headline of
// 56 to 72 px and one line of 28 px; two weights of type; and a 2 px frame
// at the edge. The frame apart, everything drawn stands 60 px or more from
// every edge. The dial and the words under it stand whole inside the middle
// 630 px square, which is all that some apps show.
//
// - The home card's dial holds the mark, and no other sign is drawn. Its
//   headline is the job's hook, the home page's opening words, a sentence to
//   a line, and under it stands the site's name on one line.
// - An entry's card's dial holds its face, drawn from its code by the pinned
//   wff_web at the job's instant, in UTC, with its sample data. Its headline
//   is the face's name, and under it stands the job's sign, when it has one:
//   the name of the working's tradition or operation, set in capitals with
//   its transliteration's marks. No statement of intent is drawn. The site's
//   sign stands in the top left corner, outside the middle square: the small
//   mark at 96 px, large enough to be known when the card is shown 190 px
//   wide, over the site's name on two lines at 36 px.
//
// The colors are the dark theme's tokens, read from the site's own
// stylesheet, and the type is the site's. Chromium's full build is used,
// since its headless shell refuses @font-face sources.
//
// Usage: node tools/frames/cards.mjs <rendered site> <jobs.json>
//   jobs: [{"kind": "home", "path": "card.png", "hook": "…"},
//          {"kind": "entry", "path": "entries/x/card.png", "tree": "faces/x",
//           "name": "…", "sign": "Prāṇa vāyu",
//           "instant": "2026-11-26T10:09:15Z", "sample": {…}}]
//   An entry's sign may be absent. Other fields are ignored. Each card is
//   drawn at its job's path; `site render` then names it by its bytes, as
//   `card-<hash>.png` beside it, and the pages name that address.

import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "./chromium.mjs";
import { serve } from "./serve.mjs";

const [site, jobsFile] = process.argv.slice(2);
if (!site || !jobsFile) {
  console.error("usage: node tools/frames/cards.mjs <rendered site> <jobs.json>");
  process.exit(2);
}
const jobs = JSON.parse(await readFile(jobsFile, "utf8"));
const mark = await readFile(join(site, "assets/mark.svg"), "utf8");
const markSmall = await readFile(join(site, "assets/mark-small.svg"), "utf8");
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

// The dial's diameter, in px, on the home card and on an entry's; words too
// tall for their place make it smaller.
const DIALS = { home: 280, entry: 336 };

// The minute track round the dial, as the site's large dial well draws it.
function ticks() {
  let lines = "";
  for (let i = 0; i < 60; i++) {
    const a = (i / 60) * 2 * Math.PI, five = i % 5 === 0, r2 = five ? 95.5 : 97.4;
    lines += `<line x1="${(99 * Math.sin(a)).toFixed(2)}" y1="${(-99 * Math.cos(a)).toFixed(2)}" x2="${(r2 * Math.sin(a)).toFixed(2)}" y2="${(-r2 * Math.cos(a)).toFixed(2)}" stroke="currentColor" stroke-width="${five ? 0.8 : 0.45}"/>`;
  }
  return `<svg class="c-ticks" viewBox="-100 -100 200 200">${lines}</svg>`;
}

function card(job) {
  const home = job.kind === "home", DIAL = home ? DIALS.home : DIALS.entry;
  // The hook's sentences, each on a line of its own.
  const head = home
    ? (String(job.hook).match(/[^.!?]+[.!?]*\s*/g) ?? []).map(s => `<span>${esc(s.trim())}</span>`).join(" ")
    : esc(job.name);
  const under = home ? `<p class="c-site">escapewheel.org</p>`
    : job.sign ? `<p class="c-under" data-fit="28">${esc(job.sign)}</p>` : "";
  return `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/assets/site.css">
<style>
  /* Every color is a token of the dark theme, which the page is opened in. */
  html, body { margin: 0; padding: 0; width: 1200px; height: 630px; overflow: hidden; }
  body { background: var(--color-ground); color: var(--color-ink); }
  .c-card { position: relative; width: 1200px; height: 630px; box-shadow: inset 0 0 0 2px var(--color-hairline); }
  .c-dial { position: absolute; left: ${600 - DIAL / 2}px; top: 76px; width: ${DIAL}px; height: ${DIAL}px; border-radius: 50%; background: var(--color-dial);
    box-shadow: 0 0 0 1px var(--color-bezel), 0 0 0 7px var(--color-raised), 0 0 0 8px var(--color-hairline); }
  .c-dial canvas { display: block; width: 100%; height: 100%; border-radius: 50%; }
  .c-dial .c-mark { position: absolute; inset: 9%; color: var(--color-ink); }
  .c-ticks { position: absolute; inset: -16px; color: var(--color-ink-quiet); }
  /* The words, inside the middle square. */
  .c-words { position: absolute; left: 320px; width: 560px; top: ${76 + DIAL + 24}px; text-align: center; }
  .c-words p { margin: 0; white-space: nowrap; text-wrap-style: balance; }
  .c-head { font: 600 72px/1.1 "Source Serif 4"; }
  .c-home .c-head { font-size: 58px; line-height: 1.15; }
  .c-words .c-site { margin-top: 22px; font: 500 28px/1.3 "IBM Plex Mono"; letter-spacing: .04em; color: var(--color-ink); }
  .c-head span { display: block; }
  .c-words .c-under { margin-top: 12px; font: 500 28px/1.3 "IBM Plex Mono"; letter-spacing: .1em; text-transform: uppercase; color: var(--color-ink-quiet); }
  /* The site's sign, in an entry's corner, outside the middle square. */
  .c-sign { position: absolute; left: 60px; top: 60px; }
  /* The mark's drawing stands inset in its box: the negative margin brings
     the drawn wheel, not the empty box, to the 60 px margin. */
  .c-sign svg { display: block; width: 96px; height: 96px; margin: -1px 0 0 -3px; color: var(--color-ink); }
  .c-sign p { margin: 16px 0 0; font: 600 36px/1 "Source Serif 4"; color: var(--color-ink); }
  .c-sign span { display: block; }
</style>
<body><div class="c-card${home ? " c-home" : ""}">
  <div class="c-dial">${ticks()}${home ? `<div class="c-mark">${mark}</div>` : `<canvas></canvas>`}</div>
  <div class="c-words"><p class="c-head" data-fit="56">${head}</p>${under}</div>
  ${home ? "" : `<div class="c-sign">${markSmall}<p><span>escapewheel</span><span>.org</span></p></div>`}
</div>
<script type="module">
  import { renderWatchFace } from "/assets/wff_web.js";
  const job = ${JSON.stringify(job).replaceAll("<", "\\u003c")};
  async function face(canvas) {
    const size = canvas.parentElement.clientWidth;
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
    // Words too long for the middle square are set smaller, down to the
    // smallest size their kind may take, and then broken over lines.
    for (const el of document.querySelectorAll("[data-fit]")) {
      let size = parseFloat(getComputedStyle(el).fontSize);
      while (el.scrollWidth > el.clientWidth && size > el.dataset.fit) el.style.fontSize = --size + "px";
      if (el.scrollWidth > el.clientWidth) el.style.whiteSpace = "normal";
    }
    // Words taller than their place take the height from the dial, so they
    // keep the margin under them.
    const words = document.querySelector(".c-words"), dial = document.querySelector(".c-dial");
    const over = Math.min(${DIAL} - 160, Math.max(0, Math.ceil(words.offsetTop + words.offsetHeight - 570)));
    if (over) {
      const d = ${DIAL} - over;
      Object.assign(dial.style, { width: d + "px", height: d + "px", left: 600 - d / 2 + "px" });
      words.style.top = words.offsetTop - over + "px";
    }
    const canvas = document.querySelector("canvas");
    if (canvas) await face(canvas);
  }
  draw().then(() => { window.cardReady = true; }, e => { window.cardError = String(e); });
</script>`;
}

// The site's faces are optional: one that misses a page's first layout is never
// used on it. A card is drawn once, so its pages wait for their faces.
const sheet = (await readFile(join(site, "assets/site.css"), "utf8")).replaceAll("font-display: optional", "font-display: block");
const routes = { "/assets/site.css": () => ["text/css", sheet] };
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
