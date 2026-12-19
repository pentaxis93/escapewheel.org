// The foot's number of witnesses, from the host's public counts. The course
// reader serves it to its own pages; the site's pages carry no count.
const link = document.querySelector("a.count[data-counts]");

async function setCount(link) {
  try {
    const response = await fetch(`${link.dataset.counts}/pages.json`, {
      referrerPolicy: "no-referrer",
      credentials: "omit",
      mode: "same-origin",
      redirect: "error",
    });
    if (response.status !== 200) return false;
    const data = await response.json();
    if (data?.contract !== 1 || !data.pages || typeof data.pages !== "object" || Array.isArray(data.pages)) return false;

    const witnesses = link.dataset.addresses.split(" ").map(address =>
      Object.hasOwn(data.pages, address) ? data.pages[address]?.witnesses : 0);
    if (!witnesses.every(n => Number.isInteger(n) && n >= 0)) return false;

    const number = document.createElement("span");
    number.textContent = witnesses.reduce((sum, n) => sum + n, 0).toLocaleString("en-US");
    link.append(" ", number);
    return true;
  } catch {
    return false;
  }
}

if (link) {
  document.documentElement.dataset.count = await setCount(link) ? "set" : "none";
}
