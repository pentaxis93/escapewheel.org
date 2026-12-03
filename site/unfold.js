// Opens Provenance, and any fold within it, for a link to what it
// holds: on arrival and whenever the address changes. The HTML standard
// has the browser do this itself, and not every browser does yet. A
// page works without it: the disclosure is one press away.
function unfold() {
  let id;
  try { id = decodeURIComponent(location.hash.slice(1)); } catch { return; }
  const target = id && document.getElementById(id);
  if (!target) return;
  for (let d = target.closest("details:not([open])"); d; d = d.parentElement?.closest("details:not([open])")) d.open = true;
  target.scrollIntoView();
}
unfold();
addEventListener("hashchange", unfold);
