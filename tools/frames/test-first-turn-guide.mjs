import { strict as assert } from "node:assert";
import { execFileSync, spawnSync } from "node:child_process";
import { access, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(new URL("first-turn-guide.mjs", import.meta.url));
const font = new URL("../../design/fonts/SourceSerif4-Regular.ttf", import.meta.url);
const scratch = await mkdtemp(join(tmpdir(), "first-turn-guide-test-"));
const source = join(scratch, "source");
const guide = join(source, "guides/the-first-turn.html");
const fontName = "fixture privée.ttf";
const fontPath = join(source, "design/fonts", fontName);
const git = (...args) => execFileSync("git", args, {
  cwd: source,
  env: { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" },
}).toString().trim();
const exportTo = out => spawnSync(process.execPath, [script, out], {
  cwd: source, encoding: "utf8", timeout: 120_000,
});
const relativeLink = "https://escapewheel.org/entries/2-calx/#MixedCase";
const absoluteLink = "https://escapewheel.org/entries/6-interval/#Clear";
const html = (resource = encodeURIComponent(fontName), extra = "") => `<!doctype html>
<meta charset="utf-8">
<title>An invented guide</title>
<style>
@font-face {
  font-family: FixtureSerif;
  src: url("../design/fonts/${resource}");
}
@page { size: Letter; margin: .6in; }
body { font: 12pt FixtureSerif; }
h1 { break-after: page; }
p { text-transform: uppercase; }
</style>
<h1>Invented cover</h1>
<p><a href="/entries/2-calx/#MixedCase">A relative address</a></p>
<p><a href="${absoluteLink}">An absolute address</a></p>
${extra}
`;

try {
  await mkdir(join(source, "guides"), { recursive: true });
  await mkdir(join(source, "design/fonts"), { recursive: true });
  await copyFile(font, fontPath);
  git("init", "-q");
  const commit = async contents => {
    await writeFile(guide, contents);
    git("-c", "core.excludesFile=/dev/null", "add", "--", "guides", "design");
    git("-c", "user.name=Guide fixture", "-c", "user.email=guide-fixture@example.org",
      "-c", "core.hooksPath=/dev/null", "commit", "-qm", "Keep an invented guide");
    return git("rev-parse", "HEAD");
  };
  const revision = await commit(html());
  await writeFile(guide, "<p>Uncommitted replacement text</p>");
  await writeFile(fontPath, "An uncommitted replacement font");

  const out = join(scratch, "exported");
  const result = exportTo(out);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "guide-source " + revision + "\n");
  const text = await readFile(join(out, "Guide.txt"), "utf8");
  const pdf = await readFile(join(out, "Guide.pdf"), "latin1");
  assert(text.includes("Invented cover"));
  assert(!text.includes("Uncommitted replacement text"));
  for (const link of [relativeLink, absoluteLink]) {
    assert(text.includes(link), text);
    assert(pdf.includes("/URI (" + link + ")"), link);
  }
  assert.equal([...pdf.matchAll(/\/MediaBox \[0 0 612 792\]/g)].length, 2);
  assert.match(pdf, /\/BaseFont \/[A-Z]+\+SourceSerif4-Regular/);
  assert.match(pdf, /\/FontFile2\b/);

  assert.equal(exportTo(out).status, 1);
  assert.equal(await readFile(join(out, "Guide.txt"), "utf8"), text);
  assert.equal(await readFile(join(out, "Guide.pdf"), "latin1"), pdf);
  const inside = join(source, "inside");
  assert.equal(exportTo(inside).status, 1);
  await assert.rejects(access(inside), { code: "ENOENT" });

  await copyFile(font, fontPath);
  await commit(html("missing.ttf"));
  const missing = join(scratch, "missing");
  assert.equal(exportTo(missing).status, 1);
  await assert.rejects(access(missing), { code: "ENOENT" });

  await commit(html(encodeURIComponent(fontName), '<img src="https://example.invalid/blocked.png">'));
  const blocked = join(scratch, "blocked");
  assert.equal(exportTo(blocked).status, 1);
  await assert.rejects(access(blocked), { code: "ENOENT" });
} finally {
  await rm(scratch, { recursive: true, force: true });
}
console.log("The First Turn guide export passes.");
