// Set the numbers into the Statistics page from its two public counts files.
const article = document.querySelector(".statistics[data-counts]");
const number = new Intl.NumberFormat("en-US");
const fields = ["rotations", "witnesses"];

function count(value) {
  if (!Number.isInteger(value) || value < 0) throw new TypeError("Invalid count");
  return value;
}

function countText(value) {
  return number.format(count(value));
}

function labelText(value) {
  if (typeof value !== "string") throw new TypeError("Invalid label");
  return value;
}

function tableBody(list) {
  return article.querySelector(`[data-list="${list}"] tbody`);
}

function labelCell(label) {
  const cell = document.createElement("th");
  cell.scope = "row";
  cell.textContent = labelText(label);
  return cell;
}

function tableRows(rows, label, columns) {
  if (!Array.isArray(rows)) throw new TypeError("Invalid list");
  const fragment = document.createDocumentFragment();
  for (const row of rows) {
    const tr = document.createElement("tr");
    tr.append(labelCell(label(row)));
    for (const column of columns) {
      const cell = document.createElement("td");
      cell.textContent = countText(row[column]);
      tr.append(cell);
    }
    fragment.append(tr);
  }
  return fragment;
}

function displayName(type) {
  const names = typeof Intl.DisplayNames === "function"
    ? new Intl.DisplayNames("en", { type, fallback: "none" })
    : null;
  return code => {
    if (labelText(code) === "") return article.dataset.wordNotKnown;
    try {
      return names?.of(code) ?? code;
    } catch {
      return code;
    }
  };
}

function named({ kind, name }) {
  const category = labelText(kind);
  return labelText(name) === "" ? category : `${category} · ${name}`;
}

function setSite(data) {
  const { totals, kinds, forms, days, breakdowns } = data;
  const totalText = fields.map(field => countText(totals[field]));
  const rotations = ["rotations"];
  const witnesses = ["witnesses"];
  const countryName = displayName("region");
  const languageName = displayName("language");
  if (!Array.isArray(days)) throw new TypeError("Invalid days");
  const newestFirst = [...days].sort((a, b) => b.day.localeCompare(a.day));
  const tables = [
    ["kinds", kinds, row => row.kind, rotations],
    ["forms", forms, row => row.form, fields],
    ["days", newestFirst, row => row.day, fields],
    ["names", breakdowns.names, named, rotations],
    ["sources", breakdowns.sources, named, fields],
    ["countries", breakdowns.countries.list, row => countryName(row.country), fields],
    ["languages", breakdowns.languages, row => languageName(row.language), fields],
    ["devices", breakdowns.devices, row => row.device, witnesses],
  ].map(([list, rows, label, columns]) => [tableBody(list), tableRows(rows, label, columns)]);

  for (const [i, field] of fields.entries()) {
    article.querySelector(`.statistics-total [data-count="${field}"]`).textContent = totalText[i];
  }
  for (const [body, rows] of tables) body.replaceChildren(rows);
}

function part(label, value) {
  const detail = document.createElement("small");
  detail.className = "statistics-part";
  detail.textContent = `${label} ${countText(value)}`;
  return detail;
}

// A page's own addresses, then the one it had before, whose counts are its.
function pageNumbers(addresses, pages, former = []) {
  const records = [...addresses, ...former].filter(address => Object.hasOwn(pages, address)).map(address => pages[address]);
  const kinds = new Map();
  for (const record of records) {
    const listed = record.kinds;
    if (!listed || typeof listed !== "object" || Array.isArray(listed)) throw new TypeError("Invalid kinds");
    for (const [kind, rotations] of Object.entries(listed)) {
      kinds.set(kind, (kinds.get(kind) ?? 0) + count(rotations));
    }
  }
  return fields.map(field => {
    const total = records.reduce((sum, record) => sum + count(record[field]), 0);
    const twin = records.reduce((sum, record) => sum + count(record.twin[field]), 0);
    const values = [countText(total)];
    if (field === "rotations") {
      for (const [kind, rotations] of kinds) values.push(part(kind, rotations));
    }
    values.push(part("twin", twin));
    if (addresses.length > 1) {
      const face = addresses[1];
      values.push(part(article.dataset.wordFace, Object.hasOwn(pages, face) ? pages[face][field] : 0));
    }
    return values;
  });
}

// Use the same fragment as the renderer for a page's row.
function rowId(address) {
  return address === "/" ? "page-home" : `page-${address.replace(/^\/+|\/+$/g, "").replaceAll("/", "-")}`;
}

function setRow(row, values) {
  for (const [i, field] of fields.entries()) {
    row.querySelector(`[data-count="${field}"]`).replaceChildren(...values[i]);
  }
}

function canonicalCoursePath(address) {
  if (address === "/course/") return true;
  const match = /^\/course\/lessons\/([1-9][0-9]{0,9})\/$/.exec(address);
  return match !== null && Number(match[1]) <= 4294967295;
}

function setPages({ pages }) {
  if (!pages || typeof pages !== "object" || Array.isArray(pages)) throw new TypeError("Invalid pages");
  const body = tableBody("pages");
  const kept = new Set();
  const ids = new Set();
  const updates = Array.from(body.rows, row => {
    const addresses = row.dataset.addresses.split(" ");
    const former = row.dataset.former ? [row.dataset.former] : [];
    for (const address of [...addresses, ...former]) kept.add(address);
    ids.add(row.id);
    return [row, pageNumbers(addresses, pages, former)];
  });
  const added = document.createDocumentFragment();
  for (const address of Object.keys(pages)) {
    if (kept.has(address)) continue;
    const course = address === "/course" || address.startsWith("/course/");
    if (course && (!article.dataset.courseOrigin || !canonicalCoursePath(address))) continue;
    const row = document.createElement("tr");
    const id = rowId(address);
    if (!ids.has(id)) {
      row.id = id;
      ids.add(id);
    }
    row.dataset.addresses = address;
    const label = labelCell(address);
    if (course) {
      const link = document.createElement("a");
      link.href = article.dataset.courseOrigin + address;
      link.textContent = address === "/course/" ? "Guided Practice" : `Lesson ${address.split("/")[3]}`;
      label.replaceChildren(link);
    }
    row.append(label);
    for (const field of fields) row.insertCell().dataset.count = field;
    setRow(row, pageNumbers([address], pages));
    added.append(row);
  }

  for (const [row, values] of updates) setRow(row, values);
  body.append(added);
}

async function update(file, fill) {
  try {
    const response = await fetch(`${article.dataset.counts}/${file}.json`, {
      referrerPolicy: "no-referrer",
      credentials: "omit",
      mode: "same-origin",
      redirect: "error",
    });
    if (response.status !== 200) return false;
    const data = await response.json();
    if (data?.contract !== 1) return false;
    fill(data);
    return true;
  } catch {
    return false;
  }
}

const [site, pages] = await Promise.all([update("site", setSite), update("pages", setPages)]);
const complete = site && pages;
article.querySelector("[data-no-counts]").hidden = complete;
document.documentElement.dataset.statistics = complete ? "set" : "none";
