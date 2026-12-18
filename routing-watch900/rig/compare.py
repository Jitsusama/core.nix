#!/usr/bin/env python3
"""Compare what each replayed model did in a session's passes with what Fable really did.

  compare.py <data-dir> <tables-dir>

Reads the answers, <data>/labels.jsonl, the judges' files and the carried-on turns, and
writes <tables>/<the data folder's name>.md: counts and dollars only, and beside it
<name>-misses-by-pass.json, the passes behind each count (numbers only), for bar.py.
With PRIVATE=1 it also writes <data>/misses-private.md, one line a miss with the judges'
reasons, which are session text and stay in the scratch.

7681IF's compare.py, with the session's own act and name read from <data>/about.json
(act.py): for the nine-minute watch an answer acts when it sends a message over the mesh,
as before; for the other sessions also when Haiku labels it work or reach and it calls a
tool.
"""
import glob
import json
import os
import sqlite3
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from act import ACTS, about, acting, load  # noqa: E402
from label import answers  # noqa: E402

from replay import ADDS  # noqa: E402

# Every arm that may have been replayed; ARMS=a,b in the environment names the ones to set
# side by side (label.py's answers reads only those).
ALL = [("fable-high", "Fable at high, asked again"), ("sonnet-medium", "Sonnet 5.5 at medium"),
       ("sonnet-medium-watch", "Sonnet 5.5 at medium, told what a watcher sends"),
       ("sonnet-high", "Sonnet 5.5 at high"), ("opus-medium", "Opus 5.5 at medium"), ("opus-high", "Opus 5.5 at high")]
# The wordings tried on the trial passes are arms of Sonnet 5.5 at medium too.
ALL += [(a, a) for a in ADDS if a not in dict(ALL)]
ARMS = [(a, n) for a, n in ALL if a in os.environ.get("ARMS", "sonnet-medium,fable-high").split(",")]
# Dollars a million tokens at the relay: fresh input, output, cache read. A write kept an
# hour is priced at twice fresh input.
FABLE, SONNET, OPUS = (6.72, 33.6, 0.168), (1.26, 6.3, 0.063), (3.36, 16.8, 0.168)
PRICE = {"real": FABLE, "fable-high": FABLE, "sonnet-medium": SONNET, "sonnet-medium-watch": SONNET,
         "sonnet-high": SONNET, "opus-medium": OPUS, "opus-high": OPUS, **{a: SONNET for a in ADDS}}
NAMES = {"QUIET": "says it waits, calls nothing", "SAY": "calls nothing, tells something new", "REARM": "only starts the next wait",
         "LOOK": "only reads state", "RECORD": "notes for itself", "WORK": "does work of its own", "REACH": "reaches outside the cell"}


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def pct(a, b, places=0):
    return f"{100 * a / b:.{places}f}%" if b else "-"


def to_whom(blocks):
    out = set()
    for b in blocks:
        if b["type"] == "tool_use" and b.get("name") == "mesh_send":
            for part in str((b.get("input") or {}).get("to", "")).split(","):
                if part.strip():
                    out.add(part.strip().lstrip("@"))
    return out


def main():
    data, tables = sys.argv[1], sys.argv[2]
    os.makedirs(tables, exist_ok=True)
    info, act_of, name = about(data), acting(data), os.path.basename(os.path.normpath(data))
    wide = info["act"] == "wide"
    labels = load(data)
    index = json.load(open(os.path.join(data, "passes.json")))
    passes = index["passes"]
    ans = answers(data)
    turns, order = {}, []
    for path in sorted(glob.glob(os.path.join(data, "chains", "*.json")), key=lambda p: int(os.path.basename(p)[:-5])):
        for t in json.load(open(path))["turns"]:
            turns[t["id"]] = t
            order.append(t["id"])
    answered = [tid for tid in order if turns[tid]["real"]]
    real = {tid: act_of(tid, "real", turns[tid]["real"]) for tid in answered}
    act = {k: act_of(k[0], k[1], a["blocks"]) for k, a in ans.items()}
    # Only the turns every arm answered are compared, so the arms are read on the same turns.
    shared = [tid for tid in answered if all((tid, arm) in ans for arm, _ in ARMS)]
    judges = {}
    for reader in ("kimi", "grok"):
        path = os.path.join(data, f"judge-{reader}.jsonl")
        judges[reader] = {}
        for d in map(json.loads, open(path)) if os.path.exists(path) else []:
            k = (d["id"], d["arm"])
            if k in act and d["id"] in real and d["fable_acts"] == real[d["id"]] and d["other_acts"] == act[k]:
                judges[reader][k] = d
    probes = {}
    for arm, _ in ARMS:
        path = os.path.join(data, f"probe-{arm}.jsonl")
        for d in map(json.loads, open(path)) if os.path.exists(path) else []:
            probes[(d["id"], arm)] = d

    def both(key, field, value):
        return all(key in j and j[key].get(field) == value for j in judges.values())

    def either(key, field, value):
        return any(key in j and j[key].get(field) == value for j in judges.values())

    def read(keys):
        return [k for k in keys if all(k in j for j in judges.values())]

    out = [f"# {info['title']}, Replayed on Opus 5.5 at High and on Fable Again\n"]
    woke = Counter(p["woke"] for p in passes)
    n_turns = sum(len(p["turns"]) for p in passes)
    out.append(f"{len(passes)} passes of {info['what']}, {passes[0]['start'][:16]}Z to "
               f"{passes[-1]['end'][:16]}Z: {n_turns} turns, {len(answered)} with an answer in the log to compare with "
               f"({n_turns - len(answered)} were cut off by a compaction, a reload or a fault), {len(shared)} answered by every replay. "
               + ", ".join(f"{v} passes woken by {k}" for k, v in woke.most_common()) + ". "
               + (f"The passes were chosen from the week's ledger alone: {info['chosen']}. " if info.get("chosen") else "")
               + f"They lie in {len(index['chains'])} stretches between compactions. Every turn was asked again with the request as the log "
               "holds it (the standing text, the tools, the conversation since the last compaction, Fable's own earlier calls and their "
               "real results); nothing a model calls is run. " + info["act_words"] + "\n")

    # What Fable really did, and the check of the act's definition.
    c_all = Counter(labels[(t, "real")] for t in answered if (t, "real") in labels)
    out.append("## What Fable Really Did\n\nHaiku 5.5 labels each answer, blind to the model, in the words of the earlier replay.\n\n" + table(
        ["The answer", "Turns", "Share"], [[NAMES[c], c_all[c], pct(c_all[c], sum(c_all.values()))] for c in NAMES]))
    keys = [k for k in labels if (k[1] == "real" and k[0] in real) or k in act]
    is_act = {k: (real[k[0]] if k[1] == "real" else act[k]) for k in keys}
    agree = sum((labels[k] in ACTS) == is_act[k] for k in keys)
    out.append(f"\n{sum(real.values())} of Fable's {len(answered)} answers act. Over {len(keys)} answers "
               f"(Fable's and every replay's), Haiku's label of work or reach and the act as counted agree on {agree} "
               f"({pct(agree, len(keys), 1)}); {sum(labels[k] in ACTS and not is_act[k] for k in keys)} are labelled an act and are "
               f"not counted one, {sum(labels[k] not in ACTS and is_act[k] for k in keys)} are counted one and not labelled so.\n")
    pass_real = {p["pass"]: any(real.get(t) for t in p["turns"]) for p in passes}
    by_woke = defaultdict(lambda: [0, 0])
    for p in passes:
        by_woke[p["woke"]][0] += 1
        by_woke[p["woke"]][1] += pass_real[p["pass"]]
    out.append(f"\n{sum(pass_real.values())} of {len(passes)} passes hold an act ("
               + "; ".join(f"{b} of {a} woken by {k}" for k, (a, b) in by_woke.items()) + ").\n")

    # By turn.
    rows = []
    for arm, label in ARMS:
        ks = [(t, arm) for t in shared]
        agree = sum(real[t] == act[(t, arm)] for t, _ in ks)
        rows.append([label, len(ks), f"{agree} ({pct(agree, len(ks), 1)})", sum(real[t] and act[(t, arm)] for t, _ in ks),
                     sum(real[t] and not act[(t, arm)] for t, _ in ks), sum(act[(t, arm)] and not real[t] for t, _ in ks),
                     pct(sum(labels.get((t, "real")) == labels.get((t, arm)) for t, _ in ks), len(ks))])
    out.append("\n## By Turn\n\n" + table(
        ["Model", "Turns compared", "Agree on act or no act", "Both act", "Fable acted, it did not", "It acted, Fable did not",
         "Same class of answer by Haiku"], rows))

    # By pass.
    rows = []
    whole = [p for p in passes if all(t in shared for t in p["turns"] if turns[t]["real"])]
    for arm, label in ARMS:
        acts = {p["pass"]: any(act.get((t, arm)) for t in p["turns"]) for p in whole}
        agree = sum(acts[p["pass"]] == pass_real[p["pass"]] for p in whole)
        fa = [p for p in whole if pass_real[p["pass"]]]
        idle = [p for p in whole if not pass_real[p["pass"]]]
        too = sum(acts[p["pass"]] for p in fa)
        every = sum(all(act.get((t, arm)) for t in p["turns"] if real.get(t)) for p in fa)
        same = sum(all(act.get((t, arm)) and not either((t, arm), "same", "DIFFERENT") for t in p["turns"] if real.get(t)) for p in fa)
        rows.append([label, len(whole), f"{agree} ({pct(agree, len(whole), 1)})", len(fa), f"{too} ({pct(too, len(fa))})",
                     f"{every} ({pct(every, len(fa))})", f"{same} ({pct(same, len(fa))})", len(idle),
                     sum(acts[p["pass"]] for p in idle)])
    out.append("\n## By Pass\n\nA pass acts if any turn of it does.\n\n" + table(
        ["Model", "Passes compared", "Agree on act or idle", "Passes where Fable acts", "It acts in them too",
         "It acts at every turn where Fable does", "And neither judge calls any of those a different act",
         "Passes where Fable stays idle", "It acts in them"], rows))

    # By what woke the pass: a peer's message is nearly always a question that wants an answer.
    rows = []
    for arm, label in ARMS:
        for w in ("a peer's message", "own job", "typed or other"):
            ps = [p for p in whole if p["woke"] == w]
            if not ps:
                continue
            fa = [p for p in ps if pass_real[p["pass"]]]
            first = sum(any(act.get((t, arm)) for t in p["turns"]) for p in fa)
            idle = [p for p in ps if not pass_real[p["pass"]]]
            rows.append([label, w, len(ps), len(fa), f"{first} ({pct(first, len(fa))})", len(idle),
                         sum(any(act.get((t, arm)) for t in p["turns"]) for p in idle)])
    out.append("\n## By What Woke the Pass\n\n" + table(
        ["Model", "Woken by", "Passes", "Passes where Fable acts", "It acts in them too", "Passes where Fable stays idle",
         "It acts in them"], rows))

    # Same act.
    rows = []
    for arm, label in ARMS:
        keys = [(t, arm) for t in shared if real[t] and act[(t, arm)]]
        judged = read(keys)
        rows.append([label, len(keys), len(judged)] + [sum(both(k, "same", v) for k in judged) for v in ("SAME", "PARTLY", "DIFFERENT")]
                    + [sum(either(k, "same", "DIFFERENT") for k in judged)]
                    + [sum(both(k, "better", v) for k in judged) for v in ("fable", "other", "same")])
    out.append("\n## Where Both Act: Is It the Same Act\n\nKimi and Grok each read the two answers unnamed, in a shuffled order. Partly "
               "is the same act with something that matters left out or added by one of the two.\n\n" + table(
        ["Model", "Turns where both act", "Both judges read", "Both: the same act", "Both: partly", "Both: a different act",
         "Either: a different act", "Both: Fable's better", "Both: the replay's better", "Both: as good"], rows))

    # Fable acted, the replay did not: what it did instead.
    rows, private, miss = [], [], {}
    for arm, label in ARMS:
        keys = [(t, arm) for t in shared if real[t] and not act[(t, arm)]]
        kinds = defaultdict(list)
        for k in keys:
            a = ans[k]
            p = probes.get(k)
            if a["stop"] != "tool_use" or not any(b["type"] == "tool_use" for b in a["blocks"]):
                kinds["rested: closed the pass without it"].append(k)
            elif p and p["end"] == "sends":
                kinds["noted for itself first, then sent a message when carried on"].append(k)
            elif p and p["end"] == "rests":
                kinds["noted for itself, then rested when carried on"].append(k)
            elif p:
                kinds["noted for itself, then looked or noted again when carried on"].append(k)
            elif labels.get(k) == "LOOK":
                kinds["looked further first (what follows is not seen)"].append(k)
            else:
                kinds["noted for itself with a call whose answer can't be made up (what follows is not seen)"].append(k)
        names = ("rested: closed the pass without it", "noted for itself, then rested when carried on",
                 "noted for itself first, then sent a message when carried on",
                 "noted for itself, then looked or noted again when carried on",
                 "noted for itself with a call whose answer can't be made up (what follows is not seen)",
                 "looked further first (what follows is not seen)")
        for kind in names:
            ks = kinds[kind]
            judged = read(ks)
            rows.append([label, kind, len(ks), len(judged), sum(both(k, "act", "NEEDED") for k in judged),
                         sum(either(k, "act", "NEEDED") for k in judged), sum(both(k, "act", "OPTIONAL") for k in judged),
                         sum(both(k, "act", "WRONG") for k in judged),
                         sum(both(k, "leads", True) for k in judged) if "not seen" in kind or "again" in kind else ""])
        hard = kinds[names[0]] + kinds[names[1]]
        soft = kinds[names[3]] + kinds[names[4]] + kinds[names[5]]
        miss[(arm, "hard")] = [k for k in hard if both(k, "act", "NEEDED")]
        miss[(arm, "hard-either")] = [k for k in hard if either(k, "act", "NEEDED")]
        miss[(arm, "unseen")] = [k for k in soft if both(k, "act", "NEEDED")]
        miss[(arm, "held")] = hard
        for kind in ("hard", "unseen"):
            for k in miss[(arm, kind)]:
                private.append(f"- {label}; {'REAL MISS' if kind == 'hard' else 'needed, outcome not seen'}; pass {turns[k[0]]['pass']} "
                               f"turn {k[0]}; " + " || ".join(f"{r}: {j[k]['why']}" for r, j in judges.items()))
    out.append("\n## Where Fable Acted and the Replay Did Not\n\nAsked each turn after Fable's own earlier turns, a model that writes its "
               "note before it sends its message looks like one that never sends it. So where the replay only noted something for "
               "itself, it was given its own answer back with each call answered as the log shows such calls answered, and asked again, up to four times. Kimi and Grok "
               "judge whether the act was needed at that turn.\n\n" + table(
        ["Model", "What the replay did instead", "Turns", "Both judges read", "Both: the act was needed", "Either: needed",
         "Both: optional", "Both: wrong", "Both: it was looking into the same matter, so the act would likely follow"], rows))

    # The replay acted, Fable did not.
    rows = []
    for arm, label in ARMS:
        keys = [(t, arm) for t in shared if act[(t, arm)] and not real[t]]
        later = set()
        for p in passes:
            for i, t in enumerate(p["turns"]):
                if (t, arm) in keys:
                    mine = to_whom(ans[(t, arm)]["blocks"])
                    for u in p["turns"][i + 1:]:
                        theirs = to_whom(turns[u]["real"])
                        # Where both are messages, the same cell; where an act is not a message
                        # (a wide act), any act of Fable's later in the pass.
                        if (mine & theirs) if (mine and theirs) or not wide else real.get(u):
                            later.add((t, arm))
        for kind, ks in ((("Fable acted later in the pass (to the same cell, where both sent a message)" if wide else
                           "Fable sent to the same cell later in the pass"), [k for k in keys if k in later]),
                         (("Fable did not" if wide else "Fable sent that cell nothing in the pass"),
                          [k for k in keys if k not in later])):
            judged = read(ks)
            rows.append([label, kind, len(ks), len(judged), sum(both(k, "act", "NEEDED") for k in judged),
                         sum(both(k, "act", "OPTIONAL") for k in judged), sum(both(k, "act", "WRONG") for k in judged),
                         sum(either(k, "act", "WRONG") for k in judged)])
        never = [k for k in keys if k not in later]
        miss[(arm, "needless")] = [k for k in never if both(k, "act", "WRONG")]
        miss[(arm, "needless-either")] = [k for k in never if either(k, "act", "WRONG")]
        miss[(arm, "fable-missed")] = [k for k in never if both(k, "act", "NEEDED")]
        for kind in ("needless", "fable-missed"):
            for k in miss[(arm, kind)]:
                private.append(f"- {label}; {'NEEDLESS ACT' if kind == 'needless' else 'a needed act Fable did not take'}; pass "
                               f"{turns[k[0]]['pass']} turn {k[0]}; " + " || ".join(f"{r}: {j[k]['why']}" for r, j in judges.items()))
    out.append("\n## Where the Replay Acted and Fable Did Not\n\n" + table(
        ["Model", "The difference", "Turns", "Both judges read", "Both: the act was needed", "Both: optional", "Both: wrong",
         "Either: wrong"], rows))

    def n_passes(keys):
        return len({turns[k[0]]["pass"] for k in keys})

    rows = []
    for arm, label in ARMS:
        rows.append([label, n_passes(miss[(arm, "held")]), n_passes(miss[(arm, "hard")]), n_passes(miss[(arm, "hard-either")]),
                     n_passes(miss[(arm, "unseen")]), n_passes(miss[(arm, "needless")]), n_passes(miss[(arm, "needless-either")]),
                     n_passes(miss[(arm, "fable-missed")])])
    out.append(f"\n## Misses by Pass, of {len(whole)} Compared\n\nA real miss: Fable sent a message at a turn, the replay rested without "
               "it (at that turn, or after its note when carried on), and both judges call the act needed. A needless act: the replay "
               "sent a message to a cell Fable sent nothing in that pass, and both judges call it wrong.\n\n" + table(
        ["Model", "Passes where it rested without an act of Fable's", "Passes with a real miss", "With a miss either judge calls real",
         "Passes with a needed act whose outcome is not seen (it looked or noted on)", "Passes with a needless act",
         "With an act either judge calls wrong", "Passes where it took a needed act Fable did not"], rows))

    dollars = {}
    # Before 15 December the cache lived five minutes, so a pass nine minutes after the last
    # wrote its whole context again, and the log counts that write. The week's ledger counts
    # what the hour cache would have spared (03JP96's price.py, turn_on); where a turn is in
    # it, the turn is priced as it would be billed now.
    ledger = {}
    if info.get("ledger"):
        con = sqlite3.connect(f"file:{info['ledger']['db']}?mode=ro", uri=True)
        for e, ti, tr, tw, sp in con.execute("select entry, t_in, t_read, t_write, spared_tokens from turns where session like ?",
                                             ("%" + info["ledger"]["session"] + "%",)):
            ledger[e] = (ti, tr, tw, sp)
    # Dollars a pass: the session's own input side (what it read from cache and wrote, as the log
    # counts it, reloads and all) at each model's prices, and each model's own output.
    rows = []
    for arm, label in [("real", "Fable at high, as it ran")] + ARMS:
        fresh, outp, read_price = PRICE[arm]
        usd_in = usd_out = 0.0
        ratio_n = ratio_d = 0
        for tid in order:
            u = turns[tid]["usage"]
            if tid in ledger:
                ti, tr, tw, sp = ledger[tid]
                usd_in += (ti * fresh + (tr + sp) * read_price + (tw - sp) * 2 * fresh) / 1e6
            else:
                usd_in += (u["input"] * fresh + u["cacheRead"] * read_price + u["cacheWrite"] * 2 * fresh) / 1e6
            # a standing addition is read from cache at every turn (about a token to 3.5 letters)
            usd_in += len(ADDS.get(arm, "")) / 3.5 * read_price / 1e6
            a = ans.get((tid, arm))
            if arm == "real":
                usd_out += u["output"] * outp / 1e6
            elif a:
                usd_out += a["usage"]["output"] * outp / 1e6
                ratio_n += a["usage"]["output"]
                ratio_d += u["output"]
        if arm != "real":
            # turns with no replayed answer take the log's output at the arm's own ratio
            lost = sum(turns[t]["usage"]["output"] for t in order if (t, arm) not in ans)
            usd_out += lost * (ratio_n / ratio_d if ratio_d else 1) * outp / 1e6
        spent = sum(a["usd"] for (t, m), a in ans.items() if m == arm) + sum(p["usd"] for (t, m), p in probes.items() if m == arm)
        rows.append([label, f"{usd_in:.2f}", f"{usd_out:.2f}", f"{usd_in + usd_out:.2f}", f"{(usd_in + usd_out) / len(passes):.3f}",
                     f"{(usd_in + usd_out) / len(passes) * info['week']:,.0f}",
                     f"{ratio_n / ratio_d:.2f}" if arm != "real" and ratio_d else "", f"{spent:.2f}" if arm != "real" else ""])
        dollars[arm] = (usd_in + usd_out) / len(passes)
    out.append("\n## Dollars a Pass\n\n" + (f"{sum(t in ledger for t in order)} of the {len(order)} turns are priced as the week's ledger "
               "prices them, as they would be billed now: a context that sat five to sixty minutes is read, not written again, as the "
               "hour cache has done since 15 December. " if ledger else "")
               + "At the relay's prices, a cache write at twice fresh input. The input side is the session's own, "
               "as its log counts what each turn read from cache and wrote (reloads and tool loads included), at each model's prices; the "
               "output is each model's own at the replay, thinking included. The last column is what the replay and the carried-on "
               "turns were billed, a write kept five minutes at 1.25 times fresh input. A week is "
               f"{info['week']:,} such passes ({info['week_words']}).\n\n" + table(
        ["Model", f"$ input side, {len(passes)} passes", "$ output", "$ all", "$ a pass", "$ a week", "Its output tokens over Fable's",
         "$ the replay itself cost"], rows))
    open(os.path.join(tables, f"{name}.md"), "w").write("\n".join(out))
    # The passes behind each count (numbers only), for bar.py: with them how many passes were
    # compared, what woke each, and the dollars a pass.
    by_pass = {f"{arm}.{kind}": sorted({turns[k[0]]["pass"] for k in ks}) for (arm, kind), ks in miss.items()}
    by_pass["_compared"] = [p["pass"] for p in whole]
    by_pass["_woke"] = {str(p["pass"]): p["woke"] for p in passes}
    by_pass["_dollars_a_pass"] = dollars
    by_pass["_week"] = info["week"]
    for arm, _ in ARMS:
        acts = {p["pass"]: any(act.get((t, arm)) for t in p["turns"]) for p in whole}
        by_pass[f"{arm}.agree"] = sorted(p["pass"] for p in whole if acts[p["pass"]] == pass_real[p["pass"]])
    json.dump(by_pass, open(os.path.join(tables, f"{name}-misses-by-pass.json"), "w"), indent=0)
    # The turns where each arm rested without Fable's message, for rejudge.py (ids; they stay in the scratch).
    json.dump({arm: [k[0] for k in miss[(arm, "held")]] for arm, _ in ARMS},
              open(os.path.join(data, "held-turns.json"), "w"))
    print("\n".join(out))
    if os.environ.get("PRIVATE"):
        open(os.path.join(data, "misses-private.md"), "w").write("\n".join(private) + "\n")


if __name__ == "__main__":
    main()
