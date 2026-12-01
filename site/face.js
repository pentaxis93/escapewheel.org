// Draws every kept face on the page from its code, with the pinned wff_web.
//
// Each face is a canvas inside a dial well:
//   <div class="well"><div class="dial"><canvas data-face="/faces/<face>/"
//     data-width="426" data-height="426" data-sample='{"HEART_RATE":72}'>
//   </canvas></div>[<div class="forms" role="group" hidden><button
//     data-form="active" aria-pressed="true">Active</button><button
//     data-form="ambient" aria-pressed="false">Ambient</button></div>]</div>
//
// The rules, the same on an entry, the map, a part's page and the specimen:
// - the face runs on the viewer's own clock and time zone;
// - the canvas is the dial's shown size in device pixels, so it is sharp at
//   every size, and it follows the dial when the window or the phone turns;
// - a face off-screen stops drawing;
// - while any face of the page is still loading, a face that is drawn holds
//   still but for a step each second: a face in motion takes the processor
//   the others need, and on a slow phone doubles the time until the last of
//   them is drawn. Once each is drawn or has given up its turn, all move
//   freely, and one drawn later moves from the start;
// - under reduced motion it draws the current instant once a minute;
// - a face has two forms, the active and the ambient, and a large well's
//   control names both and shows which is chosen. A face starts active.
//   Choosing a form sets wff_web's ambient mode and redraws at once, under
//   reduced motion too, where the face's transition between its forms is
//   skipped, since nothing animates. The control stays hidden without script;
// - a large well's dial carries a minute track round it; a small one is too
//   small for sixty ticks to read, and has none;
// - when drawing fails the well stands as it is, an empty instrument with no
//   caption. There is no still fallback;
// - the faces load in the order a reader meets them: those on or near the
//   screen first, two at a time so that they do not share the connection
//   with faces far below, and then the rest down the page, each taken ahead
//   as the reader scrolls toward it. A face's own files load together.
// Each well's data-state becomes "drawn" or "failed", which the tests read.
import { renderWatchFace } from "/assets/wff_web.js";

const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");

async function fetchOk(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  return r;
}

async function loadTree(tree) {
  const map = await (await fetchOk(`${tree}resources.json`)).json();
  const bytes = async (key, path) => [key, await (await fetchOk(`${tree}${path}`)).arrayBuffer()];
  const [xml, assets, strings] = await Promise.all([
    fetchOk(`${tree}${map.xml}`).then((r) => r.text()),
    Promise.all(map.assets.map((a) => bytes(a.key, a.path))),
    Promise.all((map.strings ?? []).map((s) => bytes(s, s))),
  ]);
  return { xml, assets: new Map([...assets, ...strings]) };
}

// A tree is fetched once, however many of the page's wells draw it.
const trees = new Map();
function tree(url) {
  if (!trees.has(url)) trees.set(url, loadTree(url));
  return trees.get(url);
}

function ticks(dial) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "-100 -100 200 200");
  svg.setAttribute("aria-hidden", "true");
  svg.classList.add("ticks");
  for (let i = 0; i < 60; i++) {
    const a = (i / 60) * 2 * Math.PI;
    const five = i % 5 === 0;
    const r2 = five ? 95.5 : 97.4;
    const l = document.createElementNS(ns, "line");
    l.setAttribute("x1", (99 * Math.sin(a)).toFixed(2));
    l.setAttribute("y1", (-99 * Math.cos(a)).toFixed(2));
    l.setAttribute("x2", (r2 * Math.sin(a)).toFixed(2));
    l.setAttribute("y2", (-r2 * Math.cos(a)).toFixed(2));
    l.setAttribute("stroke", "currentColor");
    l.setAttribute("stroke-width", five ? "0.8" : "0.45");
    svg.appendChild(l);
  }
  dial.appendChild(svg);
}

async function draw(canvas) {
  const dial = canvas.parentElement;
  const well = dial.parentElement;
  const forms = well.querySelector(".forms");
  try {
    if (well.classList.contains("well-large")) ticks(dial);
    const face = await tree(canvas.dataset.face);
    const side = Math.max(1, Math.round(dial.getBoundingClientRect().width * devicePixelRatio));
    let ambient = false;
    let visible = true;
    const options = () => ({
      ambient,
      visible,
      animate: visible && !reduced.matches && !loading,
      time: reduced.matches || loading ? new Date() : undefined,
      ambientTransitionDurationMs: reduced.matches ? 0 : undefined,
    });
    const result = await renderWatchFace(canvas, {
      xml: face.xml,
      assets: face.assets,
      width: side,
      height: side,
      dataSources: JSON.parse(canvas.dataset.sample || "{}"),
      ...options(),
      onError: () => { well.dataset.state = "failed"; },
    });
    well.dataset.state = "drawn";
    well.dataset.visible = "true";
    // A step waits for the one before it, so that a slow draw gathers no
    // queue behind it.
    let stepped = Promise.resolve();
    let stepping = false;
    const turn = {
      step: () => {
        if (stepping || !visible || reduced.matches) return;
        stepping = true;
        stepped = result.update({ time: new Date() }).catch(() => {}).finally(() => { stepping = false; });
      },
      free: () => stepped.then(() => result.update(options())),
    };
    drawn.push(turn);
    if (!loading) turn.free();
    new ResizeObserver(() => {
      const now = Math.max(1, Math.round(dial.getBoundingClientRect().width * devicePixelRatio));
      if (now !== canvas.width) result.update({ width: now, height: now });
    }).observe(dial);
    new IntersectionObserver(([seen]) => {
      if (seen.isIntersecting === visible) return;
      visible = seen.isIntersecting;
      well.dataset.visible = String(visible);
      result.update(options());
    }).observe(canvas);
    setInterval(() => { if (reduced.matches && visible) result.update({ time: new Date() }); }, 60_000);
    reduced.addEventListener("change", () => result.update(options()));
    if (forms) {
      const buttons = [...forms.querySelectorAll("button[data-form]")];
      forms.hidden = false;
      for (const button of buttons) {
        button.addEventListener("click", async () => {
          const chosen = button.dataset.form === "ambient";
          if (chosen === ambient) return;
          ambient = chosen;
          for (const b of buttons) b.setAttribute("aria-pressed", String(b === button));
          await result.update({ ambient });
          well.dataset.ambient = String(ambient);
        });
      }
    }
  } catch (e) {
    well.dataset.state = "failed";
    console.error(e);
  }
}

// The faces wait in the page's order; one on or near the screen goes first.
// A face holds its turn until it is drawn, or for SLOT_MS at most, so that a
// face whose files stall does not hold back the rest; it goes on loading.
// The page is settled once every face is drawn or has failed.
// While any is still loading, those drawn step once a second. A face is
// loading until it is drawn or has failed, or has given up its turn.
let loading = true;
const drawn = [];
const turns = [];
const stepper = setInterval(() => { for (const face of drawn) face.step(); }, 1000);
const waiting = [...document.querySelectorAll("canvas[data-face]")];
const near = new Set();
const drawing = [];
const AT_ONCE = 2;
const SLOT_MS = 15_000;
let running = 0;
let allStarted;
const started = new Promise((r) => { allStarted = r; });
const seen = new IntersectionObserver((entries) => {
  for (const e of entries) {
    if (e.isIntersecting) near.add(e.target);
    else near.delete(e.target);
  }
  pump();
}, { rootMargin: "100% 0px" });
function pump() {
  while (running < AT_ONCE && waiting.length) {
    const i = Math.max(0, waiting.findIndex((c) => near.has(c)));
    const [canvas] = waiting.splice(i, 1);
    seen.unobserve(canvas);
    running++;
    const done = draw(canvas);
    drawing.push(done);
    const turn = Promise.race([done, new Promise((r) => setTimeout(r, SLOT_MS))]);
    turns.push(turn);
    turn.then(() => {
      running--;
      pump();
    });
  }
  if (!waiting.length) allStarted();
}
for (const canvas of waiting) seen.observe(canvas);
// The observer first answers when the page is next drawn; a page that is not
// drawn yet, as a tab opened behind another, starts in the page's order.
setTimeout(pump, 1000);
if (!waiting.length) allStarted();
await started;
await Promise.all(turns);
loading = false;
clearInterval(stepper);
for (const face of drawn) face.free();
await Promise.all(drawing);
document.documentElement.dataset.faces = "settled";
