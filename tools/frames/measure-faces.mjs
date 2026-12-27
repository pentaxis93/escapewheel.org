// Measures how soon a page's faces are drawn: for each face, the time from
// the page's start until its well is marked drawn (or failed), with the
// page's first paint, as the median of several loads in the pinned Chromium,
// each in a fresh context with nothing cached.
//
// Two profiles: `wide`, a 1280 px window with the network as it is; and
// `phone`, a 390 px phone at three device pixels a CSS pixel, its network
// slowed to a slow 4G's (150 ms a round trip, 1.6 Mbit/s down) and its
// processor to a quarter of the host's. Faces are named by their tree and
// by their place among the page's wells, first to last.
//
// Usage: node tools/frames/measure-faces.mjs <url> <wide|phone> [loads]

import { chromium } from "./chromium.mjs";

const [url, profile, loads = "3"] = process.argv.slice(2);
if (!url || !["wide", "phone"].includes(profile)) {
  console.error("usage: node tools/frames/measure-faces.mjs <url> <wide|phone> [loads]");
  process.exit(2);
}
const phone = profile === "phone";
const browser = await chromium.launch({ channel: "chromium" });
const runs = [];
for (let i = 0; i < +loads; i++) {
  const context = await browser.newContext({
    viewport: phone ? { width: 390, height: 844 } : { width: 1280, height: 900 },
    deviceScaleFactor: phone ? 3 : 1,
    isMobile: phone,
    hasTouch: phone,
  });
  await context.addInitScript(() => {
    window.__drawn = [];
    const marked = new WeakSet();
    new MutationObserver(() => {
      const wells = [...document.querySelectorAll(".well")];
      for (const well of document.querySelectorAll(".well[data-state]")) {
        if (marked.has(well)) continue;
        marked.add(well);
        window.__drawn.push({
          face: well.querySelector("canvas[data-face]")?.dataset.face ?? "?",
          state: well.dataset.state,
          at: Math.round(performance.now()),
          place: wells.indexOf(well) + 1,
        });
      }
    }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
  });
  const page = await context.newPage();
  if (phone) {
    const cdp = await context.newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: (1.6 * 1024 * 1024) / 8, uploadThroughput: (750 * 1024) / 8 });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
  }
  await page.goto(url, { waitUntil: "load", timeout: 180_000 });
  await page.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: 180_000 });
  runs.push({
    paint: await page.evaluate(() => Math.round(performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? -1)),
    drawn: await page.evaluate(() => window.__drawn),
  });
  await context.close();
}
await browser.close();

const median = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)];
const key = (d) => `${String(d.place).padStart(2)}. ${d.face}`;
console.log(`${url}, ${profile}, median of ${loads} loads, in ms; first paint ${median(runs.map((r) => r.paint))}`);
for (const name of [...new Set(runs[0].drawn.map(key))].sort()) {
  const at = runs.map((r) => r.drawn.find((d) => key(d) === name)?.at ?? NaN);
  const states = new Set(runs.flatMap((r) => r.drawn.filter((d) => key(d) === name).map((d) => d.state)));
  console.log(`  ${name.padEnd(36)} ${String(median(at)).padStart(6)}  ${[...states].join(", ")}  [${at.join(", ")}]`);
}
console.log(`  first face ${median(runs.map((r) => Math.min(...r.drawn.map((d) => d.at))))}, last face ${median(runs.map((r) => Math.max(...r.drawn.map((d) => d.at))))}`);
