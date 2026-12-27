// Export both editions from the checked-in guide and fonts at one Git revision.
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { basename, dirname, extname, join, relative, resolve, sep } from "node:path";
import { chromium } from "./chromium.mjs";
import { serve } from "./serve.mjs";

const source = "guides/the-first-turn.html";
const site = "https://escapewheel.org/";
const fontTypes = new Map([[".woff2", "font/woff2"], [".ttf", "font/ttf"]]);
const git = (args, cwd = process.cwd()) =>
  execFileSync("git", args, { cwd, maxBuffer: 8 * 1024 * 1024 });

async function exportGuide(destination) {
  const root = await realpath(git(["rev-parse", "--show-toplevel"]).toString().trim());
  const revision = git(["rev-parse", "HEAD"], root).toString().trim();
  const parent = await realpath(dirname(resolve(destination)));
  const out = join(parent, basename(resolve(destination)));
  const fromRoot = relative(root, out);
  if (fromRoot !== ".." && !fromRoot.startsWith(".." + sep)) {
    throw new Error("Keep the exported guide outside the checkout.");
  }

  const html = git(["show", revision + ":" + source], root);
  const fonts = git(["ls-tree", "-r", "-z", "--name-only", revision, "design/fonts/"], root)
    .toString().split("\0").filter(path => fontTypes.has(extname(path)));
  const routes = {
    ["/" + source]: () => ["text/html; charset=utf-8", html],
    ...Object.fromEntries(fonts.map(path => [
      "/" + path, () => [fontTypes.get(extname(path)), git(["show", revision + ":" + path], root)],
    ])),
  };
  const empty = await mkdtemp(join(parent, ".first-turn-"));
  let server;
  let browser;
  try {
    server = await serve(empty, { routes });
    // The full Chromium build loads the guide's web fonts for printing.
    browser = await chromium.launch({ channel: "chromium" });
    const context = await browser.newContext({ javaScriptEnabled: false, serviceWorkers: "block" });
    let failed = false;
    await context.route("**/*", route => {
      const url = new URL(route.request().url());
      if (url.protocol === "data:" ||
          (url.origin === server.origin && Object.hasOwn(routes, decodeURIComponent(url.pathname)))) {
        return route.continue();
      }
      failed = true;
      return route.abort();
    });
    const page = await context.newPage();
    page.on("requestfailed", () => { failed = true; });
    page.on("response", response => { if (!response.ok()) failed = true; });
    await page.emulateMedia({ media: "print" });
    await page.goto(server.origin + "/" + source, { waitUntil: "networkidle" });
    await page.evaluate(async base => {
      // Printed links must lead to the site, even when the guide loads locally.
      for (const link of document.querySelectorAll("a[href]")) {
        const href = link.getAttribute("href").trim();
        if (!href || href.startsWith("#")) continue;
        const url = new URL(href, base);
        if (["https:", "http:", "mailto:"].includes(url.protocol)) link.setAttribute("href", url.href);
      }
      // Margin boxes can use a font that the body never loads.
      await Promise.all([...document.fonts].map(face => face.load()));
      await document.fonts.ready;
    }, site + source);
    const pdf = await page.pdf({ format: "Letter", preferCSSPageSize: true, printBackground: true });
    const text = await page.evaluate(() => {
      for (const link of document.querySelectorAll("a[href]")) {
        const href = link.getAttribute("href");
        if (/^(https?:|mailto:)/.test(href) && link.textContent.trim() !== href) {
          const address = document.createElement("span");
          address.style.setProperty("text-transform", "none", "important");
          address.textContent = " (" + href + ")";
          if (link.ownerSVGElement) link.ownerSVGElement.after(address);
          else link.append(address);
        }
      }
      return document.body.innerText.trim().replace(/\n{3,}/g, "\n\n");
    });
    if (failed || !text) throw new Error("The guide has no text or a print resource could not load.");

    await mkdir(out, { mode: 0o700 });
    try {
      await writeFile(join(out, "Guide.pdf"), pdf, { mode: 0o600 });
      await writeFile(join(out, "Guide.txt"), text + "\n", { mode: 0o600 });
    } catch (error) {
      await rm(out, { recursive: true, force: true });
      throw error;
    }
    console.log("guide-source " + revision);
  } finally {
    await browser?.close();
    server?.close();
    await rm(empty, { recursive: true, force: true });
  }
}

if (process.argv.length !== 3) {
  console.error("usage: node tools/frames/first-turn-guide.mjs <new private directory>");
  process.exitCode = 2;
} else {
  await exportGuide(process.argv[2]);
}
