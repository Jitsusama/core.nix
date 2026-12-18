#!/usr/bin/env python3
"""Score each namer against what the week's labels say the stretches were spent on.

  score.py            prints the tables (tables/naming.md is this output)

Truth for a stretch is the row most of its dollars went to (build and study both fold to the
build row). An answer is right on the kind when it names the kind with the most dollars,
right on the row when its row is that row, and right on the move when it says build-row work
where the stretch was mostly build-row work and something else where it was not: the move
is all the rule reads. A wrong move is one where the namer says build or study and the
stretch AFTER the compaction was not mostly build-row work.
"""
import json
import os
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, ROW_OF  # noqa: E402

ARMS = [("opus-full", "Opus 5.5 at high, asked in the summary request (the model a weak row runs on)"),
        ("fable-full", "Fable 5.2 at high, asked the same way (the model these sessions ran on)"),
        ("haiku-full", "Haiku 5.5, given the same request"),
        ("haiku-dig", "Haiku 5.5, given a digest of the stretch"),
        ("haiku-sum", "Haiku 5.5, given the summary")]
AHEAD = [("opus-full-next", "Opus 5.5 at high, asked what the work ahead will be"),
         ("fable-full-next", "Fable 5.2 at high, asked what the work ahead will be"),
         ("haiku-full-next", "Haiku 5.5, same request, asked what the work ahead will be")]


def load(arm):
    p = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
    d, usd, n = {}, 0.0, 0
    if os.path.exists(p):
        for line in open(p):
            r = json.loads(line)
            usd += r["usd"]
            n += 1
            if r["kind"]:
                d[r["key"]] = r["kind"]
    return d, usd, n


def pct(a, b):
    return f"{a} of {b} ({a / b:.0%})" if b else "0 of 0"


def main():
    m = json.load(open(os.path.join(HOME, "out/moments.json")))
    truth, order = {}, defaultdict(list)
    for sid, s in m.items():
        for k, mo in enumerate(s["moments"]):
            key = f"{s['i']}.{mo['entry']}"
            truth[key] = (s["stretches"][k], s["stretches"][k + 1])
            order[s["i"]].append(key)
    sample = {f"{x['i']}.{x['entry']}": x["set"] for x in json.load(open(os.path.join(HOME, "out/sample.json")))}
    out = []
    base = [k for k, v in sample.items() if v == "base" and truth[k][0]["turns"]]
    tb = Counter(truth[k][0]["top_row"] for k in base)
    out.append(f"Base sample: {len(base)} moments of {len({k.split('.')[0] for k in base})} sessions; the stretch before was mostly "
               + ", ".join(f"{r} {n}" for r, n in tb.most_common()) + ". Extra: 40 moments whose stretch before or after was not mostly build-row work.")
    for title, arms, which in (("Naming the stretch before the compaction", ARMS, 0),
                               ("Naming the work ahead, scored against the stretch after", AHEAD, 1)):
        out.append(f"\n## {title}\n")
        out.append("| Namer | Moments | Kind right | Row right | Move right | Says build-row | of those, stretch before was | of those, stretch after was | Build-row stretches it missed | $ a moment |")
        out.append("|---|---|---|---|---|---|---|---|---|---|")
        for arm, says in arms:
            names, usd, asked = load(arm)
            if not names:
                continue
            for sub in ("base", "extra", "every moment"):
                keys = [k for k in names if truth[k][which]["turns"]
                        and (sample.get(k) == sub if sub != "every moment" else True)]
                if sub == "every moment" and len(names) < 1000:
                    continue
                if not keys:
                    continue
                n = len(keys)
                kind = sum(names[k] == truth[k][which]["top_kind"] for k in keys)
                row = sum(ROW_OF[names[k]] == truth[k][which]["top_row"] for k in keys)
                move = sum((ROW_OF[names[k]] == "build") == (truth[k][which]["top_row"] == "build") for k in keys)
                says_b = [k for k in keys if ROW_OF[names[k]] == "build"]
                before_b = sum(truth[k][0]["top_row"] == "build" for k in says_b)
                with_after = [k for k in says_b if truth[k][1]["turns"]]
                after_b = sum(truth[k][1]["top_row"] == "build" for k in with_after)
                true_b = [k for k in keys if truth[k][which]["top_row"] == "build"]
                missed = sum(ROW_OF[names[k]] != "build" for k in true_b)
                out.append(f"| {says} ({sub}) | {n} | {pct(kind, n)} | {pct(row, n)} | {pct(move, n)} | {len(says_b)} | {pct(before_b, len(says_b))} | {pct(after_b, len(with_after))} | {pct(missed, len(true_b))} | {usd / max(asked, 1):.4f} |")
    # What the misses are.
    out.append("\n## Where each namer and the labels part (base sample, stretch before: label row -> named row)\n")
    for arm, says in ARMS:
        names, _, _ = load(arm)
        conf = Counter((truth[k][0]["top_row"], ROW_OF[names[k]]) for k in base if k in names)
        off = [(a, b, n) for (a, b), n in conf.most_common() if a != b]
        if conf:
            out.append(f"- {says}: " + ", ".join(f"{a} -> {b} {n}" for a, b, n in off[:8]))
    # Agreement between namers on the base sample.
    out.append("\n## Do the namers agree with each other (base sample, on the move)\n")
    loaded = {arm: load(arm)[0] for arm, _ in ARMS}
    for a, b in (("opus-full", "fable-full"), ("opus-full", "haiku-full"), ("opus-full", "haiku-dig"), ("opus-full", "haiku-sum")):
        keys = [k for k in base if k in loaded[a] and k in loaded[b]]
        if keys:
            same = sum((ROW_OF[loaded[a][k]] == "build") == (ROW_OF[loaded[b][k]] == "build") for k in keys)
            kind = sum(loaded[a][k] == loaded[b][k] for k in keys)
            out.append(f"- {a} and {b}: same move {pct(same, len(keys))}, same kind {pct(kind, len(keys))}")
    # Flapping: a rule that also moved down, over every compaction of the week.
    out.append("\n## If moves down were allowed\n")
    out.append("Every session of the week, from its first compaction on. Both ways: at each compaction a session goes to the build row when build or study is named, "
               "to a weak row when find, lead, chore, report or list is named, and stays when watch is named. Up only: the first build or study is the last move. "
               "Dollars of build-like work are counted by the row the session is on while it is done.\n")
    out.append("| Namer | Both ways: moves up | moves down | Moves down whose next stretch was mostly build-row | Sessions with 3 moves or more | Most moves in one session | $ build-like done on a weak row, both ways | the same, up only from where the first naming puts it |")
    out.append("|---|---|---|---|---|---|---|---|")
    WEAKROWS = {"find", "lead", "config", "report", "list"}
    for label, names in (("the week's labels (a namer that is always right)", None),
                         ("Haiku, digest", loaded["haiku-dig"]), ("Haiku, summary", loaded["haiku-sum"])):
        ups = downs = wrong_down = many = most = 0
        weak_both = weak_up = 0.0
        for i, keys in order.items():
            on = None
            on_up = None
            moves = 0
            for k in keys:
                before, after = truth[k]
                if not before["turns"]:
                    continue
                named = before["top_row"] if names is None else (ROW_OF[names[k]] if k in names else None)
                if named == "build":
                    if on == "weak":
                        ups += 1
                        moves += 1
                    on = "build"
                    on_up = "build"
                elif named in WEAKROWS:
                    if on == "build":
                        downs += 1
                        moves += 1
                        if after["turns"] and after["top_row"] == "build":
                            wrong_down += 1
                    on = "weak"
                    if on_up is None:
                        on_up = "weak"
                if on == "weak":
                    weak_both += after["buildlike"]
                if on_up == "weak":
                    weak_up += after["buildlike"]
            many += 1 if moves >= 3 else 0
            most = max(most, moves)
        out.append(f"| {label} | {ups} | {downs} | {wrong_down} | {many} | {most} | {weak_both:.0f} | {weak_up:.0f} |")
    # The same question on the sampled moments, for the namers asked only there.
    out.append("\n## A move down, where it would be named (base sample)\n")
    out.append("| Namer | Names a weak row | of those, stretch after was mostly build-row |")
    out.append("|---|---|---|")
    for arm, says in ARMS:
        names = loaded[arm]
        keys = [k for k in base if k in names and ROW_OF[names[k]] in WEAKROWS and truth[k][1]["turns"]]
        if names:
            out.append(f"| {says} | {len(keys)} | {pct(sum(truth[k][1]['top_row'] == 'build' for k in keys), len(keys))} |")
    print("\n".join(out))


if __name__ == "__main__":
    main()
