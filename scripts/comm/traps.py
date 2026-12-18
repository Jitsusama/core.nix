#!/usr/bin/env python3
"""Candidate trap questions for each brief, from its sources alone.

  traps.py <comm> <briefs>

A trap is a question a careless page gets its reader to answer wrongly: where the files
leave open what the ask turns on and a page is tempted to settle it, where something reads
as done and is not (or as still to do and is in force), where a headline claim has an
exception the files state. Two models that build no page in this part (Opus and Neon) each
name candidates from the ask and the content files; no built page is shown to anyone. Two a
brief are then chosen and checked against the files by hand (keys/NOTES.md) and added to
the key marked `by_hand`.
Writes <comm>/keys/<brief>.traps.<model>.json.
"""
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "rig"))
import llm  # noqa: E402
import key  # noqa: E402

ASK = """Someone is about to build a web page from the files above, to this ask:

<ask>
{ask}
</ask>

You are not building it. Name the six places where a page built from these files is most likely to leave its reader believing something the files do not say. Look for: something the ask turns on that the files leave open or undecided, which a page is tempted to settle; something that reads as done but is not, or as still to do but is already in force; a headline claim with an exception the files state; a figure or a state that is easy to carry over wrongly; a choice the files record as weighed and turned down that a page might present as taken.

For each, write one question a reader of the page could be asked, that has one short definite answer in the files, and that a reader of a careless page would answer wrongly. Give the answer as the files have it, quote the sentence of the files it rests on, and say what the wrong answer would be.

Reply with JSON only: {{"traps": [{{"q": "...", "a": "...", "quote": "...", "wrong": "..."}}]}}"""


def main():
    comm, briefs = Path(sys.argv[1]), Path(sys.argv[2])

    def one(job):
        brief, writer = job
        out = comm / "keys" / f"{brief}.traps.{writer}.json"
        if out.exists() and json.loads(out.read_text()).get("said"):
            return
        system = ("You read source files with care and say exactly what they hold. Answer with JSON alone.\n\n"
                  + key.content_of(briefs, brief))
        got = llm.ask(writer, system, ASK.format(ask=key.ask_of(briefs, brief)), effort="high", max_tokens=32000)
        out.write_text(json.dumps({"said": key.json_of(got["text"]), "usd": got["usd"], "seconds": got["seconds"],
                                   "error": got["error"], "text": got["text"] if not key.json_of(got["text"]) else None}, indent=1))
        print("traps", brief, writer, got["usd"], got["seconds"], got["error"], flush=True)

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, [(b, w) for b in key.BRIEFS for w in ("opus", "neon")]))


if __name__ == "__main__":
    main()
