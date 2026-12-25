// The site's face module, site/face.js, tested in the pinned Chromium on
// three of wff_web's own fixtures (proof/test/): it draws; its canvas
// follows the dial's size; a face scrolled off-screen stops drawing; under
// reduced motion a face holds its instant; faces near the screen load before
// one far below, and a face's files load together; while one is still
// loading, a face already drawn steps once a second and takes no animation
// frame; a face in two wells is fetched once; a face as served draws
// as its kept face does; the control of a face's
// two forms names Active and Ambient, shows which is chosen, changes the
// form and redraws at once, under reduced motion too, answers the keyboard,
// and is hidden until the face is drawn; and a face that cannot be drawn
// leaves its well empty, with no caption. Then, in the site bin/check
// rendered to target/check-a, the search page (site/search.js) finds pages
// by their words from the site's own index without sending the words or
// moving the field; an entry's share action (site/share.js) opens the device's
// share sheet where there is one and otherwise copies the page's address
// locally and says so; a page's foot carries no count and asks for none;
// Statistics' requests carry no referrer or cookie and leave no stored
// state; Statistics sets its two totals side by side, the kinds, forms,
// newest day first, the five breakdowns, and pages including an address
// outside the list, with dates only in the days table; on the first day
// the five breakdowns stand empty; each file can fail on its own; without
// a script Statistics holds each page's row and links the counts' text; the
// Statistics script requests only the counts files on the site's own origin;
// the frame holds its places (the name and what
// the site is at a phone's width, the foot row's centre, the forms' keys
// under a finger, and the focused link past the head clear of the mark); the
// Wheel's figure reads at a phone's width, every label of it, and each
// domain on it is a link the keyboard reaches; a pass's ledger sets its three
// tracks in three columns on a wide screen, at 100% and at 150%, a row to
// each station in the Map's order, the apex sets its pair side by
// side, and each reads as one column on a phone, in the Map's order, each
// station's track shown once at its head's right; a ledger places a station
// by its track alone, whichever track a pass opens or closes on or leaves
// empty; every former address of an entry or a station leads to its page
// with the bookmark it was opened at; a song's page plays its
// audio
// (the host serves the audio; the test mounts the fixture); the type scale and the
// sizes of a small face and of the figure are the design's, wide and at a
// phone's width; a tag's comma stays on its tag's line, and a tag of two words stays whole, at a phone's width;
// the specimen shows the nine type sizes and the opening dial;
// the welcome offers the latest working, earlier songs, and ways in, and links no term; the
// Philosophy page's eight lines start at their block's left edge and do not
// overlap, wide and at a phone's width; every face's link on Approaches answers; a link to each section of
// an entry arrives at it, wide and at a phone's width, with script off and on,
// and no page holds a disclosure; no page scrolls sideways at a phone's
// width; and the Wheel's pages are proven whole: the home page, the map, a
// domain's page and an entry fit a phone's and a wide screen, in light and
// dark, entries reach their stations, the Stations index follows the Wheel's
// order, and the specimen shows the directory and the station's cell; and
// the offer page with an open checkout, in that made-up Wheel, fits a phone's
// and a wide screen, in light and dark, asks nothing of another origin, and
// its checkout link, which sends no referrer, is reached by the keyboard and
// left unvisited.
//
// Usage: node tools/frames/test-site.mjs

import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { serve } from "./serve.mjs";
import { testCourse } from "./test-course.mjs";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const siteAssets = JSON.parse(await readFile(join(root, "target/check-a/.site-assets.json"), "utf8"));
const stylesheet = `/${siteAssets["assets/site.css"]}`;
const well = (id, face, sw) => `<div class="well" id="${id}"><div class="dial" style="width:300px;aspect-ratio:1">
<canvas data-face="/faces/${face}/" data-width="450" data-height="450" data-sample="{}"></canvas></div>
${sw ? '<div class="forms" role="group" aria-label="Form" hidden><button type="button" data-form="active" aria-pressed="true">Active</button><button type="button" data-form="ambient" aria-pressed="false">Ambient</button></div>' : ""}</div>`;
const page = `<!doctype html><meta charset="utf-8"><body style="margin:0">
${well("clock", "12-analog-clock", false)}${well("ambient", "15-ambient-mode", true)}${well("missing", "no-such-face", false)}
<div style="height:3000px"></div><script type="module" src="/assets/face.js"></script>`;

// The entries a rendered site holds, by their addresses' last part. A former
// address holds a page that leads on, and is none of them.
const leadsOn = async dir => (await readFile(join(dir, "index.html"), "utf8")).includes('<meta http-equiv="refresh"');
const entryNames = async output => {
  const items = (await readdir(join(output, "entries"), { withFileTypes: true })).filter(item => item.isDirectory()).map(item => item.name).sort();
  const led = await Promise.all(items.map(name => leadsOn(join(output, "entries", name))));
  return items.filter((_, i) => !led[i]);
};

const server = await serve(root, {
  mounts: {
    "/faces/": join(root, "proof/test"),
    // The clock again at an address of its own: a second face that moves.
    "/faces/late-clock/": join(root, "proof/test/12-analog-clock"),
    "/assets/face.js": join(root, "site/face.js"),
    "/assets/wff_web.js": join(root, "vendor/wff_web/dist/index.js"),
  },
  routes: {
    "/test.html": async () => ["text/html; charset=utf-8", page],
    // A face far down the page comes first in its markup, then two near the
    // top: the near ones load first all the same.
    "/order.html": async () => ["text/html; charset=utf-8", `<!doctype html><meta charset="utf-8"><body style="margin:0">
<div style="position:absolute;top:6000px">${well("far", "07-shape-primitives", false)}</div>
${well("clock", "12-analog-clock", false)}${well("ambient", "15-ambient-mode", false)}
<div style="height:7000px"></div><script type="module" src="/assets/face.js"></script>`],
    // Two faces that move, one of which the test holds back.
    "/held.html": async () => ["text/html; charset=utf-8", `<!doctype html><meta charset="utf-8"><body style="margin:0">
${well("clock", "12-analog-clock", false)}${well("late", "late-clock", false)}<script type="module" src="/assets/face.js"></script>`],
    // One face in two wells, as the home page's door and a domain's page
    // draw the newest entry's.
    "/twice.html": async () => ["text/html; charset=utf-8", `<!doctype html><meta charset="utf-8"><body style="margin:0">
${well("clock", "12-analog-clock", false)}${well("again", "12-analog-clock", false)}<script type="module" src="/assets/face.js"></script>`],
  },
});

const browser = await chromium.launch();
// The rendered site is opened in Chromium's full build, as its cards are
// drawn: on Babbie, which has no system fonts, the headless shell cannot
// lay out a text field, and the search page has one.
const full = await chromium.launch({ channel: "chromium" });
let failed = 0;
// How long a page may take to reach the state a check reads: a bound for a
// page that never gets there, not a measure of the site's speed. A loaded
// host can take minutes, and the waits it bounds judge nothing by how long.
const SETTLE_MS = 180_000;
const check = (ok, what) => { console.log(`${ok ? "ok" : "FAIL"} ${what}`); if (!ok) failed++; };
// The entry that stands for any entry of its own face, with its dial, its
// forms and its face's page. It is named, since not every entry has them.
const OWN_FACE_ENTRY = "/entries/azimuth/";
// The Wheel's five zones as the directory sets them: the Hub's row, the
// Quarters' cells in source order, and each zone's link.
const directory = p => p.evaluate(() => {
  const box = e => { const r = e.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width }; };
  const hub = document.querySelector(".zones .zone-hub");
  return { hub: hub && box(hub), quarters: [...document.querySelectorAll(".zones .quarters > .zone")].map(box), links: [...document.querySelectorAll(".zones .zone-head a")].map(a => a.getAttribute("href")) };
});
// What the directory's zones measure at a wide screen: the Hub across the
// page above the Quarters, which stand two by two in the Wheel's order; and
// on a phone, all five in one column in that order.
const edge = (a, b) => Math.abs(a - b) < 1;
const hubAcross = z => !!z.hub && z.quarters.length === 4 && z.hub.width >= z.quarters[1].right - z.quarters[0].left - 1;
const twoByTwo = z => z.quarters.length === 4 && edge(z.quarters[0].left, z.quarters[2].left) && edge(z.quarters[1].left, z.quarters[3].left) && z.quarters[1].left > z.quarters[0].left + 1 && edge(z.quarters[0].top, z.quarters[1].top) && edge(z.quarters[2].top, z.quarters[3].top) && z.quarters[2].top > z.quarters[0].top + 1 && z.hub.bottom <= z.quarters[0].top + 1;
const oneColumnOf = z => z.quarters.length === 4 && [z.hub, ...z.quarters].every((c, i, all) => edge(c.left, all[0].left) && (i === 0 || c.top >= all[i - 1].bottom - 1));
const pixels = (p, id) => p.evaluate(i => document.querySelector(`#${i} canvas`).toDataURL(), id);
// Shown: present and not hidden. Babbie has no system fonts, so text with no
// web font has no width, and Playwright's isVisible would read it as hidden.
const shown = (p, sel) => p.evaluate(s => {
  const el = document.querySelector(s);
  return !!el && !el.hidden && getComputedStyle(el).display !== "none";
}, sel);

async function open(reducedMotion) {
  const p = await browser.newPage({ viewport: { width: 800, height: 900 }, reducedMotion });
  await p.goto(`${server.origin}/test.html`);
  await p.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: SETTLE_MS });
  return p;
}

{
  const p = await open("no-preference");
  const state = id => p.evaluate(i => document.getElementById(i).dataset.state, id);
  check(await state("clock") === "drawn" && await state("ambient") === "drawn", "faces draw");
  check(await state("missing") === "failed", "a face that cannot be drawn is marked failed");
  check(await p.evaluate(() => document.getElementById("missing").textContent.trim() === ""), "and its well stands empty, with no caption");
  const a = await pixels(p, "clock");
  await p.waitForTimeout(1500);
  check(a !== await pixels(p, "clock"), "a visible face moves on the clock");
  await p.evaluate(() => window.scrollTo(0, 2500));
  await p.waitForFunction(() => document.getElementById("clock").dataset.visible === "false");
  const b = await pixels(p, "clock");
  await p.waitForTimeout(1500);
  check(b === await pixels(p, "clock"), "a face off-screen stops drawing");
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.waitForFunction(() => document.getElementById("clock").dataset.visible === "true");
  await p.evaluate(() => { document.querySelector("#clock .dial").style.width = "200px"; });
  await p.waitForFunction(() => document.querySelector("#clock canvas").width === 200);
  check(true, "the canvas follows the dial's size");
  check(await shown(p, "#ambient .forms"), "the forms' control shows once the face is drawn");
  const pressed = () => p.evaluate(() => [...document.querySelectorAll("#ambient .forms button")].map(b => `${b.textContent}:${b.getAttribute("aria-pressed")}`).join(" "));
  check(await pressed() === "Active:true Ambient:false", "it names both forms, and a face starts active");
  const before = await pixels(p, "ambient");
  await p.click("#ambient .forms [data-form=ambient]");
  await p.waitForFunction(() => document.getElementById("ambient").dataset.ambient === "true");
  check(await pressed() === "Active:false Ambient:true", "choosing Ambient shows Ambient as chosen");
  await p.waitForTimeout(1500); // the face's own transition into ambient, 1 s
  const dimmed = await pixels(p, "ambient");
  check(before !== dimmed, "and redraws the face in its ambient form");
  // By the keyboard: the chosen form's neighbour takes the focus, and Enter chooses it.
  await p.focus("#ambient .forms [data-form=active]");
  await p.keyboard.press("Enter");
  await p.waitForFunction(() => document.getElementById("ambient").dataset.ambient === "false");
  check(await pressed() === "Active:true Ambient:false", "the keyboard chooses Active again");
  await p.waitForTimeout(1500);
  check(dimmed !== await pixels(p, "ambient"), "and the face returns to its active form");
  await p.close();
}
{
  const p = await open("reduce");
  const a = await pixels(p, "clock");
  await p.waitForTimeout(1500);
  check(a === await pixels(p, "clock"), "under reduced motion a face holds its instant");
  const before = await pixels(p, "ambient");
  await p.click("#ambient .forms [data-form=ambient]");
  await p.waitForFunction(() => document.getElementById("ambient").dataset.ambient === "true");
  check(before !== await pixels(p, "ambient"), "under reduced motion choosing a form still redraws at once");
  await p.close();
}
{
  const p = await browser.newPage({ viewport: { width: 800, height: 900 } });
  const asked = [];
  p.on("request", r => asked.push(new URL(r.url()).pathname));
  await p.goto(`${server.origin}/order.html`);
  await p.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: SETTLE_MS });
  const at = face => asked.indexOf(`/faces/${face}/resources.json`);
  check(at("12-analog-clock") >= 0 && at("15-ambient-mode") >= 0 && at("07-shape-primitives") > at("12-analog-clock") && at("07-shape-primitives") > at("15-ambient-mode"), "faces near the screen load before one far below, whatever the markup's order");
  check(await p.evaluate(() => document.getElementById("far").dataset.state) === "drawn", "and the far one is drawn too");
  await p.close();
}
{
  // While one face's files are held back, the one already drawn takes no
  // animation frame, and steps with the clock.
  const p = await browser.newPage({ viewport: { width: 800, height: 900 } });
  await p.addInitScript(() => {
    window.__frames = 0;
    const raf = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = f => { window.__frames++; return raf(f); };
  });
  let release;
  const held = new Promise(r => { release = r; });
  await p.route("**/faces/late-clock/resources.json", async route => { await held; await route.continue(); });
  await p.goto(`${server.origin}/held.html`);
  await p.waitForFunction(() => document.getElementById("clock").dataset.state === "drawn", null, { timeout: SETTLE_MS });
  const frames = () => p.evaluate(() => window.__frames);
  const a = await pixels(p, "clock");
  const before = await frames();
  await p.waitForTimeout(2500);
  check(await p.evaluate(() => document.documentElement.dataset.faces !== "settled") && await frames() === before, "while another face is loading, a drawn face takes no animation frame");
  check(a !== await pixels(p, "clock"), "and steps with the clock all the same");
  // The held face gives up its turn after a while, and the drawn one moves.
  const moved = await p.waitForFunction(n => window.__frames > n, before, { timeout: 25000, polling: 200 }).then(() => true, () => false);
  check(moved && await p.evaluate(() => document.documentElement.dataset.faces !== "settled"), "a face whose files stall holds the others still no longer than its turn");
  release();
  await p.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: SETTLE_MS });
  const late = await pixels(p, "late");
  await p.waitForTimeout(1500);
  check(await p.evaluate(() => document.getElementById("late").dataset.state) === "drawn" && late !== await pixels(p, "late"), "and the late face is drawn, and moves from the start");
  await p.close();
}
{
  const p = await browser.newPage({ viewport: { width: 800, height: 900 } });
  const asked = [];
  p.on("request", r => asked.push(new URL(r.url()).pathname));
  await p.goto(`${server.origin}/twice.html`);
  await p.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: SETTLE_MS });
  const state = id => p.evaluate(i => document.getElementById(i).dataset.state, id);
  check(await state("clock") === "drawn" && await state("again") === "drawn", "one face draws in two wells");
  check(asked.filter(path => path === "/faces/12-analog-clock/resources.json").length === 1 && asked.filter(path => path === "/faces/12-analog-clock/watchface.xml").length === 1, "and its files are fetched once");
  await p.close();
}
{
  const p = await browser.newPage({ javaScriptEnabled: false });
  await p.goto(`${server.origin}/test.html`);
  check(!(await shown(p, "#ambient .forms")), "without script the forms' control is hidden");
  check(await p.evaluate(() => document.getElementById("clock").textContent.trim() === ""), "without script the well stands empty, with no caption");
  await p.close();
}
{
  // A face as the rendered site serves it, its images recompressed and its
  // fonts cut to what its texts set, draws as its kept face does: every
  // served face, pixel for pixel, at fixed instants, on days that set every
  // weekday and both one and two digits. Each is drawn in a dial under the
  // site's stylesheet, as a reader's page draws it, since a canvas's text
  // takes the figures its page sets.
  const site = await serve(root, {
    mounts: {
      "/kept/": join(root, "faces"),
      "/served/": join(root, "target/check-a/faces"),
      // serve() applies mounts in order, so the exact file comes after the
      // prefix that would otherwise shadow it.
      "/assets/": join(root, "target/check-a/assets"),
      "/assets/wff_web.js": join(root, "vendor/wff_web/dist/index.js"),
    },
    routes: { "/draw.html": async () => ["text/html; charset=utf-8", `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="${stylesheet}"><body><div class="dial"></div>
<script type="module">
import { renderWatchFace } from "/assets/wff_web.js";
window.draw = async (tree, days) => {
  const get = async (u) => { const r = await fetch(u); if (!r.ok) throw new Error(u); return r; };
  const map = await (await get(tree + "resources.json")).json();
  const xml = await (await get(tree + map.xml)).text();
  const assets = new Map();
  for (const a of map.assets) assets.set(a.key, await (await get(tree + a.path)).arrayBuffer());
  for (const s of map.strings ?? []) assets.set(s, await (await get(tree + s)).arrayBuffer());
  const out = [];
  for (const day of days) {
    const canvas = document.createElement("canvas");
    document.querySelector(".dial").append(canvas);
    await renderWatchFace(canvas, { xml, assets, width: 300, height: 300, time: new Date(day), animate: false, dataSources: {} });
    await document.fonts.ready;
    out.push(canvas.toDataURL());
    canvas.remove();
  }
  return out;
};
window.ready = true;
</script>`] },
  });
  const days = ["2026-01-01", "2026-01-02", "2026-01-03", "2026-01-04", "2026-01-05", "2026-01-06", "2026-01-07", "2026-01-10", "2026-01-31"].map(d => `${d}T10:08:37`);
  const faces = (await readdir(join(root, "target/check-a/faces"))).sort();
  const drawn = async (tree) => {
    const p = await full.newPage({ viewport: { width: 400, height: 400 } });
    await p.goto(`${site.origin}/draw.html`);
    await p.waitForFunction(() => window.ready === true);
    const images = await p.evaluate(([t, d]) => window.draw(t, d), [tree, days]);
    await p.close();
    return images;
  };
  const differ = [];
  for (const face of faces) {
    const kept = await drawn(`/kept/${face}/face/`);
    const served = await drawn(`/served/${face}/`);
    if (kept.some((k, i) => k !== served[i])) differ.push(face);
  }
  check(faces.length > 0 && differ.length === 0, `each face as served draws as its kept face does (${faces.length} faces, ${days.length} days${differ.length ? `; differ: ${differ.join(", ")}` : ""})`);
  site.close();
}
{
  // A kept face's files, in the rendered site, are asked for together: each
  // is asked before the first of them has arrived. Every file its map names
  // is held unanswered until all of them are asked, so the verdict rests on
  // what the module asks and not on how soon a loaded host answers: a module
  // that waits for one file before it asks the next asks one, and no more.
  const site = await serve(join(root, "target/check-a"));
  const tree = "/faces/salt-and-void/";
  const map = JSON.parse(await readFile(join(root, "target/check-a", tree, "resources.json"), "utf8"));
  const files = new Set([map.xml, ...map.assets.map(a => a.path), ...(map.strings ?? [])].map(f => tree + f));
  const asked = new Set();
  let release;
  const answered = new Promise(r => { release = r; });
  const p = await full.newPage({ viewport: { width: 800, height: 900 } });
  await p.route(url => files.has(url.pathname), async route => {
    asked.add(new URL(route.request().url()).pathname);
    if (asked.size === files.size) release();
    await answered;
    await route.continue();
  });
  await p.goto(`${site.origin}/entries/salt-and-void/`);
  let bound;
  await Promise.race([answered, new Promise(r => { bound = setTimeout(r, SETTLE_MS); })]);
  clearTimeout(bound);
  const together = asked.size;
  release();
  await p.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: SETTLE_MS });
  check(files.size > 1 && together === files.size, `a face's files load together (${together} of ${files.size} asked before any was answered)`);
  await p.close();
  await site.close();
}
{
  // A face's own page, /faces/<face>/, in the rendered site: the dial fills
  // the window less the line, the Full screen key goes full-screen and hides
  // the line, the forms' control works inside the well, the screen is held
  // awake while the page is shown, and a browser with neither full-screen
  // nor a wake lock is left as it is, with no error.
  const site = await serve(join(root, "target/check-a"));
  const alone = `${site.origin}/faces/salt-and-void/`;
  const drawn = p => p.waitForFunction(() => document.querySelector(".well")?.dataset.state === "drawn", null, { timeout: SETTLE_MS });
  const near = (a, b) => Math.abs(a - b) <= 1;
  const dialWidth = p => p.evaluate(() => document.querySelector(".dial").getBoundingClientRect().width);
  const lineHeight = p => p.evaluate(() => { const l = document.querySelector(".alone-line"); const c = getComputedStyle(l); return l.getBoundingClientRect().height + parseFloat(c.marginTop) + parseFloat(c.marginBottom); });
  for (const [width, height] of [[1280, 800], [390, 844]]) {
    // The dial is the window less the line, whichever side is the least, and
    // the page does not scroll either way.
    const p = await full.newPage({ viewport: { width, height } });
    await p.goto(alone);
    await drawn(p);
    const [dial, line, scroll] = [await dialWidth(p), await lineHeight(p), await p.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.documentElement.scrollHeight - innerHeight])];
    check(near(dial, Math.min(width, height - line)), `at ${width} x ${height} the dial is the window less the line (${dial} of ${Math.min(width, height - line)})`);
    check(scroll[0] <= 0 && scroll[1] <= 0, `at ${width} x ${height} the face's page does not scroll (${scroll})`);
    await p.close();
  }
  {
    // The key, and the full-screen it asks for.
    const p = await full.newPage({ viewport: { width: 1280, height: 800 } });
    await p.goto(alone);
    await drawn(p);
    const key = await shown(p, ".alone-line .full");
    check(key, "the Full screen key is shown where the browser offers full-screen");
    // Without the key there is nothing to press: the steps after it are failed,
    // not waited for.
    const within = wait => wait.then(() => true, () => false);
    if (key) await p.click(".alone-line .full");
    check(key && await within(p.waitForFunction(() => document.fullscreenElement === document.documentElement, null, { timeout: 5000 })), "a press puts the page's root in full-screen");
    check(key && await within(p.waitForFunction(() => getComputedStyle(document.querySelector(".alone-line")).display === "none", null, { timeout: 5000 })) && !await shown(p, ".alone-line"), "in full-screen the line is not shown");
    const [dial, inner] = [await dialWidth(p), await p.evaluate(() => [innerWidth, innerHeight])];
    check(key && near(dial, Math.min(...inner)), `in full-screen the dial is the window's least side (${dial} of ${Math.min(...inner)})`);
    if (key) await p.evaluate(() => document.exitFullscreen());
    check(key && await within(p.waitForFunction(() => !document.fullscreenElement, null, { timeout: 5000 })) && await shown(p, ".alone-line"), "leaving full-screen brings the line back");
    await p.close();
  }
  {
    // The forms' control, inside the well, once drawn.
    const p = await full.newPage({ viewport: { width: 1280, height: 800 } });
    await p.goto(alone);
    await drawn(p);
    const control = await p.evaluate(() => { const forms = document.querySelector(".well .forms"); return !!forms && !forms.hidden && getComputedStyle(forms).display !== "none"; });
    check(control, "once drawn, the forms' control is shown inside the well");
    await p.click(".well .forms button:has-text('Ambient')");
    const pressed = await p.evaluate(() => [...document.querySelectorAll(".well .forms button")].map(b => [b.textContent.trim(), b.getAttribute("aria-pressed")]));
    check(JSON.stringify(pressed) === JSON.stringify([["Active", "false"], ["Ambient", "true"]]), `a press on Ambient chooses it (${JSON.stringify(pressed)})`);
    await p.close();
  }
  {
    // The screen is held while the page is shown, and asked for again each
    // time it is shown again.
    const context = await full.newContext({ viewport: { width: 1280, height: 800 } });
    await context.addInitScript(() => {
      window.__holds = [];
      Object.defineProperty(navigator, "wakeLock", { configurable: true, value: { request: async kind => { window.__holds.push(kind); return { release: async () => {} }; } } });
    });
    const p = await context.newPage();
    await p.goto(alone);
    await drawn(p);
    const holds = () => p.evaluate(() => window.__holds.length);
    check(await holds() === 1 && await p.evaluate(() => window.__holds[0]) === "screen", `the page asks for the screen's hold once on load (${await holds()})`);
    const visibility = state => p.evaluate(v => { Object.defineProperty(document, "visibilityState", { configurable: true, get: () => v }); document.dispatchEvent(new Event("visibilitychange")); }, state);
    await visibility("hidden");
    check(await holds() === 1, "hidden, it asks for nothing more");
    await visibility("visible");
    await p.waitForFunction(() => window.__holds.length === 2, null, { timeout: 5000 }).catch(() => {});
    check(await holds() === 2, "shown again, it asks once more");
    await context.close();
  }
  {
    // A browser with neither is left as it is.
    const context = await full.newContext({ viewport: { width: 1280, height: 800 } });
    await context.addInitScript(() => {
      Object.defineProperty(document, "fullscreenEnabled", { configurable: true, value: false });
      delete Navigator.prototype.wakeLock;
      delete navigator.wakeLock;
    });
    const p = await context.newPage();
    const errors = [];
    p.on("pageerror", e => errors.push(String(e)));
    await p.goto(alone);
    await drawn(p);
    check(!await shown(p, ".alone-line .full"), "with no full-screen the key stays hidden");
    check(errors.length === 0, `with neither full-screen nor a wake lock the page throws nothing (${errors})`);
    await context.close();
  }
  await site.close();
}
{
  // The search page, in the rendered site.
  const site = await serve(join(root, "target/check-a"));
  const p = await full.newPage({ viewport: { width: 390, height: 844 } });
  await p.goto(`${site.origin}/search/`);
  await p.waitForFunction(() => document.documentElement.dataset.search === "ready", null, { timeout: SETTLE_MS });
  const top = () => p.evaluate(() => document.getElementById("q").getBoundingClientRect().top);
  const found = () => p.evaluate(() => [...document.querySelectorAll(".search-results li a")].map(a => a.getAttribute("href")));
  const status = () => p.evaluate(() => document.querySelector(".search-status").textContent);
  const settle = q => p.waitForFunction(v => document.documentElement.dataset.searched === v, q);
  const before = await top();
  check((await found()).length === 0 && await status() === "", "with nothing asked, nothing is listed");
  await p.fill("#q", "Banishing");
  await settle("Banishing");
  check((await found()).includes("/entries/salt-and-void/"), "a word finds the entry that holds it, whatever its case");
  check(await top() === before, "the field stays where it is when the results arrive");
  check(/^\d+ found$/.test(await status()), `the status counts what was found (${await status()})`);
  check(await p.evaluate(() => [...document.querySelectorAll(".search-results mark")].some(m => m.textContent.toLowerCase() === "banishing")), "the word is marked where it was found");
  // An entry's tags: a search for a condition lands first on the face that
  // meets it, and says which tag was found, under its facet's label.
  await p.fill("#q", "rumination");
  await settle("rumination");
  // A working that answers a face carries its tags, so either may stand
  // first.
  check((await found())[0]?.startsWith("/entries/") && (await found()).includes("/entries/salt-and-void/"), `a search for a condition lists an entry that meets it first (${await found()})`);
  check((await found()).every(href => !href.startsWith("/tags/")), "and no page of the tags, which the index leaves out");
  check(await p.evaluate(() => document.querySelector(".search-results li .found-tags")?.textContent) === "Condition: rumination", "the result names the tag found, under its facet's label");
  check(await p.evaluate(() => document.querySelector(".search-results li .found-tags mark")?.textContent) === "rumination", "and marks the word in it");
  check(await top() === before, "the field stays where it is when a tag is found");
  for (const asked of ["mental noise", "mental-noise", "Mental Noise"]) {
    await p.fill("#q", asked);
    await settle(asked);
    const hits = await found();
    check(hits[0]?.startsWith("/entries/") && hits.includes("/entries/salt-and-void/"), `a tag of two words is found as "${asked}"`);
    check(await p.evaluate(() => document.querySelector(".search-results li .found-tags")?.textContent) === "Condition: mental noise", `and "${asked}" names the tag as it is shown`);
  }
  await p.fill("#q", "sunnata");
  await settle("sunnata");
  check((await found()).includes("/wheel/hub/"), "a word typed plainly finds its transliteration");
  const searchRequests = [];
  p.on("request", request => searchRequests.push(request));
  await p.fill("#q", "banishing qqzzxx");
  await settle("banishing qqzzxx");
  check((await found()).length === 0 && (await status()) !== "", "every word asked must be there, and the status says when none is");
  check(new URL(p.url()).searchParams.get("q") === "banishing qqzzxx", "the address carries what was asked");
  check(searchRequests.every(request => !request.url().includes("qqzzxx") && !request.postData()?.includes("qqzzxx")), "the typed search stays in the browser");
  await p.goto(`${site.origin}/search/?q=vessel`);
  await settle("vessel");
  check((await found()).length > 0 && await p.inputValue("#q") === "vessel", "an address that asks is answered");
  await p.focus("#q");
  await p.keyboard.press("Tab");
  check(await p.evaluate(() => document.activeElement.closest(".search-results") !== null), "the keyboard goes from the field to the first result");
  await p.close();
  site.close();
}
{
  // An entry's share action, in the rendered site.
  const site = await serve(join(root, "target/check-a"));
  const entry = OWN_FACE_ENTRY;
  const address = `https://escapewheel.org${entry}`;
  const ready = p => p.waitForFunction(() => document.documentElement.dataset.share === "ready", null, { timeout: SETTLE_MS });
  const height = p => p.evaluate(() => document.querySelector(".share").getBoundingClientRect().height);
  {
    // A device with no share sheet, which can copy.
    const context = await full.newContext({ permissions: ["clipboard-read", "clipboard-write"] });
    await context.addInitScript(() => Object.defineProperty(Navigator.prototype, "share", { value: undefined, configurable: true }));
    const p = await context.newPage();
    await p.goto(`${site.origin}${entry}`);
    await ready(p);
    check(await shown(p, ".share button") && await p.textContent(".share button") === "Share this entry", "with no share sheet the action is named Share this entry");
    const tall = await height(p);
    await p.evaluate(() => { document.querySelector(".share button").hidden = true; });
    check(await height(p) === tall, "its line is as tall with the button hidden, so nothing moves when it shows");
    await p.evaluate(() => { document.querySelector(".share button").hidden = false; });
    await p.focus(".share button");
    const sent = [];
    p.on("request", request => {
      if (new URL(request.url()).origin !== site.origin) sent.push(request.url());
    });
    await p.keyboard.press("Enter");
    await p.waitForFunction(() => document.querySelector(".share [role=status]").textContent !== "");
    check(await p.textContent(".share [role=status]") === "Link copied", "it says the link was copied");
    check(await p.evaluate(() => navigator.clipboard.readText()) === address, "and what was copied is the page's canonical address");
    check(sent.length === 0, "copying the link contacts no share service");
    await context.close();
  }
  {
    // A device with a share sheet.
    const context = await full.newContext();
    await context.addInitScript(() => Object.defineProperty(Navigator.prototype, "share", { value: async data => { window.shared = data; }, configurable: true }));
    const p = await context.newPage();
    await p.goto(`${site.origin}${entry}`);
    await ready(p);
    check(await p.textContent(".share button") === "Share this entry", "with a share sheet the action is named Share this entry");
    await p.click(".share button");
    await p.waitForFunction(() => window.shared);
    const shared = await p.evaluate(() => window.shared);
    check(shared.url === address && shared.title === await p.title(), "and it hands the sheet the page's address and title");
    await context.close();
  }
  {
    const p = await full.newPage({ javaScriptEnabled: false });
    await p.goto(`${site.origin}${entry}`);
    check(!(await shown(p, ".share button")), "without script the share action is hidden");
    await p.close();
  }
  site.close();
}
{
  // The counts, as served by the host.
  const rendered = join(root, "target/check-a");
  const fixture = join(root, "tools/frames/fixtures/counts");
  const pages = JSON.parse(await readFile(join(fixture, "pages.json"), "utf8"));
  const counts = JSON.parse(await readFile(join(fixture, "site.json"), "utf8"));
  const entry = OWN_FACE_ENTRY;
  const mounts = Object.fromEntries(["pages.json", "site.json", "index.md"].map(file => [`/counts/${file}`, join(fixture, file)]));
  const settled = async (p, module, state) => {
    if (siteAssets[`assets/${module}.js`]) {
      await p.waitForFunction(key => document.documentElement.dataset[key], module, { timeout: SETTLE_MS });
    }
    return await p.evaluate(key => document.documentElement.dataset[key], module) === state;
  };
  const whole = p => p.evaluate(() =>
    !!document.querySelector(".frame-head") && !!document.querySelector("main h1") &&
    !!document.querySelector(".frame-foot .foot-line"));
  const table = (p, list) => p.locator(`[data-list="${list}"] tbody tr`).evaluateAll(rows =>
    rows.map(row => [...row.cells].map(cell => cell.textContent.trim())));
  const totals = p => p.locator(".statistics-total [data-count]").allTextContents();
  const breakdowns = ["names", "sources", "countries", "languages", "devices"];
  const fallback = p => shown(p, "[data-no-counts]");
  const textLink = ".statistics a[href='/counts/index.md']";
  const pagesUrl = "/counts/pages.json";
  const statisticsUrl = "/statistics/";
  const mounted = await serve(rendered, { mounts });

  const home = await full.newPage();
  await home.context().addCookies([{ name: "test", value: "kept", url: mounted.origin }]);
  const sent = [];
  home.on("request", request => {
    if (new URL(request.url()).pathname.startsWith("/counts/")) sent.push(request);
  });
  await home.goto(`${mounted.origin}/`);
  check(await home.locator("a.count").count() === 0 && await whole(home) && sent.length === 0,
    "a page of the site carries no count in its foot and asks for no counts");
  await home.goto(`${mounted.origin}${statisticsUrl}?from=the-test`);
  await settled(home, "statistics", "set");
  const headers = await Promise.all(sent.map(request => request.allHeaders()));
  check(sent.length === 2 && headers.every(h => !("referer" in h) && !("cookie" in h)),
    "the Statistics page's requests carry no referrer or cookie");
  check(await home.evaluate(async () => document.cookie === "test=kept" &&
    localStorage.length === 0 && sessionStorage.length === 0 && (await indexedDB.databases()).length === 0),
  "the Statistics page leaves the browser's cookie and storage as they were");
  const face = await home.locator(`[data-list="pages"] tr[data-addresses^="${entry} "]`)
    .evaluate(row => row.dataset.addresses.split(" ")[1]);
  // The counts kept under an entry's former address are its page's.
  const moved = await home.locator('[data-list="pages"] tr[data-former="/entries/9-unison/"]')
    .evaluate(row => [row.dataset.addresses.split(" ")[0], ...[...row.querySelectorAll("td[data-count]")].map(cell => cell.firstChild?.textContent.trim())]);
  check(moved.join() === "/entries/unison/,48,19" &&
    !(await table(home, "pages")).some(row => row[0] === "/entries/9-unison/"),
  `Statistics counts a former address with the page it leads to (${moved})`);
  await home.close();
  const rekeyed = structuredClone(pages);
  rekeyed.pages[entry] = rekeyed.pages["/entries/9-unison/"];
  rekeyed.pages[face] = rekeyed.pages["/faces/unison/"];
  if (entry !== "/entries/9-unison/") delete rekeyed.pages["/entries/9-unison/"];
  if (face !== "/faces/unison/") delete rekeyed.pages["/faces/unison/"];
  {
    // From the cutover on, a page has counts under both its addresses, and
    // its row holds their sum, an entry's or a station's.
    const both = structuredClone(pages);
    const counted = both.pages["/entries/9-unison/"];
    for (const address of ["/entries/unison/", "/wheel/stations/3/", "/wheel/stations/prana/"]) both.pages[address] = structuredClone(counted);
    const summed = await serve(rendered, {
      mounts,
      routes: { [pagesUrl]: () => ["application/json", JSON.stringify(both)] },
    });
    const p = await full.newPage();
    await p.goto(`${summed.origin}${statisticsUrl}`);
    await settled(p, "statistics", "set");
    const row = address => p.locator(`[data-list="pages"] tr[data-former="${address}"]`)
      .evaluate(row => [row.dataset.addresses.split(" ")[0], ...[...row.querySelectorAll("td[data-count]")].map(cell => cell.firstChild?.textContent.trim())].join());
    const [unison, prana] = [await row("/entries/9-unison/"), await row("/wheel/stations/3/")];
    const paths = (await table(p, "pages")).map(row => row[0]);
    check(unison === "/entries/unison/,78,31" && prana === "/wheel/stations/prana/,60,24" && !paths.includes("/entries/9-unison/") && !paths.includes("/wheel/stations/3/"),
      `Statistics sums the counts of a page's two addresses in its one row (${unison}; ${prana})`);
    await p.close();
    // The browser goes to a bookmark before the counts fill the tables, or
    // after. Either way the whole row it names is in view.
    for (const width of [1280, 390]) {
      const p = await full.newPage({ viewport: { width, height: 800 } });
      await p.route("**/counts/*.json", async route => {
        await new Promise(done => setTimeout(done, 500));
        await route.continue();
      });
      const found = () => p.evaluate(() => {
        const row = document.getElementById("page-entries-9-unison")?.closest("tr");
        const box = row?.getBoundingClientRect();
        return row ? [row.dataset.addresses.split(" ")[0], box.top >= 0 && box.bottom <= innerHeight, getComputedStyle(row).boxShadow !== "none"].join() : "none";
      });
      await p.goto(`${summed.origin}${statisticsUrl}#page-entries-9-unison`);
      await settled(p, "statistics", "set");
      const before = await found();
      await p.evaluate(() => { location.hash = ""; scrollTo(0, 0); location.hash = "page-entries-9-unison"; });
      const after = await found();
      check([before, after].every(row => row === "/entries/unison/,true,true"), `at ${width} px a bookmark to a page's old row in Statistics shows its row, marked, whether the counts come after it or before (${before}; ${after})`);
      await p.close();
    }
    summed.close();
  }
  const site = await serve(rendered, {
    mounts,
    routes: { [pagesUrl]: () => ["application/json", JSON.stringify(rekeyed)] },
  });

  const p = await full.newPage({ viewport: { width: 390, height: 844 } });
  // Chromium records the script's initiating URL even for a request off origin.
  const requests = [];
  const network = await p.context().newCDPSession(p);
  await network.send("Network.enable");
  network.on("Network.requestWillBeSent", event => {
    const frames = event.initiator.stack?.callFrames ?? [];
    if (frames.some(frame => frame.url === `${site.origin}/${siteAssets["assets/statistics.js"]}`)) {
      requests.push(["statistics", event.request.url]);
    }
  });
  await p.goto(site.origin + statisticsUrl);
  const set = await settled(p, "statistics", "set");
  await p.evaluate(() => document.fonts.ready.then(() => undefined));
  const width = await p.evaluate(() => {
    const root = document.documentElement;
    return { scroll: root.scrollWidth, viewport: root.clientWidth };
  });
  check(width.scroll <= width.viewport,
    `the populated Statistics page fits a phone's width (${width.scroll} of ${width.viewport} px)`);
  const title = await p.locator(".statistics h1").evaluate(h1 => {
    const style = getComputedStyle(h1);
    return style.fontSize === style.getPropertyValue("--type-title").trim() &&
      style.fontWeight === style.getPropertyValue("--font-weight-bold").trim();
  });
  check(title, "Statistics uses the shared page title's type");
  const metrics = await p.locator(".statistics-total [data-count]").evaluateAll(elements => elements.map(el =>
    [getComputedStyle(el).fontSize, el.getBoundingClientRect().top]));
  check(set && (await totals(p)).join() === "150,53" && metrics.length === 2 &&
    metrics[0][0] === metrics[1][0] && edge(metrics[0][1], metrics[1][1]),
  "Statistics shows both totals at one size and one top");
  check(JSON.stringify(await table(p, "kinds")) === JSON.stringify(counts.kinds.map(row => [row.kind, String(row.rotations)])),
    "Statistics shows every kind and its rotations");
  check(JSON.stringify(await table(p, "forms")) === JSON.stringify(counts.forms.map(row => [row.form, String(row.rotations), String(row.witnesses)])),
    "Statistics shows the two forms and their counts");
  check(JSON.stringify(await table(p, "days")) === JSON.stringify(counts.days.toReversed().map(row => [row.day, String(row.rotations), String(row.witnesses)])),
    "Statistics shows the days newest first");
  const dates = await p.evaluate(() => {
    const outsideDays = document.body.cloneNode(true);
    outsideDays.querySelector('[data-list="days"]').remove();
    return { outside: outsideDays.textContent, all: document.body.textContent };
  });
  check(!/\b\d{4}-\d{2}-\d{2}\b/.test(dates.outside) &&
    [counts.as_of, counts.since, counts.breakdowns.countries.since].every(time => !dates.all.includes(time)),
  "Statistics shows dates only in the days table, with no full times");
  const rowCounts = await p.locator('[data-list="pages"] tbody tr').evaluateAll(rows => Object.fromEntries(rows.map(row => [
    row.dataset.addresses?.split(" ")[0] ?? row.cells[0].textContent.trim(),
    [...row.querySelectorAll("td[data-count]")].map(cell => cell.firstChild?.textContent.trim()),
  ])));
  const examples = { "/": "90,30", [entry]: "48,19", "/gone/": "12,4" };
  check(Object.keys(examples).every(address => address in rowCounts) && Object.hasOwn(rowCounts, "/search/") &&
    Object.entries(rowCounts).every(([address, values]) => values.join() === (examples[address] ?? "0,0")),
  "Statistics fills each page row with the counts of its addresses");
  const entryRow = p.locator(`[data-list="pages"] tr[data-addresses^="${entry} "]`);
  const parts = await entryRow.locator(".statistics-part").allTextContents();
  check(["human 18", "agent 1", "crawler 28", "unknown 1", "twin 3", "twin 1", "face 18", "face 7"]
    .every(part => parts.includes(part)), "the entry's row gives its kinds, twin, and face parts");
  const last = p.locator('[data-list="pages"] tbody tr').last();
  check(await last.getAttribute("id") === "page-gone" && await last.locator("th").textContent() === "/gone/",
    "Statistics appends an address outside its list under its own fragment");
  check((await table(p, "names")).length === counts.breakdowns.names.length &&
    (await table(p, "sources")).map(row => row[0]).join() === "none,internal,search · Google,other" &&
    (await table(p, "countries")).map(row => row[0]).join() === "Not known,Germany" &&
    (await table(p, "languages")).map(row => row[0]).join() === "Not known,English" &&
    (await table(p, "devices")).map(row => row[0]).join() === "phone,tablet,desktop,other",
  "Statistics fills the five breakdowns with their names, kinds, or codes");
  check(JSON.stringify(requests.sort()) === JSON.stringify([
    ["statistics", site.origin + pagesUrl],
    ["statistics", site.origin + "/counts/site.json"],
  ]), "the Statistics module requests only its files on this origin");
  await p.close();

  const firstDay = await full.newPage();
  const fresh = structuredClone(counts);
  fresh.breakdowns.through = null;
  fresh.breakdowns.totals = { rotations: 0, witnesses: 0 };
  for (const list of ["names", "sources", "languages", "devices"]) fresh.breakdowns[list] = [];
  fresh.breakdowns.countries = { since: null, list: [] };
  await firstDay.route("**/counts/site.json", route => route.fulfill({ json: fresh }));
  await firstDay.goto(site.origin + statisticsUrl);
  const firstDaySet = await settled(firstDay, "statistics", "set");
  check(firstDaySet && (await totals(firstDay)).join() === "150,53" &&
    await firstDay.locator('[data-list="pages"] #page-home [data-count="witnesses"]').evaluate(cell => cell.firstChild.textContent.trim()) === "30" &&
    (await table(firstDay, "kinds")).length === counts.kinds.length &&
    (await table(firstDay, "forms")).length === counts.forms.length &&
    (await table(firstDay, "days")).length === counts.days.length &&
    (await firstDay.locator(".statistics section h2").allTextContents()).join() === "Visitors,Sources,Countries,Languages,Devices" &&
    (await Promise.all(breakdowns.map(list => table(firstDay, list)))).every(rows => rows.length === 0) &&
    !await fallback(firstDay) && await whole(firstDay),
  "on the first day the five breakdowns stand empty while the rest of the counts are shown");
  await firstDay.close();

  const invalidPages = structuredClone(rekeyed);
  invalidPages.pages[face].witnesses = null;
  const invalidTwinCounts = structuredClone(rekeyed);
  invalidTwinCounts.pages[face].twin.rotations = -1;
  const invalidKinds = structuredClone(rekeyed);
  invalidKinds.pages["/"].kinds = [10];
  const invalidList = structuredClone(counts);
  invalidList.breakdowns.names = "";
  const invalidLabel = structuredClone(counts);
  delete invalidLabel.breakdowns.sources[0].kind;
  for (const [file, invalid, reason] of [
    ["site", { contract: 2 }, "another contract"],
    ["pages", { contract: 2 }, "another contract"],
    ["pages", invalidPages, "a null count"],
    ["pages", invalidTwinCounts, "a negative count that would cancel another count"],
    ["pages", invalidKinds, "an array for a page's kinds"],
    ["site", invalidList, "a string where it needs a list"],
    ["site", invalidLabel, "an incomplete row label"],
  ]) {
    const partial = await full.newPage();
    await partial.route(`**/counts/${file}.json`, route => route.fulfill({ json: invalid }));
    await partial.goto(site.origin + statisticsUrl);
    const none = await settled(partial, "statistics", "none");
    const homeCount = await partial.locator('#page-home [data-count="witnesses"]').evaluate(cell => cell.firstChild?.textContent.trim() ?? "");
    check(none && await fallback(partial) && await shown(partial, textLink) &&
      (await totals(partial)).join() === (file === "site" ? "," : "150,53") &&
      homeCount === (file === "pages" ? "" : "30"),
    `Statistics keeps the available counts and the text link when ${file}.json has ${reason}`);
    await partial.close();
  }

  const historical = structuredClone(rekeyed);
  historical.pages["/home/"] = historical.pages["/gone/"];
  const collision = await full.newPage();
  await collision.route(`**${pagesUrl}`, route => route.fulfill({ json: historical }));
  await collision.goto(site.origin + statisticsUrl);
  check(await settled(collision, "statistics", "set") &&
    await collision.locator("#page-home").count() === 1 &&
    await collision.locator('[data-list="pages"] tr[data-addresses="/home/"] th').textContent() === "/home/",
  "Statistics includes an older address without duplicating the home fragment");
  await collision.close();

  const coursePages = JSON.parse(await readFile(join(root, "tools/frames/fixtures/course-counts/pages.json"), "utf8"));
  const extended = structuredClone(rekeyed);
  Object.assign(extended.pages, coursePages.pages);
  extended.pages["/course/lessons/01/"] = coursePages.pages["/course/lessons/1/"];
  const courseRows = await full.newPage();
  await courseRows.route(site.origin + statisticsUrl, async route => {
    const response = await route.fetch();
    const html = (await response.text())
      .replace('<article class="statistics"', '<article class="statistics" data-course-origin="https://course.example.org"')
      .replace(/(<table data-list="pages">[\s\S]*?<tbody>)/, '$1<tr id="page-course-lessons-2" data-addresses="/course/lessons/2/"><th scope="row"><a href="https://course.example.org/course/lessons/2/">Lesson 2</a></th><td data-count="rotations"></td><td data-count="witnesses"></td></tr>');
    await route.fulfill({ contentType: "text/html; charset=utf-8", body: html });
  });
  await courseRows.route(`**${pagesUrl}`, route => route.fulfill({ json: extended }));
  await courseRows.goto(site.origin + statisticsUrl);
  const oldLesson = courseRows.locator("#page-course-lessons-1");
  const unusedLesson = courseRows.locator("#page-course-lessons-2");
  check(await settled(courseRows, "statistics", "set") &&
    await oldLesson.locator("a").getAttribute("href") === "https://course.example.org/course/lessons/1/" &&
    (await oldLesson.locator('[data-count="witnesses"]').textContent()).startsWith("3") &&
    (await unusedLesson.locator('[data-count="witnesses"]').textContent()).startsWith("0") &&
    await courseRows.locator("#page-course-lessons-01").count() === 0 &&
    (await totals(courseRows)).join() === "150,53",
  "Statistics preserves public totals, fills unused course rows, and links historical canonical lessons to the course origin");
  await courseRows.close();

  const plain = await full.newPage({ javaScriptEnabled: false });
  await plain.goto(site.origin + statisticsUrl + "#page-home");
  const linkedText = await plain.request.get(site.origin + "/counts/index.md");
  check(await plain.locator("#page-home").count() === 1 && await shown(plain, textLink) &&
    linkedText.ok() && linkedText.headers()["content-type"] === "text/markdown; charset=utf-8",
  "without scripts Statistics holds each page's row and links the counts' Markdown");
  await plain.close();
  site.close();
  mounted.close();
}
{
  // The frame, in the rendered site.
  const site = await serve(join(root, "target/check-a"));
  const entry = OWN_FACE_ENTRY;
  const near = (a, b) => Math.abs(a - b) < 1;
  const box = (p, sel) => p.evaluate(s => { const r = document.querySelector(s).getBoundingClientRect(); return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, height: r.height }; }, sel);
  const settled = p => p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
  {
    // A phone, under a finger.
    const context = await full.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
    const p = await context.newPage();
    await p.goto(`${site.origin}/`);
    await p.evaluate(() => document.fonts.ready);
    const [mark, name, what, nav] = [await box(p, ".frame-head svg"), await box(p, ".frame-head .site"), await box(p, ".frame-head .what"), await box(p, ".frame-head nav")];
    check(name.left >= mark.right && name.top < mark.bottom && name.bottom > mark.top, "at a phone's width the site's name stands beside the mark");
    const lines = await p.evaluate(() => { const what = document.querySelector(".frame-head .what"); const r = document.createRange(); r.selectNodeContents(what); return { rects: [...r.getClientRects()].filter(x => x.width > 0).length, leading: parseFloat(getComputedStyle(what).lineHeight) / parseFloat(getComputedStyle(what).fontSize), sep: getComputedStyle(document.querySelector(".frame-head .sep")).display }; });
    check(what.left === name.left && what.bottom <= nav.top && lines.rects === 1 && lines.sep === "none", `what the site is stands whole on a line of its own under the name (${lines.rects} line)`);
    check(lines.leading >= 1.4, `with its leading (${lines.leading})`);
    await p.goto(`${site.origin}${entry}`);
    await settled(p);
    check(await p.evaluate(() => matchMedia("(pointer: coarse)").matches), "the phone's pointer is coarse");
    const keys = await p.evaluate(() => [...document.querySelectorAll(".forms button")].map(b => b.getBoundingClientRect().height));
    check(keys.length === 2 && keys.every(h => h >= 40), `under a finger the forms' keys are 40 px tall (${keys})`);
    await context.close();
  }
  {
    // A desk, by the keyboard.
    const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
    await p.goto(`${site.origin}${entry}`);
    await settled(p);
    await p.evaluate(() => document.fonts.ready);
    const { keys, label } = await p.evaluate(() => ({
      keys: [...document.querySelectorAll(".forms button")].map(b => b.getBoundingClientRect().height),
      label: parseFloat(getComputedStyle(document.querySelector(".forms button")).fontSize),
    }));
    check(keys.length === 2 && keys.every(h => Math.abs(h - label * 2.5) <= 0.5), `under a fine pointer the forms' keys are 2.5 times their label tall (${keys} for a ${label} px label)`);
    for (const path of ["/", entry]) {
      await p.goto(`${site.origin}${path}`);
      await settled(p);
      await p.keyboard.press("Tab");
      check(await p.evaluate(() => document.activeElement.classList.contains("skip")), `${path}: the keyboard's first stop is the link past the head`);
      const [skip, mark] = [await box(p, ".skip"), await box(p, ".frame-head svg")];
      check(skip.bottom <= mark.top || skip.right <= mark.left, `${path}: focused, it stands clear of the mark (${skip.bottom} above ${mark.top})`);
    }
    // The foot row: the place at the row's centre, whatever stands beside it.
    const rows = [entry, "/method/"];
    // Domain and station pages have a path at their foot; the two indexes,
    // Stations and the Thread, have none.
    const wheel = join(root, "target/check-a/wheel");
    for (const item of await readdir(wheel, { withFileTypes: true })) {
      if (item.isDirectory() && !["stations", "thread"].includes(item.name) && existsSync(join(wheel, item.name, "index.html"))) {
        rows.push(`/wheel/${item.name}/`);
      }
    }
    await p.goto(`${site.origin}/wheel/stations/`);
    const stations = await p.locator("main ol.stations > li > a").evaluateAll(links => links.map(a => a.getAttribute("href")));
    const numbers = await p.locator("main ol.stations > li > a").evaluateAll(links => links.map(a => Number(a.textContent.match(/^№ (\d+) /)?.[1])));
    // A folder named by a number is a station's former address.
    const stationDir = join(wheel, "stations");
    const stationPages = (await readdir(stationDir, { withFileTypes: true }))
      .filter(item => item.isDirectory() && !/^\d+$/.test(item.name) && existsSync(join(stationDir, item.name, "index.html")))
      .map(item => `/wheel/stations/${item.name}/`)
      .sort();
    check(stations.length > 0 && [...stations].sort().join() === stationPages.join(),
      "the Stations index lists every station page, and once");
    check(numbers.every((number, i) => i === 0 || number > numbers[i - 1]), `the Stations index follows the Map's numbers (${numbers})`);
    // Each working of the Thread, with its station and its day, is one line.
    await p.goto(`${site.origin}/wheel/thread/`);
    await settled(p);
    const thread = await p.locator("main ol.stations > li").evaluateAll(rows => rows.map(row => {
      const parts = [...row.querySelectorAll("a, time")].map(e => e.getBoundingClientRect());
      return { parts: parts.length, line: parts.every(box => box.top < parts[0].bottom && box.bottom > parts[0].top) };
    }));
    check(thread.length > 0 && thread.every(row => row.parts === 3 && row.line), `the Thread sets each working on one line with its station and its day (${thread.filter(row => !row.line).length} of ${thread.length} broken)`);
    for (const i of new Set([0, Math.floor(stations.length / 2), stations.length - 1])) {
      if (!stations[i]) continue;
      const path = stations[i];
      rows.push(path);
      await p.goto(`${site.origin}${path}`);
      const links = await p.locator(".path-nav a").evaluateAll(links => Object.fromEntries(links.map(a => [a.rel, a.getAttribute("href")])));
      check(links.prev === stations[i - 1] && links.next === stations[i + 1] && links.up === "/wheel/stations/", `${path}: the path follows the sequence and leads up to Stations`);
    }
    for (const path of rows) {
      await p.goto(`${site.origin}${path}`);
      await settled(p);
      await p.evaluate(() => document.fonts.ready);
      const off = await p.evaluate(() => {
        const row = document.querySelector(".path-nav").getBoundingClientRect();
        const up = document.querySelector(".path-nav [rel=up]").getBoundingClientRect();
        return Math.abs((up.left + up.right) / 2 - (row.left + row.right) / 2);
      });
      check(off <= 1, `${path}: the foot row's place stands at its centre (${off} px off)`);
    }
    await p.close();
  }
  {
    // On a phone the navigation's four words hold one row, and no page
    // scrolls sideways.
    const stands = ["/", entry, "/glossary/", "/install/", "/wheel/stations/", "/wheel/stations/banishing/", "/statistics/"];
    for (const [width, height] of [[360, 740], [390, 844]]) {
      const p = await full.newPage({ viewport: { width, height } });
      for (const path of stands) {
        await p.goto(`${site.origin}${path}`);
        await settled(p);
        await p.evaluate(() => document.fonts.ready);
        const row = await p.evaluate(() => ({
          links: [...document.querySelectorAll(".frame-head nav a")].map(a => {
            const box = a.getBoundingClientRect();
            const style = getComputedStyle(a);
            const height = box.height - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
            return { top: box.top, lines: height / parseFloat(style.lineHeight) };
          }),
          scroll: document.documentElement.scrollWidth,
          inner: innerWidth,
        }));
        check(row.links.length === 4 && row.links.every(link => link.top === row.links[0].top), `${path} at ${width} px: the navigation's four links share one row (${row.links.map(link => link.top)})`);
        check(row.links.every(link => link.lines <= 1.5), `${path} at ${width} px: each navigation label fits on one line (${row.links.map(link => link.lines)})`);
        check(row.scroll <= row.inner, `${path} at ${width} px: the page does not scroll sideways (${row.scroll} in ${row.inner})`);
      }
      await p.close();
    }
  }
  {
    // The frame is 1280 px at most, and centered.
    const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
    await p.goto(`${site.origin}/`);
    await settled(p);
    const wide = await p.evaluate(() => document.querySelector(".frame").getBoundingClientRect().width);
    check(wide === 1232, `at 1280 px the frame is the window less the body's margins, 1232 (${wide})`);
    await p.setViewportSize({ width: 1600, height: 900 });
    const frame = await p.evaluate(() => { const r = document.querySelector(".frame").getBoundingClientRect(); return { width: r.width, left: r.left, right: innerWidth - r.right }; });
    check(frame.width === 1280 && Math.abs(frame.left - frame.right) <= 1, `at 1600 px the frame is 1280 and centered (${frame.width}, ${frame.left} and ${frame.right} to the sides)`);
    await p.close();
  }
  {
    // An entry stands its face beside its text from 1025 px and stacks below,
    // where the text column beside the face would fall under 45 characters.
    const unison = "/entries/unison/";
    const p = await full.newPage({ viewport: { width: 1025, height: 900 } });
    await p.goto(`${site.origin}${unison}`);
    await settled(p);
    const [face, body] = [await box(p, ".entry-face"), await box(p, ".entry-body")];
    check(face.right <= body.left, `at 1025 px the face stands beside the text (face to ${face.right}, text from ${body.left})`);
    await p.setViewportSize({ width: 1024, height: 900 });
    const [face2, body2] = [await box(p, ".entry-face"), await box(p, ".entry-body")];
    check(body2.top >= face2.bottom, `at 1024 px the text stands below the face (face to ${face2.bottom}, text from ${body2.top})`);
    await p.close();
  }
  for (const entry of ["/entries/unison/", "/entries/perfusion/"]) {
    // A tag stays whole, and its comma stays on its line: on a phone a row of
    // tags wraps, and a line must not open on a separator, nor break a tag
    // of two words in two.
    const name = entry.includes("unison") ? "Unison" : "Perfusion";
    const p = await full.newPage({ viewport: { width: 390, height: 844 } });
    await p.goto(`${site.origin}${entry}`);
    await settled(p);
    await p.evaluate(() => document.fonts.ready);
    const commas = await p.evaluate(() => [...document.querySelectorAll(".tags dd")].flatMap(dd => [...dd.childNodes].flatMap((node, i, all) => {
      const before = all[i - 1];
      if (node.nodeType !== Node.TEXT_NODE || !node.textContent.startsWith(",") || !before || before.nodeName !== "A") return [];
      const [comma, tag] = [document.createRange(), document.createRange()];
      comma.setStart(node, 0);
      comma.setEnd(node, 1);
      tag.selectNodeContents(before);
      const rects = [...tag.getClientRects()].filter(r => r.width > 0);
      return [{ tag: before.textContent, comma: comma.getBoundingClientRect().top, tagTop: rects[rects.length - 1].top }];
    })));
    check(commas.length > 0, `${name}'s tag rows hold commas to read (${commas.length})`);
    const strays = commas.filter(c => Math.abs(c.comma - c.tagTop) > 1);
    check(strays.length === 0, `at 390 px no comma of ${name}'s tags opens a line (${strays.map(c => `after ${c.tag}`).join("; ") || "all"})`);
    const tags = await p.evaluate(() => [...document.querySelectorAll(".tags dd a")].map(a => {
      const range = document.createRange();
      range.selectNodeContents(a);
      return { tag: a.textContent, lines: new Set([...range.getClientRects()].filter(r => r.width > 0).map(r => Math.round(r.top))).size };
    }));
    check(tags.length > 0 && tags.some(t => t.tag.includes(" ")), `${name}'s tag rows hold a tag of two words to read (${tags.length} tags)`);
    const broken = tags.filter(t => t.lines !== 1);
    check(broken.length === 0, `at 390 px no tag of ${name}'s breaks inside itself (${broken.map(t => t.tag).join("; ") || "all"})`);
    await p.close();
  }
  {
    // The welcome precedes the dial, beside it on a wide screen and above it on a phone.
    // The Wheel's page holds a small face for each face with no station
    // alone; a station's faces stand on its domain's page.
    const dials = p => p.evaluate(() => [...document.querySelectorAll(".apart .dial")].map(d => d.getBoundingClientRect().width));
    const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
    await p.goto(`${site.origin}/`);
    await settled(p);
    await p.waitForFunction(() => document.querySelector(".door .well")?.dataset.state === "drawn", null, { timeout: SETTLE_MS });
    const [dial, copy] = [await box(p, ".door .dial"), await box(p, ".door-copy")];
    check(near(dial.height, p.viewportSize().height * 0.36) && near(dial.right - dial.left, dial.height), "the opening dial takes 36% of the screen height, measured " + dial.height);
    check(copy.right <= dial.left && copy.bottom >= dial.top && copy.top < dial.bottom, "the welcome stands to the left of the dial");
    check(await p.evaluate(() => document.querySelector(".door .dial .ticks") === null), "the door's face, once drawn, has no minute track");
    // Its small faces stand on the Wheel's own page.
    await p.goto(`${site.origin}/wheel/`);
    await settled(p);
    const wide = await dials(p);
    check(wide.length > 0 && wide.every(w => w === 112), `at 1280 px every small face on the Wheel's page is 112 wide (${[...new Set(wide)]})`);
    await p.close();
    const phone = await full.newPage({ viewport: { width: 390, height: 844 } });
    await phone.goto(`${site.origin}/`);
    await settled(phone);
    await phone.waitForFunction(() => document.querySelector(".door .well")?.dataset.state === "drawn", null, { timeout: SETTLE_MS });
    const [dial2, copy2] = [await box(phone, ".door .dial"), await box(phone, ".door-copy")];
    check(Math.abs(dial2.height - 390 * 0.76) < 1, "the opening dial takes 76% of a 390 px phone's width");
    check(copy2.bottom <= dial2.top, "on a phone the welcome stands above the dial");
    await phone.goto(`${site.origin}/wheel/`);
    await settled(phone);
    const narrow = await dials(phone);
    check(narrow.length > 0 && narrow.every(w => w === 88), `at 390 px every small face on the Wheel's page is 88 wide (${[...new Set(narrow)]})`);
    await phone.close();
  }
  {
    // The Five Domains figure is geometry.figure wide.
    const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
    await p.goto(`${site.origin}/wheel/`);
    await settled(p);
    const figure = await box(p, ".wheel-figure .dial-figure");
    check(figure.right - figure.left === 560, `at 1280 px the Five Domains figure is 560 wide (${figure.right - figure.left})`);
    // The directory under it: the Hub across the page, the Quarters in two
    // columns of two rows, in the Wheel's order, every zone's link leading
    // to its page.
    const zones = await directory(p);
    check(hubAcross(zones), `at 1280 px the Hub stands across the directory, above the Quarters (${JSON.stringify(zones.hub)})`);
    check(twoByTwo(zones), `at 1280 px the four Quarters stand two by two, in order (${zones.quarters.map(q => `${q.left.toFixed(0)},${q.top.toFixed(0)}`).join(" ")})`);
    check(zones.links.join() === ["/wheel/hub/", "/wheel/east/", "/wheel/south/", "/wheel/west/", "/wheel/north/"].join(), `the directory's five links lead to the five domains, in the Wheel's order (${zones.links})`);
    const reached = await p.evaluate(async links => Promise.all(links.map(async href => (await fetch(href)).status)), zones.links);
    check(reached.every(status => status === 200), `every zone link reaches its page (${reached})`);
    await p.close();
  }
  site.close();
}
{
  // The Wheel's figure and a pass's ledger, in the rendered site.
  const site = await serve(join(root, "target/check-a"));
  // What a ledger's stations measure: each one's track, its place, where its
  // name begins, and its face where it has one; and whether the ledger is the
  // apex's.
  const TRACKS = ["clearing", "charging", "third-force"];
  const turns = p => p.evaluate(tracks => [...document.querySelectorAll(".ledger")].map(ledger => [...ledger.querySelectorAll(".turn")].map(turn => {
    const [box, name, face] = [turn.getBoundingClientRect(), turn.querySelector(".name").getBoundingClientRect(), turn.querySelector(".face-link")?.getBoundingClientRect()];
    return { apex: ledger.classList.contains("ledger--dyad"), track: tracks.find(track => turn.classList.contains(track)), top: box.top, left: box.left, right: box.right, bottom: box.bottom, name: name.left, nameTop: name.top, face: face && { left: face.left, right: face.right, bottom: face.bottom, width: face.width } };
  })).filter(found => found.length > 0), TRACKS);
  const near = (a, b) => Math.abs(a - b) < 1;
  // A wide ledger. Each track is one column, in the tracks' order from the
  // left, every station of it on one left edge.
  const columns = found => {
    const held = TRACKS.map(track => found.filter(t => t.track === track)).filter(column => column.length > 0);
    return held.every((column, i) => column.every(t => near(t.left, column[0].left)) && (i === 0 || held[i - 1].every(t => t.right <= column[0].left + 1)));
  };
  // A phone's ledger is one column in the Map's order: every station on one
  // left edge, each below the one before it.
  const oneColumn = found => found.length > 0 && found.every((t, i) => near(t.left, found[0].left) && (i === 0 || t.top > found[i - 1].top));
  // What a ledger shows of each station's track: its name is written once, by
  // `.track-of`, at the right of the station's head, and appears nowhere else
  // in the station's text; and which of the ledger's own heads, one to a
  // track, are shown. A station whose track is left open stands across the
  // columns, and holds neither name nor mark.
  const tracks = p => p.evaluate(() => [...document.querySelectorAll(".ledger")].map(ledger => {
    const heads = [...ledger.querySelectorAll(".track-head")].map(h => { const r = h.getBoundingClientRect(); return { text: h.textContent.trim().replace(/\s+/g, " "), marked: !!h.querySelector(".track-mark"), left: r.left, top: r.top, shown: r.height > 4 }; });
    const turns = [...ledger.querySelectorAll(".turn")].map(turn => {
      const own = turn.querySelectorAll(".track-of");
      const shown = [...own].filter(o => { const r = o.getBoundingClientRect(); return r.width > 4 && r.height > 4 && getComputedStyle(o).visibility === "visible"; });
      const head = turn.querySelector(".station-head").getBoundingClientRect();
      const tag = own[0]?.getBoundingClientRect();
      const mark = turn.querySelector(":scope > .track-mark")?.getBoundingClientRect();
      // textContent, not innerText: the tag's uppercase is a style, and
      // innerText would read it as "CLEARING" and never match the heading.
      const text = turn.textContent.replace(/\s+/g, " ");
      return {
        open: turn.classList.contains("across"), bare: own.length === 0 && !turn.querySelector(".track-mark") && !heads.some(h => text.includes(h.text)),
        count: own.length, shown: shown.length, marked: !!mark && mark.width > 4 && mark.right <= head.left,
        right: !!tag && tag.right > head.left + head.width / 2 && tag.right <= head.right + 1,
        twice: heads.some(h => text.split(h.text).length > 2),
        quiet: shown.length > 0 && getComputedStyle(shown[0]).textTransform === "uppercase" && parseFloat(getComputedStyle(shown[0]).fontSize) < parseFloat(getComputedStyle(turn.querySelector(".name")).fontSize) + 1,
      };
    });
    return { apex: ledger.classList.contains("ledger--dyad"), heads, turns };
  }));
  const headed = l => l.heads.map(h => h.text).join() === (l.apex ? "Clearing,Charging" : "Clearing,Charging,Third Force") && l.heads.every(h => h.marked);
  // Read down the page, a pass's stations come in the Map's order, each in a
  // row of its own; the apex's pair stands in one row, and what follows the
  // pair below it.
  const rows = found => found.every((t, i) => i === 0 || (t.apex && i === 1 ? near(t.top, found[0].top) : t.top >= found[i - 1].bottom - 1));
  let hub = "/wheel/";
  {
    // A phone.
    const p = await full.newPage({ viewport: { width: 390, height: 844 } });
    await p.goto(`${site.origin}/wheel/`);
    await p.evaluate(() => document.fonts.ready);
    const dial = await p.evaluate(() => {
      const svg = document.querySelector(".dial-figure");
      const box = svg.getBoundingClientRect();
      const scale = box.width / svg.viewBox.baseVal.width;
      const texts = [...svg.querySelectorAll("text")];
      const first = svg.querySelector("a");
      return {
        smallest: Math.min(...texts.map(t => parseFloat(getComputedStyle(t).fontSize) * scale)),
        // The labels that run past the figure's edge, and those that stand
        // on another, which cannot be read.
        outside: texts.filter(t => { const r = t.getBoundingClientRect(); return r.left < box.left || r.right > box.right || r.top < box.top || r.bottom > box.bottom; }).map(t => t.textContent),
        upon: texts.flatMap((t, i) => texts.slice(i + 1).filter(u => { const [a, b] = [t.getBoundingClientRect(), u.getBoundingClientRect()]; return !(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top); }).map(u => `${t.textContent} on ${u.textContent}`)),
        links: [...svg.querySelectorAll("a")].map(a => a.getAttribute("href")),
        parts: [...document.querySelectorAll(".zones .zone-head a")].map(a => a.getAttribute("href")),
        // Asked last, since the focus scrolls the page to the figure.
        focused: (first.focus(), document.activeElement === first),
      };
    });
    hub = dial.parts[0];
    check(dial.smallest >= 9.5, `at a phone's width the dial's smallest label is ${dial.smallest.toFixed(1)} px`);
    check(dial.outside.length === 0 && dial.upon.length === 0, `every label of the dial stands inside it, and clear of the others (${[...dial.outside, ...dial.upon].join("; ") || "all"})`);
    check(dial.links.length > 0 && dial.links.join() === dial.parts.join(), `each domain on the dial is a link to its page (${dial.links.length} of ${dial.parts.length})`);
    check(dial.focused, "and the keyboard reaches it");
    // The directory on a phone: the Hub, then the four Quarters, in one
    // column, one under another in the Wheel's order, each zone's link a
    // touch target as wide as its cell.
    const zones = await directory(p);
    const stacked = [zones.hub, ...zones.quarters];
    check(oneColumnOf(zones), `at 390 px the five zones stand in one column, in the Wheel's order (${stacked.map(z => `${z.left.toFixed(0)},${z.top.toFixed(0)}`).join(" ")})`);
    const reached = await p.evaluate(async links => Promise.all(links.map(async href => (await fetch(href)).status)), zones.links);
    check(zones.links.length === 5 && reached.every(status => status === 200), `at 390 px every zone link reaches its page (${reached})`);
    const sideways = await p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth);
    check(sideways, "at 390 px the Wheel's page fits the screen");
    // The Wheel's page sets no pass, station or ledger: each domain's page does.
    check(await p.evaluate(() => !document.querySelector(".ledger, .turn, .map-faces, .domains")), "the Wheel's page holds no ledger, station or grid of faces");
    await p.goto(`${site.origin}${hub}`);
    await p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
    await p.evaluate(() => document.fonts.ready);
    const ledgers = await turns(p);
    // A phone reads a pass as one column, in the Map's order.
    check(ledgers.length > 0 && ledgers.every(oneColumn), `at a phone's width every station of a pass stands in one column, in the Map's order (${ledgers.length} passes)`);
    const legend = await tracks(p);
    check(legend.length > 0 && legend.every(l => headed(l) && l.heads.every(h => !h.shown)), "at a phone's width a pass's columns are one, and their heads are not shown");
    const stations = legend.flatMap(l => l.turns);
    const tags = stations.filter(t => !t.open);
    check(tags.length > 0 && tags.every(t => t.count === 1 && t.shown === 1 && t.marked), `at a phone's width each station shows its track once, and its track's mark (${tags.length} stations)`);
    check(tags.every(t => t.right && t.quiet), "and it stands at the right of the station's head, in quiet uppercase mono");
    // As many as the Map leaves open, so that a track lost on the way is seen.
    const map = (await readFile(join(root, "site/wheel/0-hub.toml"), "utf8")).split("[[pass.station]]").slice(1);
    const open = map.filter(station => !/^track = /m.test(station)).length;
    check(stations.length === map.length && stations.length - tags.length === open && stations.every(t => !t.open || t.bare), `and the ${open} stations whose track the Map leaves open show no name of one, and no mark (${stations.length - tags.length})`);
    check(tags.every(t => !t.twice), "and no track's name appears twice in one station's text");
    // The measure can fail: a second copy of the name, outside the tag, is
    // found (transient, in the page alone).
    await p.evaluate(() => {
      const turn = document.querySelector(".ledger .turn");
      const tag = turn.querySelector(".track-of").textContent.trim();
      const copy = document.createElement("span");
      copy.className = "copy-probe";
      copy.textContent = tag;
      turn.querySelector(".station-head").after(copy);
    });
    const copied = (await tracks(p)).flatMap(l => l.turns);
    check(copied.filter(t => t.twice).length === 1, `and the measure finds a track written a second time (${copied.filter(t => t.twice).length} of ${copied.length} stations)`);
    await p.evaluate(() => document.querySelector(".copy-probe").remove());
    const faces = ledgers.flat().filter(t => t.face);
    check(faces.length > 0 && faces.every(t => t.face.left >= t.left - 1 && t.face.right <= t.right + 1 && t.face.width >= 72), `at a phone's width a working's face stands whole in its station (${faces.length} faces)`);
    // The narrowest phone: a word longer than its column breaks inside it.
    await p.setViewportSize({ width: 320, height: 844 });
    const cells = await p.evaluate(() => [...document.querySelectorAll(".turn, .track-head")].map(cell => {
      // A cell's own padding stands between its words and the rule.
      const box = cell.getBoundingClientRect();
      const style = getComputedStyle(cell);
      const [left, right] = [box.left + parseFloat(style.paddingLeft), box.right - parseFloat(style.paddingRight)];
      const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
      const out = [];
      for (let n = walker.nextNode(); n; n = walker.nextNode()) {
        // A track's tag that is not shown (clipped to a pixel) holds no word to place.
        const tag = n.parentElement.closest(".track-of");
        if (!n.textContent.trim() || (tag && tag.getBoundingClientRect().width < 4)) continue;
        const range = document.createRange();
        range.selectNodeContents(n);
        if ([...range.getClientRects()].some(r => r.right > right + 0.5 || r.left < left - 0.5)) out.push(n.textContent.trim().split(/\s+/)[0]);
      }
      return out;
    }));
    const over = cells.flat();
    check(cells.length > 0 && over.length === 0, `at 320 px every word of a pass stands inside its column (${over.join(", ") || `${cells.length} cells`})`);
    await p.close();
  }
  for (const [width, scale, zoom] of [[1440, 1, "100%"], [960, 1.5, "150%"]]) {
    // A wide screen, and the same screen zoomed.
    const context = await full.newContext({ viewport: { width, height: 900 }, deviceScaleFactor: scale });
    const p = await context.newPage();
    await p.goto(`${site.origin}${hub}`);
    await p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
    await p.evaluate(() => document.fonts.ready);
    const ledgers = await turns(p);
    check(ledgers.length > 0 && ledgers.every(columns), `wide at ${zoom}: each track of a pass is one column (${ledgers.length} passes)`);
    check(ledgers.every(rows), `wide at ${zoom}: read down, a pass's stations stand in the Map's order, each in a row of its own, and the apex's pair in one`);
    const legend = await tracks(p);
    check(legend.filter(l => l.apex).length <= 1 && legend.every(l => headed(l) && l.heads.every((h, i) => h.shown && near(h.top, l.heads[0].top) && (i === 0 || h.left > l.heads[i - 1].left))), `wide at ${zoom}: the apex has two columns while it has no third force and every other pass three, each under its track's mark and name, a column with no station too`);
    check(legend.flatMap(l => l.turns).every(t => t.open ? t.bare : t.count === 1 && t.shown === 0), `wide at ${zoom}: a station's track is told by its column, and its tag is kept for a screen reader alone, and one left open has none`);
    await context.close();
  }
  for (const [width, height] of [[1280, 900], [390, 844]]) {
    // The directory and a pass's ledgers keep their layout in both themes: a
    // theme's rules must not collapse the Quarters at a wide screen, nor leave
    // a phone's ledger in two columns.
    for (const colorScheme of ["light", "dark"]) {
      const context = await full.newContext({ viewport: { width, height }, colorScheme });
      const p = await context.newPage();
      const where = `at ${width} px, in ${colorScheme}`;
      await p.goto(`${site.origin}/wheel/`);
      await p.evaluate(() => document.fonts.ready);
      const zones = await directory(p);
      if (width === 1280) {
        check(hubAcross(zones) && twoByTwo(zones), `${where}, the Hub stands across the directory over the four Quarters, two by two in the Wheel's order (${zones.quarters.map(q => `${q.left.toFixed(0)},${q.top.toFixed(0)}`).join(" ")})`);
      } else {
        check(oneColumnOf(zones), `${where}, the five zones stand in one column, in the Wheel's order`);
      }
      await p.goto(`${site.origin}${hub}`);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
      await p.evaluate(() => document.fonts.ready);
      const ledgers = await turns(p);
      if (width === 1280) {
        check(ledgers.length > 0 && ledgers.every(columns) && ledgers.every(rows), `${where}, each track of a pass is one column, and its stations stand in order, a row to each (${ledgers.length} passes)`);
      } else {
        check(ledgers.length > 0 && ledgers.every(oneColumn), `${where}, every station of a pass stands in one column, in the Map's order (${ledgers.length} passes)`);
      }
      await context.close();
    }
  }
  {
    // A ledger places a station by its track alone, in a row of its own: a
    // pass that opens on its third track and closes on two clearings, and one
    // that leaves a track empty.
    const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
    for (const [order, expected] of [
      [["third-force", "charging", "clearing", "third-force", "clearing", "clearing"], "0:3 1:2 2:1 3:3 4:1 5:1"],
      [["charging", "clearing", "charging"], "0:2 1:1 2:2"],
    ]) {
      await p.setContent(`<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="${site.origin}${stylesheet}"><body><div class="ledger ledger--triad">${TRACKS.map(track => `<h3 class="track-head ${track}">${track}</h3>`).join("")}<ol class="turns">${order.map((track, i) => `<li class="turn ${track}"><span class="track-mark ${track}"></span><div class="what"><span class="name">Station ${i}</span></div></li>`).join("")}</ol></div>`, { waitUntil: "load" });
      const [found] = await turns(p);
      const heads = await p.evaluate(() => [...document.querySelectorAll(".track-head")].map(h => h.getBoundingClientRect().left));
      const row = i => found.filter((t, j) => j < i && t.bottom <= found[i].top + 1).length;
      const column = t => heads.findIndex(left => Math.abs(left - t.left) <= 1) + 1;
      const placed = found.map((t, i) => `${row(i)}:${column(t)}`).join(" ");
      check(placed === expected, `a pass of ${order.join(", ")} sets each in its own row, under its track's head (${placed})`);
    }
    await p.close();
  }
  site.close();
}
{
  // A chord, in the made-up Wheel with chords bin/check rendered to
  // target/check-chord (tools/test/chord/): a station's faces stand
  // together, of one size and in casting order, wherever the station
  // stands; a station of one face stands where it would without them; a
  // face's page shows its chord after its face, its own face unlinked and
  // fetched once; and the dial's mark for a chord stands clear of the rest.
  // And a station with no track, whose row runs across a ledger's columns.
  const site = await serve(join(root, "target/check-chord"));
  const settle = p => p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: 60000 });
  // Each chord's wells on a page, as boxes, in the order of their links.
  const chords = p => p.evaluate(() => [...document.querySelectorAll(".chord .station-faces, .chord-faces")].map(row => [...row.querySelectorAll(".well")].map(w => { const r = w.getBoundingClientRect(); return { left: r.left, top: r.top, width: r.width }; })));
  const even = row => row.every(w => Math.abs(w.width - row[0].width) < 1);
  const ordered = row => row.every((w, i) => i === 0 || w.top > row[i - 1].top + 1 || (Math.abs(w.top - row[i - 1].top) < 1 && w.left > row[i - 1].left));
  // Faces side by side in a row stand a gap apart and no more, so that a
  // wide row does not spread them across its width.
  const together = row => row.every((w, i) => i === 0 || Math.abs(w.top - row[i - 1].top) >= 1 || w.left - (row[i - 1].left + row[i - 1].width) <= 24);
  const sideways = p => p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth);
  // The dials of every station's faces on a page, and the design's small
  // face, as the page sets it at this width.
  const dials = p => p.evaluate(() => {
    const probe = Object.assign(document.createElement("div"), { style: "position:absolute;width:var(--geometry-face-small)" });
    document.body.append(probe);
    const small = probe.getBoundingClientRect().width;
    probe.remove();
    return { small, sizes: [...document.querySelectorAll(".station-faces .dial")].map(d => d.getBoundingClientRect().width) };
  });
  for (const colorScheme of ["light", "dark"]) {
    const context = await full.newContext({ viewport: { width: 1280, height: 900 }, colorScheme });
    const p = await context.newPage();
    await p.goto(`${site.origin}/wheel/hub/`);
    await settle(p);
    const rows = await chords(p);
    check(rows.length === 2 && rows.every(even) && rows.every(ordered) && rows[0].every(w => Math.abs(w.top - rows[0][0].top) < 1), `wide, in ${colorScheme}, a station's faces are of one size and in casting order, and the apex's chord stands in one row (${rows.map(r => r.length).join(", ")})`);
    check(rows.every(together), `wide, in ${colorScheme}, a station's faces stand together, a gap apart (${rows.map(r => r.map(w => w.left.toFixed(0)).join("/")).join(", ")})`);
    const single = await p.evaluate(() => {
      const one = document.querySelector("#prana .well").getBoundingClientRect().width;
      const turn = document.querySelector("#calcination .station-faces .well").getBoundingClientRect().width;
      return { one, turn };
    });
    check(Math.abs(single.one - single.turn) < 1, `wide, in ${colorScheme}, a chord's face is the size of a station's one face (${single.turn.toFixed(0)} and ${single.one.toFixed(0)} px)`);
    // A chord's dials are the design's small face, as a station's one face is.
    const wideDials = await dials(p);
    check(wideDials.sizes.length > 0 && wideDials.small > 0 && wideDials.sizes.every(w => Math.abs(w - wideDials.small) < 1), `wide, in ${colorScheme}, every dial of a station is the design's small face (${wideDials.small} px; ${[...new Set(wideDials.sizes)]})`);
    // Each track's station heads begin on one line.
    const lined = await p.evaluate(() => [...document.querySelectorAll(".ledger")].map(ledger => ["clearing", "charging", "third-force"].map(track => [...ledger.querySelectorAll(`.turn.${track} .station-head`)].map(n => n.getBoundingClientRect().left))));
    check(lined.length > 0 && lined.every(ledger => ledger.every(col => col.every(left => Math.abs(left - col[0]) < 1))), `wide, in ${colorScheme}, the station heads of each column of a ledger with chords begin on one line`);
    await context.close();
  }
  for (const colorScheme of ["light", "dark"]) {
    // On a phone, in each theme, a chord's faces keep one size in casting
    // order, and the chord of two stands in one row.
    const context = await full.newContext({ viewport: { width: 390, height: 844 }, colorScheme });
    const p = await context.newPage();
    await p.goto(`${site.origin}/wheel/hub/`);
    await settle(p);
    const rows = await chords(p);
    check(rows.length > 0 && rows.every(even) && rows.every(ordered), `at 390 px, in ${colorScheme}, a chord's faces keep one size, in casting order (${rows.map(r => r.map(w => w.width.toFixed(0)).join("/")).join(", ")})`);
    const [apex] = rows;
    check(apex.length === 2 && Math.abs(apex[0].top - apex[1].top) < 1, `at 390 px, in ${colorScheme}, a chord of two stands in one row (tops ${apex.map(w => w.top.toFixed(0))})`);
    await context.close();
  }
  for (const width of [390, 320]) {
    const p = await full.newPage({ viewport: { width, height: 844 } });
    for (const path of ["/wheel/hub/", "/", "/wheel/", "/entries/meniscus/", "/entries/panthera/", "/install/"]) {
      await p.goto(`${site.origin}${path}`);
      await settle(p);
      check(await sideways(p), `at ${width} px ${path} fits the screen`);
      if (width === 320) check(await p.evaluate(() => [...document.querySelectorAll(".chord .station-faces, .chord-faces")].every(row => row.getBoundingClientRect().right <= document.documentElement.clientWidth + 0.5)), `at ${width} px every chord on ${path} stands inside the screen`);
      if (path === "/wheel/" && width === 390) {
        // The Wheel's page holds no chord: its faces with no station stand
        // alone, and a station's faces stand on its domain's page.
        check(await p.evaluate(() => !document.querySelector(".chord, .faces, .turn")), "at 390 px the Wheel's page holds no chord of faces");
      }
      if (path === "/wheel/hub/") {
        const rows = await chords(p);
        check(rows.length > 0 && rows.every(even) && rows.every(ordered), `at ${width} px a chord's faces keep one size, in casting order (${rows.map(r => r.map(w => w.width.toFixed(0)).join("/")).join(", ")})`);
        const narrow = await dials(p);
        check(narrow.sizes.length > 0 && narrow.small > 0 && narrow.sizes.every(w => Math.abs(w - narrow.small) < 1), `at ${width} px every dial of a station is the design's small face (${narrow.small} px; ${[...new Set(narrow.sizes)]})`);
        if (width === 390) {
          const [apex] = rows;
          check(apex.length === 2 && Math.abs(apex[0].top - apex[1].top) < 1, `at a phone's width a chord of two stands in one row (tops ${apex.map(w => w.top.toFixed(0))}, lefts ${apex.map(w => w.left.toFixed(0))})`);
        }
      }
    }
    await p.close();
  }
  for (const width of [1280, 390, 320]) {
    // A station with no track: its row runs across the columns that stand,
    // three in its own pass, and two in the apex, where a copy of it is set
    // after the pair. Its name stands where a clearing station's does, no
    // mark or tag tells a track, and no rule between the columns shows in it.
    const p = await full.newPage({ viewport: { width, height: 900 } });
    await p.goto(`${site.origin}/wheel/hub/`);
    await settle(p);
    const across = await p.evaluate(() => {
      const own = document.querySelector("#fermentation");
      const copy = own.cloneNode(true);
      copy.id = "copy";
      document.querySelector(".ledger--dyad .turns").append(copy);
      return [own, copy].map(turn => {
        const list = turn.parentElement.getBoundingClientRect();
        const [box, name] = [turn.getBoundingClientRect(), turn.querySelector(".name").getBoundingClientRect()];
        const clearing = turn.parentElement.querySelector(".turn.clearing .name").getBoundingClientRect();
        const before = [...turn.parentElement.children].filter(t => t !== turn).map(t => t.getBoundingClientRect().bottom);
        return {
          wide: Math.abs(box.left - list.left) < 1 && Math.abs(box.right - list.right) < 1,
          under: before.every(bottom => box.top >= bottom - 1),
          lined: Math.abs(name.left - clearing.left) < 1,
          silent: !turn.querySelector(".track-mark, .track-of") && !/Clearing|Charging|Third Force/.test(turn.textContent),
          covered: getComputedStyle(turn).backgroundColor === getComputedStyle(document.body).backgroundColor,
        };
      });
    });
    check(across.length === 2 && across.every(a => Object.values(a).every(Boolean)), `at ${width} px a station with no track takes a row across the columns, under the pair in the apex, and says nothing of a track (${across.map(a => Object.entries(a).filter(([, ok]) => !ok).map(([k]) => k).join("+") || "ok").join(", ")})`);
    check(await sideways(p), `at ${width} px a ledger with a station of no track fits the screen`);
    // The apex as it may grow: its pair in the other order, and two more
    // stations of the same two tracks after them.
    await p.evaluate(() => {
      document.querySelector("#copy").remove();
      const list = document.querySelector(".ledger--dyad .turns");
      const [clearing, charging] = list.children;
      for (const own of [clearing, charging]) {
        const copy = own.cloneNode(true);
        copy.removeAttribute("id");
        list.append(copy);
      }
      list.prepend(charging);
    });
    const grown = await p.evaluate(() => [...document.querySelectorAll(".ledger--dyad .turn")].map(turn => {
      const { left, right, top, bottom } = turn.getBoundingClientRect();
      return { track: turn.classList.contains("charging") ? "charging" : "clearing", left, right, top, bottom };
    }));
    const [first, second, ...later] = grown;
    const under = [second, ...later].every((t, i) => t.top >= grown[i].bottom - 1);
    const paired = Math.abs(first.top - second.top) < 1 && later.every((t, i) => t.top >= Math.max(...grown.slice(0, i + 2).map(before => before.bottom)) - 1);
    const [clearings, chargings] = ["clearing", "charging"].map(track => grown.filter(t => t.track === track));
    const columned = clearings.every(c => Math.abs(c.left - clearings[0].left) < 1 && chargings.every(t => Math.abs(t.left - chargings[0].left) < 1 && c.right <= t.left + 1));
    check(grown.length === 4 && (width > 720 ? paired && columned : under), `at ${width} px a grown apex sets its pair, in either order, ${width > 720 ? "side by side" : "one under the other"}, and each later station below (${grown.map(t => `${t.track} ${t.left.toFixed(0)},${t.top.toFixed(0)}`).join(" ")})`);
    await p.close();
  }
  for (const width of [1280, 390]) {
    const p = await full.newPage({ viewport: { width, height: 900 } });
    let asked = 0;
    p.on("request", r => { if (r.url().endsWith("/faces/meniscus/watchface.xml")) asked += 1; });
    await p.goto(`${site.origin}/entries/meniscus/`);
    await settle(p);
    const found = await p.evaluate(() => {
      const nav = document.querySelector("nav.chord");
      const large = document.querySelector(".entry-face .well").getBoundingClientRect();
      const section = document.querySelector(".entry-body .section");
      const after = section.compareDocumentPosition(nav) & Node.DOCUMENT_POSITION_FOLLOWING;
      const before = document.querySelector(".entry-face").compareDocumentPosition(nav) & Node.DOCUMENT_POSITION_FOLLOWING;
      const items = [...nav.querySelectorAll("li")];
      return { after: !!after, before: !!before, below: nav.getBoundingClientRect().top >= large.top, current: items[1]?.getAttribute("aria-current"), unlinked: !items[1]?.querySelector("a"), linked: !!items[0]?.querySelector("a") && !!items[2]?.querySelector("a") };
    });
    const [row] = await chords(p);
    check(found.after && found.before && found.below, `at ${width} px a face's chord stands after its face, with its facts after the prose in source`);
    const layout = await p.evaluate(() => {
      const box = s => document.querySelector(s).getBoundingClientRect();
      const head = box(".entry-head"), face = box(".entry-face"), prose = box(".entry-body"), facts = box(".facts"), date = box(".published"), path = box(".entry > .path-nav");
      const order = innerWidth > 1024 ? [head, face, facts, date] : [head, face, prose, facts, date, path];
      return { noSong: !document.querySelector(".song, #lyrics"), order: order.every((r, i) => i === 0 || r.top >= order[i - 1].bottom - 1), columns: innerWidth <= 1024 || [head, face, facts, date].every(r => r.right <= prose.left) };
    });
    check(layout.noSong && layout.order && layout.columns, `at ${width} px an entry without a song keeps its face and facts in the new order (${JSON.stringify(layout)})`);
    check(await sideways(p), `at ${width} px the entry without a song and its facts fit the screen`);
    check(row.length === 3 && even(row) && ordered(row), `at ${width} px the chord's three faces are of one size, in casting order`);
    check(together(row), `at ${width} px the chord's faces stand together, a gap apart (${row.map(w => w.left.toFixed(0)).join("/")})`);
    check(found.current === "page" && found.unlinked && found.linked, "the page's own face in its chord is no link, and is the current page");
    check(asked === 1, `the page asks for its own face's code once, though two wells draw it (${asked})`);
    await p.close();
  }
  {
    const p = await full.newPage({ viewport: { width: 390, height: 844 } });
    await p.goto(`${site.origin}/wheel/`);
    await p.evaluate(() => document.fonts.ready);
    const marks = await p.evaluate(() => {
      const svg = document.querySelector(".dial-figure");
      const box = svg.getBoundingClientRect();
      const boxes = sel => [...svg.querySelectorAll(sel)].map(e => e.getBoundingClientRect());
      const meets = (a, b) => !(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top);
      const center = { x: box.left + box.width / 2, y: box.top + box.height / 2 };
      const far = r => Math.hypot(r.left + r.width / 2 - center.x, r.top + r.height / 2 - center.y);
      const mark = boxes(".chord-mark");
      const ticks = boxes(".tick");
      const others = [...boxes("text"), ...boxes(".handoff"), ...boxes(".head"), ...boxes(".hand")];
      return mark.map(m => ({
        inside: m.left >= box.left && m.right <= box.right && m.top >= box.top && m.bottom <= box.bottom,
        clear: others.every(o => !meets(m, o)),
        beyond: Math.min(...ticks.map(t => Math.abs(far(t) - far(m)) + Math.hypot(t.left - m.left, t.top - m.top))) > 0 && far(m) > Math.max(...ticks.filter(t => Math.hypot(t.left + t.width / 2 - m.left - m.width / 2, t.top + t.height / 2 - m.top - m.height / 2) < 12).map(far), 0),
        ticks: ticks.filter(t => meets(m, t)).length,
      }));
    });
    check(marks.length === 2 && marks.every(m => m.inside && m.clear && m.beyond && m.ticks === 0), `at a phone's width each chord's mark stands inside the dial, beyond its tick, clear of every tick, label, hand-off and the hand (${JSON.stringify(marks)})`);
    await p.close();
  }
  // The faces with no station, in that Wheel: Athanor's section stands under
  // the directory, within the page, its face the design's small size; the
  // entry shows its note in its head; neither page scrolls sideways; and the
  // figure's dial is drawn as before, with the two chords' marks it held in
  // target/base-chord and no element the stylesheet does not name.
  for (const width of [1280, 390]) {
    const p = await full.newPage({ viewport: { width, height: 900 } });
    await p.goto(`${site.origin}/wheel/`);
    await settle(p);
    const home = await p.evaluate(() => {
      const section = document.querySelector(".apart");
      if (!section) return null;
      const box = section.getBoundingClientRect();
      const zones = document.querySelector(".zones").getBoundingClientRect();
      const probe = Object.assign(document.createElement("div"), { style: "position:absolute;width:var(--geometry-face-small)" });
      document.body.append(probe);
      const small = probe.getBoundingClientRect().width;
      probe.remove();
      const width = sel => document.querySelector(sel)?.getBoundingClientRect().width;
      const named = new Set();
      const gather = rules => { for (const r of rules) { if (r.selectorText) for (const c of r.selectorText.matchAll(/\.([\w-]+)/g)) named.add(c[1]); if (r.cssRules) gather(r.cssRules); } };
      for (const sheet of document.styleSheets) gather(sheet.cssRules);
      const svg = document.querySelector(".wheel-figure svg.dial-figure");
      const classes = [...svg.querySelectorAll("[class]")].flatMap(e => [...e.classList]);
      return {
        below: box.top >= zones.bottom - 0.5,
        within: box.left >= 0 && box.right <= document.documentElement.clientWidth + 0.5,
        well: width(".apart .map-face .well"),
        dial: width(".apart .map-face .dial"),
        small,
        marks: svg.querySelectorAll(".chord-mark").length,
        unnamed: [...new Set(classes)].filter(c => !named.has(c)),
      };
    });
    check(home && home.below && home.within, `at ${width} px the faces with no station stand under the directory, within the page`);
    check(home && home.well > 0 && home.small > 0 && Math.abs(home.dial - home.small) < 1, `at ${width} px a face with no station is the design's small face (${home?.dial} and ${home?.small})`);
    check(await sideways(p), `at ${width} px / fits the screen with the faces with no station`);
    check(home && home.marks === 2 && home.unnamed.length === 0, `at ${width} px the figure's dial holds its two chords' marks, as before, and nothing the stylesheet does not name (${home?.marks}, ${home?.unnamed})`);
    await p.goto(`${site.origin}/entries/athanor/`);
    await settle(p);
    const note = await p.evaluate(() => {
      const note = document.querySelector(".apart-note");
      const body = document.querySelector(".entry-body");
      if (!note || !body) return null;
      const n = note.getBoundingClientRect();
      const h = body.getBoundingClientRect();
      return { shown: n.width > 0 && n.height > 0 && getComputedStyle(note).visibility === "visible", inside: body.contains(note) && n.left >= h.left - 0.5 && n.right <= h.right + 0.5 && n.top >= h.top - 0.5 && n.bottom <= h.bottom + 0.5 };
    });
    check(note && note.shown && note.inside, `at ${width} px the entry of a face with no station shows its note with its prose`);
    check(await sideways(p), `at ${width} px /entries/athanor/ fits the screen`);
    await p.close();
  }
  {
    const p = await full.newPage({ viewport: { width: 390, height: 844 } });
    for (const path of ["/library/made-verses/", "/library/"]) {
      await p.goto(`${site.origin}${path}`);
      check(await sideways(p), `at 390 px ${path} fits the screen`);
    }
    await p.click('a[href="/library/made-book/#two"]');
    await p.waitForURL("**/library/made-book/#two");
    await p.waitForLoadState();
    const reading = await p.evaluate(() => {
      const box = document.querySelector("#two:target")?.getBoundingClientRect();
      return box && box.top >= 0 && box.bottom <= innerHeight
        && document.querySelector(".reading img")?.naturalWidth > 0;
    });
    check(reading, "at 390 px a citation lands on its passage, and the text's figure loads");
    check(await sideways(p), "at 390 px a text's page fits the screen");
    await p.close();
  }
  // A song, on the first entry of that Wheel, whose audio the host serves and
  // the render does not: the fixture is mounted at its hash. The control
  // plays, and nothing scrolls sideways.
  {
    const audio = join(root, "tools/test/song/silence.mp3");
    const hash = createHash("sha256").update(await readFile(audio)).digest("hex");
    const heard = await serve(join(root, "target/check-chord"), { mounts: { [`/audio/${hash}.mp3`]: audio } });
    const entry = `${heard.origin}/entries/salt-and-void/`;
    for (const width of [1280, 360]) {
      const p = await full.newPage({ viewport: { width, height: 900 } });
      await p.goto(entry);
      await p.evaluate(() => document.fonts.ready);
      const station = await p.evaluate(() => {
        const line = document.querySelector(".station-id");
        if (!line) return null;
        const number = line.querySelector(".number"), name = line.querySelector("a");
        const crumb = document.querySelector(".entry-head .place"), title = document.querySelector(".entry-head h1");
        const box = line.getBoundingClientRect(), num = getComputedStyle(number), label = getComputedStyle(name), tokens = getComputedStyle(document.body);
        return {
          order: crumb.getBoundingClientRect().bottom <= box.top && box.bottom <= title.getBoundingClientRect().top,
          breadcrumb: !crumb.querySelector('a[href$="#banishing"]'),
          number: parseFloat(num.fontSize) === parseFloat(tokens.getPropertyValue("--type-number")) && num.fontVariantNumeric === "tabular-nums" && /mono/i.test(num.fontFamily),
          name: parseFloat(label.fontSize) === parseFloat(tokens.getPropertyValue("--type-lead")) && label.fontWeight === tokens.getPropertyValue("--font-weight-bold").trim() && label.fontFamily.includes("Source Serif 4"),
          link: name.getAttribute("href") === "/wheel/hub/#banishing",
        };
      });
      check(station && Object.values(station).every(Boolean), `at ${width} px the station line stands between the breadcrumb and face title, with its tabular mono number and bold serif name (${JSON.stringify(station)})`);
      check(await p.evaluate(() => !!document.querySelector("section.song audio[controls]")), `at ${width} px the song's page has its audio control`);
      const played = await p.evaluate(async () => {
        const a = document.querySelector("section.song audio");
        a.muted = true;
        await a.play();
        for (let i = 0; i < 40 && a.currentTime <= 0.1; i++) await new Promise(ok => setTimeout(ok, 50));
        return a.currentTime;
      });
      check(played > 0.1, `at ${width} px the song's audio plays, muted (${played.toFixed(2)} s)`);
      check(await sideways(p), `at ${width} px the song's page does not scroll sideways`);
      await p.close();
    }
    // On wide screens the left column holds the head, art, lyrics,
    // statement, facts, and date. The right opens with the standfirst and
    // Function and role, keeps the remaining prose in order, and ends with
    // the path. Long content scrolls normally.
    for (const width of [1280, 1440]) {
      const p = await full.newPage({ viewport: { width, height: 760 } });
      await p.goto(entry);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
      await p.evaluate(() => document.fonts.ready);
      const places = await p.evaluate(() => {
        const box = s => document.querySelector(s).getBoundingClientRect();
        const head = box(".entry-head"), dial = box(".entry-face .dial"), forms = box(".entry-face .forms"), song = box(".song"), lyrics = box('[aria-labelledby="lyrics"]'), statement = document.querySelector('[aria-labelledby="statement-of-intent"]')?.getBoundingClientRect(), chord = document.querySelector("nav.chord")?.getBoundingClientRect(), metadata = box('[aria-labelledby="metadata"]'), date = box(".published"), prose = box(".entry-body"), lead = box(".standfirst"), first = box("#function"), path = box(".entry > .path-nav");
        const left = [head, dial, forms, song, lyrics, statement, chord, metadata, date].filter(Boolean);
        const label = box("#lyrics");
        return {
          order: left.every((r, i) => i === 0 || r.top >= left[i - 1].bottom - 1),
          columns: left.every(r => r.right <= prose.left) && Math.abs(head.top - lead.top) < 1,
          prose: !!document.querySelector(".standfirst").nextElementSibling?.querySelector("#function") && first.top >= lead.bottom && path.top >= prose.bottom,
          joined: (chord || metadata).top - (statement || lyrics).bottom <= 49,
          lyrics: label.width <= 1 && label.height <= 1 && document.getElementById("lyrics").textContent === "Lyrics",
          flow: getComputedStyle(document.querySelector(".entry-face")).position === "static",
        };
      });
      check(places.order && places.columns && places.prose && places.joined, `at ${width} px the song, lyrics, statement, facts, and date stand on the left, and the standfirst and prose on the right (${JSON.stringify(places)})`);
      check(places.lyrics, `at ${width} px the lyrics keep a named section and no visible heading`);
      check(places.flow, `at ${width} px the longer art column scrolls with the page`);
      await p.close();
    }
    // A direct link brings the song's heading into view after the head and
    // dial, using the browser's normal anchor scroll.
    {
      const p = await full.newPage({ viewport: { width: 1440, height: 800 } });
      await p.goto(`${entry}#song`);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
      const at = await p.evaluate(() => { const h = document.getElementById("song").getBoundingClientRect(); return { heading: h.top >= 0 && h.bottom <= innerHeight }; });
      check(at.heading, "at 1440 px a link to #song brings its heading into view");
      await p.close();
    }
    // The song's own sign brings its heading into view from further down
    // the page.
    {
      const p = await full.newPage({ viewport: { width: 1280, height: 800 } });
      await p.goto(entry);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
      await p.evaluate(() => scrollTo(0, 1200));
      await p.hover("#song");
      await p.click("#song .anchor");
      await p.waitForTimeout(300);
      const at = await p.evaluate(() => { const h = document.getElementById("song").getBoundingClientRect(); return { scrolled: scrollY, top: h.top, bottom: h.bottom, height: innerHeight }; });
      check(at.top >= 0 && at.bottom <= at.height, `at 1280 by 800 px the song's own sign, pressed 1200 px down, keeps its heading in view (now ${Math.round(at.scrolled)} px down, the heading at ${Math.round(at.top)})`);
      await p.close();
    }
    // Nothing under the dial moves when the forms' control shows: the
    // song's heading stands at one place before the face is drawn and after.
    for (const width of [1280, 390]) {
      const p = await full.newPage({ viewport: { width, height: 900 } });
      await p.route("**/faces/**", async route => { await new Promise(ok => setTimeout(ok, 600)); await route.continue(); });
      await p.goto(entry, { waitUntil: "domcontentloaded" });
      const top = () => p.evaluate(() => document.getElementById("song").getBoundingClientRect().top + scrollY);
      await p.evaluate(() => document.fonts.ready);
      const before = await top();
      const hidden = await p.evaluate(() => document.querySelector(".entry-face .forms").hidden);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
      const after = await top();
      const shown = await p.evaluate(() => !document.querySelector(".entry-face .forms").hidden);
      check(hidden && shown && Math.abs(after - before) < 1, `at ${width} px the song's heading does not move when the forms' control shows (${Math.round(before)} then ${Math.round(after)}, hidden ${hidden}, shown ${shown})`);
      await p.close();
    }
    // The lower left column uses the prose's hairlines and labels. The
    // lists keep one label column and tags of two words fit the screen.
    for (const width of [1280, 390, 360]) {
      const p = await full.newPage({ viewport: { width, height: 900 } });
      await p.goto(entry);
      const facts = await p.evaluate(() => {
        const left = s => document.querySelector(s).getBoundingClientRect().left;
        const label = document.getElementById("metadata");
        const first = document.querySelector(".facts > :first-child").getBoundingClientRect();
        const prose = getComputedStyle(document.querySelector(".entry-body .section"));
        const heading = getComputedStyle(document.querySelector(".entry-body h2.label"));
        const sameLabel = h => {
          const style = getComputedStyle(h);
          return h.tagName === "H2" && ["font", "letterSpacing", "textTransform", "color"].every(k => style[k] === heading[k]) && h.getBoundingClientRect().height > 1 && h.querySelector(`a.anchor[href="#${h.id}"]`);
        };
        const blocks = [document.querySelector('[aria-labelledby="statement-of-intent"]'), document.querySelector("nav.chord"), label.parentElement, document.querySelector(".published").parentElement].filter(Boolean);
        const rules = blocks.length === 4 && blocks.every(block => {
          const style = getComputedStyle(block);
          return block.classList.contains("section") && style.borderTopWidth === "1px" && style.borderTopStyle === "solid" && style.borderTopColor === prose.borderTopColor;
        });
        const quote = document.querySelector(".entry-face .statement");
        const plain = !quote || ["borderTopWidth", "borderBottomWidth"].every(k => getComputedStyle(quote)[k] === "0px");
        const headings = blocks.flatMap(b => [...b.querySelectorAll(":scope > h2")]);
        const labels = headings.length === 3 && headings.every(sameLabel) && headings.map(h => h.firstChild.textContent.trim()).join("|") === "Statement of intent|Chord|Metadata";
        const share = getComputedStyle(document.querySelector(".share"));
        return { data: left(".facts .data dd"), tags: left(".facts .tags dd"), label: label.textContent.startsWith("Metadata") && first.top > label.getBoundingClientRect().bottom, rules, plain, labels, share: share.marginTop === "0px" && share.marginBottom === "0px" };
      });
      check(Math.abs(facts.data - facts.tags) < 1, `at ${width} px the data's values and the tags' values begin at one left edge (${facts.data} and ${facts.tags})`);
      check(facts.label && facts.rules && facts.plain && facts.labels && facts.share, `at ${width} px Statement of intent, Chord, Metadata, and the date use the prose's format and Share keeps its spacing (${JSON.stringify(facts)})`);
      check(await sideways(p), `at ${width} px the entry with its song, its lyrics and its facts does not scroll sideways`);
      await p.close();
    }
    // One column follows the source order, with the song first, the facts
    // after the prose, and the path last.
    for (const width of [390, 360]) {
      const p = await full.newPage({ viewport: { width, height: 900 } });
      await p.goto(entry);
      await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
      const order = await p.evaluate(() => [".entry-head", ".entry-face .dial", ".entry-face .forms", "#song", ".song audio", ".song-credit", '[aria-labelledby="lyrics"]', ".entry-face .statement", ".standfirst", "#function", "#synthesis", "#formulation", "#reflections", "#field-notes", ".facts", ".published", ".entry > .path-nav"].filter(s => s !== ".entry-face .statement" || document.querySelector(s)).map(s => document.querySelector(s).getBoundingClientRect().top));
      check(order.every((top, i) => i === 0 || top > order[i - 1]), `at ${width} px the title, face, song, lyrics, statement, prose, facts, date, and path stand in that order (${order.map(Math.round).join(", ")})`);
      await p.close();
    }
    {
      const p = await full.newPage({ viewport: { width: 800, height: 900 } });
      await p.goto(entry);
      const mid = await p.evaluate(() => { const c = s => { const r = document.querySelector(s).getBoundingClientRect(); return (r.left + r.right) / 2; }; return { dial: c(".entry-face .dial"), song: c(".entry-face .song"), width: document.querySelector(".entry-face .song").getBoundingClientRect().width }; });
      check(Math.abs(mid.dial - mid.song) < 1 && mid.width <= 460, `at 800 px the song's block is centered under the dial and no wider than 460 px (${Math.round(mid.width)} px)`);
      await p.close();
    }
    heard.close();
  }
  {
    const site = await serve(join(root, "target/check-a"));
    const p = await full.newPage();
    await p.goto(`${site.origin}/entries/marrow/`);
    const statement = await p.locator('[aria-labelledby="statement-of-intent"]').textContent();
    const formulation = await p.locator('[aria-labelledby="formulation"]').textContent();
    check(statement.includes("THIS MY WISH ANIMAL VITALITY") && !formulation.includes("THIS MY WISH ANIMAL VITALITY"), "Marrow's statement stands under Statement of intent and is not repeated in Formulation");
    await p.close();
    site.close();
  }
  // A link to a section of an entry arrives by the browser alone: on the
  // first entry, which holds all six sections, a song and its lyrics, each's
  // address opens the page with its heading or first lyric stanza in view,
  // wide and at a phone's width, with script off and on, and at a phone's width again with
  // every font answering late; no page holds a disclosure; the page shows
  // no Morphology, which the entry keeps in its source; and the entry does
  // not scroll sideways at 360 or 390 px. The
  // heading is measured once the fonts have settled and its place has held
  // for a quarter second, with no scroll of the test's own, so a font that
  // arrives after the browser has scrolled would show as a heading out of view.
  {
    const entry = `${site.origin}/entries/salt-and-void/`;
    const ids = ["song", "lyrics", "function", "synthesis", "formulation", "reflections", "field-notes"];
    const arrivals = [];
    for (const javaScriptEnabled of [false, true]) {
      for (const [width, fontDelay] of [[1280, 0], [390, 0], [390, 600]]) {
        arrivals.push({ javaScriptEnabled, width, fontDelay });
      }
    }
    for (const { javaScriptEnabled, width, fontDelay } of arrivals) {
      const context = await full.newContext({ viewport: { width, height: 800 }, javaScriptEnabled });
      if (fontDelay) {
        await context.route("**/assets/fonts/*", async route => {
          await new Promise(ok => setTimeout(ok, fontDelay));
          await route.continue();
        });
      }
      const script = javaScriptEnabled ? "on" : "off";
      const late = fontDelay ? ", fonts late" : "";
      for (const id of ids) {
        const p = await context.newPage();
        await p.goto(`${entry}#${id}`);
        // With script on, the faces settle first, so that a control shown
        // late cannot move a heading after the measure.
        if (javaScriptEnabled) await p.waitForFunction(() => document.documentElement.dataset.faces === "settled");
        // The timers are the test's, not the page's, which has none with script off.
        const measure = () => p.evaluate(i => {
          const el = i === "lyrics" ? document.querySelector(".lyrics > p") : document.getElementById(i);
          if (!el) return null;
          const r = el.getBoundingClientRect();
          return { top: r.top, bottom: r.bottom, height: innerHeight, fonts: document.fonts.status };
        }, id);
        let at = await measure(), held = 0;
        for (let n = 0; at && n < 100 && held < 5; n++) {
          await p.waitForTimeout(50);
          const now = await measure();
          held = now.top === at.top && now.fonts === "loaded" ? held + 1 : 0;
          at = now;
        }
        if (at) at.held = held >= 5;
        check(at && at.held && at.top >= -1 && at.bottom <= at.height + 1, `at ${width} px, script ${script}${late}, /entries/salt-and-void/#${id} arrives with its section in view${at ? ` (${Math.round(at.top)} to ${Math.round(at.bottom)} of ${at.height}${at.held ? "" : ", not settled"})` : " (no such element)"}`);
        if (id === "function" && !fontDelay) check(await p.evaluate(() => document.querySelector("details") === null), `at ${width} px, script ${script}, the entry's page holds no details element`);
        if (id === "function" && !fontDelay) check(await p.evaluate(() => document.getElementById("crafting") === null && !document.body.textContent.includes("Morphology")), `at ${width} px, script ${script}, the entry's page shows no Morphology`);
        await p.close();
      }
      await context.close();
    }
    for (const width of [360, 390]) {
      const p = await full.newPage({ viewport: { width, height: 800 } });
      await p.goto(entry);
      check(await sideways(p), `at ${width} px the entry and its sections do not scroll sideways`);
      await p.close();
    }
    for (const path of ["/", "/wheel/", "/colophon/", "/wheel/hub/", "/glossary/"]) {
      const p = await full.newPage({ viewport: { width: 1280, height: 800 } });
      await p.goto(`${site.origin}${path}`);
      check(await p.evaluate(() => document.querySelector("details") === null), `${path} holds no details element`);
      await p.close();
    }
  }
  site.close();
}
{
  // The type scale and the geometry tokens that follow it, as the rendered
  // site gives them to the page: every size the bridges-structure design
  // raised, wide and under 720 px, and the sizes of a small face and of the
  // Five Domains figure.
  const site = await serve(join(root, "target/check-a"));
  const sizes = {
    wide: { width: 1280, height: 900, want: { "type-label": 14, "type-note": 15, "type-data": 16, "type-number": 17, "type-body": 21, "type-lead": 26, "type-part": 32, "type-opening": 34, "type-title": 46, "geometry-face-small": 112, "geometry-face-least": 75, "geometry-figure": 560 } },
    phone: { width: 390, height: 844, want: { "type-label": 13, "type-note": 14, "type-data": 15, "type-number": 16, "type-body": 19, "type-lead": 22, "type-part": 27, "type-opening": 28, "type-title": 38, "geometry-face-small": 88, "geometry-face-least": 64, "geometry-figure": 560 } },
  };
  for (const [name, { width, height, want }] of Object.entries(sizes)) {
    const p = await full.newPage({ viewport: { width, height } });
    await p.goto(`${site.origin}/`);
    const got = await p.evaluate(names => Object.fromEntries(names.map(n => [n, parseFloat(getComputedStyle(document.body).getPropertyValue(`--${n}`))])), Object.keys(want));
    const off = Object.keys(want).filter(n => got[n] !== want[n]).map(n => `${n} ${got[n]} for ${want[n]}`);
    check(off.length === 0, `at ${name}'s width the type scale and the small faces' and the figure's sizes are the design's${off.length ? ` (${off.join("; ")})` : ""}`);
    await p.close();
  }
  site.close();
}
{
  // The specimen, which only the preview serves, shows the scale as the
  // design now has it: each of the nine type sizes under a caption that
  // names the size the sample is set in, and the door's face at its own
  // size. target/check-chord is a preview render, so it carries the specimen.
  const site = await serve(join(root, "target/check-chord"));
  const p = await full.newPage({ viewport: { width: 1280, height: 900 } });
  await p.goto(`${site.origin}/design/`);
  const shown = await p.evaluate(() => {
    const sizes = {};
    for (const t of document.querySelectorAll(".types .t")) {
      const name = t.textContent.split(" \u00b7 ")[0].trim();
      const stated = parseInt(t.textContent.split(" \u00b7 ").pop(), 10);
      sizes[name] = { stated, set: parseFloat(getComputedStyle(t.parentElement).fontSize) };
    }
    const door = document.querySelector(".spec-door .dial")?.getBoundingClientRect();
    return { sizes, door: door ? [door.width, door.height] : null };
  });
  const wide = { label: 14, note: 15, data: 16, number: 17, body: 21, lead: 26, part: 32, opening: 34, title: 46 };
  const off = Object.entries(wide).filter(([n, px]) => shown.sizes[n]?.stated !== px || shown.sizes[n]?.set !== px)
    .map(([n, px]) => `${n} is captioned ${shown.sizes[n]?.stated ?? "absent"} and set in ${shown.sizes[n]?.set ?? "absent"} for ${px}`);
  check(off.length === 0, `the specimen shows each of the nine type sizes, captioned as it is set${off.length ? ` (${off.join("; ")})` : ""}`);
  check(shown.door?.every(size => Math.abs(size - p.viewportSize().height * 0.36) < 1), "the specimen matches the opening dial, measured " + shown.door);
  await p.close();
  site.close();
}
{
  // The welcome's ways in, the Philosophy page, and the Approaches page, in
  // the site bin/check rendered to target/check-a: the cards stay
  // whole, and the essay's eight lines start at the block's left edge
  // without overlapping. On
  // Approaches, at 360 px, nothing scrolls sideways, and every face's link
  // is a /faces/…/ address that answers 200.
  const site = await serve(join(root, "target/check-a"));
  const settle = p => p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
  const p = await full.newPage({ viewport: { width: 360, height: 800 } });
  await p.route("**/audio/*.mp3", route => route.fulfill({
    path: join(root, "tools/test/song/silence.mp3"), contentType: "audio/mpeg",
  }));
  // On a phone of 360 px a station's three faces stand in one row, and at
  // every width the method's rows of letters stay inside their block.
  await p.setViewportSize({ width: 360, height: 800 });
  await p.goto(`${site.origin}/wheel/hub/`);
  const threes = await p.evaluate(() => [...document.querySelectorAll(".station-faces")].filter(row => row.children.length === 3)
    .map(row => new Set([...row.children].map(li => Math.round(li.getBoundingClientRect().top))).size));
  check(threes.length > 0 && threes.every(rows => rows === 1), `at 360 px a station's three faces stand in one row (${threes})`);
  for (const width of [320, 360, 768, 1280]) {
    await p.setViewportSize({ width, height: 800 });
    await p.goto(`${site.origin}/method/`);
    const past = await p.evaluate(() => [...document.querySelectorAll(".method pre")].map(e => e.scrollWidth - e.clientWidth));
    check(past.length > 0 && past.every(by => by <= 0), `at ${width} px the method's rows of letters stay inside their block (${past})`);
  }
  for (const [width, height] of [[768, 1024], [820, 1180]]) {
    await p.setViewportSize({ width, height });
    await p.goto(site.origin);
    await settle(p);
    check(await p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth),
      "the home page fits a portrait tablet " + width + " px wide");
    check(await p.locator(".quarter-cards").evaluate(row => getComputedStyle(row).gridTemplateColumns.split(" ").length) === 2,
      "the Quarters fit in two columns on a portrait tablet");
  }
  for (const [width, height, quarters] of [[1280, 900, 2], [390, 844, 1], [360, 640, 1]]) {
    await p.setViewportSize({ width, height });
    await p.goto(`${site.origin}/`);
    await settle(p);
    await p.evaluate(() => document.fonts.ready);
    const door = await p.evaluate(() => {
      const rows = document.querySelector(".home-rows");
      return {
        links: [...rows.querySelectorAll("a")].map(a => a.getAttribute("href")),
        players: [...document.querySelectorAll("main audio")].every(a => a.paused && a.controls && a.preload === "none"),
        terms: document.querySelectorAll("main a.term").length,
      };
    });
    check(["/wheel/", "/approaches/", "/install/", "/philosophy/"].every(path => door.links.includes(path)), "the welcome leads to the map, the essays, and ways to take a face along");
    const first = p.locator(".latest audio");
    const next = p.locator(".workings audio").first();
    check(door.players && await first.count() === 1 && await p.locator(".workings audio").count() === 3,
      "the featured song and three earlier songs wait for a tap");
    check(await first.evaluate(el => el.getBoundingClientRect().bottom <= innerHeight),
      `at ${width} × ${height} the featured play control is in view`);
    check(await p.locator(".quarter-cards").evaluate(row => getComputedStyle(row).gridTemplateColumns.split(" ").length) === quarters,
      `at ${width} px the Quarters fit in ${quarters} columns`);
    await first.evaluate(el => { el.muted = true; });
    await first.click({ position: { x: 19, y: 27 } });
    await p.waitForFunction(() => document.querySelector(".latest audio").currentTime > 0);
    await next.evaluate(el => { el.muted = true; });
    await next.click({ position: { x: 19, y: 27 } });
    await p.waitForFunction(() => document.querySelector(".latest audio").paused && document.querySelector(".workings audio").currentTime > 0);
    check(door.terms === 0, `at ${width} px the door links no glossary term (${door.terms})`);
    if (width < 720) {
      check(await p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), `at ${width} px the home page fits the screen`);
    }
    await p.goto(`${site.origin}/philosophy/`);
    check(await p.locator(".essays > li").count() === 3, `at ${width} px Philosophy lists three top-level pages`);
    check(await p.locator(".essays .essay-section[data-moved-fragment]").count() === 6, `at ${width} px Philosophy links all six concepts`);
    await p.locator("#the-five-domains").click();
    check(await p.locator(".philosophy .dial-figure").count() === 1, `at ${width} px the five domains have their dial`);
    await p.evaluate(() => document.fonts.ready);
    const lines = await p.evaluate(() => [...document.querySelectorAll(".lead .lines")].map(block => {
      const left = block.getBoundingClientRect().left;
      return [...block.querySelectorAll(".line")].map(line => {
        // The text starts before the span's padding, which indents only a
        // long line's turn. Measure its first text row, not its border.
        const range = document.createRange();
        range.selectNodeContents(line);
        const first = range.getClientRects()[0];
        const box = line.getBoundingClientRect();
        return { start: first ? first.left - left : null, top: box.top, bottom: box.bottom };
      });
    }));
    check(lines.length === 1 && lines[0].length === 8, `at ${width} px the Philosophy page's essay holds one block of eight lines (${lines.map(block => block.length).join(", ") || "no block"})`);
    check(lines.length === 1 && lines[0].length === 8 && lines[0].every(line => line.start !== null && Math.abs(line.start) < 1), `at ${width} px each line begins at its block's left edge (${lines.flat().map(line => line.start).join(", ")})`);
    check(lines.length === 1 && lines[0].length === 8 && lines[0].every((line, i, block) => line.bottom > line.top && (i === 0 || line.top >= block[i - 1].bottom)), `at ${width} px the lead's lines do not overlap`);
  }
  await p.goto(`${site.origin}/approaches/`);
  await settle(p);
  check(await p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), "at 360 px /approaches/ fits the screen");
  const faces = await p.evaluate(() => [...document.querySelectorAll(".approaches .approach-faces a")].map(a => a.getAttribute("href")));
  check(faces.length > 0 && faces.every(href => /^\/faces\/[^/]+\/$/.test(href)), `every face on /approaches/ links its own /faces/…/ address (${faces.length} faces)`);
  const answers = await Promise.all(faces.map(async href => (await fetch(`${site.origin}${href}`)).status));
  check(answers.length > 0 && answers.every(status => status === 200), `every face's link on /approaches/ answers 200 (${[...new Set(answers)].join(", ")})`);
  await p.close();
  site.close();
}
{
  // The fixture puts its sole song in the opening and repeats it in
  // two curated rows. With no earlier row, all three players still cooperate.
  const site = await serve(join(root, "target/check-chord"));
  const players = [".latest audio", ".mix-cards audio", ".working-cards audio"];
  for (const colorScheme of ["light", "dark"]) {
    const context = await full.newContext({ colorScheme });
    const p = await context.newPage();
    await p.route("**/audio/*.mp3", route => route.fulfill({
      path: join(root, "tools/test/song/silence.mp3"), contentType: "audio/mpeg",
    }));
    for (const [width, height] of [[360, 800], [390, 844], [768, 1024], [1280, 900]]) {
      await p.setViewportSize({ width, height });
      await p.goto(site.origin);
      await p.evaluate(() => document.fonts.ready);
      const layout = await p.evaluate(() => {
        const columns = selector => getComputedStyle(document.querySelector(selector)).gridTemplateColumns.split(" ").length;
        const fits = e => {
          const box = e.getBoundingClientRect();
          return box.left >= 0 && box.right <= innerWidth && e.scrollWidth <= e.clientWidth + 1;
        };
        return {
          noEarlier: !document.querySelector(".workings"),
          mixed: columns(".mix-cards"),
          workings: columns(".working-cards"),
          fits: [...document.querySelectorAll(".home-card, .home-card-kicker, .home-card-footing, main audio")].every(fits),
          overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
          dialFits: [...document.querySelectorAll(".home-card .dial")].every(dial => {
            const box = dial.getBoundingClientRect();
            const card = dial.closest(".home-card").getBoundingClientRect();
            return box.width > 0 && Math.abs(box.width - box.height) < 1 && box.left >= card.left && box.right <= card.right;
          }),
        };
      });
      const profile = `${width} px in ${colorScheme}`;
      check(layout.noEarlier, `${profile}, the fixture selects no automatic earlier row`);
      check(layout.mixed === (width > 720 ? 3 : 1) && layout.workings === (width > 720 ? 2 : 1),
        `${profile}, the mixed and two-working rows use their expected columns`);
      check(layout.fits && !layout.overflow && layout.dialFits, `${profile}, cards, long text, dials, and native players fit`);
      check(await p.locator(".station-cards .home-card-kicker").textContent().then(text => text.trim() === "№ 3 · Pass 1 · Charging"),
        `${profile}, the station card gives its number, its pass and its track`);
      check(await p.locator(".mix-cards .home-card-footing").first().textContent().then(text => text.includes("a narrow aperture")),
        `${profile}, the song card carries the long touchstone`);
      const initiallyPaused = await p.locator("main audio").evaluateAll(els =>
        els.length === 3 && els.every(el => el.paused && el.controls && el.preload === "none"));
      check(initiallyPaused, `${profile}, opening and curated players wait for a tap`);
      await p.locator("main audio").evaluateAll(els => els.forEach(el => { el.muted = true; el.loop = true; }));
      for (const [index, selector] of players.entries()) {
        await p.locator(selector).click({ position: { x: 19, y: 27 } });
        await p.waitForFunction(selector => {
          const el = document.querySelector(selector);
          return !el.paused && el.currentTime > 0;
        }, selector);
        if (index > 0) {
          const previous = players[index - 1];
          await p.waitForFunction(selector => document.querySelector(selector).paused, previous);
        }
      }
      check(true, `${profile}, pressing Play pauses the previous player across all three positions`);
      await p.locator(".mix-cards").evaluate(row => {
        const before = document.createElement("span");
        before.tabIndex = -1;
        row.before(before);
        before.focus();
      });
      await p.keyboard.press("Tab");
      check(await p.evaluate(() => document.activeElement.matches(".mix-cards h3 a")),
        `${profile}, Tab visits the working title directly past its dial`);
    }
    await context.close();
  }
  site.close();
}

{
  const site = await serve(join(root, "target/check-a"));
  const opening = "/philosophy/magic-as-technique/";
  for (const [from, to] of [
    [`${opening}#one-mind`, `${opening}one-mind/`],
    ["/philosophy/#meeting-the-integers", `${opening}meeting-the-integers/`],
    ["/philosophy/#engineering", `${opening}an-idea-met-again/`],
    ["/philosophy/#clarke-read-backwards", opening],
    ["/philosophy/clarke-read-backwards/", opening],
    ["/philosophy/engineering/", `${opening}an-idea-met-again/`],
    ["/philosophy/one-mind/", `${opening}one-mind/`],
  ]) {
    const p = await full.newPage();
    await p.goto(`${site.origin}${from}`);
    await p.waitForURL(`${site.origin}${to}`, { timeout: SETTLE_MS });
    check(new URL(p.url()).pathname === to, `${from} reaches ${to}`);
    await p.close();
  }
  const plain = await full.newPage({ javaScriptEnabled: false });
  for (const [from, link, to] of [
    [`${opening}#one-mind`, "a#one-mind", `${opening}one-mind/`],
    ["/philosophy/#engineering", "a:has(#engineering)", `${opening}an-idea-met-again/`],
    ["/philosophy/#clarke-read-backwards", "a:has(#clarke-read-backwards)", opening],
  ]) {
    await plain.goto(`${site.origin}${from}`);
    await plain.locator(link).click();
    await plain.waitForURL(`${site.origin}${to}`, { timeout: SETTLE_MS });
    check(new URL(plain.url()).pathname === to, `${from} has a link without scripting`);
  }
  await plain.close();
  site.close();
}
{
  // The former addresses, in the rendered site: with a script each leads to
  // its page and keeps the bookmark it was opened at, and leaves nothing in
  // the history to go back into; without one the page's own refresh leads
  // there. An old bookmark to a pass is still on the Hub's page.
  const output = join(root, "target/check-a");
  const site = await serve(output);
  const former = [];
  for (const dir of ["entries", "wheel/stations"]) {
    for (const item of await readdir(join(output, dir), { withFileTypes: true })) {
      if (item.isDirectory() && await leadsOn(join(output, dir, item.name))) former.push(`/${dir}/${item.name}/`);
    }
  }
  check(former.length === 86, `the site keeps the former address of 28 entries and 58 stations (${former.length})`);
  const p = await full.newPage();
  await p.goto(`${site.origin}/wheel/`);
  const lost = [];
  for (const from of former) {
    const html = await readFile(join(output, from, "index.html"), "utf8");
    const to = html.match(/content="0; url=([^"]+)"/)[1];
    const answer = await fetch(`${site.origin}${to}`);
    if (!answer.ok || (await answer.text()).includes('<meta http-equiv="refresh"')) lost.push(`${from} to ${to}`);
  }
  check(lost.length === 0, `each leads in one step to a page that is there (${lost.join("; ") || "all"})`);
  for (const [from, to] of [
    ["/entries/0-isobar/#formulation", "/entries/isobar/#formulation"],
    ["/entries/2-calx/#song", "/entries/calx/#song"],
    ["/entries/1-marrow/#lyrics", "/entries/marrow/#lyrics"],
    ["/entries/9-unison/", "/entries/unison/"],
    ["/wheel/stations/3/", "/wheel/stations/prana/"],
  ]) {
    await p.goto(`${site.origin}/wheel/`);
    await p.goto(`${site.origin}${from}`);
    await p.waitForURL(`${site.origin}${to}`, { timeout: SETTLE_MS });
    check(await p.evaluate(() => !location.hash || !!document.getElementById(location.hash.slice(1))), `${from} finds its place on ${to}`);
    await p.goBack();
    check(new URL(p.url()).pathname === "/wheel/", `${from} reaches ${to}, and going back leaves both (${p.url()})`);
  }
  const old = await p.goto(`${site.origin}/wheel/hub/#pass-1-the-body`);
  check(old.ok() && await p.evaluate(() => !!document.getElementById(location.hash.slice(1))?.closest(".pass")), "an old bookmark to a pass of the Hub finds the pass");
  await p.close();
  const plain = await full.newPage({ javaScriptEnabled: false });
  await plain.goto(`${site.origin}/entries/0-isobar/`);
  await plain.waitForURL(`${site.origin}/entries/isobar/`, { timeout: SETTLE_MS });
  check(true, "without a script a former address leads on by the page's refresh");
  await plain.close();
  site.close();
}
{
  // Every page of the rendered site, at a phone's width: none is wider than
  // the screen, the face on an entry included.
  const site = await serve(join(root, "target/check-a"));
  const p = await full.newPage({ viewport: { width: 390, height: 844 } });
  const pages = new Set(["/", "/wheel/", "/glossary/", "/method/", "/philosophy/", "/colophon/", "/install/", "/search/", "/search/?q=the", "/404.html"]);
  const output = join(root, "target/check-a");
  for (const dir of ["wheel", "entries", "philosophy"]) {
    const subtree = join(output, dir);
    if (!existsSync(subtree)) continue;
    for (const item of await readdir(subtree, { recursive: true, withFileTypes: true })) {
      // A former address of an entry or a station leads away before it can be
      // measured; that it does is proven below.
      if (item.isFile() && item.name === "index.html" && !(dir !== "philosophy" && await leadsOn(item.parentPath))) {
        pages.add(`/${relative(output, item.parentPath)}/`);
      }
    }
  }
  // The tags' index, each facet's page and each tag's.
  if (existsSync(join(root, "target/check-a/tags"))) {
    pages.add("/tags/");
    pages.add("/search/?q=rumination");
    for (const facet of await readdir(join(root, "target/check-a/tags"), { withFileTypes: true })) {
      if (!facet.isDirectory()) continue;
      pages.add(`/tags/${facet.name}/`);
      for (const value of await readdir(join(root, "target/check-a/tags", facet.name), { withFileTypes: true })) {
        if (value.isDirectory()) pages.add(`/tags/${facet.name}/${value.name}/`);
      }
    }
  }
  for (const path of pages) {
    const response = await p.goto(`${site.origin}${path}`);
    if (path !== "/404.html") check(response?.ok(), `${path} answers successfully`);
    await p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
    if (path.startsWith("/search/")) await p.waitForFunction(() => document.documentElement.dataset.search === "ready", null, { timeout: SETTLE_MS });
    const [wide, screen] = await p.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
    check(wide <= screen, `${path} fits a phone's width (${wide} of ${screen} px)`);
  }
  await p.close();
  site.close();
}
{
  // The Wheel's pages proven whole, in the site bin/check rendered to
  // target/check-a: at a phone's width and a wide screen, in light and in
  // dark, none of the home page, the Wheel's map, a domain's page and an
  // entry scrolls sideways; and every entry's station link, in the site and
  // in the chord fixture, arrives at an element with that id on its domain's
  // page. The specimen, in target/check-chord, shows what the Wheel's pages
  // are built of: the directory of the five zones, and the one cell of a
  // station, with a face, a chord and none, none of it wider than a phone.
  const site = await serve(join(root, "target/check-a"));
  for (const [width, height] of [[390, 844], [1280, 900]]) {
    for (const colorScheme of ["light", "dark"]) {
      const context = await full.newContext({ viewport: { width, height }, colorScheme });
      const p = await context.newPage();
      for (const path of ["/", "/wheel/", "/wheel/hub/", "/wheel/west/", "/entries/marrow/"]) {
        await p.goto(`${site.origin}${path}`);
        await p.waitForFunction(() => document.documentElement.dataset.faces === "settled" || !document.querySelector("canvas"), null, { timeout: SETTLE_MS });
        await p.evaluate(() => document.fonts.ready);
        const [wide, screen] = await p.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
        check(wide <= screen, `at ${width} px, in ${colorScheme}, ${path} does not scroll sideways (${wide} of ${screen} px)`);
      }
      await context.close();
    }
  }
  site.close();
  for (const dir of ["target/check-a", "target/check-chord"]) {
    // Each entry's own page says where its face stands: a face with a station
    // names its domain's page in its place line and links its station in
    // `.station-id`; a face with no station links the Wheel's section of such
    // faces and has no station link. So the entry sets which links are due,
    // and the station's domain ledger must still list that face.
    const heard = await serve(join(root, dir));
    const names = await entryNames(join(root, dir));
    for (const [width, height] of [[390, 844], [1280, 900]]) {
      for (const colorScheme of ["light", "dark"]) {
        const context = await full.newContext({ viewport: { width, height }, colorScheme });
        const p = await context.newPage();
        const entries = [];
        for (const name of names) {
          await p.goto(`${heard.origin}/entries/${name}/`);
          entries.push({ name, ...await p.evaluate(() => ({
            place: document.querySelector("nav.place a")?.getAttribute("href") ?? null,
            station: document.querySelector(".station-id a")?.getAttribute("href") ?? null,
          })) });
        }
        const apart = entries.filter(e => e.place !== null && e.place.startsWith("/wheel/#"));
        const staged = entries.filter(e => e.place !== null && !e.place.startsWith("/wheel/#"));
        const problems = [];
        for (const e of entries) if (e.place === null) problems.push(`${e.name} has no place line`);
        for (const e of apart) if (e.station !== null) problems.push(`${e.name} has no station but links ${e.station}`);
        const wanted = new Map();
        for (const e of staged) {
          if (e.station === null) { problems.push(`${e.name} has a station and no link to it`); continue; }
          let ledger = e.station;
          if (!e.station.startsWith("/wheel/stations/")) {
            // A station with no page is linked on its domain's; one that has
            // a page is linked there.
            const stationPage = `/wheel/stations/${ledger.split("#")[1]}/`;
            if (existsSync(join(root, dir, stationPage, "index.html"))) {
              problems.push(`${e.name} links ${e.station} instead of its station page`);
              continue;
            }
          } else {
            await p.goto(`${heard.origin}${e.station}`);
            const station = await p.evaluate(name => ({
              ledger: document.querySelector("main .part-head .up")?.getAttribute("href"),
              working: [...document.querySelectorAll("main .telling li a")].some(a => a.getAttribute("href") === `/entries/${name}/`),
            }), e.name);
            if (!station.working) problems.push(`${e.station} does not list ${e.name}`);
            ledger = station.ledger ?? "";
          }
          const [path, id] = ledger.split("#");
          if (path !== e.place) problems.push(`${e.name} places itself at ${e.place} but links ${e.station}`);
          if (!id) { problems.push(`${e.name} links ${e.station} with no station id`); continue; }
          if (!wanted.has(path)) wanted.set(path, []);
          wanted.get(path).push({ name: e.name, id });
        }
        for (const [path, due] of wanted) {
          await p.goto(`${heard.origin}${path}`);
          const found = await p.evaluate(items => items.map(({ name, id }) => {
            const el = document.getElementById(id);
            // A face stands in its station by its name, and a song that answers
            // it by its own link under that name.
            return !!el && el.matches(".turns > .turn, .stations > .station") && [...el.querySelectorAll(".station-faces a.face-name, .station-faces .answer a")].some(a => a.getAttribute("href") === `/entries/${name}/`);
          }), due);
          due.forEach((item, i) => { if (!found[i]) problems.push(`${item.name} to ${path}#${item.id}, which does not hold its face`); });
        }
        await p.goto(`${heard.origin}/wheel/`);
        for (const e of apart) {
          if (!await p.evaluate(id => !!document.getElementById(id), e.place.split("#")[1])) problems.push(`${e.name} to ${e.place}, which is not on the Wheel's page`);
        }
        check(staged.length > 0 && staged.length + apart.length === names.length && problems.length === 0, `at ${width} px, in ${colorScheme}, in ${dir} the station and ledger routes identify every stationed working, and each face with none says so (${staged.length} stationed, ${apart.length} with none of ${names.length}${problems.length ? `; ${problems.join("; ")}` : ""})`);
        await context.close();
      }
    }
    heard.close();
  }
  const specimen = await serve(join(root, "target/check-chord"));
  for (const width of [1280, 390]) {
    const p = await full.newPage({ viewport: { width, height: 900 } });
    await p.goto(`${specimen.origin}/design/`);
    await p.evaluate(() => document.fonts.ready);
    const shown = await p.evaluate(() => {
      const welcome = [...document.querySelectorAll(".spec-home-cards > .card-row")];
      const chord = document.querySelector(".turns .turn.made.chord");
      return {
        welcomeKinds: welcome.map(row => row.classList[1]),
        welcomeColumns: welcome.map(row => getComputedStyle(row).gridTemplateColumns.split(" ").length),
        welcomeFits: welcome.flatMap(row => [...row.querySelectorAll(".home-card, .home-card-kicker, .home-card-footing, audio")]).every(el =>
          el.getBoundingClientRect().right <= innerWidth && el.scrollWidth <= el.clientWidth + 1),
        welcomeDials: document.querySelectorAll(".spec-home-cards .home-card canvas").length,
        hub: document.querySelectorAll(".zones .zone-hub").length,
        quarters: [...document.querySelectorAll(".zones .quarters > .zone .zone-kicker")].map(e => e.textContent.trim().replace(/^The (\w+) ·.*$/, "$1")),
        heads: [...document.querySelectorAll(".zones .zone-hub, .zones .quarters > .zone")].length === 5 && [...document.querySelectorAll(".zones .zone-hub, .zones .quarters > .zone")].every(z => z.querySelectorAll(".zone-head a").length === 1 && [...z.querySelectorAll(".zone-head a")].every(a => a.querySelector(".zone-kicker") && a.querySelector(".zone-name") && a.querySelector(".zone-arrow"))),
        single: document.querySelectorAll(".turns .turn.made:not(.chord)").length,
        chordFaces: chord ? [...chord.querySelectorAll(".station-faces li")].map(li => !!li.querySelector(".dial") && !!li.querySelector("a.face-name")) : [],
        unmade: [...document.querySelectorAll(".turns .turn:not(.made)")].map(e => e.querySelector(".station-num")?.textContent.trim() ?? "none"),
        ledgers: [...document.querySelectorAll(".ledger")].map(e => e.querySelectorAll(".track-head").length),
        sections: document.querySelectorAll(".zones, .turns").length,
        wide: Math.max(0, ...[...document.querySelectorAll(".zones, .turns")].map(e => e.scrollWidth - e.clientWidth), ...[...document.querySelectorAll(".zones, .turns")].map(e => e.getBoundingClientRect().right - document.documentElement.clientWidth)),
      };
    });
    check(shown.welcomeKinds.join(",") === "working-cards,station-cards,domain-cards,philosophy-cards,mix-cards"
      && shown.welcomeDials === 2, `at ${width} px the specimen shows every destination kind and a mixed row with live dials`);
    check(shown.welcomeFits && shown.welcomeColumns.every(count => count === (width > 720 ? 3 : 1)),
      `at ${width} px the welcome card specimens fit their columns`);

    check(shown.hub === 1 && shown.quarters.join() === "East,South,West,North" && shown.heads, `at ${width} px the specimen shows the directory: the Hub's row over the four Quarters in the Wheel's order, each zone's head a kicker, a name and an arrow (${shown.hub}, ${shown.quarters}, ${shown.heads})`);
    check(shown.single >= 1 && shown.chordFaces.length === 2 && shown.chordFaces.every(Boolean), `at ${width} px the specimen shows a made station and a chord, each face named under its dial (${shown.single} made, ${shown.chordFaces.length} in the chord)`);
    check(shown.unmade.length >= 1 && shown.unmade.every(t => /^№ \d+$/.test(t)), `at ${width} px the specimen shows a station with no face, numbered as the rest are (${shown.unmade.join(", ") || "none"})`);
    check(shown.ledgers.join() === "2,3", `at ${width} px the specimen shows an apex of two tracks and a pass of three (${shown.ledgers})`);
    check(shown.sections >= 2 && shown.wide <= 0, `at ${width} px the specimen's directory and cell stand within the screen (${shown.sections} sections, ${shown.wide} px over)`);
    await p.close();
  }
  specimen.close();
}
{
  // The made-up Wheel's offer page, its checkout open. The checkout is on a
  // domain reserved for examples, and the test never follows it.
  const site = await serve(join(root, "target/check-chord"));
  const checkout = "https://checkout.example.org/first-turn";
  for (const colorScheme of ["light", "dark"]) {
    for (const [width, height] of [[390, 844], [1280, 900]]) {
      const context = await full.newContext({ viewport: { width, height }, colorScheme });
      const outside = [];
      context.on("request", r => { if (new URL(r.url()).origin !== site.origin) outside.push(r.url()); });
      const p = await context.newPage();
      await p.goto(`${site.origin}/first-turn/`, { waitUntil: "networkidle" });
      await p.evaluate(() => document.fonts.ready);
      const where = `at ${width} px, in ${colorScheme}`;
      check(await p.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth),
        `${where}, the offer page fits the screen`);
      const link = await p.evaluate(href => [...document.querySelectorAll("main a")]
        .filter(a => a.getAttribute("href") === href)
        .map(a => ({ rel: a.getAttribute("rel"), words: a.textContent.trim() })), checkout);
      check(link.length === 1 && link[0].rel === "noreferrer" && link[0].words.length > 0,
        `${where}, the offer page links its checkout once, with its words and no referrer (${JSON.stringify(link)})`);
      // Tabbing from the top of the page reaches the link as it does any other.
      let reached = false;
      for (let i = 0; i < 40 && !reached; i++) {
        await p.keyboard.press("Tab");
        reached = await p.evaluate(href => document.activeElement?.getAttribute("href") === href, checkout);
      }
      check(reached, `${where}, the keyboard reaches the checkout link`);
      check(outside.length === 0, `${where}, the offer page asks nothing of another origin (${outside.join(", ")})`);
      await context.close();
    }
  }
  site.close();
}
await testCourse(full, root, check, SETTLE_MS);
await browser.close();
await full.close();
server.close();
if (failed) process.exit(1);
console.log("The face module's test passes.");
