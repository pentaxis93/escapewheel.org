// The review pack: every page of a rendered site, the specimen included when
// the preview rendered it, shot at 390 px (at twice the pixels, as a phone)
// and 1280 px wide, in the light and the dark theme, into a folder outside
// the repository, for the liaison. The faces in these stills are for review
// and never site content. Chromium's full build is used, since its headless
// shell refuses @font-face sources.
//
// Usage: node tools/frames/pack.mjs <rendered site> <out folder>

import { mkdir, readdir, stat } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "./chromium.mjs";
import { serve } from "./serve.mjs";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const [site, out] = process.argv.slice(2);
if (!site || !out) {
  console.error("usage: node tools/frames/pack.mjs <rendered site> <out folder>");
  process.exit(2);
}
if (resolve(out).startsWith(root + "/")) {
  console.error("pack.mjs: the out folder must be outside the repository");
  process.exit(2);
}

async function pages(dir) {
  const found = [];
  for (const name of await readdir(dir)) {
    const path = join(dir, name);
    if ((await stat(path)).isDirectory()) found.push(...(await pages(path)));
    else if (name === "index.html") found.push("/" + relative(site, dir).replace(/\\/g, "/") + (dir === resolve(site) ? "" : "/"));
  }
  return found;
}

await mkdir(out, { recursive: true });
const server = await serve(site);
const browser = await chromium.launch({ channel: "chromium" });
const list = (await pages(resolve(site))).map(p => p.replace(/^\/+/, "/"));
for (const path of list) {
  for (const width of [390, 1280]) {
    for (const scheme of ["light", "dark"]) {
      const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: width < 500 ? 2 : 1, colorScheme: scheme });
      await page.goto(server.origin + path);
      await page.waitForFunction(() => document.documentElement.dataset.faces === "settled", null, { timeout: 60000 });
      await page.evaluate(() => document.fonts.ready);
      const name = (path === "/" ? "home" : path.replace(/^\/|\/$/g, "").replace(/\//g, "-")) + `-${scheme}-${width}.png`;
      await page.screenshot({ path: join(out, name), fullPage: true });
      console.log(join(out, name));
      await page.close();
    }
  }
}
await browser.close();
server.close();
