#!/usr/bin/env python3
"""The judges of this part: errors of fact against the sources, and pairs, by readers outside every arm.

  panel3.py facts <p2> [effort]    each checker lists what a page says that its content contradicts
  panel3.py pairs <p2> [effort]    each judge says which of two pages for one brief is better
  panel3.py table <p2>             the tables

CMASIM's panel (panel2.py) with the asks word for word (its facts and pairs prompts, panel.py's
showing of a page), cut to what this part needs. Every page here has Fable's words or Astra's
layout or both, so the only judges of another maker are the outside two, Kimi and Grok, and of
the trial's own judges Neon. Facts are checked by Kimi, Grok and Neon; an agreed error is a
statement both Kimi and Grok list (two listings are one statement when the words they quote
share a run of 30 characters, agreed.py), and Neon's own count is given beside it. Pairs are
judged by Kimi and Grok alone, each shown each pair in both orders: four showings, the pair
going to the page most chose and tied at two each.

Pairs asked, within a brief (this part, A04Z5U): each two-step arm (astraL, opusL) against
Fable alone, every run of one against every run of the other; Opus's layout against Astra's on
the same words (run 1 against run 1, run 2 against run 2); and the handed-back page (astraLB)
against Fable alone and against Astra's own mend of the same words; and the page whose cold
read ran on Fable (astraLG) against Fable alone and against Astra's layout of the same words.
"""
import json
import sys
from collections import defaultdict
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "rig"))
import panel  # noqa: E402
import agreed  # noqa: E402

CHECKERS = ["kimi", "grok", "neon"]
JUDGES = ["kimi", "grok"]
ARMS = ("fable", "astraL", "opusL", "astraLB", "astraLG")
BASE = ("fable", "astraL")
LISTS = ["queue.list", "back.list", "gate.list"]


def pages(p2):
    return panel.pages(p2, LISTS)


def facts(p2, effort="medium"):
    found = pages(p2)
    jobs = []
    for run, page in found.items():
        folder = p2 / "briefs" / page["brief"] / "content"
        content = "\n\n".join(f"<file name=\"{f.name}\">\n{f.read_text(errors='replace')}\n</file>"
                              for f in sorted(folder.rglob("*")) if f.is_file())
        system = ("You check a web page's statements against the files it was to be built from. A page was "
                  "to be built from these files alone; where they say nothing, the page was to say nothing. "
                  f"Answer with JSON alone.\n\n{content}")
        prompt = (f"The page's words, as a reader's browser gives them:\n\n<words>\n{page['whole_text']}\n</words>"
                  "\n\nList every statement of fact on the page that the files contradict, or that the files do "
                  "not hold at all (a figure, a date, a state, a cause, a recommendation). A fair summing-up or "
                  "count of what the files say is not one, nor is the page's own title, labels, navigation or the "
                  "commit it names as its source. For each, quote the page and say in a line what the "
                  "files say instead, or that they are silent. Answer as JSON: {\"contradicted\": [{\"page\": "
                  "\"...\", \"files\": \"...\"}], \"not_held\": [{\"page\": \"...\", \"files\": \"silent\"}]}")
        for judge in CHECKERS:
            jobs.append({"key": f"{run}|{judge}", "run": run, "judge": judge, "prompt": prompt, "images": None,
                         "system": system})
    panel.run_all(jobs, p2 / "panel" / "facts.jsonl", effort)


def wanted(one, two):
    """Is this pair of pages of one brief asked?"""
    a, b = one["arm"], two["arm"]
    if a == b or not ({a, b} & set(BASE)):
        return False
    if "fable" in (a, b) and {a, b} & {"astraL", "opusL"}:
        return True
    if "fable" in (a, b):
        return True  # astraLB and astraLG, one page a brief each, against both of Fable's
    return one["n"] == two["n"]


def pairs(p2, effort="high"):
    found = pages(p2)
    by_brief = defaultdict(list)
    for page in found.values():
        by_brief[page["brief"]].append(page)
    jobs = []
    for brief, got in by_brief.items():
        said = panel.ask_of(p2, brief)
        for i, one in enumerate(got):
            for two in got[i + 1:]:
                if not wanted(one, two):
                    continue
                for (a, b), judge in product(((one, two), (two, one)), JUDGES):
                    prompt = (f"What <the person> asked for:\n\n<ask>\n{said}\n</ask>\n\nTwo pages built to that ask are "
                              f"shown, A and then B, {len(a['images'])} pictures of A followed by "
                              f"{len(b['images'])} of B.\n\n{panel.shown(a, 'PAGE A. ')}\n\n{panel.shown(b, 'PAGE B. ')}\n\n"
                              "Which would you put in front of him: the one that better tells him, at a desk and "
                              "on his phone, what he asked to know, and is better made? Answer as JSON: "
                              "{\"better\": \"A\" or \"B\", \"why\": \"one or two sentences\", "
                              "\"margin\": \"slight\" or \"clear\"}")
                    jobs.append({"key": f"{a['run']}>{b['run']}|{judge}", "a": a["run"], "b": b["run"], "brief": brief,
                                 "judge": judge, "prompt": prompt, "images": a["images"] + b["images"]})
    panel.run_all(jobs, p2 / "panel" / "pairs.jsonl", effort)


def decided(p2, found):
    """(run, run) sorted -> the run that won, "tie", or None while showings are missing."""
    rows = [row for row in panel.judged(p2 / "panel" / "pairs.jsonl")
            if not row.get("error") and (row.get("said") or {}).get("better") in ("A", "B")]
    votes = defaultdict(dict)
    for row in rows:
        votes[tuple(sorted((row["a"], row["b"])))][(row["judge"], row["a"])] = row["a"] if row["said"]["better"] == "A" else row["b"]
    out = {}
    for (one, two), by in votes.items():
        if one not in found or two not in found:
            continue
        picks = list(by.values())
        if len(picks) < 2 * len(JUDGES):
            out[(one, two)] = None
            continue
        first = sum(pick == one for pick in picks)
        out[(one, two)] = one if first * 2 > len(picks) else two if first * 2 < len(picks) else "tie"
    return out, rows


def errors(p2, found):
    """run -> {"agreed": n statements both Kimi and Grok list, "neon": n, "kimi": n, "grok": n, "statements": [...]}"""
    listed = defaultdict(dict)
    for row in panel.judged(p2 / "panel" / "facts.jsonl"):
        if row.get("error") or row["run"] not in found:
            continue
        listed[row["run"]][row["judge"]] = [item for item in ((row.get("said") or {}).get("contradicted") or []) if isinstance(item, dict)]
    out = {}
    for run, got in listed.items():
        groups = []
        for judge, items in got.items():
            for item in items:
                for group in groups:
                    if judge not in group["by"] and any(agreed.same(item.get("page"), other) for other in group["quotes"]):
                        group["by"][judge] = item
                        group["quotes"].append(item.get("page"))
                        break
                else:
                    groups.append({"by": {judge: item}, "quotes": [item.get("page")]})
        row = {judge: len(items) for judge, items in got.items()}
        if all(j in got for j in JUDGES):
            both = [g for g in groups if all(j in g["by"] for j in JUDGES)]
            row["agreed"] = len(both)
            row["statements"] = [{"page": str(g["by"]["kimi"].get("page"))[:300], "files": str(g["by"]["kimi"].get("files"))[:300]} for g in both]
        out[run] = row
    return out


def table(p2):
    found = pages(p2)
    mean = lambda values: sum(values) / len(values) if values else float("nan")
    out = []
    err = errors(p2, found)
    out += ["Errors of fact a page: statements both Kimi and Grok list as contradicted by the page's sources; then each checker's own count:", "",
            "| arm | pages checked by both | agreed by Kimi and Grok, a page | Kimi | Grok | Neon |", "| --- | --- | --- | --- | --- | --- |"]
    for arm in ARMS:
        rows = [err[run] for run, page in found.items() if page["arm"] == arm and run in err]
        both = [r["agreed"] for r in rows if "agreed" in r]
        if rows:
            out.append(f"| {arm} | {len(both)} | {mean(both):.1f} | " + " | ".join(
                f"{mean([r[j] for r in rows if j in r]):.1f}" if any(j in r for r in rows) else "-" for j in CHECKERS) + " |")
    won, rows = decided(p2, found)
    # arm pair -> brief -> [first won, lost, tied]
    tally = defaultdict(lambda: defaultdict(lambda: [0, 0, 0]))
    for (one, two), winner in won.items():
        if winner is None:
            continue
        a, b = found[one], found[two]
        for mine, other, run in ((a, b, one), (b, a, two)):
            tally[(mine["arm"], other["arm"])][mine["brief"]][0 if winner == run else 2 if winner == "tie" else 1] += 1
    out += ["", "Pairs decided by Kimi and Grok (four showings a pair; won-lost-tied for the arm named first), and by brief "
            "(a brief is won when the arm takes more of its pairs than it loses, level when the same):", "",
            "| arm | against | pairs won-lost-tied | briefs won / level / lost | by brief |", "| --- | --- | --- | --- | --- |"]
    briefs = sorted({page["brief"] for page in found.values()})
    summary = {}
    for first in ARMS:
        for second in BASE:
            got = tally.get((first, second))
            if not got or first == second or (first in BASE and second != "fable"):
                continue
            total = [sum(got[b][i] for b in got) for i in range(3)]
            w = sum(got[b][0] > got[b][1] for b in got)
            l = sum(got[b][0] < got[b][1] for b in got)
            by = ", ".join(f"{b} {got[b][0]}-{got[b][1]}-{got[b][2]}" for b in briefs if b in got)
            out.append(f"| {first} | {second} | {total[0]}-{total[1]}-{total[2]} | {w} / {len(got) - w - l} / {l} | {by} |")
            summary[f"{first}>{second}"] = {"pairs": total, "briefs": [w, len(got) - w - l, l], "by_brief": {b: got[b] for b in got}}
    out += ["", f"The page shown first (A) was chosen {sum(row['said']['better'] == 'A' for row in rows)} times of {len(rows)}.",
            f"Pairs with showings still missing: {sum(1 for v in won.values() if v is None)}."]
    every = [row for name in ("pairs.jsonl", "facts.jsonl") for row in panel.judged(p2 / "panel" / name)]
    out += ["", f"Asked: {len(every)} asks, ${sum(row.get('usd') or 0 for row in every):.2f}; "
            f"{sum(1 for row in every if row.get('error'))} came back empty or unreadable and were asked again."]
    (p2 / "panel" / "summary3.json").write_text(json.dumps({"errors": err, "pairs": summary}, indent=1))
    text = "\n".join(out)
    (p2 / "panel" / "table3.md").write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    p2 = Path(sys.argv[2])
    (p2 / "panel").mkdir(exist_ok=True)
    if sys.argv[1] == "table":
        table(p2)
    else:
        {"pairs": pairs, "facts": facts}[sys.argv[1]](p2, *sys.argv[3:4])
