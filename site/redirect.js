// Leads an old address to the new one with the bookmark it was opened at. The
// page's own refresh, which a reader without scripts follows, drops it.
const refresh = document.querySelector('meta[http-equiv="refresh"]');
const target = refresh?.content.replace(/^\s*\d+\s*;\s*url=/i, "");
if (target) {
  const to = new URL(target, location.href);
  if (location.hash) to.hash = location.hash;
  if (to.origin === location.origin) location.replace(to);
}
