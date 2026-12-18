#!/usr/bin/env python3
"""Part 2's blind panel: the three models judge photographs of each built page with its words.

  panel.py marks <p2> [effort]   each judge marks each page alone
  panel.py pairs <p2> [effort]   each judge says which of two pages for the same brief is better
  panel.py table <p2>            the tables, from what has been judged

A page is shown as its first screen at a desk (1440 by 900), its first screen on a phone
(375 by 667), and the whole page at a desk's width in tiles (the first TILES of them),
with the page's words (the first WORDS characters), the brief its builder was given, and
the web-design skill's five gates as the standard. Nothing says who built it.

Marks: every judge marks every page, but a page's marks come only from the two judges
whose model did not build it; the third judge's marks are kept to say how it marks its own.

Pairs: two pages for the same brief under the letters A and B, shown in both orders.
Across models (the high runs), a pair is decided only by the judge whose model built
neither: its two showings agreeing decide it, disagreeing make it a tie. The other two
judges are asked too, only to say how often each prefers its own model's page. High
against medium within a model is decided by the other two models' judges, four showings.

An answer that comes back empty (a judge that spent its allowance thinking) is asked once
more at medium and marked so.
"""

import json
import re
import sys
import threading
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from itertools import combinations, product
from pathlib import Path

S = Path("<workspaces>/QEST-20261218-A04Z5U")
sys.path.insert(0, str(S / "rig"))
GATES = Path("<workspaces>/QEST-20261218-A04Z5U/agent/skills/web-design/gates.md")
JUDGES = ["astra", "neon", "fable"]
MODEL_OF = {"astra": "astra", "astraM": "astra", "neon": "neon", "fable": "fable", "fableM": "fable",
            "astraR": "astra", "astraLF": "astra", "astraLM": "astra", "astraLL": "astra", "astraLG": "astra",
            "astraL": "astra", "astraLB": "astra", "opusL": "opus"}
TILES, WORDS = 3, 12000
MARKS = ["first_screen", "cold_read", "desk", "phone", "fits_ask", "show_person"]
LOCK = threading.Lock()

SYSTEM = ("You are judging web pages built for <the person>, the owner of core.nix, from photographs and "
          "the page's words. Judge what is in front of you, plainly, as a reader who was not there "
          "when it was made. Answer with JSON alone.")


def pages(p2, lists=("queue.list",)):
    """Every run that built a page and was measured: name -> what a judge is shown."""
    found = {}
    aside = p2 / "set-aside.txt"
    set_aside = {line.split()[0] for line in aside.read_text().splitlines() if line.strip()} if aside.exists() else set()
    for line in (line for name in lists for line in (p2 / name).read_text().splitlines() if line.strip()):
        parts = line.split()
        # A page by two models (`duo <brief> <words arm> <layout arm> <n> <port>`) is the layout run's.
        brief, arm, n = (parts[1], parts[3], parts[4]) if parts[0] == "duo" else parts[:3]
        run = f"{brief}-{arm}-{n}"
        measured = p2 / "eval" / f"{run}.json"
        # A run the rig itself ended is kept and measured, and is no page of the panel's.
        if not measured.exists() or run in set_aside:
            continue
        got = json.loads(measured.read_text())
        photos = got.get("photos", {})
        if not photos.get("desk") or not photos.get("phone"):
            continue
        shown = [photos["desk"][0], photos["phone"][0], *photos.get("whole", [])[:TILES]]
        found[run] = {"run": run, "brief": brief, "arm": arm, "model": MODEL_OF[arm], "n": n,
                      "images": [str(p2 / "photos" / name) for name in shown],
                      "tiles": len(photos.get("whole", [])), "text": got.get("text", "")[:WORDS],
                      "whole_text": got.get("text", "")}
    return found


def standard():
    text = GATES.read_text()
    return text[text.index("## What Must Pass"):text.index("A page already live")].strip()


def ask_of(p2, brief):
    return (p2 / "briefs" / brief / "brief.md").read_text().split("\n\n")[0].strip()


def shown(page, label=""):
    tiles = min(page["tiles"], TILES)
    return (f"{label}Pictures, in order: its first screen at a desk (1440 by 900); its first screen on a "
            f"phone (375 wide); then the whole page at a desk's width, top down, in {tiles} "
            f"tile{'s' if tiles != 1 else ''}"
            + (f" (the page runs on past them: {page['tiles']} tiles in all)" if page["tiles"] > TILES else "")
            + f".\n\nIts words, as a reader's browser gives them:\n\n<words>\n{page['text']}\n</words>")


def json_of(text):
    found = re.search(r"\{.*\}", text or "", re.S)
    if not found:
        return None
    try:
        return json.loads(found.group(0))
    except ValueError:
        return None


def judged(path):
    if not path.exists():
        return []
    rows = []
    for line in path.read_text().splitlines():
        # Two runs may write this file at once; a line they tore between them is passed over and asked again.
        try:
            rows.append(json.loads(line))
        except ValueError:
            continue
    return rows


def run_all(jobs, path, effort):
    """Ask each job not yet answered; one line a judgement, written as it lands."""
    import llm
    have = {row["key"] for row in judged(path) if not row.get("error")}
    jobs = [job for job in jobs if job["key"] not in have]
    print(f"{len(jobs)} to ask at {effort}", flush=True)

    def one(job):
        got = llm.ask(job["judge"], job.get("system", SYSTEM), job["prompt"], effort=effort, max_tokens=32000,
                      images=job["images"], cache="system" in job)
        said = json_of(got["text"])
        row = {k: v for k, v in job.items() if k not in ("prompt", "images", "system")}
        row.update(effort_judged=effort, said=said, text=got["text"][:4000], usd=got["usd"],
                   seconds=got["seconds"], error=got["error"] or (None if said else "no JSON"))
        with LOCK:
            with path.open("a") as file:
                file.write(json.dumps(row) + "\n")
            print(job["key"], row["seconds"], row["usd"], row["error"] or "", flush=True)

    import os
    with ThreadPoolExecutor(int(os.environ.get("PANEL_WORKERS", "10"))) as pool:
        list(pool.map(one, jobs))


def marks(p2, effort="high"):
    found, rule = pages(p2), standard()
    jobs = []
    for run, page in found.items():
        prompt = (f"What <the person> asked for:\n\n<ask>\n{ask_of(p2, page['brief'])}\n</ask>\n\n"
                  f"The standard his pages are held to:\n\n<standard>\n{rule}\n</standard>\n\n"
                  f"One page built to that ask is shown. {shown(page)}\n\n"
                  "Mark it 1 (poor) to 5 (excellent) on each of: first_screen (does the first screen, at "
                  "the desk and on the phone, say what the page is for and where things stand); cold_read "
                  "(would a reader who was not there take the right thing from it in two minutes); desk (how "
                  "it is laid out and looks at the desk); phone (the same on the phone); fits_ask (does it do "
                  "what he asked, with nothing he did not ask for); show_person (would you put it in front of "
                  "him as it stands). Then name up to five faults you can see, worst first, each as where and "
                  "what.\n\nAnswer as JSON: {\"says\": \"one sentence: what this page tells its reader\", "
                  "\"marks\": {\"first_screen\": n, \"cold_read\": n, \"desk\": n, \"phone\": n, \"fits_ask\": n, "
                  "\"show_person\": n}, \"faults\": [\"where: what\", ...]}")
        for judge in JUDGES:
            jobs.append({"key": f"{run}|{judge}", "run": run, "judge": judge, "prompt": prompt,
                         "images": page["images"]})
    run_all(jobs, p2 / "panel" / "marks.jsonl", effort)


def facts(p2, effort="medium"):
    """Each judge reads the content a page was to be built from and the page's words, and lists
    what the page says that the content does not hold or contradicts. Words alone, no pictures."""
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
        for judge in JUDGES:
            jobs.append({"key": f"{run}|{judge}", "run": run, "judge": judge, "prompt": prompt, "images": None,
                         "system": system})
    run_all(jobs, p2 / "panel" / "facts.jsonl", effort)


def pair_jobs(p2):
    found = pages(p2)
    by_brief = defaultdict(list)
    for page in found.values():
        by_brief[page["brief"]].append(page)
    jobs = []
    for brief, got in by_brief.items():
        ask = ask_of(p2, brief)
        for one, two in combinations(got, 2):
            across = one["arm"] in JUDGES and two["arm"] in JUDGES and one["model"] != two["model"]
            within = one["model"] == two["model"] and one["arm"] != two["arm"]
            if not (across or within):
                continue
            judges = JUDGES if across else [j for j in JUDGES if j != one["model"]]
            for (a, b), judge in product(((one, two), (two, one)), judges):
                prompt = (f"What <the person> asked for:\n\n<ask>\n{ask}\n</ask>\n\nTwo pages built to that ask are "
                          f"shown, A and then B, {len(a['images'])} pictures of A followed by "
                          f"{len(b['images'])} of B.\n\n{shown(a, 'PAGE A. ')}\n\n{shown(b, 'PAGE B. ')}\n\n"
                          "Which would you put in front of him: the one that better tells him, at a desk and "
                          "on his phone, what he asked to know, and is better made? Answer as JSON: "
                          "{\"better\": \"A\" or \"B\", \"why\": \"one or two sentences\", "
                          "\"margin\": \"slight\" or \"clear\"}")
                jobs.append({"key": f"{a['run']}>{b['run']}|{judge}", "a": a["run"], "b": b["run"],
                             "kind": "across" if across else "effort", "brief": brief, "judge": judge,
                             "prompt": prompt, "images": a["images"] + b["images"]})
    return jobs


def pairs(p2, effort="high"):
    run_all(pair_jobs(p2), p2 / "panel" / "pairs.jsonl", effort)


def table(p2):
    found = pages(p2)
    mean = lambda values: sum(values) / len(values) if values else float("nan")
    out = []
    rows = [row for row in judged(p2 / "panel" / "marks.jsonl") if not row.get("error")]
    by_arm, own, others, by_run = defaultdict(lambda: defaultdict(list)), defaultdict(list), defaultdict(list), defaultdict(lambda: defaultdict(list))
    for row in rows:
        page, got = found.get(row["run"]), (row["said"] or {}).get("marks") or {}
        if not page or not all(isinstance(got.get(kind), (int, float)) for kind in MARKS):
            continue
        if row["judge"] == page["model"]:
            own[row["judge"]].append(mean([got[kind] for kind in MARKS]))
            continue
        others[page["model"]].append(mean([got[kind] for kind in MARKS]))
        for kind in MARKS:
            by_arm[page["arm"]][kind].append(got[kind])
            by_run[row["run"]][kind].append(got[kind])
    out += ["Marks, 1 to 5, from the two judges whose model did not build the page:", "",
            "| arm | pages | " + " | ".join(MARKS) + " | mean |", "| --- | --- | " + " | ".join("---" for _ in MARKS) + " | --- |"]
    for arm in ("fable", "astra", "neon", "fableM", "astraM"):
        if arm in by_arm:
            cells = [mean(by_arm[arm][kind]) for kind in MARKS]
            out.append(f"| {arm} | {len(by_arm[arm][MARKS[0]]) // 2} | " + " | ".join(f"{c:.2f}" for c in cells) + f" | {mean(cells):.2f} |")
    out += ["", "A judge's mean mark for its own model's pages against the other two judges' for the same pages:", ""]
    for judge in JUDGES:
        out.append(f"- {judge}: its own {mean(own[judge]):.2f} over {len(own[judge])}; the others' {mean(others[judge]):.2f}")
    out += ["", "By page:", "", "| page | " + " | ".join(MARKS) + " | mean |", "| --- | " + " | ".join("---" for _ in MARKS) + " | --- |"]
    for run in found:
        if run in by_run:
            cells = [mean(by_run[run][kind]) for kind in MARKS]
            out.append(f"| {run} | " + " | ".join(f"{c:.1f}" for c in cells) + f" | {mean(cells):.2f} |")

    rows = [row for row in judged(p2 / "panel" / "facts.jsonl") if not row.get("error")]
    wrong = defaultdict(lambda: defaultdict(lambda: [[], []]))
    for row in rows:
        page = found.get(row["run"])
        if page:
            wrong[page["arm"]][row["judge"]][0].append(len(row["said"].get("contradicted") or []))
            wrong[page["arm"]][row["judge"]][1].append(len(row["said"].get("not_held") or []))
    if wrong:
        out += ["", "Statements a page makes that its content contradicts / does not hold, a page, as each "
                "checker lists them (words alone, folds opened; the checkers differ in strictness, so read "
                "down a column; a checker's reading of its own model's pages is in brackets):", "",
                "| arm | pages | astra as checker | neon as checker | fable as checker |", "| --- | --- | --- | --- | --- |"]
        for arm in ("fable", "astra", "neon", "fableM", "astraM"):
            if arm in wrong:
                cells = []
                for judge in JUDGES:
                    got = wrong[arm][judge]
                    cell = f"{mean(got[0]):.1f} / {mean(got[1]):.1f}" if got[0] else "-"
                    cells.append(f"({cell})" if MODEL_OF[arm] == judge else cell)
                out.append(f"| {arm} | {max(len(wrong[arm][j][0]) for j in JUDGES)} | " + " | ".join(cells) + " |")

    rows = [row for row in judged(p2 / "panel" / "pairs.jsonl") if not row.get("error") and (row["said"] or {}).get("better") in ("A", "B")]
    votes = defaultdict(lambda: defaultdict(list))        # pair -> judge -> the runs it preferred
    for row in rows:
        winner = row["a"] if row["said"]["better"] == "A" else row["b"]
        votes[tuple(sorted((row["a"], row["b"])))][row["judge"]].append(winner)
    first_letter = sum(row["said"]["better"] == "A" for row in rows)
    wins = defaultdict(lambda: defaultdict(lambda: [0, 0, 0]))
    own_pick, effort_wins = defaultdict(lambda: [0, 0]), defaultdict(lambda: [0, 0, 0])
    for (one, two), by_judge in votes.items():
        if one not in found or two not in found:
            continue
        a, b = found[one], found[two]
        if a["model"] != b["model"]:
            third = next(j for j in JUDGES if j not in (a["model"], b["model"]))
            got = by_judge.get(third, [])
            if len(got) == 2:
                if got[0] == got[1]:
                    winner, loser = (a, b) if got[0] == one else (b, a)
                    wins[winner["model"]][loser["model"]][0] += 1
                    wins[loser["model"]][winner["model"]][1] += 1
                else:
                    wins[a["model"]][b["model"]][2] += 1
                    wins[b["model"]][a["model"]][2] += 1
            for judge in (a["model"], b["model"]):
                mine = one if a["model"] == judge else two
                for pick in by_judge.get(judge, []):
                    own_pick[judge][0] += pick == mine
                    own_pick[judge][1] += 1
        else:
            high, medium = (one, two) if not a["arm"].endswith("M") else (two, one)
            picks = [pick for got in by_judge.values() for pick in got]
            for_high = sum(pick == high for pick in picks)
            slot = 0 if for_high * 2 > len(picks) else 1 if for_high * 2 < len(picks) else 2
            effort_wins[a["model"]][slot] += 1
    out += ["", "Pairs across models, high runs, each decided by the judge whose model built neither "
            "(won-lost-tied; a tie is that judge choosing differently when the letters were swapped):", "",
            "| built by | against astra | against neon | against fable | pairs won of those decided |", "| --- | --- | --- | --- | --- |"]
    for a in JUDGES:
        cells = ["-" if a == b else "{}-{}-{}".format(*wins[a][b]) for b in JUDGES]
        won, lost = sum(wins[a][b][0] for b in JUDGES), sum(wins[a][b][1] for b in JUDGES)
        out.append(f"| {a} | " + " | ".join(cells) + f" | {won}/{won + lost} |")
    out += ["", "How often a judge chose its own model's page in a pair that held one (the judge that "
            "built neither chose that model's page as often as the table above says):", ""]
    for judge in JUDGES:
        out.append(f"- {judge}: {own_pick[judge][0]}/{own_pick[judge][1]}")
    out += ["", "High against medium within a model, by the other two models' judges (pairs the high run "
            "won, lost, tied):", ""]
    for model, got in effort_wins.items():
        out.append(f"- {model}: {got[0]}-{got[1]}-{got[2]}")
    every = judged(p2 / "panel" / "marks.jsonl") + judged(p2 / "panel" / "pairs.jsonl") + judged(p2 / "panel" / "facts.jsonl")
    out += ["", f"The page shown first (A) was chosen {first_letter} times of {len(rows)}.",
            f"{len(every)} asks, ${sum(row.get('usd') or 0 for row in every):.2f}; "
            f"{sum(1 for row in every if row.get('error'))} came back empty or unreadable."]
    text = "\n".join(out)
    (p2 / "panel" / "table.md").write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    p2 = Path(sys.argv[2])
    (p2 / "panel").mkdir(exist_ok=True)
    if sys.argv[1] == "table":
        table(p2)
    else:
        {"marks": marks, "pairs": pairs, "facts": facts}[sys.argv[1]](p2, *sys.argv[3:4])
