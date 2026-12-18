#!/usr/bin/env python3
"""The research cell's script measures (its measures.md, M1 to M28) on every measured page.

  rubric.py <comm>      after measure.js and picture.py

Reads m/<page>.json and pic/<page>.json; writes rubric/<page>.json (each measure's values
and whether it passes its threshold, at the desk and on the phone), rubric.json, and
table-rubric.md: a row a measure, a column an arm, each cell the arm's mean value and how
many of its pages pass. Each threshold carries its standing as measures.md gives it:
standard (WCAG), study, ruling (the web-design skill already holds pages to it) or
provisional (a starting value, not yet set against pages <the person> has judged).

Where this differs from measures.md, and why:
  M1   the measure is each wrapping block's widest line in characters (measure.js), and
       the median is over blocks; measures.md takes it over lines.
  M3   a drawing's labels are left out of the sizes (they scale with the drawing; M21 holds
       them to 12 px).
  M7   the lede is left out, and a run counts as marked by colour when it differs from its
       own block's colour, not the body's.
  M8   a short line set close over a heading (a kicker) counts as part of the heading.
  M5   the words' order is by size, then top, then left, from runs of text, not single words.
  M10  APCA is coded here from its published constants (0.1.9), not the reference package.
  M12  the leader counts as the title when it overlaps the title or the lede most: on these
       pages the two blur into one mass.
  M13 (a trained attention model) is not run: none is installed here.
  M21's legend and far-text checks, M22's position cue, M23's message terms and M25 (state
       by colour alone) are not coded; they need a person or a viewer, or a file these pages
       do not have.
  The looks: every page is measured in the dark look alone, the look the pages were built
       to open in on <the person>'s machines.
"""
import json
import re
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

ARMS = ("fable", "fableM", "opus", "opusM", "neon", "astra", "astraM", "astraR")
NAN = float("nan")


def arm_of(name):
    return name.rsplit("-", 2)[1]


def inside(run, box):
    return bool(box) and run["left"] >= box[0] - 2 and run["right"] <= box[2] + 2 and run["top"] >= box[1] - 2 and run["bottom"] <= box[3] + 2


def words_of(text):
    return [w for w in text.split() if any(ch.isalnum() for ch in w)]


def apca(text, ground):
    def y(c):
        v = sum(k * (ch / 255) ** 2.4 for k, ch in zip((0.2126729, 0.7151522, 0.0721750), c))
        return v + (0.022 - v) ** 1.414 if v < 0.022 else v
    yt, yb = y(text), y(ground)
    if abs(yb - yt) < 0.0005:
        return 0.0
    if yb > yt:
        s = (yb ** 0.56 - yt ** 0.57) * 1.14
        return 0.0 if s < 0.1 else (s - 0.027) * 100
    s = (yb ** 0.65 - yt ** 0.62) * 1.14
    return 0.0 if s > -0.1 else (s + 0.027) * 100


def measures(page, pic, where):
    w = page["windows"][where]
    x = w.get("extra") or {}
    if x.get("error") or not x:
        return {}
    p = (pic.get("windows") or {}).get(where, {})
    desk = where == "desk"
    runs = w["runs"]
    out = {}

    def put(mid, name, value, ok, threshold, standing):
        out[f"{mid} {name}"] = {"value": value, "pass": ok, "threshold": threshold, "standing": standing}

    # M1 measure.
    blocks = [m for m in w["measures"] if m["lines"] >= 3]
    if blocks:
        cpl = st.median(m["measure"] for m in blocks)
        over = sum(m["chars"] for m in blocks if m["measure"] > 80) / sum(m["chars"] for m in blocks)
        widths = sorted(m["measure"] for m in blocks)
        p95 = widths[min(len(widths) - 1, round(0.95 * (len(widths) - 1)))]
        # The research cell's change of 20:28Z (its commit 5092c55928ce): 45 to 80 at the desk and the
        # widest twentieth at most 90; the share set wider than 80 is still said but no longer scored.
        put("M1", "characters a line, median", cpl, (45 <= cpl <= 80) if desk else (30 <= cpl <= 50), "45..80 desk, 30..50 phone", "ruling and standard (WCAG 1.4.8); floor and phone provisional")
        if desk:
            put("M1", "characters a line, 95th percentile", p95, p95 <= 90, "<= 90", "provisional")
        put("M1", "share of prose set wider than 80", over, None, "said, not scored", "not scored")
    # M2 body type.
    body = x["body"]
    put("M2", "body size, px", body["size"], body["size"] >= 16, ">= 16", "provisional")
    put("M2", "x-height, px", body["xheight"], body["xheight"] >= 8, ">= 8 (9.4 the target)", "study")
    if body.get("leading"):
        put("M2", "leading", body["leading"], 1.4 <= body["leading"] <= 1.7, "1.4..1.7", "provisional (1.5 is WCAG 1.4.8)")
    # M3 type scale.
    own = [r for r in runs if not r["nav"] and not r["svg"]]  # a drawing's labels scale with it and are held to M21
    chars = sum(r["chars"] for r in own) or 1
    by_size = defaultdict(lambda: defaultdict(int))
    for r in own:
        by_size[r["size"]][(r["weight"], r["italic"], r["family"])] += r["chars"]
    heads = {v["size"] for v in x.get("headStyles", {}).values()}
    sizes = sorted(s for s, looks in by_size.items() if sum(looks.values()) / chars >= 0.005 or any(abs(s - h) < 0.26 for h in heads))
    look = {s: max(by_size[s].items(), key=lambda kv: kv[1])[0] for s in sizes}
    near = [(a, b) for a, b in zip(sizes, sizes[1:]) if b / a < 1.12 and abs(look[a][0] - look[b][0]) < 200 and look[a][1] == look[b][1] and look[a][2] == look[b][2]]
    ranks = [("body", {"size": body["size"], "weight": body["weight"], "italic": body["italic"], "family": body["family"]})]
    ranks += [(k, x["headStyles"][k]) for k in ("h4", "h3", "h2", "h1") if k in x.get("headStyles", {})]
    breaks = [f"{hi[0]}/{lo[0]}" for lo, hi in zip(ranks, ranks[1:])
              if not (hi[1]["size"] / lo[1]["size"] >= 1.12 or hi[1]["size"] == lo[1]["size"] and hi[1]["weight"] - lo[1]["weight"] >= 100
                      or hi[1]["italic"] != lo[1]["italic"] or hi[1]["family"] != lo[1]["family"])]
    put("M3", "type sizes in use", len(sizes), len(sizes) <= 6, "<= 6", "provisional")
    put("M3", "pairs of sizes too near to tell apart", len(near), not near, "0", "provisional")
    put("M3", "heading ranks not told apart", len(breaks), not breaks, "0", "provisional")
    # M4 first screen's budget.
    first = x["first"]
    seen = [r for r in runs if r["first"]]
    count = lambda rs: sum(len(words_of(r["words"])) for r in rs)
    title = [r for r in seen if inside(r, first.get("h1"))]
    lede = [r for r in seen if inside(r, first.get("lede")) and r not in title]
    chrome = [r for r in seen if r["nav"] and r not in title and r not in lede]
    figure = [r for r in seen if (r["svg"] or inside(r, first.get("figure"))) and r not in title and r not in lede and r not in chrome]
    total = count(seen) or 1
    words_own = total - count(title) - count(lede) - count(chrome) - count(figure)
    if desk:
        put("M4", "first screen's words beyond title, lede, chrome and figure", words_own, words_own <= 75, "<= 75", "provisional")
    else:
        put("M4", "first screen's words beyond title, lede, chrome and figure", words_own, None, "reported", "-")
    put("M4", "chrome's share of the first screen's words", count(chrome) / total, count(chrome) / total < 0.15, "< 0.15", "provisional")
    put("M4", "something crosses the fold", 1.0 if first.get("foldCross") or p.get("fold_band_ink", 0) > 0.02 else 0.0,
        bool(first.get("foldCross") or p.get("fold_band_ink", 0) > 0.02), "true", "provisional")
    # M5 glance words.
    tw = first.get("h1Words", 0)
    put("M5", "title's words", tw, 3 <= tw <= 8, "3..8 (the skill rules 3..6)", "ruling")
    if p.get("glance_20") is not None and title:
        glance = set(words_of(p["glance_20"].replace("/", " ")))
        whole = all(word in glance for r in title for word in words_of(r["words"]))
        put("M5", "whole title among the 20 largest words", 1.0 if whole else 0.0, whole, "true", "provisional")
    # M6 the skim layer.
    sk = x["skim"]
    heads_words = [len(words_of(h)) for h in sk["headings"]]
    openings = sum(len(words_of(part.get("first") or "")) for part in w.get("skim", []))
    core = tw + first.get("ledeWords", 0) + sum(heads_words)
    layer = tw + sum(heads_words) + openings + sk["marked"] + sum(sk["captions"]) + sum(len(words_of(s)) for s in sk["summaries"])
    put("M6", "words in title, lede and headings", core, 40 <= core <= 120, "40..120", "provisional (120 is thirty seconds' reading)")
    put("M6", "words in the whole skim layer", layer, layer <= 350, "<= 350", "provisional")
    if heads_words:
        good = sum(3 <= n <= 12 for n in heads_words) / len(heads_words)
        put("M6", "share of headings of 3 to 12 words", good, good == 1, "1", "provisional")
    put("M6", "most words between two headings", sk["maxBetween"], sk["maxBetween"] <= 400, "<= 400", "ruling")
    # M7 emphasis.
    em = x["emphasis"]
    share = em["markedWords"] / em["proseWords"] if em["proseWords"] else 0.0
    put("M7", "share of prose words marked out", share, share <= 0.10, "<= 0.10", "provisional")
    put("M7", "prose blocks more than half marked out", em["loudBlocks"], em["loudBlocks"] == 0, "0", "provisional")
    # M8 proximity.
    ties = x["ties"]
    if ties:
        tied = sum(1 for t in ties if t["below"] <= 0 or t["above"] / max(t["below"], 0.5) >= 1.5) / len(ties)
        put("M8", "share of headings nearer what they head than what they follow", tied, tied >= 0.9, ">= 0.9", "ruling for the direction; 1.5 provisional")
    # M9 alignment.
    if desk:
        put("M9", "left edges holding 5% of blocks or more", len(x["edges"]), len(x["edges"]) <= 2, "<= 2", "provisional")
    # M10 contrast of body text.
    prose = defaultdict(int)
    for r in runs:
        if abs(r["size"] - body["size"]) < 0.26 and not (r["heading"] or r["nav"] or r["svg"] or r["link"]):
            prose[(tuple(r["colour"]), tuple(r["ground"]))] += r["chars"]
    if prose:
        colour, ground = max(prose.items(), key=lambda kv: kv[1])[0]
        ratio = next(r["ratio"] for r in runs if tuple(r["colour"]) == colour and tuple(r["ground"]) == ground)
        put("M10", "body text's contrast, WCAG ratio", ratio, ratio >= 4.5, ">= 4.5 (7 for AAA)", "standard")
        lc = abs(apca(colour, ground))
        put("M10", "body text's contrast, APCA Lc", lc, None, "reported; 75 the method's floor for body text", "a draft method")
    # M11 size of the page.
    put("M11", "the page's own words", sk["ownWords"], None, "reported", "-")
    # M12, M14 to M18 from the picture.
    if p:
        m12 = p["M12"]
        put("M12", "blur masses on the first screen", m12["masses"], 2 <= m12["masses"] <= 7, "2..7", "provisional")
        put("M12", "masses at least half as loud as the loudest", m12["competing"], m12["competing"] <= 3, "<= 3", "provisional")
        lead = m12["leader_is"] in ("h1", "lede", "figure")
        put("M12", "the loudest mass is the title or the main figure", 1.0 if lead else 0.0, lead, "true", "provisional")
        dens = p["M14"]["contour_density"]
        put("M14", "contour density of the first screen", dens, dens < 0.0495, "< 0.0495 (AIM's dense band)", "study")
        put("M15", "PNG bytes a pixel", p["M15"]["png_bpp"], None, "reported", "-")
        put("M17", "colourfulness", p["M17"]["colourfulness"], None, "reported (15 slightly, 33 moderately)", "study")
        put("M18", "hue clusters", p["M18"]["hue_clusters"], p["M18"]["hue_clusters"] <= 3, "<= 3", "provisional")
        put("M18", "accent's share of the first screen", p["M18"]["accent_share"], p["M18"]["accent_share"] < 0.10, "< 0.10", "provisional")
    put("M16", "items on the first screen", first["items"], first["items"] <= 25, "<= 25", "provisional")
    # M19 scent.
    sc = x["scent"]
    put("M19", "links named 'here', 'more' and the like", sc["vague"], sc["vague"] == 0, "0", "standard (WCAG 2.4.4)")
    put("M19", "folds whose name is under 3 or over 15 words", sc["bareSummaries"], sc["bareSummaries"] == 0, "0", "provisional")
    # M20 setting.
    put("M20", "share of prose justified", em["justifiedShare"], em["justifiedShare"] == 0, "0", "standard (WCAG 1.4.8)")
    # M21 figures.
    figs = x["figures"]
    put("M21", "figures", len(figs), None, "reported", "-")
    if figs:
        capped = sum(1 for f in figs if 5 <= f["caption"] <= 40) / len(figs)
        put("M21", "share of figures with a caption of 5 to 40 words", capped, capped == 1, "1", "study")
        labels = [f["labelMin"] for f in figs if f.get("labelMin")]
        if labels:
            put("M21", "smallest label in a drawing, px", min(labels), min(labels) >= 12, ">= 12", "ruling")
    # M22 wayfinding.
    way = x["way"]
    put("M22", "screens tall", way["screens"], None, "reported", "-")
    put("M22", "one h1 and no heading level skipped", 1.0 if way["h1"] == 1 and way["skipped"] == 0 else 0.0, way["h1"] == 1 and way["skipped"] == 0, "true", "standard practice (WCAG 1.3.1)")
    # M23 disclosure.
    shut, opened = len(words_of(w.get("text") or "")), len(words_of(w.get("textOpened") or ""))
    put("M23", "share of words behind closed folds", max(0.0, 1 - shut / opened) if opened else 0.0, None, "reported", "-")
    # M24 tables.
    tables = x["tables"]
    put("M24", "tables", len(tables), None, "reported", "-")
    if tables:
        put("M24", "tables without header cells", sum(1 for t in tables if not t["headed"]), all(t["headed"] for t in tables), "0", "standard (WCAG 1.3.1)")
        put("M24", "number columns not set right in tabular figures", sum(t["ragged"] for t in tables), not any(t["ragged"] for t in tables), "0", "provisional")
        put("M24", "cells of more than 25 words", sum(t["proseCells"] for t in tables), not any(t["proseCells"] for t in tables), "0", "provisional")
    # M26 motion (measured once, at the desk).
    motion = page.get("motion")
    if desk and motion:
        at5 = motion["at5"]
        quiet = at5["running"] == 0 and at5["endless"] == 0 and at5["autoplay"] == 0 and motion["still"]
        put("M26", "nothing moves five seconds in", 1.0 if quiet else 0.0, quiet, "true", "standard (WCAG 2.2.2) and ruling")
        put("M26", "layout shift on arrival", motion["cls"], motion["cls"] < 0.02, "< 0.02", "ruling")
        put("M26", "share of the window held by sticky parts", motion["stickyShare"], motion["stickyShare"] < 0.10, "< 0.10", "provisional")
    # M27 one kind, one look.
    split = [k for k, v in x["kinds"].items() if v["looks"] > 1]
    put("M27", "kinds of thing set in more than one look", len(split), not split, "0", "provisional")
    return out


def main():
    comm = Path(sys.argv[1])
    aside = comm / "set-aside.txt"
    set_aside = {line.split()[0] for line in aside.read_text().splitlines() if line.strip()} if aside.exists() else set()
    (comm / "rubric").mkdir(exist_ok=True)
    every = {}
    for file in sorted((comm / "m").glob("*.json")):
        if file.stem in set_aside:
            continue
        page = json.loads(file.read_text())
        pic = comm / "pic" / f"{file.stem}.json"
        pic = json.loads(pic.read_text()) if pic.exists() else {}
        got = {where: measures(page, pic, where) for where in ("desk", "phone") if where in page.get("windows", {})}
        if not got.get("desk"):
            continue
        (comm / "rubric" / f"{file.stem}.json").write_text(json.dumps(got, indent=1))
        every[file.stem] = got
    (comm / "rubric.json").write_text(json.dumps(every))
    by_arm = defaultdict(list)
    for name, got in every.items():
        by_arm[arm_of(name)].append(got)
    arms = [a for a in ARMS if a in by_arm] + sorted(a for a in by_arm if a not in ARMS)
    out = []
    for where in ("desk", "phone"):
        names = []
        for got in every.values():
            for key in got.get(where, {}):
                if key not in names:
                    names.append(key)
        order = {key: i for i, key in enumerate(names)}
        names = sorted(names, key=lambda k: (int(re.match(r"M(\d+)", k).group(1)), order[k]))
        out += [f"At the {where} ({'1440 by 900' if where == 'desk' else '390 by 844'}), a cell the arm's mean and, where the measure has a threshold, how many of its pages pass:", "",
                "| measure | threshold | standing | " + " | ".join(f"{a} ({len(by_arm[a])})" for a in arms) + " |", "| --- | --- | --- | " + " | ".join("---" for _ in arms) + " |"]
        fails = {a: {"firm": [], "provisional": []} for a in arms}
        for key in names:
            cells, sample = [], None
            for arm in arms:
                rows = [g[where][key] for g in by_arm[arm] if key in g.get(where, {})]
                if not rows:
                    cells.append("-")
                    continue
                sample = rows[0]
                value = st.mean(r["value"] for r in rows)
                shown = f"{value:.0%}" if "share" in key and value <= 1 else f"{value:.3f}" if value < 0.1 and value else f"{value:.1f}" if value < 100 else f"{value:.0f}"
                judged = [r for r in rows if r["pass"] is not None]
                cells.append(shown + (f" ({sum(r['pass'] for r in judged)}/{len(judged)})" if judged else ""))
            out.append(f"| {key} | {sample['threshold']} | {sample['standing']} | " + " | ".join(cells) + " |")
        for arm in arms:
            for g in by_arm[arm]:
                judged = [v for v in g.get(where, {}).values() if v["pass"] is not None]
                fails[arm]["firm"].append(sum(1 for v in judged if not v["pass"] and not v["standing"].startswith("provisional")))
                fails[arm]["provisional"].append(sum(1 for v in judged if not v["pass"] and v["standing"].startswith("provisional")))
        out.append("| thresholds failed a page: standard, study or ruling | | | " + " | ".join(f"{st.mean(fails[a]['firm']):.1f}" for a in arms) + " |")
        out.append("| thresholds failed a page: provisional | | | " + " | ".join(f"{st.mean(fails[a]['provisional']):.1f}" for a in arms) + " |")
        out.append("")
    text = "\n".join(out)
    (comm / "table-rubric.md").write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
