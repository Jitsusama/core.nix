#!/usr/bin/env python3
"""The key each page is read against, written from the page's source and never from a page.

  key.py list <comm> <briefs>     each of the four trial models lists, from the ask and the
                                  content files alone, what a page built to that ask must get
                                  across: at a glance, and as facts
  key.py merge <comm> <briefs>    a reader from a maker outside the trial (Kimi) merges the four
                                  lists into one key, keeping what at least two lists say

Writes <comm>/keys/<brief>.<model>.json and <comm>/keys/<brief>.json:
  {"glance": {"about": ..., "most_important": ..., "next": ...},
   "items": [{"q": ..., "a": ...}, ...]}       at most ten questions, most important first

The merged key is then read against the content by hand, and what was changed is written
in <comm>/keys/<brief>.notes.md. No built page is shown to anyone here.
"""
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "rig"))
import llm  # noqa: E402

WRITERS = ("astra", "neon", "fable", "opus")
BRIEFS = ("proposal", "tour", "tracker", "herd", "kernel", "site")

LIST = """Someone is about to build a web page from the files above, to this ask:

<ask>
{ask}
</ask>

You are not building it. Say what a good page built to that ask must get across to its reader, from the files alone, at two depths.

1. At a glance. A reader who sees only the first screen for a few seconds should come away with three things. Give each in one plain sentence, as the files have it:
   - about: what the page is about.
   - most_important: the single most important thing it has to tell this reader, the one that most bears on what they came to decide or do. State the thing itself, with its figures or names, not a description of it.
   - next: what the reader is to do next with it.

2. As facts. List the facts a reader who reads the whole page must be able to answer for, at most twelve, most important first: one plain sentence each, holding its own figures and names, each one something the files state and the ask makes matter. Where the files leave something open or undecided that the ask turns on, say so as a fact. No file names, no section names.

Reply with JSON only: {{"glance": {{"about": "...", "most_important": "...", "next": "..."}}, "facts": ["...", ...]}}"""

MERGE = """Four assistants each read the same files and the same ask, and each said what a web page built to that ask must get across to its reader: three things at a glance, and a list of facts. Merge them into one key that a page can be read against.

The ask:

<ask>
{ask}
</ask>

{lists}

Write:
- glance: about, most_important and next, each one plain sentence, as most of the four have it. Where they disagree on most_important, take what the most of them say and put any other that two or more name into "also", a list.
- items: twelve questions a reader of a good page should be able to answer, most important first, keeping only what at least two of the four lists say. Each question asks for one thing and has one short, definite answer: a name, a figure, a state, or a yes or no with its reason. Never a question whose answer is a list of many things; where a fact in the lists is compound, ask for its single most important point. Give each answer in one short sentence with its figures and names. Where at least two lists say the files leave something the ask turns on open or undecided, ask about that too, and its answer is that the files do not say or do not decide it. A question must not give its own answer away, and no two may ask the same thing.

Reply with JSON only: {{"glance": {{"about": "...", "most_important": "...", "also": ["..."], "next": "..."}}, "items": [{{"q": "...", "a": "...", "said_by": n}}]}}"""


def content_of(briefs, brief):
    folder = briefs / brief / "content"
    return "\n\n".join(f"<file name=\"{f.name}\">\n{f.read_text(errors='replace')}\n</file>"
                       for f in sorted(folder.rglob("*")) if f.is_file())


def ask_of(briefs, brief):
    return (briefs / brief / "brief.md").read_text().split("\n\n")[0].strip()


def json_of(text):
    found = re.search(r"\{.*\}", text or "", re.S)
    try:
        return json.loads(found.group(0)) if found else None
    except ValueError:
        return None


def listed(comm, briefs):
    def one(job):
        brief, writer = job
        out = comm / "keys" / f"{brief}.{writer}.json"
        if out.exists() and json.loads(out.read_text()).get("said"):
            return
        system = ("You read source files with care and say exactly what they hold. Answer with JSON alone.\n\n"
                  + content_of(briefs, brief))
        got = llm.ask(writer, system, LIST.format(ask=ask_of(briefs, brief)), effort="medium", max_tokens=32000)
        out.write_text(json.dumps({"said": json_of(got["text"]), "usd": got["usd"], "seconds": got["seconds"],
                                   "error": got["error"], "text": got["text"] if not json_of(got["text"]) else None}, indent=1))
        print("list", brief, writer, got["usd"], got["seconds"], got["error"], flush=True)

    (comm / "keys").mkdir(exist_ok=True)
    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, [(b, w) for b in BRIEFS for w in WRITERS]))


def merged(comm, briefs):
    for brief in BRIEFS:
        out = comm / "keys" / f"{brief}.merged2.json"
        if out.exists():
            continue
        lists = []
        for i, writer in enumerate(WRITERS, 1):
            said = json.loads((comm / "keys" / f"{brief}.{writer}.json").read_text())["said"]
            glance = said["glance"]
            lists.append(f"ASSISTANT {i}\nabout: {glance['about']}\nmost_important: {glance['most_important']}\n"
                         f"next: {glance['next']}\nfacts:\n" + "\n".join(f"- {f}" for f in said["facts"]))
        got = llm.ask("kimi", "You merge lists exactly and answer with JSON alone.",
                      MERGE.format(ask=ask_of(briefs, brief), lists="\n\n".join(lists)), effort="medium", max_tokens=20000)
        out.write_text(json.dumps({"key": json_of(got["text"]), "usd": got["usd"], "error": got["error"]}, indent=1))
        print("merged", brief, got["usd"], got["error"], flush=True)


if __name__ == "__main__":
    comm, briefs = Path(sys.argv[2]), Path(sys.argv[3])
    {"list": listed, "merge": merged}[sys.argv[1]](comm, briefs)
