// The local proof page uses the same content-address rule as the published
// site. Its module is hashed after its renderer import has been rewritten.
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

export async function proofAssets(root) {
  const files = new Map();
  const asset = (stem, body) => {
    const hash = createHash("sha256").update(body).digest("hex").slice(0, 12);
    const path = `/assets/${stem}-${hash}.js`;
    files.set(path, body);
    return path;
  };
  const renderer = asset("wff_web", await readFile(join(root, "vendor/wff_web/dist/index.js")));
  const source = await readFile(join(root, "proof/proof.js"), "utf8");
  const script = asset("proof", Buffer.from(source.replace('"../vendor/wff_web/dist/index.js"', JSON.stringify(renderer))));
  const page = await readFile(join(root, "proof/index.html"), "utf8");
  files.set("/proof/index.html", Buffer.from(page.replace('src="proof.js"', `src="${script}"`)));
  return files;
}
