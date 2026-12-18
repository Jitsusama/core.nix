#!/usr/bin/env python3
"""Layout by script: one row a page and one an arm, from what measure.js read off each page.

  layout.py <comm>      reads <comm>/m/*.json; writes <comm>/layout.json, table-layout-pages.md
                        and table-layout-arms.md

What each number is, at a desk's window (1440 by 900) and a phone's (390 by 844), dark look:

  measure          characters a full line of running prose holds: for each paragraph, list item
                   or caption that wraps, its widest line's width over its mean character width;
                   the median, weighted by characters. 45 to 75 is the range typography holds to.
  wide             share of that prose set wider than 80 characters a line.
  sizes            distinct type sizes a reader meets (to half a pixel), and those that set at
                   least 1% of the page's characters; body is the size most characters are set in.
  top / body       the largest size over the body size.
  contrast         WCAG contrast of each run of text against the ground behind it: the lowest, and
                   the share of characters under 4.5 and under 7. Text over a picture or gradient is
                   left out and counted apart.
  first words      words on the first screen, and their share of the page's.
  louder styles    on the first screen, the distinct ways text is made louder than body text:
                   larger (15% or more), bolder (600 or more where body is lighter), in a colour
                   (chroma 0.3 or more, by 30-degree hue), in capitals, or in a filled box. Each
                   distinct combination is one voice competing for the eye.
  loud runs        how many separate runs of text on the first screen are in a louder style.
  contenders       runs on the first screen set at 70% or more of its largest size: more than one
                   or two and nothing leads.
  ink              share of the first screen's pixels that are not ground; hues, the 30-degree
                   hue bands holding at least 0.05% of them; empty band, the tallest run of rows
                   with no ink, as a share of the screen.
  words, tables, lists, items, headings, folds, drawings: counted on the page as it loads.
  in lists / in tables   share of the page's characters set in list items / table cells.
  screens          the page's height in screens.
"""
import json
import re
import statistics as st
import sys
from collections import Counter, defaultdict
from pathlib import Path

ARMS = ("fable", "fableM", "opus", "opusM", "neon", "astra", "astraM")


def arm_of(name):
    brief, arm, n = name.rsplit("-", 2)
    return brief, arm, n


def weighted_median(pairs):
    pairs = sorted(pairs)
    total = sum(w for _, w in pairs)
    at = 0
    for value, weight in pairs:
        at += weight
        if at * 2 >= total:
            return value
    return None


def window(win):
    runs = [r for r in win["runs"] if not r["svg"]]
    chars = sum(r["chars"] for r in runs) or 1
    out = {}
    # Measure.
    prose = [(m["measure"], m["chars"]) for m in win["measures"]]
    out["measure"] = weighted_median(prose)
    out["wide"] = sum(c for m, c in prose if m > 80) / (sum(c for _, c in prose) or 1)
    out["narrow"] = sum(c for m, c in prose if m < 30) / (sum(c for _, c in prose) or 1)
    # Type scale.
    by_size = Counter()
    for r in runs:
        by_size[r["size"]] += r["chars"]
    body_runs = [r for r in runs if not r["heading"] and not r["nav"]]
    body_size = Counter()
    for r in body_runs:
        body_size[r["size"]] += r["chars"]
    body = body_size.most_common(1)[0][0] if body_size else 16
    out["body"] = body
    out["sizes"] = len(by_size)
    out["sizes_1pct"] = sum(1 for s, c in by_size.items() if c / chars >= 0.01)
    out["top"] = max(by_size) if by_size else body
    out["top_over_body"] = out["top"] / body
    out["smallest"] = min(by_size) if by_size else body
    out["small_share"] = sum(c for s, c in by_size.items() if s < 12) / chars
    # Contrast.
    plain = [r for r in win["runs"] if not r["picture"] and r["chars"] >= 2]
    plain_chars = sum(r["chars"] for r in plain) or 1
    out["contrast_min"] = min((r["ratio"] for r in plain), default=None)
    out["under_45"] = sum(r["chars"] for r in plain if r["ratio"] < 4.5) / plain_chars
    out["under_7"] = sum(r["chars"] for r in plain if r["ratio"] < 7) / plain_chars
    out["over_picture"] = sum(r["chars"] for r in win["runs"] if r["picture"]) / (sum(r["chars"] for r in win["runs"]) or 1)
    # The first screen.
    first = [r for r in win["runs"] if r["first"]]
    words = lambda rs: sum(len(r["words"].split()) for r in rs)
    out["first_words"] = words(first)
    out["first_share"] = words(first) / (words(win["runs"]) or 1)
    body_weight = Counter()
    for r in body_runs:
        if r["size"] == body:
            body_weight[r["weight"]] += r["chars"]
    weight = body_weight.most_common(1)[0][0] if body_weight else 400

    def voice(r):
        larger = r["size"] >= body * 1.15
        bolder = r["weight"] >= 600 and weight < 600
        hued = r["sat"] >= 0.3
        if not (larger or bolder or hued or r["upper"] or r["boxed"]):
            return None
        return (r["size"] if larger else 0, bolder, r["hue"] // 30 if hued else -1, r["upper"], r["boxed"])

    voices = [voice(r) for r in first]
    out["louder_styles"] = len({v for v in voices if v})
    out["loud_runs"] = sum(1 for v in voices if v)
    out["loud_share"] = sum(r["chars"] for r, v in zip(first, voices) if v) / (sum(r["chars"] for r in first) or 1)
    top_first = max((r["size"] for r in first if not r["svg"]), default=body)
    out["contenders"] = sum(1 for r in first if not r["svg"] and r["size"] >= 0.7 * top_first)
    out["first_top"] = top_first
    out["first_hues"] = len({r["hue"] // 30 for r in first if r["sat"] >= 0.3})
    picture = win.get("picture") or {}
    out["ink"] = picture.get("ink")
    out["hues"] = picture.get("hues")
    out["empty_band"] = picture.get("longestEmptyBand")
    # The whole page.
    text = win["text"]
    out["words"] = len(text.split())
    out["words_opened"] = len(win.get("textOpened", text).split())
    counts = win["counts"]
    for key in ("headings", "tables", "rows", "lists", "items", "folds", "drawings", "paragraphs", "pages", "links"):
        out[key] = counts[key]
    all_chars = sum(r["chars"] for r in win["runs"]) or 1
    out["in_lists"] = sum(r["chars"] for r in win["runs"] if r["item"]) / all_chars
    out["in_tables"] = sum(r["chars"] for r in win["runs"] if r["cell"]) / all_chars
    out["words_a_heading"] = out["words"] / max(1, counts["headings"])
    sentences = [s for s in re.split(r"(?<=[.!?])\s+", " ".join(r["words"] for r in win["runs"] if not r["heading"] and not r["nav"] and not r["cell"] and r["chars"] > 40)) if len(s.split()) > 2]
    out["sentence_words"] = st.mean(len(s.split()) for s in sentences) if sentences else None
    out["screens"] = win["height"] / win["vh"]
    out["sideways"] = win["wide"] > win["vw"] + 2
    out["errors"] = len(win.get("errors") or [])
    return out


COLUMNS = [
    ("measure", "measure", "{:.0f}"), ("wide", "wide", "{:.0%}"), ("sizes", "sizes", "{:.0f}"), ("sizes_1pct", "sizes over 1%", "{:.0f}"),
    ("top_over_body", "top / body", "{:.1f}"), ("contrast_min", "lowest contrast", "{:.1f}"), ("under_45", "under 4.5", "{:.1%}"),
    ("under_7", "under 7", "{:.0%}"), ("first_words", "first words", "{:.0f}"), ("first_share", "share of page", "{:.0%}"),
    ("louder_styles", "louder styles", "{:.1f}"), ("loud_runs", "loud runs", "{:.0f}"), ("contenders", "contenders", "{:.1f}"),
    ("ink", "ink", "{:.1%}"), ("hues", "hues", "{:.1f}"), ("empty_band", "empty band", "{:.0%}"),
]
WHOLE = [
    ("words", "words", "{:.0f}"), ("words_opened", "with folds opened", "{:.0f}"), ("screens", "screens", "{:.1f}"), ("headings", "headings", "{:.0f}"),
    ("words_a_heading", "words a heading", "{:.0f}"), ("sentence_words", "words a sentence", "{:.0f}"), ("tables", "tables", "{:.1f}"),
    ("lists", "lists", "{:.1f}"), ("items", "list items", "{:.0f}"), ("in_lists", "in lists", "{:.0%}"), ("in_tables", "in tables", "{:.0%}"),
    ("folds", "folds", "{:.1f}"), ("drawings", "drawings", "{:.1f}"), ("pages", "pages", "{:.1f}"),
]


def cell(value, shape):
    return "-" if value is None else shape.format(value)


def main():
    comm = Path(sys.argv[1])
    aside = {line.split()[0] for line in (comm / "set-aside.txt").read_text().splitlines() if line.strip()} if (comm / "set-aside.txt").exists() else set()
    rows = {}
    for file in sorted((comm / "m").glob("*.json")):
        got = json.loads(file.read_text())
        if got.get("error") or "desk" not in got["windows"] or "phone" not in got["windows"]:
            print("skipped", file.stem, got.get("error"))
            continue
        rows[file.stem] = {"desk": window(got["windows"]["desk"]), "phone": window(got["windows"]["phone"])}
    (comm / "layout.json").write_text(json.dumps(rows, indent=1))
    mean = lambda values: st.mean(v for v in values if v is not None) if any(v is not None for v in values) else None
    by_arm = defaultdict(list)
    for name, row in rows.items():
        if name not in aside:
            by_arm[arm_of(name)[1]].append(row)
    arms = [a for a in ARMS if a in by_arm] + sorted(a for a in by_arm if a not in ARMS)
    out = []
    for where in ("desk", "phone"):
        out += [f"At the {where}'s window, a page (mean of the arm's pages):", "",
                "| arm | pages | " + " | ".join(label for _, label, _ in COLUMNS) + " |",
                "| --- | --- | " + " | ".join("---" for _ in COLUMNS) + " |"]
        for arm in arms:
            got = by_arm[arm]
            out.append(f"| {arm} | {len(got)} | " + " | ".join(cell(mean([r[where][k] for r in got]), shape) for k, _, shape in COLUMNS) + " |")
        out.append("")
    out += ["The whole page, as it loads at the desk:", "",
            "| arm | pages | " + " | ".join(label for _, label, _ in WHOLE) + " |", "| --- | --- | " + " | ".join("---" for _ in WHOLE) + " |"]
    for arm in arms:
        got = by_arm[arm]
        out.append(f"| {arm} | {len(got)} | " + " | ".join(cell(mean([r['desk'][k] for r in got]), shape) for k, _, shape in WHOLE) + " |")
    text = "\n".join(out)
    (comm / "table-layout-arms.md").write_text(text + "\n")
    pages = []
    for where in ("desk", "phone"):
        pages += [f"At the {where}'s window:", "", "| page | " + " | ".join(label for _, label, _ in COLUMNS) + " |",
                  "| --- | " + " | ".join("---" for _ in COLUMNS) + " |"]
        for name, row in rows.items():
            pages.append(f"| {name} | " + " | ".join(cell(row[where][k], shape) for k, _, shape in COLUMNS) + " |")
        pages.append("")
    pages += ["The whole page, as it loads at the desk:", "", "| page | " + " | ".join(label for _, label, _ in WHOLE) + " |",
              "| --- | " + " | ".join("---" for _ in WHOLE) + " |"]
    for name, row in rows.items():
        pages.append(f"| {name} | " + " | ".join(cell(row['desk'][k], shape) for k, _, shape in WHOLE) + " |")
    (comm / "table-layout-pages.md").write_text("\n".join(pages) + "\n")
    print(text)


if __name__ == "__main__":
    main()
