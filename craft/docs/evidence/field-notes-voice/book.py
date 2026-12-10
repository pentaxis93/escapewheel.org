#!/usr/bin/env python3
"""The book of field-notes-voice, read for a round.

book.py extract <out-dir> <voice-passages.md>
    Writes <id>/recording.md for every sample of both parts and for the
    companion's five Field notes recordings (C1 to C5), <id>/intent.md,
    what the working is (Kiln's for the book, Gnomon's or Fathom's from
    the companion for its five), <id>/brief.md where the sample has one,
    and checklist.json: each sample's planted and must-hold lines and its
    note.
book.py verify <out-dir>
    Fails, naming each, on a run that did not succeed: a rendering whose
    render.json is not JSON or whose status is not SUCCESS, or that wrote
    no out/held-back.md; an acquaintance, where the sample has a brief and
    a note, that wrote no answers.md of three answers; and a transcript of
    either that names a path outside its own workspace's sample (the
    book's other samples, checklist.json, kept-back.md).
book.py overlap <out-dir>
    Prints every run of eight or more words that a kept-back recording
    shares with a shown recording or a shown note, and that a kept-back
    sample's rendering shares with a shown note: a near-copy across the
    two parts, which would let the round reward copying.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
SHOWN = os.path.join(ROOT, "skills/field-notes-voice/references/book.md")
KEPT = os.path.join(HERE, "kept-back.md")
FENCE = re.compile(r"^```([\w-]+)\n(.*?)^```\n", re.S | re.M)


def samples(path, part):
    text = open(path, encoding="utf-8").read()
    for chunk in re.split(r"^## ", text, flags=re.M)[1:]:
        head, body = chunk.split("\n", 1)
        sid = head.split(".", 1)[0].strip()
        blocks = {label: content for label, content in FENCE.findall(body)}
        lists = {}
        for name in ("Planted", "Must hold"):
            m = re.search(rf"^{name}:\n((?:- .*\n(?:  .*\n)*)+)", body, re.M)
            items = re.split(r"^- ", m.group(1), flags=re.M)[1:] if m else []
            lists[name] = [" ".join(i.split()) for i in items]
        approved = bool(re.search(r"^The note \(approved by the operator", body, re.M))
        yield sid, {"part": part, "recording": blocks.get("recording", ""),
                    "brief": blocks.get("brief"), "note": blocks.get("note", ""),
                    "approved": approved,
                    "planted": lists["Planted"], "must_hold": lists["Must hold"]}


def section(text, start):
    """The text after the heading `start`, up to the next heading."""
    part = text.split(start, 1)[1]
    return re.split(r"^#{2,4} ", part, maxsplit=1, flags=re.M)[0]


def working(text, name, label):
    """What a companion working is: its opening paragraph and one passage."""
    part = text.split(f"## {name}\n", 1)[1]
    intro = part.strip().split("\n\n", 1)[0]
    block = dict(FENCE.findall(part))[label]
    return f"# {name}\n\n{intro}\n\n{block}"


def companion(path):
    text = open(path, encoding="utf-8").read()
    gnomon = working(text, "Gnomon", "function")
    fathom = working(text, "Fathom", "synthesis")
    names = ["At first sight", "A call", "A box", "In the drafting"]
    out = {}
    for n, name in enumerate(names, 1):
        rec = dict(FENCE.findall(section(text, f"#### {name}\n")))
        out[f"C{n}"] = {"recording": rec["recording"], "note": rec["field-notes"],
                        "intent": gnomon}
    part = text.split("## Fathom\n", 1)[1]
    rec = dict(FENCE.findall(section(part, "### Field notes\n")))
    out["C5"] = {"recording": rec["recording"], "note": rec["field-notes"],
                 "intent": fathom}
    for v in out.values():
        v.update(part="companion", brief=None, approved=False, planted=[], must_hold=[
            "each episode the companion's passage tells is told",
            "nothing the passage cut is told; an occasion may be told more "
            "coarsely than the passage tells it, since the passage models the "
            "voice and not the filter's bar"])
    return out


def extract(out, passages):
    kiln = open(os.path.join(HERE, "kiln-intent.md"), encoding="utf-8").read()
    book = dict(samples(SHOWN, "shown"))
    book.update(samples(KEPT, "kept-back"))
    for s in book.values():
        s["intent"] = kiln
    book.update(companion(passages))
    for sid, s in book.items():
        d = os.path.join(out, sid)
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "recording.md"), "w").write(s["recording"])
        open(os.path.join(d, "intent.md"), "w").write(s["intent"])
        if s["brief"]:
            open(os.path.join(d, "brief.md"), "w").write(s["brief"])
    json.dump(book, open(os.path.join(out, "checklist.json"), "w"), indent=1)
    print(f"{len(book)} samples: " + " ".join(sorted(book)))


def grams(text, n=8):
    w = re.findall(r"[a-z']+", text.lower())
    return {" ".join(w[i:i + n]) for i in range(len(w) - n + 1)}


def overlap(out):
    book = json.load(open(os.path.join(out, "checklist.json")))
    shown = {k: v for k, v in book.items() if v["part"] == "shown"}
    found = 0
    for k, v in book.items():
        if v["part"] != "kept-back":
            continue
        rendered = os.path.join(out, k, "out", "field-notes.md")
        rendered = open(rendered).read() if os.path.exists(rendered) else ""
        for s, w in shown.items():
            for what, a, b in (("recording", v["recording"], w["recording"] + w["note"]),
                               ("rendering", rendered, w["note"])):
                for g in sorted(grams(a) & grams(b)):
                    found += 1
                    print(f"{k} {what} ~ {s}: {g}")
    print(f"{found} shared runs")


def verify(out):
    book = json.load(open(os.path.join(out, "checklist.json")))
    brain = os.path.expanduser("~/.gemini/antigravity-cli/brain")
    bad = []
    for sid in sorted(book):
        d = os.path.join(out, sid)
        runs = [("render", os.path.join(d, "render.json"))]
        if book[sid]["brief"] and os.path.exists(os.path.join(d, "out", "field-notes.md")):
            runs.append(("acquaintance", os.path.join(d, "acquaintance.json")))
            answers = os.path.join(d, "answers.md")
            if not os.path.exists(answers) or len(
                    [l for l in open(answers) if l.strip()]) < 3:
                bad.append(f"{sid}: the acquaintance wrote no three answers")
        if not os.path.exists(os.path.join(d, "out", "held-back.md")):
            bad.append(f"{sid}: the rendering wrote no held-back.md")
        for what, path in runs:
            try:
                run = json.load(open(path))
            except (OSError, ValueError):
                bad.append(f"{sid}: the {what}'s run left no JSON")
                continue
            if run.get("status") != "SUCCESS":
                bad.append(f"{sid}: the {what}'s run ended {run.get('status')}: {run.get('error')}")
                continue
            log = os.path.join(brain, run["conversation_id"], ".system_generated",
                               "logs", "transcript_full.jsonl")
            seen = open(log, encoding="utf-8").read() if os.path.exists(log) else ""
            if not seen:
                bad.append(f"{sid}: the {what}'s transcript cannot be read")
            for other in ["checklist.json", "kept-back.md", out] + [
                    f"/{o}/{f}" for o in book if o != sid
                    for f in ("recording.md", "brief.md", "out/")]:
                if other in seen:
                    bad.append(f"{sid}: the {what}'s transcript names {other}")
    print("\n".join(bad) or "every run succeeded, inside its own workspace")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    {"extract": lambda: extract(sys.argv[2], sys.argv[3]),
     "overlap": lambda: overlap(sys.argv[2]),
     "verify": lambda: verify(sys.argv[2])}[sys.argv[1]]()
