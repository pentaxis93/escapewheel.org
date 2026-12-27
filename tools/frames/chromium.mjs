// Playwright's Chromium, in the builds the pinned Playwright names. Where Nix is,
// they come from nixpkgs at the commit ffmpeg comes from, so that an update of
// the host's browsers changes nothing here. Elsewhere Playwright finds its own.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const pin = readFileSync(new URL("../song-release/ffmpeg-pin", import.meta.url), "utf8").trim();
const browsers = `(builtins.getFlake "github:NixOS/nixpkgs/${pin}")
  .legacyPackages.\${builtins.currentSystem}.playwright-driver.browsers.override
  { withFirefox = false; withWebkit = false; }`;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = execFileSync(
    "nix", ["--extra-experimental-features", "nix-command flakes",
      "build", "--no-link", "--print-out-paths", "--impure", "--expr", browsers],
    { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] },
  ).trim();
} catch (error) {
  if (error.code !== "ENOENT") throw error;
}

// Playwright reads the path as it loads, so it is imported after.
export const { chromium } = await import("playwright");
