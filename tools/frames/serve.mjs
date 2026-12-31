// A static server on 127.0.0.1 for a directory, with extra routes, for the
// site's cards, proof page, and tests.
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, normalize, resolve, sep } from "node:path";

const types = {
  ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".md": "text/markdown; charset=utf-8", ".csv": "text/csv; charset=utf-8", ".txt": "text/plain; charset=utf-8",
  ".json": "application/json", ".xml": "application/xml", ".svg": "image/svg+xml", ".png": "image/png",
  ".webp": "image/webp", ".jpg": "image/jpeg", ".gif": "image/gif", ".woff2": "font/woff2", ".ttf": "font/ttf", ".otf": "font/otf", ".mp3": "audio/mpeg",
};

// Serves `dir`. `mounts` maps a URL prefix ending in / to another directory,
// or an exact path to a file; `routes` maps a path to a function returning
// [content type, body].
export async function serve(dir, { mounts = {}, routes = {} } = {}) {
  const root = resolve(dir);
  const server = createServer(async (req, res) => {
    let path;
    try {
      path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname));
    } catch {
      res.writeHead(400).end();
      return;
    }
    if (routes[path]) {
      const [type, body] = await routes[path]();
      res.writeHead(200, { "content-type": type }).end(body);
      return;
    }
    let base = root;
    let file = join(root, path);
    for (const [prefix, target] of Object.entries(mounts)) {
      if (prefix.endsWith("/") && path.startsWith(prefix)) {
        base = resolve(target);
        file = join(base, path.slice(prefix.length));
      } else if (path === prefix) {
        base = file = resolve(target);
      }
    }
    if (file !== base && !file.startsWith(base + sep)) {
      res.writeHead(403).end();
      return;
    }
    try {
      if ((await stat(file)).isDirectory()) file = join(file, "index.html");
      res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" }).end(await readFile(file));
    } catch {
      res.writeHead(404).end();
    }
  });
  await new Promise(ok => server.listen(0, "127.0.0.1", ok));
  return { origin: `http://127.0.0.1:${server.address().port}`, close: () => server.close() };
}
