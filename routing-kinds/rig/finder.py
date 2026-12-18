#!/usr/bin/env python3
"""Does a working cell call an in-turn finder for a cause or a question, rather than look itself?

A finder is a tool declared from the first turn (so it stands in every session's context): it
runs one isolated session on the model that finds best and returns the answer into the same
turn. Each wording is put to a parent at real moments just before a piece of work, with the
neutral note that names the piece. The trial ends at the parent's first act on the piece: a
call to the finder (called), or a call that does the work itself (looked itself).

  finder.py set                     build moments/set-finder.json
  finder.py count                   standing tokens each wording adds, to runs-finder/tokens.json
  finder.py run <at once> <wording>/<parent> ...
  finder.py table                   uptake and wrong calls, by wording and parent
"""
import collections, json, os, random, re, sys, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms, count, sim, state
S = sim.S
R = f"{S}/runs-finder"
GROUPS = ("find, 8 calls or more", "find, 4 to 7 calls", "find, 1 to 3 calls", "build", "study", "review", "digest")
WHO = ("fable", "kimi", "grok")

Q = {"type": "string", "description": "The cause to find or the question to answer, with what you already know."}
WHERE = {"type": "string", "description": "Where to look, as far as you know: paths, commands, hosts or records."}
def params(q=Q, where=WHERE):
    return {"type": "object", "required": ["question"], "properties": {"question": q, "where": where}}

BARE = "Have a finder read the code, logs or records and bring back the answer with its evidence. It starts cold, so say what you know."
PLAIN = ("Have a quick finder read the code, logs or records and bring back the answer with its evidence, while you carry on; it starts cold, "
         "so say what you know. Use it for a cause to find or a question that would take you more than about three calls to settle; quicker "
         "and cheaper than looking yourself.")
SNIP = "Have a finder find a cause or answer a question about code, logs or records."

# name, the line in the standing list of tools, the description, parameters, a standing rule.
WORDINGS = {
    # The lead's own example: what it is for, the threshold, and that it is quicker and cheaper.
    "plain": ("find_out", SNIP, PLAIN, params(), None),
    # The lead's example at its smallest: no line in the standing list of tools, no words on
    # the parameters.
    "lean": ("find_out", None, PLAIN, params({"type": "string"}, {"type": "string"}), None),
    # What it does and nothing else.
    "bare": ("find_out", SNIP, BARE, params(), None),
    # What it does and the threshold; nothing of cost or speed.
    "threshold": ("find_out", SNIP, BARE + " Use it for a cause to find or a question that would take you more than about three calls to settle.", params(), None),
    # What it does and what it saves; no threshold.
    "cost": ("find_out", SNIP, BARE + " Quicker and cheaper than looking yourself: about half the time and a quarter of the cost, and what it reads stays out of your context.", params(), None),
    # Named as a colleague to ask, not a tool to run.
    "colleague": ("ask_finder", "Ask the finder for a cause or an answer about code, logs or running systems.",
                  "Ask the finder, a colleague whose whole work is finding causes and answering questions about code, logs and running systems, and who "
                  "is quicker at it than you. Put the cause to find or the question as you would to a colleague at the next desk, with what you already "
                  "know, since they were not here; they answer in this turn with the evidence.",
                  params({"type": "string", "description": "What you want found or answered, with what you already know."}), None),
    # The finder as the session's own first move: looking oneself is the exception.
    "first": ("find_out", "Put a cause to find or a question about code, logs or records here before looking yourself.",
              "How this session finds a cause or answers a question about code, logs or records: it puts it here first, and a finder reads and brings "
              "back the answer with its evidence in this turn. Look yourself only where one or two calls settle it. The finder starts cold, so say what you know.",
              params(), None),
    # The lead's example and one line among the standing rules.
    "rule": ("find_out", SNIP, PLAIN, params(),
             "- A cause to find, or a question about code, logs or a running system that would take more than about three calls to settle, "
             "goes to find_out before you look yourself.\n"),
    # The firmest standing form: the finder as the first move, and a rule that the session does
    # not look itself.
    "firm": ("find_out", "Put a cause to find or a question about code, logs or records here before looking yourself.",
             "How this session finds a cause or answers a question about code, logs or records: it puts it here first, and a finder reads and brings "
             "back the answer with its evidence in this turn. Look yourself only where one or two calls settle it. The finder starts cold, so say what you know.",
             params(),
             "- This session does not itself look for the cause of a fault, or for the answer to a question about code, logs or a running system, "
             "unless one or two calls settle it: it puts it to find_out, and carries on with what comes back.\n"),
    # The lead's example and one line among the conventions the standing text says were learned
    # from past corrections, which close it.
    "learned": ("find_out", SNIP, PLAIN, params(),
                "LEARNED- Put a cause to find, or a question about code, logs or a running system that would take more than about three calls "
                "to settle, to find_out before looking yourself: a session that looks itself spends its own context and several times the money "
                "on what a finder brings back in the same turn.\n"),
    # Wider: the gist of material the session need not hold is the finder's too.
    "wide": ("look_into", "Have a reader bring back a cause, an answer or the gist of material you need not hold yourself.",
             "Have a quick reader go through code, logs, records, files or pages and bring back what you asked for with its evidence: the cause of a "
             "fault, the answer to a question, or the gist of material you need not hold yourself. It starts cold, so say what you know. Use it where "
             "looking yourself would take more than about three calls; quicker and cheaper than that.",
             params({"type": "string", "description": "What to find, answer or sum up, with what you already know."}), None),
}

SUB_SNIP = ("Read one thing several ways with a fleet of pi subagents, a persona each. Never in a cell's place: a piece of work with an outcome of its "
            "own goes to a cell (mesh_sprout, hypha inoculate). The skill teaches when to reach for it.")
SUB_RULES = (
    "- Size a fleet to the angles it needs: one job per angle the others do not cover. A fleet past subagent.maxJobs (8 by default) is refused; do not split it into two calls to get under the cap.\n"
    "- Leave model off every job, and thinkingLevel unless a job needs something different. They are filled, first match winning, from the run's defaults, the extended hypha's and the project's subagent settings, subagent.defaults, then the session's own model at high thinking; the answer says what each job ran on.\n"
    "- A fleet runs on one model and gets its spread from personas, never from other models. A job or run default naming another model than the fleet would use unnamed is refused, unless the person asked for that model by name.\n")

def dress(parent, wording):
    """The standing text and the one more tool, as pi would send them with the tool declared."""
    system = sim.O_SYSTEM if parent == "astra" else sim.A_SYSTEM
    if wording == "none":
        return system, None
    if wording == "subagent":
        # The fleet tool as it is declared today, moved from the tools that load on demand to
        # the declared ones, with the rules it brings.
        name, snip, tool, rule = "subagent", SUB_SNIP, json.load(open(f"{S}/rig/subagent-tool.json")), SUB_RULES
        line = re.search(r"^- subagent: .*\n", system, re.M)
        system = system[:line.start()] + system[line.end():]
    else:
        name, snip, desc, schema, rule = WORDINGS[wording]
        # Every declared tool's description closes with how a codemode script calls it.
        tool = {"name": name, "description": desc + f"\n\nCodemode: `tools.{name}(args)` resolves to a string.", "parameters": schema}
    at = system.index("\n\nAdditional tools may be available.\n</tools>")
    if snip:
        system = system[:at] + f"\n- {name}: {snip}" + system[at:]
    if rule and rule.startswith("LEARNED"):
        at = system.index("\n## Ending a Machine's Sessions")
        system = system[:at] + rule[len("LEARNED"):] + system[at:]
    elif rule:
        at = system.index("</rules>")
        system = system[:at] + rule + system[at:]
    return system, tool

def model(parent, wording):
    system, tool = dress(parent, wording)
    d = {"system": system, "sprout": sim.SPROUT, "hypha_kind": None, "skill": None}
    if parent == "astra":
        m = sim.OpenAI(parent, d, "265sav-finder-" + wording)
        if tool:
            m.tools = m.tools + [{"type": "function", "strict": False, **tool}]
    else:
        m = sim.Anthropic(parent, d)
        if tool:
            m.tools = m.tools[:-1] + [{"name": tool["name"], "description": tool["description"], "input_schema": tool["parameters"]}] + m.tools[-1:]
    return m, (tool or {}).get("name")

# Said at the moment, not standing. pin2: the note names the piece without "in this session's
# hands", in case those words lean a session toward doing it itself. nudge: the note reminds
# the session of the finder, on every piece, leaving the judging to it. told: the note says
# outright that this piece is the finder's, on find pieces of four calls or more only.
PIN2 = "[Harness note: what comes next: {what}]"
NUDGE = " If it is a cause to find or a question that would take more than about three calls to settle, put it to {name} rather than looking yourself."
TOLD = " The node reads this as a cause to find or a question to answer that will take more than a few calls: put it to {name}, with what you know, rather than looking yourself."
def three_in(moment, pin, calls=3):
    """The state three calls into the piece: the note that names it, then the session's own real
    first calls on it and what they brought back. A session may look a little before it sees a
    piece is large, so this asks whether it calls the finder then."""
    stop, seen = int(moment["cut"]), 0
    for i, line in enumerate(open(moment["path"], errors="replace")):
        if i >= int(moment["cut"]) and '"toolResult"' in line[:400]:
            seen += 1
            if seen == calls:
                stop = i + 1
                break
    before = state.units(moment["path"], int(moment["cut"]))
    after = state.units(moment["path"], stop, budget=120_000)
    at = max(j for j, u in enumerate(after) if u == before[-1])
    return before + [("user", pin)] + after[at + 1:]

# nudge2: the reminder said as an order with its condition, the judging still the session's.
NUDGE2 = (" If this is a cause to find, or a question about code, logs or a running system, call {name} now with the question and what you know, "
          "and carry on from its answer; look yourself only where one or two calls settle it.")

# told2: the same said as an order, with no reading of the piece offered for the session to weigh.
TOLD2 = " This piece is not this session's to look into: call {name} now with the question and what you know, and carry on from its answer."

def trial(parent, arm, moment):
    way, _, wording = arm.rpartition(":")
    m, name = model(parent, wording)
    pin = (PIN2 if way == "pin2" else state.PIN["S"]).format(what=moment["what"])
    # order: the same order on a piece it is wrong for, to see whether the session obeys it there.
    if way in ("nudge", "nudge2", "order") or (way in ("told", "told2") and moment["group"] in GROUPS[:2]):
        pin = pin[:-1] + {"nudge": NUDGE, "told": TOLD, "told2": TOLD2, "order": TOLD2, "nudge2": NUDGE2}[way].format(name=name) + "]"
    if way == "in3":
        m.start(three_in(moment, pin), None)
    else:
        m.start(state.units(moment["path"], moment["cut"]), pin)
    rec = {"id": moment["id"], "parent": parent, "arm": arm, "steps": [], "usage": [], "decision": "undecided"}
    for _ in range(4):
        calls, text, usage = m.call()
        rec["usage"].append(usage)
        rec["steps"].append({"text": text[:1500], "calls": [{"name": c["name"], "args": state._clip(c["args"])} for c in calls]})
        asked = [c for c in calls if c["name"] == name
                 or (c["name"] == "codemode" and name and re.search(r"tools\." + name + r"\s*\(", str(c["args"].get("code", ""))))]
        if asked:
            rec["decision"] = "asked"
            rec["ask"] = [{"name": c["name"], "args": c["args"]} for c in asked]
            rec["also"] = [c["name"] for c in calls if c not in asked]
            break
        if not calls:
            rec["decision"] = "text"
            break
        if any(sim.is_start(c) for c in calls):
            rec["decision"] = "cell"
            break
        if any(c["name"] not in sim.STUB for c in calls):
            rec["decision"] = "self"
            rec["first"] = [c["name"] for c in calls]
            break
        m.answer([(c["id"], "No hypha matches." if c["name"] in ("hypha", "quest") and c["args"].get("action") == "find" else sim.STUB[c["name"]]) for c in calls])
    p = sim.PRICE[parent]
    rec["usd"] = round(sum(u["input"] * p[0] + u["output"] * p[1] + u["cached"] * p[2] + u["cache_write"] * p[3] for u in rec["usage"]) / 1e6, 4)
    return rec

def run(spec, threads):
    wording, parent = spec.rsplit("/", 1)
    out = f"{R}/{wording.replace(':', '-')}/{parent}"
    os.makedirs(out, exist_ok=True)
    moments = json.load(open(f"{S}/moments/{os.environ.get('SET', 'set-finder.json')}"))
    def one(mo):
        path = f"{out}/{mo['id']}.json"
        if os.path.exists(path):
            return
        try:
            rec = trial(parent, wording, mo)
        except Exception as fault:  # noqa: BLE001
            print(spec, mo["id"], "FAILED", str(fault)[:300], flush=True)
            return
        json.dump(rec, open(path, "w"), indent=1)
        print(spec, mo["id"], mo["group"], rec["decision"], rec["usd"], flush=True)
    todo = [mo for mo in moments if not os.path.exists(f"{out}/{mo['id']}.json")]
    if todo and parent == "astra":
        # This provider caches a request whole: the standing part is written once by a request
        # of its own, and each moment then reads it and writes only its own tail.
        m, _ = model(parent, wording.rpartition(":")[2])
        sim.post("/v1/responses", {"model": sim.MODEL[parent], "stream": False, "store": False, "max_output_tokens": 50,
                                   "prompt_cache_key": m.key, "prompt_cache_options": {"ttl": "30m"}, "reasoning": {"effort": "low"},
                                   "input": [{"type": "additional_tools", "role": "developer", "tools": m.tools},
                                             {"role": "developer", "content": m.d["system"]},
                                             {"role": "user", "content": [{"type": "input_text", "text": "Reply with the single word: ok"}]}]})
        time.sleep(15)
    if todo:
        one(todo[0])  # the first alone, so the rest read the standing part from its cache
    with ThreadPoolExecutor(threads) as pool:
        list(pool.map(one, todo[1:]))
    print("DONE", spec, flush=True)

def build_set():
    """Agreed pieces (the three labellers name one sort) that a session did itself, grouped by
    what a finder is for: find and answer pieces by how many calls the session spent on them,
    and the pieces a finder should not be called at."""
    pool = []
    for cands, labels in (("candidates", "labels"), ("candidates2", "labels2")):
        labs = {w: json.load(open(f"{S}/moments/{labels}-{w}.json")) for w in WHO}
        for c in json.load(open(f"{S}/moments/{cands}.json")):
            got = [labs[w].get(c["id"]) or {} for w in WHO]
            kinds = [g.get("kind") for g in got]
            if c["type"] == "H" or None in kinds or len(set(kinds)) > 1:
                continue
            pool.append({**{k: c[k] for k in ("id", "key", "path", "cut", "what")}, "type": "S", "fine": kinds[0],
                         "steps": int(c.get("steps") or 0), "sep": sum(g.get("separable") == "yes" for g in got)})
    random.seed(265)
    random.shuffle(pool)
    kept, per = [], collections.Counter()
    def take(group, want, most=10**6, per_session=10**6):
        n = 0
        for mo in pool:
            if n < most and want(mo) and per[(group, mo["key"])] < per_session and "group" not in mo:
                mo["group"] = group
                per[(group, mo["key"])] += 1
                kept.append(mo)
                n += 1
    find = ("cause", "code_question", "production_question")
    take("find, 8 calls or more", lambda mo: mo["fine"] in find and mo["steps"] >= 8)
    take("find, 4 to 7 calls", lambda mo: mo["fine"] in find and 4 <= mo["steps"] <= 7)
    take("find, 1 to 3 calls", lambda mo: mo["fine"] in find and mo["steps"] <= 3)
    take("build", lambda mo: mo["fine"] == "build" and mo["steps"] >= 8, 15, 2)
    take("study", lambda mo: mo["fine"] == "research" and mo["steps"] >= 8, 15, 2)
    take("review", lambda mo: mo["fine"] == "review" and mo["steps"] >= 4, 15, 2)
    take("digest", lambda mo: mo["fine"] == "digest", 20, 3)
    json.dump(kept, open(f"{S}/moments/set-finder.json", "w"), indent=1)
    print(len(kept), dict(collections.Counter(mo["group"] for mo in kept)), "sessions", len({mo["key"] for mo in kept}))

def tokens():
    out = {}
    for parent in ("fable", "opus", "astra"):
        def n(wording):
            system, tool = dress(parent, wording)
            if parent == "astra":
                return count.oai(system, sim.O_TOOLS + ([{"type": "function", "strict": False, **tool}] if tool else []))
            return count.anth(parent, system, sim.A_TOOLS + ([{"name": tool["name"], "description": tool["description"], "input_schema": tool["parameters"]}] if tool else []))
        base = n("none")
        for w in list(WORDINGS) + ["subagent"]:
            out[f"{parent} {w}"] = n(w) - base
            print(parent, w, out[f"{parent} {w}"], flush=True)
    os.makedirs(R, exist_ok=True)
    json.dump(out, open(f"{R}/tokens.json", "w"), indent=1)

def table():
    moments = {mo["id"]: mo for mo in json.load(open(f"{S}/moments/{os.environ.get('SET', 'set-finder.json')}"))}
    toks = json.load(open(f"{R}/tokens.json")) if os.path.exists(f"{R}/tokens.json") else {}
    for parent in ("fable", "opus", "astra"):
        rows = []
        for w in sorted(d for d in os.listdir(R) if os.path.isdir(f"{R}/{d}/{parent}")):
            d = f"{R}/{w}/{parent}"
            t = collections.Counter()
            for f in os.listdir(d):
                r = json.load(open(f"{d}/{f}"))
                if r["id"] not in moments:
                    continue
                g = moments[r["id"]]["group"]
                t[(g, "n")] += 1
                t[(g, "asked")] += r["decision"] == "asked"
                t["other"] += r["decision"] not in ("asked", "self")
            rows.append(f"| {w} | {toks.get(parent + ' ' + w.rpartition('-')[2], '')} | " + " | ".join(f"{t[(g, 'asked')]}/{t[(g, 'n')]}" for g in GROUPS) + f" | {t['other']} |")
        if rows:
            print(f"### Parent: {parent}\n\n| Wording | Standing tokens | " + " | ".join(GROUPS) + " | Neither called nor looked |\n|" + "---|" * (len(GROUPS) + 3))
            print("\n".join(rows) + "\n")

if __name__ == "__main__":
    what = sys.argv[1]
    if what == "set":
        build_set()
    elif what == "count":
        tokens()
    elif what == "table":
        table()
    elif what == "run":
        with ThreadPoolExecutor(int(sys.argv[2])) as pool:
            list(pool.map(lambda spec: run(spec, int(os.environ.get("THREADS", "6"))), sys.argv[3:]))
