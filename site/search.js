// Searches the site in the reader's browser, from the site's own index.
//
// The index, /assets/search.json, is written by tools/site: one record for
// each page, and for each term of the glossary, with its path, title and
// text, and for an entry its tags, each as its facet's label, its value as
// shown and its value as written. The tags' own pages are not in it.
// Nothing is asked of another host, and nothing typed leaves the browser.
//
// The rules:
// - every word asked must be in a record's title, text or tags for it to be
//   found;
// - letters match whatever their case and without a transliteration's marks,
//   so "sunnata" finds "Suññatā";
// - a record with a tag that holds a word stands above one whose title does,
//   and that above one whose text alone does, so a search for a condition
//   lists first the entries that meet it. A tag is matched by its value, as
//   shown ("mental noise", "five vāyus") or as written ("mental-noise",
//   "five-vayus");
// - each result is the record's title, linked; the tags found, each under
//   its facet's label; and the text round the first word found, with the
//   words marked;
// - the address carries what was asked, as /search/?q=…, so a search can be
//   linked, and an address that asks is answered;
// - the status line says how many were found. It and the field keep their
//   places: the results only ever grow below them.
// The root's data-search becomes "ready" once the index is read, and its
// data-searched what was last answered, which the tests read.
const field = document.getElementById("q");
const status = document.querySelector(".search-status");
const list = document.querySelector(".search-results");

// A letter without its marks and in lowercase, one for one, so that a place
// in the folded text is the same place in the text as written.
const fold = text => Array.from(text, c => (c.normalize("NFD")[0] ?? c).toLowerCase()[0] ?? c).join("");
const words = asked => fold(asked).split(/\s+/).filter(Boolean);

let records = [];

function count(text, word) {
  let n = 0;
  for (let at = text.indexOf(word); at !== -1 && n < 5; at = text.indexOf(word, at + word.length)) n++;
  return n;
}

// Whether a tag's value holds a word, as shown or as written.
const tagged = (tag, word) => tag.folded.includes(word) || tag.written.includes(word);

function find(asked) {
  const found = [];
  for (const [order, r] of records.entries()) {
    let score = 0;
    for (const w of asked) {
      const inTags = r.tags.some(t => tagged(t, w));
      const inTitle = r.foldedTitle.includes(w);
      const inText = count(r.foldedText, w);
      if (!inTags && !inTitle && !inText) { score = 0; break; }
      score += (inTags ? 20 : 0) + (inTitle ? 10 : 0) + inText;
    }
    if (score) found.push({ r, score, order });
  }
  return found.sort((a, b) => b.score - a.score || a.order - b.order).map(f => f.r);
}

// `text` as nodes, with each of the words asked marked where it stands.
function marked(text, asked) {
  const folded = fold(text);
  const spans = [];
  for (const w of asked) {
    for (let at = folded.indexOf(w); at !== -1; at = folded.indexOf(w, at + w.length)) spans.push([at, at + w.length]);
  }
  spans.sort((a, b) => a[0] - b[0]);
  const nodes = [];
  let at = 0;
  for (const [from, to] of spans) {
    if (from < at) continue;
    nodes.push(text.slice(at, from));
    const mark = document.createElement("mark");
    mark.textContent = text.slice(from, to);
    nodes.push(mark);
    at = to;
  }
  nodes.push(text.slice(at));
  return nodes;
}

// The text round the first word found, cut at spaces.
function passage(r, asked) {
  const starts = asked.map(w => r.foldedText.indexOf(w)).filter(at => at !== -1);
  const first = starts.length ? Math.min(...starts) : 0;
  let from = Math.max(0, first - 70);
  let to = Math.min(r.text.length, first + 150);
  if (from > 0) from = r.text.indexOf(" ", from) + 1 || from;
  if (to < r.text.length) to = r.text.lastIndexOf(" ", to) > from ? r.text.lastIndexOf(" ", to) : to;
  return (from > 0 ? "… " : "") + r.text.slice(from, to) + (to < r.text.length ? " …" : "");
}

function answer() {
  const asked = words(field.value);
  const found = asked.length ? find(asked) : [];
  list.replaceChildren(...found.map(r => {
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.href = r.path;
    link.append(...marked(r.title, asked));
    item.append(link);
    // The tags found, each under its facet's label: "Condition: rumination".
    const tags = r.tags.filter(t => asked.some(w => tagged(t, w)));
    if (tags.length) {
      const line = document.createElement("p");
      line.className = "found-tags";
      tags.forEach((t, i) => {
        const label = document.createElement("span");
        label.className = "facet-label";
        label.textContent = `${t.label}:`;
        // A word asked as written, "mental-noise", marks the value whole.
        const whole = asked.some(w => !t.folded.includes(w));
        const value = document.createElement(whole ? "mark" : "span");
        value.append(...(whole ? [t.value] : marked(t.value, asked)));
        line.append(...(i ? [", "] : []), label, " ", value);
      });
      item.append(line);
    }
    const text = document.createElement("p");
    text.append(...marked(passage(r, asked), asked));
    item.append(text);
    return item;
  }));
  status.textContent = !asked.length ? "" : !found.length ? "Nothing found." : `${found.length} found`;
  const address = new URL(location.href);
  if (field.value.trim()) address.searchParams.set("q", field.value.trim());
  else address.searchParams.delete("q");
  history.replaceState(null, "", address);
  document.documentElement.dataset.searched = field.value;
}

field.form.addEventListener("submit", event => { event.preventDefault(); answer(); });
field.value = new URL(location.href).searchParams.get("q") ?? "";
try {
  const response = await fetch("/assets/search.json");
  if (!response.ok) throw new Error(`search.json: ${response.status}`);
  records = (await response.json()).map(r => ({
    ...r,
    foldedTitle: fold(r.title),
    foldedText: fold(r.text),
    tags: (r.tags ?? []).map(([label, value, written]) => ({ label, value, folded: fold(value), written: fold(written) })),
  }));
  field.addEventListener("input", answer);
  answer();
} catch (e) {
  status.textContent = "The index could not be read.";
  console.error(e);
}
document.documentElement.dataset.search = "ready";
