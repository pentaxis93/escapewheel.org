// A face's own page: the browser's full-screen at a press, and the
// screen held awake while the page is shown, asked again each time it
// is shown again, since a browser drops the hold when the page is
// hidden. Where the browser has neither, nothing is said or changed.
const key = document.querySelector(".alone-line .full");
if (key && document.fullscreenEnabled) {
  key.hidden = false;
  key.addEventListener("click", () => document.documentElement.requestFullscreen().catch(() => {}));
}
async function hold() {
  if (!("wakeLock" in navigator) || document.visibilityState !== "visible") return;
  try { await navigator.wakeLock.request("screen"); } catch {}
}
hold();
document.addEventListener("visibilitychange", hold);
