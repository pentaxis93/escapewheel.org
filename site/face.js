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
// - under reduced motion it draws the current instant once a minute;
// - a face has two forms, the active and the ambient, and a large well's
//   control names both and shows which is chosen. A face starts active.
//   Choosing a form sets wff_web's ambient mode and redraws at once, under
//   reduced motion too, where the face's transition between its forms is
//   skipped, since nothing animates. The control stays hidden without script;
// - a large well's dial carries a minute track round it; a small one is too
//   small for sixty ticks to read, and has none;
// - when drawing fails the well stands as it is, an empty instrument with no
//   caption. There is no still fallback.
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
  const xml = await (await fetchOk(`${tree}${map.xml}`)).text();
  const assets = new Map();
  for (const a of map.assets) assets.set(a.key, await (await fetchOk(`${tree}${a.path}`)).arrayBuffer());
  for (const s of map.strings ?? []) assets.set(s, await (await fetchOk(`${tree}${s}`)).arrayBuffer());
  return { xml, assets };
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
  if (well.classList.contains("well-large")) ticks(dial);
  try {
    const face = await loadTree(canvas.dataset.face);
    const side = Math.max(1, Math.round(dial.getBoundingClientRect().width * devicePixelRatio));
    let ambient = false;
    let visible = true;
    const options = () => ({
      ambient,
      visible,
      animate: visible && !reduced.matches,
      time: reduced.matches ? new Date() : undefined,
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

await Promise.all([...document.querySelectorAll("canvas[data-face]")].map(draw));
document.documentElement.dataset.faces = "settled";
