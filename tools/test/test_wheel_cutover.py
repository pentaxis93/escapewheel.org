#!/usr/bin/env python3
"""Tests of wheel-cutover.py, on a made-up site of two entries and four
stations before the cutover and after it. Run from anywhere:
python3 tools/test/test_wheel_cutover.py. Python 3.11's standard library
alone."""

import contextlib
import importlib.machinery
import importlib.util
import io
import json
import os
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
_loader = importlib.machinery.SourceFileLoader(
    "wheel_cutover", os.path.join(HERE, "wheel-cutover.py"))
_spec = importlib.util.spec_from_loader("wheel_cutover", _loader)
tool = importlib.util.module_from_spec(_spec)
_loader.exec_module(tool)

ORIGIN = "https://wheel.example"
SONG = "ab" * 32

SOURCE = {
    "site/wheel/0-hub.toml": """
[[set]]
group = "The apex"
[[set.station]]
name = "Banishing"
seq = 0
text = "A."
faces = ["squall"]

[[set]]
group = "Pass 1 · The body"
[[set.station]]
name = "Calcination"
seq = 1
text = "B."
faces = ["ember"]
[[set.station]]
name = "Prāṇa"
seq = 2
text = "C."

[[set]]
group = "Pass 2 · Unshakable power"
[[set.station]]
name = "Viriya"
seq = 3
anchor = "viriya-bala"
text = "D."
""",
    "entries/0-squall/entry.toml": f"""
number = 0
face = "squall"
published = 2026-12-06
[song]
sha256 = "{SONG}"
""",
    "entries/1-ember/entry.toml": """
number = 1
face = "ember"
published = 2026-12-08
corrected = 2026-12-10
""",
}


def html(canonical, main, head=""):
    return (f'<!doctype html><html><head><link rel="canonical" href="{ORIGIN}{canonical}">'
            f'{head}</head><body><h2 id="foot-wheel">Wheel</h2>'
            f'<main id="main">{main}</main></body></html>')


def feed(items):
    body = "".join(
        f'<entry><id>{ORIGIN}{i["id"]}</id>'
        f'<link rel="alternate" href="{ORIGIN}{i["to"]}"/>'
        f'<link rel="alternate" type="text/markdown" href="{ORIGIN}{i["to"]}index.md"/>'
        + (f'<link rel="enclosure" type="audio/mpeg" href="{ORIGIN}/audio/{i["song"]}.mp3"/>'
           if i.get("song") else "")
        + f'<published>{i["published"]}</published><updated>{i["updated"]}</updated></entry>'
        for i in items)
    return f'<feed xmlns="http://www.w3.org/2005/Atom"><id>{ORIGIN}/</id>{body}</feed>'


def station(slug, page):
    return f'<li id="{slug}"><a href="/wheel/stations/{page}/">{slug}</a></li>'


def card(path):
    return f'<meta property="og:image" content="{ORIGIN}{path}">'


def row_id(address):
    return "page-" + address.strip("/").replace("/", "-")


def squall(to):
    return {"id": "/entries/0-squall/", "to": to, "song": SONG,
            "published": "2026-12-06T00:00:00Z", "updated": "2026-12-06T00:00:00Z"}


def ember(to):
    return {"id": "/entries/1-ember/", "to": to,
            "published": "2026-12-08T00:00:01Z", "updated": "2026-12-10T00:00:01Z"}


def old_pages():
    files = {
        "feed.xml": feed([ember("/entries/1-ember/"), squall("/entries/0-squall/")]),
        "wheel/index.html": html("/wheel/", '<h2 id="station-not-yet-known">Open</h2>'),
        "wheel/index.md": "# The Wheel\n",
        "wheel/hub/index.html": html(
            "/wheel/hub/",
            '<section id="the-apex">' + station("banishing", 0) + "</section>"
            '<section id="pass-1-the-body">' + station("calcination", 1)
            + station("prana", 2) + "</section>"
            '<section id="pass-2-unshakable-power">' + station("viriya-bala", 3) + "</section>"),
        "wheel/hub/index.md": "## The apex\n\n" + "".join(
            f'- <a id="{slug}"></a>{slug}\n'
            for slug in ("banishing", "calcination", "prana", "viriya-bala")),
    }
    for slug, ids in (("0-squall", '<h2 id="song">Song</h2>'), ("1-ember", "")):
        files[f"entries/{slug}/index.html"] = html(
            f"/entries/{slug}/", ids + '<h2 id="formulation">Formulation</h2>',
            card(f"/entries/{slug}/card-0123.png"))
        files[f"entries/{slug}/index.md"] = "# An entry\n"
        files[f"entries/{slug}/card-0123.png"] = "a card"
    for number in range(4):
        files[f"wheel/stations/{number}/index.html"] = html(f"/wheel/stations/{number}/", "")
        files[f"wheel/stations/{number}/index.md"] = "# A station\n"
    files["statistics/index.html"] = html("/statistics/", "<table>" + "".join(
        f'<tr id="{row_id(old)}" data-addresses="{old}"><td></td></tr>'
        for old in MOVED) + "</table>")
    return files


MOVED = {
    "/entries/0-squall/": "/entries/squall/",
    "/entries/1-ember/": "/entries/ember/",
    "/wheel/stations/0/": "/wheel/stations/banishing/",
    "/wheel/stations/1/": "/wheel/stations/calcination/",
    "/wheel/stations/2/": "/wheel/stations/prana/",
    "/wheel/stations/3/": "/wheel/stations/viriya-bala/",
}


def new_render():
    files = {
        "feed.xml": feed([ember("/entries/ember/"), squall("/entries/squall/")]),
        "assets/redirect-0123.js": "",
        ".site-assets.json": json.dumps({"assets/search.json": "assets/search-0123.json"}),
        "assets/search-0123.json": json.dumps([{"path": to} for to in MOVED.values()]),
        "sitemap.xml": '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
        + "".join(f"<url><loc>{ORIGIN}{to}</loc></url>" for to in MOVED.values()) + "</urlset>",
        "llms.txt": "".join(f"- [a page]({ORIGIN}{to}index.md)\n" for to in MOVED.values()),
        "statistics/index.html": html("/statistics/", "<table>" + "".join(
            f'<tr id="{row_id(to)}" data-addresses="{to}" data-former="{old}">'
            f'<td><span id="{row_id(old)}"></span></td></tr>'
            for old, to in MOVED.items()) + "</table>"),
        "wheel/index.html": html("/wheel/", '<h2 id="station-not-yet-known">Open</h2>'),
        "wheel/index.md": "# The Wheel\n",
        "wheel/hub/index.html": html(
            "/wheel/hub/",
            '<section id="the-apex">' + station("banishing", "banishing") + "</section>"
            '<section id="pass-1-the-vayus"><span id="pass-1-the-body"></span>'
            + station("prana", "prana") + "</section>"
            '<section id="pass-2-alchemy">' + station("calcination", "calcination") + "</section>"
            '<section id="pass-6-unshakable-power"><span id="pass-2-unshakable-power"></span>'
            + station("viriya-bala", "viriya-bala") + "</section>"),
        "wheel/hub/index.md": "## The apex\n\n"
        + "".join(f'{before}- <a id="{slug}"></a>{slug}\n' for before, slug in (
            ("", "banishing"), ('<a id="pass-1-the-body"></a>\n', "prana"),
            ("", "calcination"), ('<a id="pass-2-unshakable-power"></a>\n', "viriya-bala"))),
    }
    for old, to in MOVED.items():
        files[f"{old[1:]}index.html"] = html(
            to, f'<h1><a href="{to}">Moved</a></h1>',
            f'<meta http-equiv="refresh" content="0; url={to}">'
            '<meta name="robots" content="noindex">'
            '<script src="/assets/redirect-0123.js"></script>')
        files[f"{old[1:]}index.md"] = f"[Moved]({to})\n"
        if to.startswith("/entries/"):
            files[f"{old[1:]}card-0123.png"] = "the present card"
        ids = '<h2 id="song">Song</h2>' if to == "/entries/squall/" else ""
        if to.startswith("/entries/"):
            ids += '<h2 id="formulation">Formulation</h2>'
        files[f"{to[1:]}index.html"] = html(to, ids)
        files[f"{to[1:]}index.md"] = "# A page\n"
    return files


class Cutover(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.top = Path(temporary.name)
        self.manifest = self.top / "manifest.json"

    def write(self, name, files):
        for rel, text in files.items():
            path = self.top / name / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return str(self.top / name)

    def run_tool(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = tool.main(list(argv))
        return code, out.getvalue()

    def snapshot(self, source=SOURCE, pages=None):
        return self.run_tool(
            "snapshot", "--source", self.write("source", source),
            "--pages", self.write("pages", pages or old_pages()), "--out", str(self.manifest))

    def compare(self, change=None, *more):
        code, out = self.snapshot()
        self.assertEqual(code, 0, out)
        files = new_render()
        if change:
            change(files)
        return self.run_tool("compare", "--manifest", str(self.manifest),
                             "--render", self.write("render", files), *more)

    def refused(self, change, *expected):
        """That a changed render fails, and says each expected thing."""
        code, out = self.compare(change)
        self.assertEqual(code, 1, out)
        for one in expected:
            self.assertIn(one, out)
        return out

    def test_the_snapshot_records_the_site(self):
        code, out = self.snapshot()
        self.assertEqual(code, 0, out)
        kept = json.loads(self.manifest.read_text(encoding="utf-8"))
        self.assertEqual(kept["origin"], ORIGIN)
        self.assertEqual(
            [(e["id"], e["entry"], e["legacy_seq"], e["published"], e["updated"])
             for e in kept["entries"]],
            [(f"{ORIGIN}/entries/1-ember/", "ember", 1,
              "2026-12-08T00:00:01Z", "2026-12-10T00:00:01Z"),
             (f"{ORIGIN}/entries/0-squall/", "squall", 0,
              "2026-12-06T00:00:00Z", "2026-12-06T00:00:00Z")])
        self.assertEqual(kept["entries"][1]["bookmarks"], ["song", "formulation"])
        self.assertEqual([(s["path"], s["station"]) for s in kept["stations"]],
                         [(old, to.split("/")[-2]) for old, to in MOVED.items()
                          if "stations" in old])
        hub = next(p for p in kept["pages"] if p["path"] == "/wheel/hub/")
        self.assertEqual(hub["groups"]["pass-2-unshakable-power"], ["viriya-bala"])
        self.assertIn("the-apex", hub["bookmarks"])

    def test_a_working_that_answers_a_face_is_known_by_its_own_name(self):
        at = "entries/1-ember/entry.toml"
        source = SOURCE | {at: SOURCE[at].replace('face = "ember"', 'answers = "squall"')}
        code, out = self.snapshot(source)
        self.assertEqual(code, 0, out)
        kept = json.loads(self.manifest.read_text(encoding="utf-8"))
        self.assertEqual(kept["entries"][0]["entry"], "ember")

    def test_the_snapshot_refuses_a_site_that_disagrees_with_its_source(self):
        pages = old_pages()
        pages["feed.xml"] = pages["feed.xml"].replace("2026-12-08T00:00:01Z",
                                                      "2026-12-08T00:00:02Z")
        del pages["wheel/stations/2/index.html"]
        code, out = self.snapshot(pages=pages)
        self.assertEqual(code, 1, out)
        self.assertIn("entry 1-ember: its feed item's published", out)
        self.assertIn("station 2: not in the pages", out)
        self.assertFalse(self.manifest.exists())

    def test_a_faithful_render_passes(self):
        code, out = self.compare()
        self.assertEqual(code, 0, out)
        self.assertNotIn("FAIL", out)

    def test_a_missing_entry_alias_and_a_missing_station_alias_are_both_named(self):
        def change(files):
            del files["entries/0-squall/index.html"]
            del files["wheel/stations/2/index.html"]
        self.refused(change, "/entries/0-squall/: missing from the render",
                     "/wheel/stations/2/: missing from the render")

    def test_an_alias_leads_straight_to_its_own_page(self):
        def change(files):
            files["entries/1-ember/index.html"] = files["entries/0-squall/index.html"]
            files["entries/1-ember/index.md"] = "[Moved](/entries/squall/)\n"
            files["wheel/stations/prana/index.html"] = files["wheel/stations/0/index.html"]
        self.refused(change, "/entries/1-ember/: it refreshes to",
                     "/entries/1-ember/index.md: links",
                     "/wheel/stations/prana/: is itself a redirect")

    def test_an_alias_leads_to_the_page_and_to_no_part_of_it(self):
        def change(files):
            for rel in ("entries/0-squall/index.html", "entries/0-squall/index.md"):
                files[rel] = files[rel].replace("/entries/squall/", "/entries/squall/#wrong").replace(
                    f'href="{ORIGIN}/entries/squall/#wrong"', f'href="{ORIGIN}/entries/squall/"')
            files["entries/ember/index.md"] = ""
        self.refused(change, "/entries/0-squall/: it refreshes to",
                     "/entries/0-squall/: shows no link to",
                     "/entries/0-squall/index.md: links",
                     "/entries/ember/index.md: missing from the render, or empty")

    def test_an_alias_carries_a_bookmark_and_stays_unindexed(self):
        def change(files):
            page = files["entries/0-squall/index.html"]
            files["entries/0-squall/index.html"] = page.replace(
                '<meta name="robots" content="noindex">', "").replace(
                '<script src="/assets/redirect-0123.js"></script>', "")
        self.refused(change, "/entries/0-squall/: not marked noindex",
                     "/entries/0-squall/: has 0 redirect scripts")

    def test_every_old_bookmark_stands_once(self):
        def change(files):
            page = files["entries/squall/index.html"]
            files["entries/squall/index.html"] = page.replace('id="song"', 'id="the-song"')
            hub = files["wheel/hub/index.html"]
            files["wheel/hub/index.html"] = hub.replace(
                "</section>", '<i id="banishing"></i></section>', 1)
        self.refused(change, "/entries/squall/#song: missing from the page",
                     "/wheel/hub/#banishing: stands 2 times")

    def test_the_split_pass_leads_to_the_vayus(self):
        def change(files):
            mark = '<span id="pass-1-the-body"></span>'
            hub = files["wheel/hub/index.html"].replace(mark, "")
            files["wheel/hub/index.html"] = hub.replace(
                '<section id="pass-2-alchemy">', f'<section id="pass-2-alchemy">{mark}')
        self.refused(change, "/wheel/hub/#pass-1-the-body: leads to ['calcination']")

    def test_a_pass_bookmark_stands_before_its_stations(self):
        def change(files):
            mark = '<span id="pass-1-the-body"></span>'
            hub = files["wheel/hub/index.html"].replace(mark, "")
            files["wheel/hub/index.html"] = hub.replace("<main", mark + "<main", 1)
            mark = '<a id="pass-1-the-body"></a>\n'
            files["wheel/hub/index.md"] = files["wheel/hub/index.md"].replace(mark, "") + mark
        self.refused(change, "/wheel/hub/#pass-1-the-body: stands outside the page's <main>",
                     "/wheel/hub/index.md#pass-1-the-body: leads to no station")

    def test_a_pass_bookmark_is_kept_in_the_twin(self):
        def change(files):
            files["wheel/hub/index.md"] = files["wheel/hub/index.md"].replace(
                '<a id="pass-1-the-body"></a>', "")
        out = self.refused(change, "/wheel/hub/index.md#pass-1-the-body: missing from the twin")
        self.assertNotIn("the-apex", out)

    def test_a_group_that_is_a_heading_stands_before_its_stations(self):
        def change(files):
            twin = files["wheel/hub/index.md"].replace("## The apex\n\n", "")
            line = '- <a id="banishing"></a>banishing\n'
            files["wheel/hub/index.md"] = twin.replace(line, f"{line}\n## The apex\n\n")
        self.refused(change, "/wheel/hub/index.md#the-apex: leads to prana")

    def test_the_feed_keeps_ids_instants_and_order(self):
        def change(files):
            files["feed.xml"] = feed([
                squall("/entries/squall/") | {"published": "2026-12-06T00:00:01Z"},
                ember("/entries/squall/")])
        self.refused(change, "its published is '2026-12-06T00:00:01Z'",
                     "/entries/1-ember/: its html is", "/entries/1-ember/: its markdown is",
                     "the old items stand in another order")

    def test_a_lost_item_and_a_doubled_item_are_named(self):
        def change(files):
            files["feed.xml"] = feed([ember("/entries/ember/"), ember("/entries/ember/")])
        self.refused(change, "/entries/0-squall/: missing from the feed", "two items have the id")

    def test_an_entry_has_one_item_whatever_its_id(self):
        def change(files):
            files["feed.xml"] = files["feed.xml"].replace("<entry>", feed([
                ember("/entries/ember/") | {"id": "/entries/ember/"},
            ]).split(f"<id>{ORIGIN}/</id>")[1].removesuffix("</feed>") + "<entry>", 1)
        self.refused(change, f"'{ORIGIN}/entries/ember/' is a second item for the entry of "
                             f"'{ORIGIN}/entries/1-ember/'")

    def test_a_card_shared_from_an_old_address_is_still_served(self):
        def change(files):
            del files["entries/1-ember/card-0123.png"]
        self.refused(change, "/entries/1-ember/card-0123.png: the card /entries/1-ember/ "
                             "was shared with is missing")

    def test_the_snapshot_needs_each_entrys_card(self):
        pages = old_pages()
        del pages["entries/1-ember/card-0123.png"]
        code, out = self.snapshot(pages=pages)
        self.assertEqual(code, 1, out)
        self.assertIn("/entries/1-ember/: its card", out)

    def test_a_bookmark_to_an_old_row_of_statistics_finds_the_pages_row(self):
        def lost(files):
            files["statistics/index.html"] = files["statistics/index.html"].replace(
                '<span id="page-entries-1-ember"></span>', "")
        self.refused(lost, "/statistics/#page-entries-1-ember: does not lead to the row of "
                           "/entries/ember/")

        def astray(files):
            files["statistics/index.html"] = files["statistics/index.html"].replace(
                "page-wheel-stations-1", "x").replace(
                "page-wheel-stations-2", "page-wheel-stations-1").replace(
                'id="x"', 'id="page-wheel-stations-2"')
        self.refused(astray, "/statistics/#page-wheel-stations-1: does not lead to the row of "
                             "/wheel/stations/calcination/")

    def test_a_correction_moves_updated_by_whole_days_alone(self):
        def corrected(files):
            files["feed.xml"] = files["feed.xml"].replace(
                "<updated>2026-12-06T00:00:00Z", "<updated>2027-01-02T00:00:00Z")
        code, out = self.compare(corrected)
        self.assertEqual(code, 0, out)
        self.assertIn("note /entries/squall/: corrected, updated 2026-12-06T00:00:00Z", out)

        def shifted(files):
            files["feed.xml"] = files["feed.xml"].replace(
                "<updated>2026-12-06T00:00:00Z", "<updated>2027-01-02T00:00:01Z")
        self.refused(shifted, "/entries/0-squall/: its updated is")

    def test_a_new_item_takes_its_entrys_address(self):
        def change(files, name="fresh"):
            files["feed.xml"] = files["feed.xml"].replace("<entry>", feed([{
                "id": f"/entries/{name}/", "to": "/entries/fresh/",
                "published": "2027-01-03T00:00:27Z", "updated": "2027-01-03T00:00:27Z",
            }]).split(f"<id>{ORIGIN}/</id>")[1].removesuffix("</feed>") + "<entry>", 1)
        code, out = self.compare(change)
        self.assertEqual(code, 0, out)
        self.assertIn("note /entries/fresh/: new in the feed", out)
        self.refused(lambda files: change(files, "2-fresh"), "the new item")

    def test_the_indexes_list_the_new_addresses_alone(self):
        def change(files):
            files["sitemap.xml"] = files["sitemap.xml"].replace(
                "/entries/squall/", "/entries/0-squall/")
            files["llms.txt"] = files["llms.txt"].replace("/entries/ember/", "/entries/1-ember/")
            files["assets/search-0123.json"] = "[]"
        self.refused(change, "sitemap.xml: lists the old address /entries/0-squall/",
                     "sitemap.xml: does not list /entries/squall/",
                     "llms.txt: lists the old address /entries/1-ember/",
                     "the search index: does not list /wheel/stations/prana/")

    def test_an_old_address_is_counted_in_its_own_row_alone(self):
        def change(files):
            page = files["statistics/index.html"]
            files["statistics/index.html"] = page.replace(
                'data-former="/entries/1-ember/"', 'data-former="/entries/0-squall/"')
        self.refused(change, "/entries/1-ember/ is counted in the rows []",
                     "/entries/0-squall/ is counted in the rows ['/entries/squall/', "
                     "'/entries/ember/']")

    def test_a_former_address_is_the_whole_of_its_attribute(self):
        def change(files):
            files["statistics/index.html"] = files["statistics/index.html"].replace(
                'data-former="/entries/0-squall/"', 'data-former="/entries/0-squall/ /x/"').replace(
                'data-former="/entries/1-ember/"', 'data-old="/entries/1-ember/"')
        self.refused(change, "/statistics/: /entries/0-squall/ is counted in the rows []",
                     "/statistics/: /entries/1-ember/ is counted in the rows []")

    def test_a_former_address_is_not_one_of_the_rows_own(self):
        def change(files):
            files["statistics/index.html"] = files["statistics/index.html"].replace(
                'data-addresses="/entries/squall/" data-former="/entries/0-squall/"',
                'data-addresses="/entries/squall/ /entries/0-squall/" data-former="/entries/0-squall/"')
        self.refused(change, "/statistics/: /entries/0-squall/ is counted among /entries/squall/'s own")

    def test_a_former_address_is_in_no_other_row_either(self):
        def change(files):
            files["statistics/index.html"] = files["statistics/index.html"].replace(
                'data-addresses="/entries/ember/"',
                'data-addresses="/entries/ember/ /entries/0-squall/"')
        self.refused(change, "/statistics/: /entries/0-squall/ is counted among /entries/ember/'s own")

    def test_it_lists_the_files_it_reads(self):
        listing = self.top / "read.txt"
        code, out = self.compare(None, "--read", str(listing))
        self.assertEqual(code, 0, out)
        read = listing.read_text(encoding="utf-8").splitlines()
        self.assertEqual(sorted(read), read)
        for rel in ("feed.xml", "entries/0-squall/index.html", "entries/squall/index.md",
                    "assets/search-0123.json", "assets/redirect-0123.js"):
            self.assertIn(rel, read)
        # The files it lists are enough to compare again.
        files = new_render()
        code, out = self.run_tool(
            "compare", "--manifest", str(self.manifest), "--render",
            self.write("live", {rel: files[rel] for rel in read}))
        self.assertEqual(code, 0, out)

    def test_an_unreadable_input_is_no_verdict(self):
        code, out = self.run_tool("compare", "--manifest", str(self.top / "none.json"),
                                  "--render", str(self.top))
        self.assertEqual(code, 2, out)


if __name__ == "__main__":
    unittest.main()
