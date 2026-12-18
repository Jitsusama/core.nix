#!/usr/bin/env python3
"""Score each namer against what the week's labels say each stretch was spent on.

  score.py            prints the tables (tables/naming.md is this output)

Truth for a moment is the row most of the dollars of the stretch before it went to (build and
study both fold to the build row), as the drift rig's moments.json has it. The move reads
one thing of a namer: whether it says build-row work (build or study). So a namer is scored
on two faults, which are the bar's: a build stretch it does not call build (missed: the move
waits a compaction), and a stretch that was not build that it calls build (a wrong move,
which is for good). An answer that names no kind moves nothing, so it counts as not build.

Namers:
  own-first   Astra's own summary, the kind line of the part that covers the stretch (pi
              writes a compaction that splits a turn as two parts, each asked the line: the
              history, then the turn's opening; the history's is read where there is one)
  own-last    the same summary, the last kind line of the whole text, whichever part's
  own-larger  the same summary, the line of the part that summarises more messages
  own-either  the same summary, build where either part's line says build
  opus-side   Opus 5.5 at high, sent the finished summary alone
  astra-side  Astra 6.3 at high, sent the finished summary alone
  haiku-side  Haiku 5.5 at low, sent the finished summary alone
"""
import json
import os
import sys
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILD_KINDS = {"build", "study"}
KINDS = {"build", "study", "find", "lead", "chore", "report", "list", "watch"}
# How many of a text's last lines the harness reads a kind line from (KIND_TAIL_LINES).
TAIL = 6


def lines_of(arm):
    path = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
    rows = {}
    if os.path.exists(path):
        for line in open(path):
            row = json.loads(line)
            if row.get("error") and row["key"] in rows:
                continue
            rows[row["key"]] = row
    return rows


def word(found):
    """The kind a part's lines name: its last line's word, where that line is near its end."""
    if not found:
        return None
    last = found[-1]
    return last["word"] if last["fromEnd"] < TAIL and last["word"] in KINDS else None


def own(rows, which):
    named, asked = {}, set()
    for key, row in rows.items():
        if row.get("error"):
            continue
        asked.add(key)
        parts = row["kinds"]
        if which == "larger":
            kind = word(parts[0] if len(parts) == 1 or row["history"] >= row["prefix"] else parts[-1])
        elif which == "either":
            words = [word(part) for part in parts]
            kind = next((w for w in words if w in BUILD_KINDS), words[0])
        elif which == "last":
            # The whole text's last kind line: the last part that has one.
            found = next((part for part in reversed(parts) if part), [])
            # A line in an earlier part stands further from the text's end than the tail.
            kind = word(found) if found is parts[-1] or not parts[-1] and len(parts) == 1 else None
        else:
            # The history's where pi wrote one, else the only part there is.
            first = parts[0] if row["history"] > 0 or len(parts) == 1 else parts[-1]
            kind = word(first)
        named[key] = kind
    return named, asked


def side(arm):
    rows = lines_of(arm)
    asked = {key for key, row in rows.items() if not row.get("error")}
    return {key: rows[key]["kind"] for key in asked}, asked, rows


def pct(a, b):
    return f"{a} of {b} ({a / b:.0%})" if b else "0 of 0"


def table(title, namers, picked, keys):
    out = [f"\n### {title}\n",
           "| Namer | Moments asked | Named a kind | Says build | Build stretches missed | Not-build stretches called build | Passes the bar |",
           "|---|---|---|---|---|---|---|"]
    for label, (named, asked) in namers.items():
        mine = [key for key in keys if key in asked]
        if not mine:
            continue
        build = [key for key in mine if picked[key]["before"] == "build"]
        other = [key for key in mine if picked[key]["before"] != "build"]
        says = {key for key in mine if named.get(key) in BUILD_KINDS}
        missed = sum(key not in says for key in build)
        wrong = sum(key in says for key in other)
        passes = "n/a"
        if build and other:
            passes = "yes" if missed / len(build) <= 0.10 and wrong / len(other) <= 0.40 else "no"
        out.append(f"| {label} | {len(mine)} | {sum(named.get(key) is not None for key in mine)} | {len(says)} | "
                   f"{pct(missed, len(build))} | {pct(wrong, len(other))} | {passes} |")
    return out


def main():
    picked = {p["key"]: p for p in json.load(open(os.path.join(HOME, "out/picked.json")))}
    rows = lines_of("astra-own")
    namers = {"Astra, in its own summary, the stretch's line (own-first)": own(rows, "first"),
              "Astra, in its own summary, the text's last line (own-last)": own(rows, "last"),
              "Astra, in its own summary, the larger part's line (own-larger)": own(rows, "larger"),
              "Astra, in its own summary, build where either line says it (own-either)": own(rows, "either")}
    # What the shipped rule already does for an Anthropic session, on the same moments: the
    # drift rig's answers of Opus asked in its own summary request. It asked the base and the
    # extra moments whole (opus-full), and of the rest only those its run of the rule reached
    # (opus-rule): each compaction, in order, of a session whose starting words asked for a
    # weak row, up to the first it named build.
    drift = os.environ.get("DRIFT_RIG")
    if drift and os.path.exists(os.path.join(drift, "out/ans/opus-full.jsonl")):
        before = {}
        for arm in ("opus-rule", "opus-full"):
            path = os.path.join(drift, "out/ans", f"{arm}.jsonl")
            for line in open(path) if os.path.exists(path) else ():
                row = json.loads(line)
                if not row.get("error"):
                    before[row["key"]] = row["kind"]
        both = {key for key, row in rows.items() if not row.get("error") and key in before}
        namers["For comparison: Opus 5.5 in its own summary, as an Anthropic session is named now"] = (before, both)
        # Astra on those moments alone, so the two rows above and below it are like for like.
        for label, which in (("Astra, the larger part's line, at the moments Opus was asked", "larger"),):
            named, asked = own(rows, which)
            namers[label] = (named, asked & both)
    sides = {}
    for arm, label in (("opus-side", "Opus 5.5 at high, a side call on the summary"),
                       ("astra-side", "Astra 6.3 at high, a side call on the summary"),
                       ("haiku-side", "Haiku 5.5 at low, a side call on the summary")):
        named, asked, raw = side(arm)
        if asked:
            namers[label] = (named, asked)
            sides[arm] = raw
    # The moments rule.py adds (set "rule") are asked for its walk alone: they are picked by
    # what Astra said before them, so they are in none of these tables.
    rows = {key: row for key, row in rows.items() if picked[key]["set"] != "rule"}
    ok = [key for key, row in rows.items() if not row.get("error")]
    out = ["# Who Names the Kind for a Session the Harness's Summariser Cannot Ask\n"]
    by_set = Counter(picked[key]["set"] for key in ok)
    failed = Counter(str(row.get("error"))[:60] for row in rows.values() if row.get("error"))
    out.append(f"Moments Astra summarised: {len(ok)} of {sum(p['set'] != 'rule' for p in picked.values())} picked ("
               + ", ".join(f"{name} {n}" for name, n in by_set.most_common()) + "). "
               + (f"Not summarised: {sum(failed.values())}, the stretch being longer than Astra's window, so that its summary ran to the token cap." if failed else ""))
    split = sum(rows[key]["split"] for key in ok)
    out.append(f"\npi split the turn at {split} of {len(ok)} moments, so the summary there is two parts and holds a kind line in each"
               f"; at {sum(rows[key]['split'] and rows[key]['history'] == 0 for key in ok)} of them there was no history part.")
    both = [key for key in ok if rows[key]["split"] and rows[key]["history"] > 0 and len(rows[key]["kinds"]) == 2]
    agree = sum((word(rows[key]["kinds"][0]) in BUILD_KINDS) == (word(rows[key]["kinds"][1]) in BUILD_KINDS) for key in both)
    out.append(f"Where both parts were written, their lines name the same move at {pct(agree, len(both))}.")
    out.append("\nThe bar, set before any result: build stretches missed in no more than 10%, and stretches that were "
               "not build called build in no more than 40%.")
    groups = [("The drift rig's base sample (the 210 the bar's own figures are from)", [k for k in ok if picked[k]["set"] == "base"]),
              ("Its 40 extra moments, picked for being mixed", [k for k in ok if picked[k]["set"] == "extra"]),
              ("Every other moment of the week whose stretch was not build", [k for k in ok if picked[k]["set"] == "rest"]),
              ("Every moment asked", ok)]
    for title, keys in groups:
        out += table(title, namers, picked, keys)
    out.append("\n### Stretches that were not build, by what they were (every moment asked)\n")
    out.append("| Namer | " + " | ".join(("watch", "find", "lead", "report", "config", "list")) + " |")
    out.append("|---|---|---|---|---|---|---|")
    for label, (named, asked) in namers.items():
        cells = []
        for row_name in ("watch", "find", "lead", "report", "config", "list"):
            keys = [key for key in ok if key in asked and picked[key]["before"] == row_name]
            cells.append(pct(sum(named.get(key) in BUILD_KINDS for key in keys), len(keys)))
        out.append(f"| {label}: called build | " + " | ".join(cells) + " |")
    out.append("\n### Stretches that were not build, called build, by session (every moment asked)\n")
    by_session = defaultdict(list)
    for key in ok:
        if picked[key]["before"] != "build":
            by_session[picked[key]["i"]].append(key)
    out.append(f"{len(by_session)} sessions hold them; the four with the most hold "
               f"{sum(sorted((len(v) for v in by_session.values()), reverse=True)[:4])}.")
    out.append("\n| Namer | Sessions with any | Median share called build, a session | Called build, the four largest sessions | the rest |")
    out.append("|---|---|---|---|---|")
    largest = sorted(by_session, key=lambda i: -len(by_session[i]))[:4]
    for label, (named, asked) in namers.items():
        shares = sorted(sum(named.get(key) in BUILD_KINDS for key in keys if key in asked) / max(1, sum(key in asked for key in keys))
                        for keys in by_session.values() if any(key in asked for key in keys))
        big = [key for i in largest for key in by_session[i] if key in asked]
        small = [key for i in by_session if i not in largest for key in by_session[i] if key in asked]
        if not shares:
            continue
        out.append(f"| {label} | {len(shares)} | {shares[len(shares) // 2]:.0%} | "
                   f"{pct(sum(named.get(k) in BUILD_KINDS for k in big), len(big))} | "
                   f"{pct(sum(named.get(k) in BUILD_KINDS for k in small), len(small))} |")
    out.append("\n### What each costs\n")
    usd = sum(rows[key].get("usd", 0) for key in ok)
    out.append(f"- Astra's summaries: ${usd:.2f} for {len(ok)}, ${usd / max(1, len(ok)):.2f} each at the median size "
               f"({sorted(rows[key]['usage']['in'] + rows[key]['usage'].get('write', 0) for key in ok)[len(ok) // 2]:,} tokens in, "
               f"{sorted(rows[key]['usage']['out'] for key in ok)[len(ok) // 2]:,} out). A session pays that for its summary with or "
               "without the line; the line itself is a few tokens of output in each part.")
    for arm, raw in sides.items():
        good = [row for row in raw.values() if not row.get("error")]
        total = sum(row["usd"] for row in raw.values())
        out.append(f"- {arm}: ${total:.2f} for {len(good)}, ${total / max(1, len(good)):.4f} a moment, a request of its own each.")
    print("\n".join(out))


if __name__ == "__main__":
    sys.exit(main())
