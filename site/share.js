// The share action under an entry's data: one button, which hands the
// entry's address to the device's own share sheet where there is one, and
// otherwise copies it. Nothing is sent to any share service.
//
//   <p class="share"><button type="button" hidden>Share this entry</button>
//     <span role="status"></span></p>
//
// The rules:
// - what is shared is the entry's canonical address and its title;
// - the button keeps one name, Share this entry, on a phone and on a
//   desktop alike, so that it says the entry itself is what is shared;
// - where the device has a share sheet (the Web Share API), the button
//   opens it; a sheet the reader closes is no failure;
// - where it has none but can copy, the button copies the address, and
//   after copying its status says "Link copied" for a few seconds;
// - where the device can do neither, or without script, the button stays
//   hidden. Its paragraph keeps its height either way.
const COPIED_FOR = 4000;

for (const share of document.querySelectorAll(".share")) {
  const button = share.querySelector("button");
  const status = share.querySelector("[role=status]");
  const url = document.querySelector("link[rel=canonical]")?.href ?? location.href;
  const title = document.title;
  const sheet = typeof navigator.share === "function";
  const copies = typeof navigator.clipboard?.writeText === "function";
  if (!sheet && !copies) continue;
  button.hidden = false;
  let clearing;
  button.addEventListener("click", async () => {
    try {
      if (sheet) {
        await navigator.share({ title, url });
        return;
      }
      await navigator.clipboard.writeText(url);
      status.textContent = "Link copied";
    } catch (e) {
      if (e.name === "AbortError") return;
      status.textContent = "Not copied";
      console.error(e);
    }
    clearTimeout(clearing);
    clearing = setTimeout(() => { status.textContent = ""; }, COPIED_FOR);
  });
}
document.documentElement.dataset.share = "ready";
