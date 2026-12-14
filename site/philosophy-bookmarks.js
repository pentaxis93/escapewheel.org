function followBookmark() {
  const bookmark = document.getElementById(location.hash.slice(1));
  if (bookmark?.matches("[data-moved-fragment]")) {
    const link = bookmark.closest("a");
    if (link) location.replace(link.href);
  }
}

followBookmark();
window.addEventListener("hashchange", followBookmark);
