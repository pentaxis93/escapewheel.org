// Compare a base render with the inactive candidate, including phone layouts.
// Usage: node tools/frames/compare-dormant.mjs BASE_RENDER CANDIDATE_RENDER
import { readFile, readdir } from 'node:fs/promises';
import { join, relative, resolve } from 'node:path';
import { chromium } from './chromium.mjs';
import { serve } from './serve.mjs';

if (process.argv.length !== 4) throw new Error('Supply both rendered trees');
const [base, candidate] = process.argv.slice(2).map(path => resolve(path));
async function files(dir, root = dir) {
  const result = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) result.push(...await files(path, root));
    else if (entry.isFile()) result.push(relative(root, path));
  }
  return result.sort();
}
const oldCss = JSON.parse(await readFile(join(base, '.site-assets.json')))["assets/site.css"];
const newCss = JSON.parse(await readFile(join(candidate, '.site-assets.json')))["assets/site.css"];
const oldFiles = (await files(base)).filter(path => path !== oldCss);
const newFiles = (await files(candidate)).filter(path => path !== newCss);
if (JSON.stringify(oldFiles) !== JSON.stringify(newFiles)) throw new Error('Rendered paths differ beyond the stylesheet');
for (const path of oldFiles) {
  const normalize = data => Buffer.from(data.toString('latin1').replaceAll(oldCss, 'STYLESHEET').replaceAll(newCss, 'STYLESHEET'), 'latin1');
  if (!normalize(await readFile(join(base, path))).equals(normalize(await readFile(join(candidate, path))))) throw new Error(`Rendered bytes differ: ${path}`);
}
console.log(`Normalized ${oldFiles.length} files match; stylesheet ${oldCss} -> ${newCss}`);
const before = await serve(base);
const after = await serve(candidate);
const browser = await chromium.launch({ channel: 'chromium', headless: true });
try {
  for (const colorScheme of ['light', 'dark']) for (const width of [360, 390, 1280]) for (const path of ['/', '/wheel/', '/wheel/hub/']) {
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme, reducedMotion: 'reduce' });
    const page = await context.newPage();
    const boxes = async origin => {
      await page.goto(`${origin}${path}`);
      await page.evaluate(() => document.fonts.ready);
      await page.waitForFunction(() => document.documentElement.dataset.faces === 'settled' || !document.querySelector('canvas'), null, { timeout: 60000 });
      return page.evaluate(() => [...document.querySelectorAll('.frame-head, .frame-head nav a, main, .latest, .home-card, .turn, .station-faces a, .frame-foot')].map(el => {
        const r = el.getBoundingClientRect(); return [r.x, r.y, r.width, r.height];
      }));
    };
    const a = await boxes(before.origin); const b = await boxes(after.origin);
    if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(`Layout differs: ${path} ${width} ${colorScheme}`);
    await context.close();
  }
  console.log('All 18 layout comparisons match');
} finally { await browser.close(); before.close(); after.close(); }
