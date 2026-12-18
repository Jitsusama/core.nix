#!/usr/bin/env python3
"""Where the reads that fail fall short, by arm: counted from cold.json (cold.py's count).

  why.py <p3>
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

KINDS = (("message breaks its rule", "the message breaks its rule"), ("line leaks", "the reader's line leaks"),
         ("first screen not taken", "the first screen is not taken"), ("headings", "the headings fall short"),
         ("whole page", "the whole page falls short"))


def main():
    p3 = Path(sys.argv[1])
    pages = json.loads((p3 / "cold.json").read_text())
    for which, pick in (("first reads", lambda each: each[:1]), ("every read", lambda each: each)):
        got = defaultdict(lambda: defaultdict(int))
        for page in pages:
            arm = page["run"].split("-")[1]
            for read in pick(page["each"]):
                got[arm]["reads"] += 1
                got[arm]["fail"] += not read["pass"]
                for start, _ in KINDS:
                    got[arm][start] += any(s.startswith(start) for s in read["short"])
        print(f"\nOf {which}, how many fall short where (a read may fall short in several places):\n")
        arms = [a for a in ("fable", "astraL", "opusL", "astraLB", "astraLG") if a in got]
        print("| | " + " | ".join(arms) + " |")
        print("| --- |" + " --- |" * len(arms))
        for key, name in (("reads", "reads"), ("fail", "reads that fail")) + KINDS:
            print(f"| {name} | " + " | ".join(str(got[a][key]) for a in arms) + " |")


if __name__ == "__main__":
    main()
