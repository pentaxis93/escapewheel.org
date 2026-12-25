#!/usr/bin/env python3
"""Compares the site published before the wheel-architecture cutover with a
render of the site after it: every old entry and station address still reaches
its page, every old bookmark on a page of the Wheel or to a page's row in
Statistics still stands, every share card an entry named is still served, and
every item of the feed keeps its ID, its publication instant, and its place.

  wheel-cutover.py snapshot --source OLD_SOURCE --pages OLD_PAGES --out MANIFEST
  wheel-cutover.py compare --manifest MANIFEST --render CANDIDATE [--read LIST]

OLD_PAGES is a checkout of the published Pages tree, and OLD_SOURCE one of the
commit its subject names. `snapshot` refuses the pair unless the source, the
feed, and the pages agree. CANDIDATE is a render, or the same files downloaded
from the live site; `--read` writes the path of each file the comparison
opened, one to a line, which is what to download. Both commands read local
files alone. They exit 0 when everything agrees, 1 after naming each problem,
and 2 when an input cannot be read. Python 3.11's standard library alone."""

import argparse
import datetime
import hashlib
import json
import re
import sys
import tomllib
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path

FORMAT = 3
ATOM = "{http://www.w3.org/2005/Atom}"
OLD_ENTRY = re.compile(r"/entries/(\d+)-([a-z0-9]+(?:-[a-z0-9]+)*)/")
OLD_STATION = re.compile(r"/wheel/stations/(\d+)/")
STATION = re.compile(r"/wheel/stations/([^/#?]+)/")
NAMED_ANCHOR = re.compile(r'<a id="([^"]+)"></a>')
MARKDOWN_LINK = re.compile(r"\]\(([^)\s]+)\)")
MARKDOWN_HEADING = re.compile(r"^#+ +(.+?) *$", re.MULTILINE)
# Both in the order they stand: a group may be an anchor or a heading.
TWIN_MARK = re.compile(f"{NAMED_ANCHOR.pattern}|{MARKDOWN_HEADING.pattern}", re.MULTILINE)

# The one pass that is split. Its old bookmark leads to the vāyus, by the
# design's decision; the other half of the old pass is Alchemy. Every other
# old bookmark leads to the stations its pass already held.
SPLIT = {"pass-1-the-body": ["prana", "apana", "samana", "udana", "vyana"]}

# source::unmarked of the site tool: the marks of scholarly transliteration.
UNMARKED = str.maketrans(
    "āáēéīíōóūúḍḥḷṃṇñńṛṣśṭẓź", "aaeeiioouudhlmnnnrsstzz", "ʻʼ")


class Unreadable(Exception):
    """An input that cannot be read, so that nothing can be compared."""


class Page(HTMLParser):
    """What the comparison reads of one HTML page."""

    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.canonicals = []
        self.refreshes = []
        self.robots = []
        self.scripts = []
        self.ids = []
        self.marks = []  # ("id" | "href", value) within <main>, in order
        self.rows = []  # each Statistics row: its addresses, its former one, its ids
        self.cards = []
        self.in_row = False
        self.in_main = False
        self.feed(text)
        self.close()

    def handle_starttag(self, tag, attrs):
        a = {name: value or "" for name, value in attrs}
        if tag == "main":
            self.in_main = True
        if tag == "link" and "canonical" in a.get("rel", "").split():
            self.canonicals.append(a.get("href", ""))
        if tag == "meta" and a.get("http-equiv", "").lower() == "refresh":
            target = re.fullmatch(r"\s*\d+\s*;\s*url=(.+?)\s*",
                                  a.get("content", ""), re.IGNORECASE)
            self.refreshes.append(target.group(1) if target else "")
        if tag == "meta" and a.get("name", "").lower() == "robots":
            self.robots.append(a.get("content", ""))
        if tag == "meta" and a.get("property") == "og:image":
            self.cards.append(a.get("content", ""))
        if tag == "script" and "src" in a:
            self.scripts.append(a["src"])
        if "id" in a:
            self.ids.append(a["id"])
            if self.in_main:
                self.marks.append(("id", a["id"]))
        if self.in_main and tag == "a" and "href" in a:
            self.marks.append(("href", a["href"]))
        if tag == "tr" and "data-addresses" in a:
            # site/statistics.js reads a former address as the whole value.
            addresses = a["data-addresses"].split()
            self.rows.append((addresses, a.get("data-former", ""), []))
            self.in_row = True
        if self.in_row and "id" in a:
            self.rows[-1][2].append(a["id"])

    def handle_endtag(self, tag):
        if tag == "tr":
            self.in_row = False
        if tag == "main":
            self.in_main = False

    def bookmarks(self):
        """The ids within <main>, which is where a reader's bookmark leads."""
        return [v for kind, v in self.marks if kind == "id" and v != "main"]

    def links(self):
        return [v for kind, v in self.marks if kind == "href"]

    def stations(self):
        """Each station's id on a page of the Wheel, with the last segment of
        the station page it links first."""
        found = {}
        for i, (kind, value) in enumerate(self.marks):
            if kind != "id" or i + 1 == len(self.marks):
                continue
            next_kind, href = self.marks[i + 1]
            match = STATION.fullmatch(href) if next_kind == "href" else None
            if match:
                found[value] = match.group(1)
        return found

    def row(self, address):
        """The ids of the Statistics row of the page at an address."""
        return [one for addresses, _, ids in self.rows if addresses[:1] == [address]
                for one in ids]

    def following(self, bookmark, stations):
        """The stations that stand after `bookmark`, in the page's order."""
        ids = [v for kind, v in self.marks if kind == "id"]
        return [v for v in ids[ids.index(bookmark) + 1:] if v in stations]


class Site:
    """A directory of published files, read by their addresses."""

    def __init__(self, root):
        self.root = Path(root)
        if not self.root.is_dir():
            raise Unreadable(f"{root} is not a directory")
        self.opened = set()
        self.pages = {}

    def has(self, rel):
        self.opened.add(rel)
        return (self.root / rel).is_file()

    def text(self, rel):
        """A file's text, or None where there is no such file."""
        if not self.has(rel):
            return None
        return (self.root / rel).read_text(encoding="utf-8")

    def need(self, rel):
        text = self.text(rel)
        if text is None:
            raise Unreadable(f"{self.root}: no {rel}")
        return text

    def page(self, address):
        """The page at an address, or None where nothing answers there."""
        if address not in self.pages:
            text = self.text(html_of(address))
            self.pages[address] = None if text is None else Page(text)
        return self.pages[address]

    def twin(self, address):
        return self.text(twin_of(address)[1:])


def html_of(address):
    return f"{address}index.html"[1:]


def twin_of(address):
    return f"{address}index.md"


def anchor(name):
    """source::anchor of the site tool: a name as an id on a page."""
    plain = name.lower().translate(UNMARKED)
    return re.sub(r"[\W_]+", "-", plain).strip("-")


def twin_bookmarks(text):
    """The ids a Markdown twin serves: its named anchors and its headings."""
    return NAMED_ANCHOR.findall(text), [anchor(h) for h in MARKDOWN_HEADING.findall(text)]


def twice(values):
    return sorted({v for v in values if values.count(v) > 1})


def feed_items(site, problems):
    """The feed's origin, and its items in order."""
    text = site.need("feed.xml")
    try:
        feed = ET.fromstring(text)
    except ET.ParseError as e:
        raise Unreadable(f"{site.root}/feed.xml: {e}") from e
    origin = (feed.findtext(f"{ATOM}id") or "").rstrip("/")
    if not origin.startswith("https://"):
        raise Unreadable(f"{site.root}/feed.xml: its id {origin!r} is not an HTTPS origin")
    items = []
    for item in feed.iter(f"{ATOM}entry"):
        found = {"html": [], "markdown": [], "audio": []}
        for link in item.iter(f"{ATOM}link"):
            rel, kind = link.get("rel", "alternate"), link.get("type", "")
            if rel == "enclosure":
                found["audio"].append(link.get("href", ""))
            elif rel == "alternate" and kind == "text/markdown":
                found["markdown"].append(link.get("href", ""))
            elif rel == "alternate" and kind in ("", "text/html"):
                found["html"].append(link.get("href", ""))
        one = {key: (item.findtext(ATOM + key) or "").strip()
               for key in ("id", "published", "updated")}
        for key in ("html", "markdown"):
            if len(found[key]) != 1:
                problems.append(f"feed: {one['id'] or 'an item with no id'} has "
                                f"{len(found[key])} {key} alternates, and needs one")
        if len(found["audio"]) > 1:
            problems.append(f"feed: {one['id']} has {len(found['audio'])} enclosures")
        one["html"] = (found["html"] or [""])[0]
        one["markdown"] = (found["markdown"] or [""])[0]
        one["audio"] = (found["audio"] or [""])[0]
        items.append(one)
    for one in twice([item["id"] for item in items]):
        problems.append(f"feed: two items have the id {one!r}")
    return origin, items


def when(text):
    try:
        return datetime.datetime.strptime(text, "%Y-%m-%dT%H:%M:%SZ")
    except ValueError:
        return None


def instant(day, number):
    """instant_of of the site tool: a day, and a number as its second."""
    start = datetime.datetime.combine(day, datetime.time())
    return (start + datetime.timedelta(seconds=number)).strftime("%Y-%m-%dT%H:%M:%SZ")


def toml(path):
    try:
        with open(path, "rb") as f:
            return tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise Unreadable(f"{path}: {e}") from e


# The snapshot.


def differ(what, problems, **sides):
    """Whether named sets of one thing agree, naming what each alone holds."""
    everything = set().union(*sides.values())
    for one in sorted(everything, key=str):
        absent = [name for name, side in sides.items() if one not in side]
        if absent:
            problems.append(f"{what} {one}: not in the {' or the '.join(absent)}")


def snapshot_row(site, path, problems):
    """The id of a page's row in Statistics, which a bookmark may name."""
    statistics = site.page("/statistics/")
    ids = statistics.row(path) if statistics else []
    if len(ids) != 1:
        problems.append(f"/statistics/: the row of {path} has the ids {ids}, and needs one")
    return ids[0] if ids else ""


def snapshot_card(site, origin, path, page, problems):
    """The share card an entry's page names, by its path."""
    card = page.cards[0].removeprefix(origin) if len(page.cards) == 1 else ""
    if not card.startswith("/") or not site.has(card[1:]):
        problems.append(f"{path}: its card {page.cards} is not served")
    return card


def snapshot_entries(source, site, problems):
    origin, items = feed_items(site, problems)
    facts = {path.parent.name: toml(path)
             for path in sorted((source / "entries").glob("*/entry.toml"))}
    by_slug = {}
    for place, item in enumerate(items):
        path = item["id"].removeprefix(origin)
        match = OLD_ENTRY.fullmatch(path)
        if not match:
            problems.append(f"feed: {item['id']!r} is not an entry's old address")
            continue
        by_slug[f"{match.group(1)}-{match.group(2)}"] = (place, item)
    pages = {path.parent.name for path in (site.root / "entries").glob("*/index.html")}
    differ("entry", problems, source=set(facts), feed=set(by_slug), pages=pages)

    entries = []
    for slug in sorted(set(facts) & set(by_slug) & pages, key=lambda s: by_slug[s][0]):
        fact, (_, item), path = facts[slug], by_slug[slug], f"/entries/{slug}/"
        at = f"entry {slug}"
        # A working that answers a face has none: its directory is its own
        # name's, which the site's own check holds it to.
        number = fact.get("number")
        name = fact.get("face", slug.split("-", 1)[1])
        if slug != f"{number}-{name}":
            problems.append(f"{at}: its entry.toml gives {number}-{name}")
            continue
        page = site.page(path)
        expected = {
            "published": instant(fact["published"], number),
            "updated": instant(fact.get("corrected") or fact["published"], number),
            "html": f"{origin}{path}",
            "markdown": f"{origin}{twin_of(path)}",
        }
        for key, value in expected.items():
            if item[key] != value:
                problems.append(f"{at}: its feed item's {key} is {item[key]!r}, "
                                f"and the source gives {value!r}")
        song = fact.get("song", {}).get("sha256")
        audio = item["audio"].rsplit("/", 1)[-1]
        if audio != (f"{song}.mp3" if song else ""):
            problems.append(f"{at}: its feed item's audio is {audio!r}, "
                            f"and the source's song is {song!r}")
        if page.canonicals != [f"{origin}{path}"]:
            problems.append(f"{at}: its page's canonical link is {page.canonicals}")
        if site.twin(path) is None:
            problems.append(f"{at}: no {twin_of(path)}")
        entries.append({
            "path": path, "entry": name, "legacy_seq": number, "id": item["id"],
            "published": item["published"], "updated": item["updated"],
            "audio": item["audio"], "bookmarks": page.bookmarks(),
            "card": snapshot_card(site, origin, path, page, problems),
            "row": snapshot_row(site, path, problems),
        })
    return origin, entries


def snapshot_stations(source, site, origin, problems):
    named = {}
    for path in sorted((source / "site/wheel").glob("[0-9]*-*.toml")):
        for group in toml(path).get("set", []):
            for station in group.get("station", []):
                # A station with no account has no page.
                if station.get("text") is not None and station.get("seq") is not None:
                    slug = station.get("anchor") or anchor(station["name"])
                    if station["seq"] in named:
                        problems.append(f"station {station['seq']}: two in the source")
                    named[station["seq"]] = slug

    pages = {int(path.parent.name)
             for path in (site.root / "wheel/stations").glob("*/index.html")
             if path.parent.name.isdecimal()}
    differ("station", problems, source=set(named), pages=pages)
    shown = {}
    kept = []
    for file in sorted((site.root / "wheel").rglob("index.html")):
        path = f"/{file.parent.relative_to(site.root).as_posix()}/"
        if OLD_STATION.fullmatch(path):
            continue
        page = site.page(path)
        for one in twice(page.ids):
            problems.append(f"{path}: two elements have the id {one!r}")
        here = page.stations()
        for slug, number in here.items():
            if not number.isdecimal():
                problems.append(f"{path}#{slug}: leads to {number!r}, not an old station")
                continue
            if int(number) in shown:
                problems.append(f"station {number}: on {shown[int(number)][0]} and {path}")
            shown[int(number)] = (path, slug)
        kept.append(snapshot_page(site, path, page, here, problems))

    stations = []
    for number in sorted(set(named) & pages):
        path = f"/wheel/stations/{number}/"
        domain, slug = shown.get(number, (None, None))
        if slug != named[number]:
            problems.append(f"station {number}: the source calls it {named[number]!r}, "
                            f"and its domain's page {slug!r}")
            continue
        page = site.page(path)
        if page.canonicals != [f"{origin}{path}"]:
            problems.append(f"station {number}: its page's canonical link is {page.canonicals}")
        if site.twin(path) is None:
            problems.append(f"station {number}: no {twin_of(path)}")
        stations.append({"path": path, "station": slug, "domain": domain,
                         "bookmarks": page.bookmarks(),
                         "row": snapshot_row(site, path, problems)})
    for one in twice([station["station"] for station in stations]):
        problems.append(f"station {one}: two old addresses lead to it")
    return stations, kept


def snapshot_page(site, path, page, stations, problems):
    """A page of the Wheel that keeps its address, with its bookmarks: the
    stations by slug, and each pass by the stations it may lead to."""
    bookmarks = page.bookmarks()
    groups = {}
    for i, one in enumerate(bookmarks):
        if one in stations:
            continue
        held = []
        for after in bookmarks[i + 1:]:
            if after not in stations:
                break
            held.append(after)
        if held:
            groups[one] = [slug for slug in SPLIT.get(one, held) if slug in held]
            if not groups[one]:
                problems.append(f"{path}#{one}: holds none of {SPLIT[one]}")
    twin = site.twin(path)
    if twin is None:
        problems.append(f"{path}: no {twin_of(path)}")
    return {"path": path, "bookmarks": bookmarks, "stations": sorted(stations),
            "groups": groups, "twin_bookmarks": twin_bookmarks(twin or "")[0]}


def snapshot(source, pages, problems):
    source, site = Path(source), Site(pages)
    if not (source / "entries").is_dir() or not (source / "site/wheel").is_dir():
        raise Unreadable(f"{source} is not a checkout of the site's source")
    origin, entries = snapshot_entries(source, site, problems)
    stations, kept = snapshot_stations(source, site, origin, problems)
    if not entries or not stations:
        problems.append("the snapshot holds no entry or no station")
    feed = (site.root / "feed.xml").read_bytes()
    return {"format": FORMAT, "origin": origin,
            "feed_sha256": hashlib.sha256(feed).hexdigest(),
            "entries": entries, "stations": stations, "pages": kept}


# The comparison.


def target_of(record):
    """The canonical address an old entry's or station's address leads to."""
    if "entry" in record:
        return f"/entries/{record['entry']}/"
    return f"/wheel/stations/{record['station']}/"


def compare_alias(site, origin, old, new, problems):
    """That an old address leads straight to the new one, and so does its
    Markdown twin."""
    page = site.page(old)
    if page is None:
        problems.append(f"{old}: missing from the render")
    else:
        if page.canonicals != [f"{origin}{new}"]:
            problems.append(f"{old}: its canonical link is {page.canonicals}, not {origin}{new}")
        if page.refreshes != [new]:
            problems.append(f"{old}: it refreshes to {page.refreshes}, not to {new}")
        if not any("noindex" in robots for robots in page.robots):
            problems.append(f"{old}: not marked noindex")
        if new not in page.links():
            problems.append(f"{old}: shows no link to {new}")
        scripts = [src for src in page.scripts if src.startswith("/assets/redirect")]
        if len(scripts) != 1:
            problems.append(f"{old}: has {len(scripts)} redirect scripts, and needs one "
                            "to carry a bookmark across")
        elif not site.has(scripts[0][1:]):
            problems.append(f"{old}: its script {scripts[0]} is missing from the render")
    twin = site.twin(old)
    if twin is None:
        problems.append(f"{twin_of(old)}: missing from the render")
    else:
        links = {to.removeprefix(origin) for to in MARKDOWN_LINK.findall(twin)}
        if len(links) != 1 or not links <= {new, twin_of(new)}:
            problems.append(f"{twin_of(old)}: links {sorted(links)}, not {new} alone")


def compare_target(site, origin, record, new, problems):
    """That the canonical page is there, is no redirect itself, and keeps the
    old page's bookmarks."""
    page = site.page(new)
    if page is None:
        problems.append(f"{new}: missing from the render")
        return
    if page.refreshes:
        problems.append(f"{new}: is itself a redirect")
    if page.canonicals != [f"{origin}{new}"]:
        problems.append(f"{new}: its canonical link is {page.canonicals}")
    compare_bookmarks(new, page, record["bookmarks"], problems)
    if not (site.twin(new) or "").strip():
        problems.append(f"{twin_of(new)}: missing from the render, or empty")


def compare_bookmarks(path, page, bookmarks, problems):
    for one in bookmarks:
        count = page.ids.count(one)
        if count != 1:
            problems.append(f"{path}#{one}: "
                            + ("missing from the page" if count == 0 else f"stands {count} times"))


def compare_page(site, origin, record, problems):
    path = record["path"]
    page = site.page(path)
    if page is None:
        problems.append(f"{path}: missing from the render")
        return
    if page.canonicals != [f"{origin}{path}"]:
        problems.append(f"{path}: its canonical link is {page.canonicals}")
    compare_bookmarks(path, page, record["bookmarks"], problems)
    stations = page.stations()
    for slug in record["stations"]:
        if slug in page.ids and stations.get(slug) != slug:
            problems.append(f"{path}#{slug}: leads to the station page "
                            f"{stations.get(slug)!r}, not {slug!r}")
    for group, may_lead_to in record["groups"].items():
        if group in page.bookmarks():
            first = page.following(group, stations)[:1]
            if not set(first) & set(may_lead_to):
                problems.append(f"{path}#{group}: leads to {first or 'no station'}, "
                                f"not to one of {may_lead_to}")
        elif group in page.ids:
            problems.append(f"{path}#{group}: stands outside the page's <main>")
    twin = site.twin(path)
    if twin is None:
        problems.append(f"{twin_of(path)}: missing from the render")
        return
    named, headings = twin_bookmarks(twin)
    for one in dict.fromkeys([*record["twin_bookmarks"], *record["groups"]]):
        if one not in named and one not in headings:
            problems.append(f"{twin_of(path)}#{one}: missing from the twin")
    marks = [found[1] or anchor(found[2]) for found in TWIN_MARK.finditer(twin)]
    for group, may_lead_to in record["groups"].items():
        if group in marks:
            after = marks[marks.index(group) + 1:]
            first = next((slug for slug in after if slug in stations), "no station")
            if first not in may_lead_to:
                problems.append(f"{twin_of(path)}#{group}: leads to {first}, "
                                f"not to one of {may_lead_to}")
    for one in twice(named):
        problems.append(f"{twin_of(path)}#{one}: stands twice in the twin")


def compare_feed(site, manifest, problems, notes):
    origin, items = feed_items(site, problems)
    if origin != manifest["origin"]:
        problems.append(f"feed: its origin is {origin}, not {manifest['origin']}")
    by_id = {item["id"]: item for item in items}
    for old in manifest["entries"]:
        item, at = by_id.get(old["id"]), f"feed: {old['id']}"
        if item is None:
            problems.append(f"{at}: missing from the feed")
            continue
        new = target_of(old)
        for key, value in (("published", old["published"]), ("audio", old["audio"]),
                           ("html", f"{origin}{new}"), ("markdown", f"{origin}{twin_of(new)}")):
            if item[key] != value:
                problems.append(f"{at}: its {key} is {item[key]!r}, not {value!r}")
        if item["updated"] != old["updated"]:
            before, after = when(old["updated"]), when(item["updated"])
            if after and after > before and after.time() == before.time():
                notes.append(f"{new}: corrected, updated {old['updated']} -> {item['updated']}")
            else:
                problems.append(f"{at}: its updated is {item['updated']!r}, and was "
                                f"{old['updated']!r}: only a later day at the same second "
                                "is a correction")
    known = {old["id"] for old in manifest["entries"]}
    moved = {f"{origin}{target_of(old)}": old["id"] for old in manifest["entries"]}
    order = [item["id"] for item in items if item["id"] in known]
    if order != [old["id"] for old in manifest["entries"] if old["id"] in by_id]:
        problems.append("feed: the old items stand in another order")
    for item in items:
        if item["id"] in known:
            continue
        if item["html"] in moved or item["id"] in moved:
            first = moved.get(item["html"]) or moved[item["id"]]
            problems.append(f"feed: {item['id']!r} is a second item for the entry of {first!r}")
        elif item["id"] != item["html"] or OLD_ENTRY.fullmatch(item["id"].removeprefix(origin)):
            problems.append(f"feed: the new item {item['id']!r} is not its entry's address")
        else:
            notes.append(f"{item['id'].removeprefix(origin)}: new in the feed")


def compare_indexes(site, manifest, moved, problems):
    """That the indexes list each canonical address, and no old one, and that
    a bookmark to an old row of Statistics finds the page's row."""
    origin = manifest["origin"]
    sitemap = site.need("sitemap.xml")
    try:
        locations = [loc.text or "" for loc in ET.fromstring(sitemap).iter(
            "{http://www.sitemaps.org/schemas/sitemap/0.9}loc")]
    except ET.ParseError as e:
        raise Unreadable(f"{site.root}/sitemap.xml: {e}") from e
    assets = json.loads(site.need(".site-assets.json"))
    records = json.loads(site.need(assets.get("assets/search.json", "assets/search.json")))
    listed = {
        "sitemap.xml": {loc.removeprefix(origin) for loc in locations},
        "llms.txt": {to.removeprefix(origin).split("#")[0].removesuffix("index.md")
                     for to in MARKDOWN_LINK.findall(site.need("llms.txt"))},
        "the search index": {record["path"].split("#")[0] for record in records},
    }
    for name, paths in listed.items():
        for old, new in moved:
            if old in paths:
                problems.append(f"{name}: lists the old address {old}")
            if new not in paths:
                problems.append(f"{name}: does not list {new}")

    statistics = site.page("/statistics/")
    if statistics is None:
        problems.append("/statistics/: missing from the render")
        return
    for old, new in moved:
        rows = [addresses[0] for addresses, former, _ in statistics.rows
                if addresses and old == former]
        if rows != [new]:
            problems.append(f"/statistics/: {old} is counted in the rows {rows}, not in {new}'s alone")
        # A former address among a row's own would be counted as its face's page.
        for addresses, _, _ in statistics.rows:
            if old in addresses:
                problems.append(f"/statistics/: {old} is counted among {addresses[0]}'s own addresses")
    for record in [*manifest["entries"], *manifest["stations"]]:
        new, one = target_of(record), record["row"]
        if statistics.ids.count(one) != 1 or one not in statistics.row(new):
            problems.append(f"/statistics/#{one}: does not lead to the row of {new}")


def compare(manifest, site, problems, notes):
    origin = manifest["origin"]
    moved = []
    for record in [*manifest["entries"], *manifest["stations"]]:
        old, new = record["path"], target_of(record)
        moved.append((old, new))
        compare_alias(site, origin, old, new, problems)
        compare_target(site, origin, record, new, problems)
        if "card" in record and not site.has(record["card"][1:]):
            problems.append(f"{record['card']}: the card {old} was shared with is missing "
                            "from the render")
    for record in manifest["pages"]:
        compare_page(site, origin, record, problems)
    compare_feed(site, manifest, problems, notes)
    compare_indexes(site, manifest, moved, problems)


def report(problems, done):
    for problem in problems:
        print(f"FAIL {problem}")
    if problems:
        print(f"wheel-cutover: {len(problems)} problems")
        return 1
    print(f"wheel-cutover: {done}")
    return 0


def counts(manifest):
    bookmarks = sum(len(page["bookmarks"]) for page in manifest["pages"])
    return (f"{len(manifest['entries'])} entries, {len(manifest['stations'])} stations, and "
            f"{bookmarks} bookmarks on {len(manifest['pages'])} pages of the Wheel")


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    modes = parser.add_subparsers(dest="mode", required=True)
    one = modes.add_parser("snapshot", help="record the published site")
    one.add_argument("--source", required=True)
    one.add_argument("--pages", required=True)
    one.add_argument("--out", required=True)
    one = modes.add_parser("compare", help="compare a render with the record")
    one.add_argument("--manifest", required=True)
    one.add_argument("--render", required=True)
    one.add_argument("--read", metavar="LIST", help="write the paths of the files opened")
    args = parser.parse_args(argv)
    problems, notes = [], []
    try:
        if args.mode == "snapshot":
            manifest = snapshot(args.source, args.pages, problems)
            if not problems:
                text = json.dumps(manifest, ensure_ascii=False, indent=1) + "\n"
                Path(args.out).write_text(text, encoding="utf-8")
            return report(problems, f"recorded {counts(manifest)}")
        manifest = json.loads(Path(args.manifest).read_text(encoding="utf-8"))
        if manifest.get("format") != FORMAT:
            raise Unreadable(f"{args.manifest}: not a manifest of this tool's")
        site = Site(args.render)
        try:
            compare(manifest, site, problems, notes)
        finally:
            if args.read:
                Path(args.read).write_text(
                    "".join(f"{rel}\n" for rel in sorted(site.opened)), encoding="utf-8")
        for note in notes:
            print(f"note {note}")
        return report(problems, f"all reached: {counts(manifest)}")
    except (Unreadable, OSError, ValueError) as e:
        print(f"wheel-cutover: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
