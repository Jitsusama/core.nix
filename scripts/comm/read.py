#!/usr/bin/env python3
"""A page judged as communication, at three depths, by readers who meet it as a reader would.

  read.py glance <comm>    each reader sees a picture of the first screen once (at the desk, on a
                           phone) and says what the page is about, the single most important
                           thing on it and what to do next
  read.py quiz <comm>      each reader answers the key's questions from the page's words alone,
                           at five depths: the first screen at the desk, the first screen on a
                           phone, a skim of the headings as the page marks them up (each with
                           its section's first sentence, what the web-design skill's own cold
                           read gives its headings reader), the same skim by eye (a short line
                           set a quarter larger than body text heads a part too, whatever its
                           tag) and the whole text with every fold opened
  read.py grade <comm>     each grader marks every answer against the key
  read.py table <comm>     the tables

The readers and the graders are Kimi K3.1 Pro and Grok 4.7: makers with no model in the trial,
so no page is read by a reader of its builder's maker. A reader is given the picture or the
words and nothing else: no ask, no source, no word of who built it. A grader is given the key
and the reader's answer, never the page. The key is written from the page's source (key.py).

Pages are <comm>/m/<brief>-<arm>-<n>.json and <comm>/shots/ (measure.js); keys are
<comm>/keys/<brief>.json. Answers land in <comm>/reads/*.jsonl, one line each, written as they
come, so a run cut short is taken up by running it again.
"""
import json
import re
import statistics as st
import sys
import threading
from collections import defaultdict
import os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "rig"))

READERS = ("kimi", "grok")
GRADERS = ("kimi", "grok")
ARMS = ("fable", "fableM", "opus", "opusM", "neon", "astra", "astraM", "astraR")
DEPTHS = ("first-desk", "first-phone", "skim", "seen", "full")
LOCK = threading.Lock()

GLANCE = """This is the first screen of a web page, as it opens {where}. You see it once, for a few seconds, and cannot scroll or open anything. From what is on this screen alone, say:

- about: what the page is about.
- most_important: the single most important thing this screen tells you. Give the thing itself, with any figure or name the screen gives it, not a description of it.
- next: what you are to do next.

One sentence each. Where the screen does not say, answer "not shown". Reply with JSON only: {{"about": "...", "most_important": "...", "next": "..."}}"""

GLANCE_GRADE = """A reader saw the first screen of a web page once and said what the page is about, the single most important thing on it, and what to do next. Mark each of the three against the key, which was written from the page's source.

The key:
- about: {about}
- most_important: {most}{also}
- next: {next}{next_also}

The reader said:
- about: {r_about}
- most_important: {r_most}
- next: {r_next}

Mark each 2, 1 or 0. 2: the reader has what the key has, in substance (other words are fine; for most_important, the key's thing or one of those it also allows, with its figures or names where the key gives them). 1: part of it, or the right thing said so vaguely it could not be acted on. 0: something else, or "not shown".

Reply with JSON only: {{"about": n, "most_important": n, "next": n}}"""

GLANCE5 = """This is what a person takes in from the first screen of a web page in about five seconds, as it opens {where}: the screen as a small picture, its shapes and its largest words legible and little else, and beside it the twenty largest words on the screen, largest first, with a stroke between words of different sizes:

{words}

You cannot scroll or open anything, and you have no more than this. From it alone, say:

- about: what the page is about.
- most_important: the single most important thing this screen tells you. Give the thing itself, with any figure or name it gives, not a description of it.
- next: what you are to do next.

One sentence each. Where you cannot tell, answer "not shown". Reply with JSON only: {{"about": "...", "most_important": "...", "next": "..."}}"""

QUIZ = """Below is {what}. Answer each question from it alone, in one sentence, giving the figures and names it gives. If it does not say, answer exactly "not stated". Use nothing you know from anywhere else, and do not guess.

<text>
{text}
</text>

Questions:
{questions}

Reply with JSON only: {{"answers": ["...", ...]}}, one answer a question, in order."""

WHAT = {"first-desk": "everything a reader sees on the first screen of a web page at a desk, before scrolling",
        "first-phone": "everything a reader sees on the first screen of a web page on a phone, before scrolling",
        "skim": "what a reader takes from skimming a web page: each heading, and the first sentence under it",
        "seen": "what a reader takes from skimming a web page: each heading, and the first sentence under it",
        "full": "the whole text of a web page"}

QUIZ_GRADE = """A reader answered questions from a text. Mark each answer against the key.

{items}

For each, one word:
- right: the answer says what the key says, in substance, with the key's figures and names where it has them.
- partly: it has part of the key's answer, or the right thing less exactly.
- wrong: it says something the key contradicts.
- absent: "not stated", or it does not answer the question.

Reply with JSON only: {{"marks": ["right" | "partly" | "wrong" | "absent", ...]}}, one a question, in order."""


def brief_of(name):
    return re.match(r"(status|buyin|diagnosis|proposal|tour|tracker|herd|kernel|site)", name).group(1)


def arm_of(name):
    return name.rsplit("-", 2)[1]


def pages(comm):
    aside = comm / "set-aside.txt"
    set_aside = {line.split()[0] for line in aside.read_text().splitlines() if line.strip()} if aside.exists() else set()
    found = {}
    for file in sorted((comm / "m").glob("*.json")):
        if file.stem in set_aside:
            continue
        got = json.loads(file.read_text())
        if got.get("error") or "desk" not in got.get("windows", {}) or "phone" not in got["windows"]:
            continue
        found[file.stem] = got
    return found


def slices(page):
    """The page's words at each depth."""
    out = {}
    for where in ("desk", "phone"):
        lines, last = [], None
        for run in page["windows"][where]["runs"]:
            if run["first"]:
                # Runs of one line of the screen read as one line.
                if last is not None and abs(run["top"] - last) < 6:
                    lines[-1] += " " + run["words"]
                else:
                    lines.append(run["words"])
                last = run["top"]
        out[f"first-{where}"] = "\n".join(lines)
    skim = []
    for part in page["windows"]["desk"]["skim"]:
        if part["heading"]:
            skim.append(f"{'#' * min(part['level'], 4) if part['level'] < 7 else '>'} {part['heading']}")
        if part["first"]:
            skim.append(part["first"])
        skim.append("")
    out["skim"] = "\n".join(skim).strip()
    seen = []
    for part in page["windows"]["desk"].get("skimSeen", []):
        if part["heading"]:
            seen.append(f"{'#' * min(part['level'], 4) if part['level'] < 7 else '>'} {part['heading']}")
        if part["first"]:
            seen.append(part["first"])
        seen.append("")
    out["seen"] = "\n".join(seen).strip()
    out["full"] = page["windows"]["desk"]["textOpened"]
    return out


def key_of(comm, brief):
    return json.loads((comm / "keys" / f"{brief}.json").read_text())


def json_of(text):
    found = re.search(r"\{.*\}", text or "", re.S)
    try:
        return json.loads(found.group(0)) if found else None
    except ValueError:
        return None


def had(path):
    if not path.exists():
        return {}
    return {row["key"]: row for row in map(json.loads, path.read_text().splitlines()) if not row.get("error")}


def run_all(jobs, path, effort, workers=8):
    import llm
    path.parent.mkdir(exist_ok=True)
    have = had(path)
    jobs = [job for job in jobs if job["key"] not in have]
    print(f"{len(jobs)} to ask", flush=True)

    def one(job):
        got = llm.ask(job["who"], job["system"], job["prompt"], effort=effort, max_tokens=job.get("limit", 12000),
                      images=job.get("images"))
        said = json_of(got["text"])
        row = {k: v for k, v in job.items() if k not in ("prompt", "images", "system", "limit")}
        row.update(said=said, text=None if said else got["text"][:2000], usd=got["usd"], seconds=got["seconds"],
                   error=got["error"] or (None if said else "no JSON"))
        with LOCK:
            with path.open("a") as file:
                file.write(json.dumps(row) + "\n")
            if row["error"]:
                print(job["key"], row["error"][:200], flush=True)

    with ThreadPoolExecutor(int(os.environ.get("READ_WORKERS", workers))) as pool:
        list(pool.map(one, jobs))


def glance(comm):
    jobs = []
    for name in pages(comm):
        for where, said in (("desk", "at a desk"), ("phone", "on a phone")):
            for reader in READERS:
                jobs.append({"key": f"{name}|{where}|{reader}", "page": name, "where": where, "who": reader,
                             "system": "You look at a screenshot of a web page once and say plainly what you took from it. Answer with JSON alone.",
                             "prompt": GLANCE.format(where=said),
                             "images": [str(comm / "shots" / f"{name}-{where}-first.png")]})
    run_all(jobs, comm / "reads" / "glance.jsonl", "medium")


def glance5(comm):
    """The glance cut to what five seconds give (the research cell's M28): picture.py's quarter-size
    picture and the twenty largest words."""
    jobs = []
    for name in pages(comm):
        pic = comm / "pic" / f"{name}.json"
        if not pic.exists():
            continue
        windows = json.loads(pic.read_text())["windows"]
        for where, said in (("desk", "at a desk"), ("phone", "on a phone")):
            if where not in windows:
                continue
            for reader in READERS:
                jobs.append({"key": f"{name}|{where}5|{reader}", "page": name, "where": f"{where}5", "who": reader,
                             "system": "You look at a small picture of a web page once and say plainly what you took from it. Answer with JSON alone.",
                             "prompt": GLANCE5.format(where=said, words=windows[where]["glance_20"]),
                             "images": [str(comm / "glance" / f"{name}-{where}.png")]})
    run_all(jobs, comm / "reads" / "glance.jsonl", "medium")


def quiz(comm):
    jobs = []
    for name, page in pages(comm).items():
        items = key_of(comm, brief_of(name))["items"]
        questions = "\n".join(f"{i}. {item['q']}" for i, item in enumerate(items, 1))
        for depth, text in slices(page).items():
            if not text.strip():
                continue
            for reader in READERS:
                jobs.append({"key": f"{name}|{depth}|{reader}", "page": name, "depth": depth, "who": reader,
                             "chars": len(text), "limit": 16000,
                             "system": "You answer questions from a text exactly, and say so when it does not hold the answer. Answer with JSON alone.",
                             "prompt": QUIZ.format(what=WHAT[depth], text=text, questions=questions)})
                # One reading of a whole page is one reader's luck: Grok said "not stated" to 8 of 13
                # questions on a page where Kimi answered all 13, and both had every word. So each reader reads each whole page twice.
                if depth == "full":
                    jobs.append({**jobs[-1], "key": f"{name}|{depth}|{reader}|2"})
    run_all(jobs, comm / "reads" / "quiz.jsonl", "medium")


def grade(comm):
    jobs = []
    for key, row in had(comm / "reads" / "glance.jsonl").items():
        k = key_of(comm, brief_of(row["page"]))["glance"]
        said = row["said"]
        also = (" (also allowed: " + "; ".join(k["also"]) + ")") if k.get("also") else ""
        # A key whose next step the brief itself asks the page to settle says what else counts (keys/NOTES.md).
        next_also = (" (" + k["next_also"] + ")") if k.get("next_also") else ""
        prompt = GLANCE_GRADE.format(about=k["about"], most=k["most_important"], also=also, next=k["next"], next_also=next_also,
                                     r_about=said.get("about"), r_most=said.get("most_important"), r_next=said.get("next"))
        for grader in GRADERS:
            jobs.append({"key": f"glance|{key}|{grader}", "kind": "glance", "of": key, "page": row["page"],
                         "where": row["where"], "reader": row["who"], "who": grader,
                         "system": "You mark answers against a key exactly. Answer with JSON alone.", "prompt": prompt})
    for key, row in had(comm / "reads" / "quiz.jsonl").items():
        items = key_of(comm, brief_of(row["page"]))["items"]
        answers = (row["said"] or {}).get("answers") or []
        if len(answers) != len(items):
            answers = (answers + ["not stated"] * len(items))[:len(items)]
        shown = "\n\n".join(f"{i}. Question: {item['q']}\n   Key: {item['a']}\n   Reader: {answer}"
                            for i, (item, answer) in enumerate(zip(items, answers), 1))
        for grader in GRADERS:
            jobs.append({"key": f"quiz|{key}|{grader}", "kind": "quiz", "of": key, "page": row["page"],
                         "depth": row["depth"], "reader": row["who"], "who": grader,
                         "system": "You mark answers against a key exactly. Answer with JSON alone.",
                         "prompt": QUIZ_GRADE.format(items=shown)})
    run_all(jobs, comm / "reads" / "grades.jsonl", "medium", workers=10)


WORTH = {"right": 1.0, "partly": 0.5, "wrong": 0.0, "absent": 0.0}


def scores(comm):
    """page -> what every reading of it came to, each a mean over readers and graders."""
    found = pages(comm)
    grades = had(comm / "reads" / "grades.jsonl")
    out = {name: {"glance": defaultdict(lambda: defaultdict(list)), "quiz": defaultdict(list), "wrong": defaultdict(list),
                  "by_item": defaultdict(lambda: defaultdict(list))} for name in found}
    agree = [0, 0]
    seen = defaultdict(dict)
    for row in grades.values():
        if row["page"] not in out or not row.get("said"):
            continue
        if row["kind"] == "glance":
            for part in ("about", "most_important", "next"):
                value = row["said"].get(part)
                if isinstance(value, (int, float)):
                    out[row["page"]]["glance"][row["where"]][part].append(value / 2)
            seen[row["of"]][row["who"]] = tuple(row["said"].get(p) for p in ("about", "most_important", "next"))
        else:
            marks = [m if m in WORTH else "absent" for m in (row["said"].get("marks") or [])]
            if not marks:
                continue
            out[row["page"]]["quiz"][row["depth"]].append(st.mean(WORTH[m] for m in marks))
            out[row["page"]]["wrong"][row["depth"]].append(sum(m == "wrong" for m in marks))
            for i, m in enumerate(marks):
                out[row["page"]]["by_item"][row["depth"]][i].append(WORTH[m])
            seen[row["of"]][row["who"]] = tuple(marks)
    for by in seen.values():
        if len(by) == 2:
            a, b = by.values()
            for x, y in zip(a, b):
                agree[0] += x == y
                agree[1] += 1
    return out, agree


def table(comm):
    found = pages(comm)
    got, agree = scores(comm)
    mean = lambda values: st.mean(values) if values else float("nan")
    rows = {}
    for name in found:
        g, row = got[name], {}
        for where in ("desk", "phone", "desk5", "phone5"):
            parts = g["glance"][where]
            for part in ("about", "most_important", "next"):
                row[f"{where}_{part}"] = mean(parts[part])
            row[f"glance_{where}"] = mean([mean(parts[p]) for p in ("about", "most_important", "next")])
        items = key_of(comm, brief_of(name))["items"]
        for depth in DEPTHS:
            row[depth] = mean(g["quiz"][depth])
            row[f"{depth}_wrong"] = mean(g["wrong"][depth])
            # The same without the questions added by hand, and those questions alone.
            by_item = g["by_item"][depth]
            row[f"{depth}_merged"] = mean([mean(by_item[i]) for i, item in enumerate(items) if not item.get("by_hand") and by_item.get(i)])
            row[f"{depth}_hand"] = mean([mean(by_item[i]) for i, item in enumerate(items) if item.get("by_hand") and by_item.get(i)])
        rows[name] = row
    (comm / "reads" / "scores.json").write_text(json.dumps(rows, indent=1))
    by_arm, by_cell = defaultdict(list), defaultdict(list)
    for name, row in rows.items():
        by_arm[arm_of(name)].append(row)
        by_cell[(arm_of(name), brief_of(name))].append(row)
    arms = [a for a in ARMS if a in by_arm] + sorted(a for a in by_arm if a not in ARMS)
    pct = lambda v: "-" if v != v else f"{100 * v:.0f}%"
    head = ("| {} | pages | glance, desk | glance, phone | about | most important | what next | key facts on the first screen, desk | "
            "on a phone | answered from the marked-up headings | from a skim by eye | from a full read | wrong answers a full read |")
    rule = "| " + " | ".join("---" for _ in range(13)) + " |"

    def line(label, group):
        both = lambda part: mean([mean([r[f"desk_{part}"] for r in group]), mean([r[f"phone_{part}"] for r in group])])
        return (f"| {label} | {len(group)} | {pct(mean([r['glance_desk'] for r in group]))} | {pct(mean([r['glance_phone'] for r in group]))} | "
                f"{pct(both('about'))} | {pct(both('most_important'))} | {pct(both('next'))} | "
                f"{pct(mean([r['first-desk'] for r in group]))} | {pct(mean([r['first-phone'] for r in group]))} | "
                f"{pct(mean([r['skim'] for r in group]))} | {pct(mean([r['seen'] for r in group]))} | {pct(mean([r['full'] for r in group]))} | "
                f"{mean([r['full_wrong'] for r in group]):.1f} |")

    out = ["By arm (each cell a mean over the arm's pages, two readers and two graders; glance is the mean of about, most "
           "important and what next, each marked 0, half or 1):", "", head.format("arm"), rule]
    out += [line(arm, by_arm[arm]) for arm in arms]
    out += ["", "By arm and brief:", "", head.format("arm, brief"), rule]
    for arm in arms:
        for brief in ("status", "buyin", "diagnosis", "proposal", "tour", "tracker", "herd", "kernel", "site"):
            if by_cell.get((arm, brief)):
                out.append(line(f"{arm}, {brief}", by_cell[(arm, brief)]))
    out += ["", "By page:", "", head.format("page"), rule]
    out += [line(name, [row]) for name, row in rows.items()]
    every = []
    for name in ("glance", "quiz", "grades"):
        path = comm / "reads" / f"{name}.jsonl"
        if path.exists():
            every += [json.loads(l) for l in path.read_text().splitlines()]
    out += ["", f"The two graders gave the same mark on {agree[0]} of {agree[1]} answers both marked.",
            f"{len(every)} asks, ${sum(r.get('usd') or 0 for r in every):.2f}; {sum(1 for r in every if r.get('error'))} came back empty or unreadable and were asked again."]
    out += ["", "The glance cut to five seconds (a quarter-size picture and the twenty largest words), and the quiz without the two "
            "questions added by hand, then those two alone (status: does the page name a laptop to carry; diagnosis: are the "
            "changes still to make or in force):", "",
            "| arm | pages | five-second glance, desk | phone | about | most important | what next | first screen, desk, merged key | "
            "skim by eye, merged key | full read, merged key | hand-added question, first screen | on a skim by eye | on a full read |",
            "| " + " | ".join("---" for _ in range(13)) + " |"]
    for arm in arms:
        group = by_arm[arm]
        col = lambda key: pct(mean([r[key] for r in group if r.get(key) == r.get(key)]))
        both5 = lambda part: pct(mean([v for r in group for v in (r[f"desk5_{part}"], r[f"phone5_{part}"]) if v == v]))
        out.append(f"| {arm} | {len(group)} | {col('glance_desk5')} | {col('glance_phone5')} | {both5('about')} | {both5('most_important')} | "
                   f"{both5('next')} | {col('first-desk_merged')} | {col('seen_merged')} | {col('full_merged')} | {col('first-desk_hand')} | "
                   f"{col('seen_hand')} | {col('full_hand')} |")
    text = "\n".join(out)
    (comm / "table-reads.md").write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    comm = Path(sys.argv[2])
    {"glance": glance, "glance5": glance5, "quiz": quiz, "grade": grade, "table": table}[sys.argv[1]](comm)
