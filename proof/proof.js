// face-code's proof page: one kept face drawn from its tree by the pinned
// wff_web bundle, at the watch's pixel size. It loads nothing from outside.
//
//   ?tree=<path to a tree, relative to this page>   (default ../faces/salt-and-void/face)
//   &w=<width>&h=<height>                           the watch's pixel size (default 456)
//   &mode=live                                      the browser's clock, moving (the default)
//   &mode=fixed&t=<epoch ms>&tz=<IANA zone>&h24=<1|0>&locale=<tag>
//        &ambient=<1|0>&elapsed=<ms>
//   In either: &atd=<ms> (the measured transition into always-on),
//        &config=<JSON> (the face's user configuration) and &data=<JSON>
//        (neutral sample data for the device's data sources).
//   &mode=driver                                    window.faceProof.draw(...) for tools/frames

import { renderWatchFace } from "../vendor/wff_web/dist/index.js";

const params = new URLSearchParams(location.search);
const tree = params.get("tree") ?? "../faces/salt-and-void/face";
const width = Number(params.get("w") ?? 456);
const height = Number(params.get("h") ?? 456);
const canvas = document.getElementById("face");
canvas.width = width;
canvas.height = height;

async function fetchOk(path) {
  const r = await fetch(path);
  if (!r.ok) throw new Error(`${path}: ${r.status}`);
  return r;
}

async function loadTree() {
  const map = await (await fetchOk(`${tree}/resources.json`)).json();
  const xml = await (await fetchOk(`${tree}/${map.xml}`)).text();
  const assets = new Map();
  for (const a of map.assets) assets.set(a.key, await (await fetchOk(`${tree}/${a.path}`)).arrayBuffer());
  for (const s of map.strings) assets.set(s, await (await fetchOk(`${tree}/${s}`)).arrayBuffer());
  return { xml, assets };
}

// The face's XML with elements taken out, by their place in document order
// (the root is 0), as the measures number them.
function strip(xml, remove, onlyAnimation) {
  if (!remove?.length && onlyAnimation === undefined) return xml;
  const doc = new DOMParser().parseFromString(xml, "text/xml");
  const all = Array.from(doc.getElementsByTagName("*"));
  const out = new Set((remove ?? []).map(i => all[i]).filter(Boolean));
  if (onlyAnimation !== undefined) {
    for (const [i, el] of all.entries()) if (el.tagName === "Animation" && i !== onlyAnimation) out.add(el);
  }
  for (const el of out) el.remove();
  return new XMLSerializer().serializeToString(doc);
}

// A JSON value given in the address as text, or by the driver as an object.
function json(v) {
  if (v === undefined || v === null || v === "") return undefined;
  return typeof v === "string" ? JSON.parse(v) : v;
}

function fixedOptions(p, face) {
  return {
    xml: strip(face.xml, p.remove, p.onlyAnimation),
    assets: face.assets,
    width,
    height,
    time: new Date(Number(p.t)),
    timeZone: p.tz || undefined,
    is24Hour: p.h24 === undefined ? undefined : Boolean(Number(p.h24)),
    locale: p.locale || undefined,
    ambient: Boolean(Number(p.ambient ?? 0)),
    elapsedMs: Number(p.elapsed ?? 0),
    ambientTransitionDurationMs: p.atd === undefined ? undefined : Number(p.atd),
    configuration: json(p.config),
    dataSources: json(p.data),
    animate: false,
  };
}

function report(e) {
  document.getElementById("error").textContent = String(e?.stack ?? e);
  throw e;
}

async function main() {
  const face = await loadTree();
  const mode = params.get("mode") ?? "live";
  if (mode === "fixed") {
    document.body.classList.add("fixed");
    await renderWatchFace(canvas, fixedOptions(Object.fromEntries(params), face));
  } else if (mode === "driver") {
    document.body.classList.add("driver");
    window.faceProof = {
      ready: true,
      // Draws one frame from scratch and returns the canvas as a PNG data URL.
      async draw(p) {
        const result = await renderWatchFace(canvas, fixedOptions(p, face));
        result.stop();
        return canvas.toDataURL("image/png");
      },
      // For each Animation, the face drawn with that Animation alone at one
      // instant and four points of its timeline: driven when the drawings
      // differ, so that wff_web's elapsedMs moves it.
      async probe(p) {
        const all = Array.from(new DOMParser().parseFromString(face.xml, "text/xml").getElementsByTagName("*"));
        const out = [];
        for (const [index, el] of all.entries()) {
          if (el.tagName !== "Animation") continue;
          const duration = Number(el.getAttribute("duration") ?? 0) * 1000;
          const span = duration > 0 ? duration : 1000;
          const at = async elapsed => this.draw({ ...p, elapsed, onlyAnimation: index });
          const first = await at(0);
          let driven = false;
          for (const e of [span / 4, span / 2, span * 0.75]) {
            if ((await at(e)) !== first) {
              driven = true;
              break;
            }
          }
          out.push({ index, duration_ms: duration, driven });
        }
        return out;
      },
    };
  } else {
    const atd = params.get("atd");
    let ambient = false;
    const result = await renderWatchFace(canvas, {
      xml: face.xml,
      assets: face.assets,
      width,
      height,
      animate: true,
      ambientTransitionDurationMs: atd === null ? undefined : Number(atd),
      configuration: json(params.get("config")),
      dataSources: json(params.get("data")),
      onError: report,
    });
    document.getElementById("ambient").addEventListener("click", async () => {
      ambient = !ambient;
      await result.update({ ambient });
    });
  }
}

main().catch(report);
