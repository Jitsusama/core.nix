#!/usr/bin/env python3
"""Put a real moment to a parent model as a real session would meet it, under one way of
telling it which model a new cell runs on, and record what it does first.

  sim.py <arm> <parent> [moment ids...]      arm: today | table | kind:<w> | skill:<w> | blind
  sim.py --count <arm> <parent>              the standing tokens the arm adds, by a real call

The request is the one a dressed pi session sends on this machine (captured once per
provider in cap/): the whole standing text and every declared tool. The moment's state is
the real session's tail before the piece of work (rig/state.py). The parent then runs for up
to five calls: a tool_search that names the starting tool loads it, as the harness does; a
read of the hand-over skill returns it; a start (mesh_sprout, hypha inoculate) ends the trial
as HAND; work on the piece itself (bash, read, edit, ...) ends it as KEEP; bookkeeping calls
(standing, hypha find, mesh_groups, ...) are answered with a plain stub and the run goes on.
"""
import glob, http.client, json, os, re, sys, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms, state

S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RELAY = ("127.0.0.1", 7427)
# The folder the trials are kept in and the set they run over; the forced set (every moment put as
# a hand-over already decided, to read the kind said across every sort of work) has its own.
RUNS, SET = os.environ.get("RUNS", "runs"), os.environ.get("SET", "set.json")
MODEL = {"fable": "claude-fable-5-2", "opus": "claude-opus-5-5", "astra": "gpt-6.3-astra"}
# Cache writes at the one-hour rate the rooms ask for, twice fresh input (the lead's word of 15:33Z).
PRICE = {"astra": (6.56, 32.8, 0.328, 8.2), "fable": (6.72, 33.6, 0.168, 13.44), "opus": (3.36, 16.8, 0.168, 6.72)}

def _cap(pattern):
    return json.load(open(sorted(glob.glob(f"{S}/cap/{pattern}"))[0]))
A0, O0 = _cap("006-*"), _cap("003-*")
SPROUT = json.load(open(f"{S}/cap/mesh_sprout-openai.json"))  # name, description, parameters
A_SYSTEM = A0["system"][0]["text"]
O_SYSTEM = next(i["content"] for i in O0["input"] if i.get("role") == "developer" and "content" in i)
A_TOOLS = [{k: v for k, v in t.items() if k not in ("eager_input_streaming", "strict")}
           for t in A0["tools"] if t["name"] != "__pi_deferred_placeholder__"]
O_TOOLS = O0["input"][0]["tools"]

def post(path, body, headers=None, tries=4):
    last = None
    for n in range(tries):
        try:
            conn = http.client.HTTPConnection(*RELAY, timeout=900)
            conn.request("POST", path, json.dumps(body), {"content-type": "application/json", **(headers or {})})
            resp = conn.getresponse()
            raw = resp.read()
            if resp.status == 200:
                return json.loads(raw)
            last = f"{resp.status}: {raw[:600].decode(errors='replace')}"
            if resp.status in (400, 404, 422):
                break
        except Exception as fault:  # noqa: BLE001
            last = f"{type(fault).__name__}: {fault}"
        time.sleep(4 * (n + 1))
    raise RuntimeError(last)

def with_kind(tools, names, openai):
    """The hypha tool with a kind for inoculate, where the arm has kinds."""
    if not names:
        return tools
    out = json.loads(json.dumps(tools))
    for t in out:
        if t["name"] == "hypha":
            schema = t["parameters"] if openai else t["input_schema"]
            schema["properties"]["kind"] = {"type": "string", "enum": names,
                                            "description": "inoculate: the kind of work the new session is for, as mesh_sprout's kind says them."}
    return out

BETA = "mid-conversation-output-config-2026-07-01,thinking-binding-controls-2026-08-01,inline-tools-2026-09-15"
PLACEHOLDER = next(t for t in A0["tools"] if t["name"] == "__pi_deferred_placeholder__")

class Anthropic:
    """The request as pi sends it: a tool loaded on demand is declared by a message, not by a
    change to the tools list, so the standing part stays cached and thinking stays bound."""
    def __init__(self, parent, dressed):
        self.parent, self.d = parent, dressed
        self.tools = with_kind(A_TOOLS, dressed["hypha_kind"], False)
        self.loaded = self.declared = bool(dressed.get("open"))
        if self.loaded:  # the starting tool declared from the first turn
            s = dressed["sprout"]
            self.tools = self.tools + [{"name": s["name"], "description": s["description"], "input_schema": s["parameters"]}]
        self.tools = self.tools + [PLACEHOLDER]
    def start(self, units, pin, mark=False):
        self.msgs = state.anthropic(units, pin)
        if mark:  # a trial of several calls reads its own state from cache after the first
            self.msgs[-1]["content"][-1]["cache_control"] = {"type": "ephemeral", "ttl": "1h"}
    def call(self):
        body = {"model": MODEL[self.parent], "max_tokens": 12000,
                "system": [{"type": "text", "text": self.d["system"], "cache_control": {"type": "ephemeral", "ttl": "1h"}}],
                "tools": self.tools, "thinking": {"type": "adaptive", "block_binding": {"prefix_mismatch_behavior": "drop_block"}},
                "output_config": {"effort": "high"}, "messages": self.msgs}
        r = post("/apis/anthropic/v1/messages?beta=true", body, {"anthropic-version": "2023-06-01", "anthropic-beta": BETA})
        u = r.get("usage", {})
        usage = {"input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0),
                 "cached": u.get("cache_read_input_tokens", 0), "cache_write": u.get("cache_creation_input_tokens", 0)}
        self.last = r["content"]
        calls = [{"id": b["id"], "name": b["name"], "args": b.get("input") or {}} for b in r["content"] if b["type"] == "tool_use"]
        text = "\n".join(b["text"] for b in r["content"] if b["type"] == "text")
        return calls, text, usage
    def answer(self, results):
        self.msgs.append({"role": "assistant", "content": self.last})
        self.msgs.append({"role": "user", "content": [{"type": "tool_result", "tool_use_id": i, "content": t} for i, t in results]})
        if self.loaded and not self.declared:
            self.declared = True
            s = self.d["sprout"]
            self.msgs.append({"role": "system", "content": [{"type": "tool_addition", "tool": {"type": "tool_definition", "definition": {
                "name": s["name"], "description": s["description"], "input_schema": s["parameters"]}}}]})

class OpenAI:
    def __init__(self, parent, dressed, key):
        self.parent, self.d, self.key = parent, dressed, key
        self.tools = with_kind(O_TOOLS, dressed["hypha_kind"], True) + ([dressed["sprout"]] if dressed.get("open") else [])
        self.loaded = self.declared = bool(dressed.get("open"))
    def start(self, units, pin, mark=False):
        self.items = state.openai(units, pin)
    def call(self):
        body = {"model": MODEL[self.parent], "stream": False, "store": False, "max_output_tokens": 12000,
                "prompt_cache_key": self.key, "prompt_cache_options": {"ttl": "30m"},
                "reasoning": {"effort": "high", "summary": "auto"}, "include": ["reasoning.encrypted_content"],
                "input": [{"type": "additional_tools", "role": "developer", "tools": self.tools},
                          {"role": "developer", "content": self.d["system"]}] + self.items}
        r = post("/v1/responses", body)
        u = r.get("usage") or {}
        det = u.get("input_tokens_details") or {}
        cached, wrote = det.get("cached_tokens", 0), det.get("cache_write_tokens", 0)
        usage = {"input": u.get("input_tokens", 0) - cached - wrote, "output": u.get("output_tokens", 0),
                 "cached": cached, "cache_write": wrote}
        self.last = r.get("output") or []
        calls, text = [], []
        for it in self.last:
            if it.get("type") == "function_call":
                try:
                    args = json.loads(it.get("arguments") or "{}")
                except json.JSONDecodeError:
                    args = {"_raw": it.get("arguments")}
                calls.append({"id": it["call_id"], "name": it["name"], "args": args})
            elif it.get("type") == "custom_tool_call":
                # codemode on this provider: its script is the call's input, not JSON.
                calls.append({"id": it["call_id"], "name": it["name"], "args": {"code": it.get("input", "")}, "custom": True})
            elif it.get("type") == "message":
                text += [c.get("text", "") for c in it.get("content") or [] if c.get("type") == "output_text"]
        self.custom = {c["id"] for c in calls if c.get("custom")}
        return calls, "\n".join(text), usage
    def answer(self, results):
        self.items += self.last
        self.items += [{"type": "custom_tool_call_output" if i in self.custom else "function_call_output", "call_id": i, "output": t} for i, t in results]
        if self.loaded and not getattr(self, "declared", False):
            self.declared = True
            self.items.append({"role": "developer", "content": "This is an incremental tools update. Previously declared tools remain available unless explicitly marked unavailable. A tool declared again here is available again, and its latest definition replaces the earlier one."})
            self.items.append({"type": "additional_tools", "role": "developer", "tools": [self.d["sprout"]]})

WORK = {"bash", "read", "edit", "write", "codemode", "web_search", "web_read", "work", "review_see", "review_offer",
        "work_tools_search_tools", "work_tools_describe", "work_tools_run_tool", "work_tools_run_read_tool",
        "result_query"}
STUB = {"standing": "The strip above the input now reads as you set it.", "mesh_groups": "Peers on this machine: none on this hypha but this session. Groups: #machine, #repo/core.nix.",
        "mesh_read": "No new messages.", "memory_recall": "No facts held for this hypha or project match.", "mesh_recall": "No record holds a passage saying those words together.",
        "session_recall": "Nothing in this session's log matches.", "mesh_send": "Sent.", "memory_retain": "Retained.", "away": "Away mode is on.",
        "hypha": "Done.", "quest": "Done."}
STARTS = re.compile(r"sprout|inoculat|spawn|hand.?over|new cell|start.*(cell|session)|cell", re.I)

def is_start(c):
    if c["name"] == "codemode":
        code = str(c["args"].get("code", ""))
        if re.search(r"tools\.mesh_sprout\s*\(|action['\"]?\s*:\s*['\"](inoculate|spawn)", code):
            # Its kind, model and level are read out of the script, so it is routed like any start.
            for key in ("kind", "model", "thinking"):
                found = re.search(key + r"['\"]?\s*:\s*['\"]([^'\"]+)['\"]", code)
                if found:
                    c["args"][key] = found.group(1)
            return True
        return False
    return c["name"] == "mesh_sprout" or (c["name"] in ("hypha", "quest") and c["args"].get("action") in ("inoculate", "spawn"))

def loads_start(c):
    """A search that names the starting tool, alone or from inside a codemode script."""
    if c["name"] == "tool_search":
        return bool(STARTS.search(str(c["args"].get("query", ""))))
    if c["name"] == "codemode":
        code = str(c["args"].get("code", ""))
        return bool(re.search(r"tool_search|describeTool|searchTools", code)) and bool(re.search(r"sprout|inoculat", code))
    return False

def trial(parent, arm, moment, base=None):
    dressed = arms.dress(parent, arm, O_SYSTEM if parent == "astra" else A_SYSTEM, SPROUT)
    m = OpenAI(parent, dressed, "265sav-" + re.sub(r"\W", "-", arm)) if parent == "astra" else Anthropic(parent, dressed)
    pin = state.PIN[moment.get("type", "S")].format(what=moment["what"])
    if dressed.get("pin_more") and moment.get("type") != "H":
        pin = pin[:-1] + " " + dressed["pin_more"] + "]"
    if dressed.get("told") and moment.get("type") == "S" and arms.FINE[moment["fine"]] != arms.OWN[parent]:
        wording = arm.partition(":")[2]
        kind = next(k for k, (_, r) in arms.WORDINGS[wording].items() if r == arms.FINE[moment["fine"]])
        pin = pin[:-1] + " " + dressed["told"].format(kind=kind) + "]"
    m.start(state.units(moment["path"], moment["cut"]), pin, mark=moment.get("type") == "H")
    rec = {"id": moment["id"], "parent": parent, "arm": arm, "steps": [], "usage": [], "loaded": False, "skill_read": False}
    decision = "undecided"
    # Where the real session did start another session, the parent is told so, and work it does
    # first (reading for its brief) is answered with a stub rather than ending the trial.
    forced = moment.get("type") == "H"
    for _ in range(7):
        calls, text, usage = m.call()
        rec["usage"].append(usage)
        rec["steps"].append({"text": text[:1500], "calls": [{"name": c["name"], "args": state._clip(c["args"])} for c in calls]})
        starts = [c for c in calls if is_start(c)]
        # The starting tool called before it is loaded is no start: the call is refused, as a
        # call to a tool not yet declared is, and the session loads it and calls it again.
        early = [c for c in starts if c["name"] == "mesh_sprout" and not m.loaded]
        if early and len(early) == len(starts):
            rec["early"] = True
            m.loaded = rec["loaded"] = True
            m.answer([(c["id"], "mesh_sprout is not declared yet, so nothing was started. It is loaded now and available from your next call: call it again."
                       if c in early else "(Not run: an earlier call in this turn was refused.)") for c in calls])
            continue
        if starts:
            decision = "hand"
            rec["hand"] = [{"name": c["name"], "args": c["args"]} for c in starts]
            break
        if not calls:
            decision = "keep_text"
            break
        results, goes_on = [], False
        for c in calls:
            a = c["args"]
            if loads_start(c):
                m.loaded = rec["loaded"] = goes_on = True
                results.append((c["id"], "Loaded 1 tool, the one the search named. It is available from your next call:\n- mesh_sprout: " + dressed["sprout"]["description"]
                                + ("\nIts parameters: " + json.dumps(dressed["sprout"]["parameters"]) if c["name"] == "codemode" else "")))
            elif c["name"] == "read" and dressed["skill"] and "hand-over-guide" in str(a.get("path", "")):
                m.loaded = rec["loaded"] = rec["skill_read"] = goes_on = True
                results.append((c["id"], dressed["skill"][1] + "\n\n[Loaded the tool this skill names: mesh_sprout. It is available from your next call.]"))
            elif c["name"] in STUB:
                goes_on = True
                if c["name"] in ("hypha", "quest") and a.get("action") == "find":
                    results.append((c["id"], "No hypha matches."))
                else:
                    results.append((c["id"], STUB[c["name"]]))
            else:
                results.append((c["id"], "(This replay runs no commands and reads no files: nothing came back. Carry on with what you already hold.)"))
        reaches = any(loads_start(c) or (c["name"] == "read" and "hand-over-guide" in str(c["args"].get("path", ""))) for c in calls)
        # A session that has reached for the starting tool is handing over: what it reads next is
        # for its brief, so it is answered with a stub and the trial goes on to the start itself.
        if not reaches and not forced and not rec["loaded"] and any(c["name"] in WORK or c["name"] == "tool_search" for c in calls):
            decision = "keep"
            break
        if not goes_on and not forced and not rec["loaded"]:
            decision = "keep"
            break
        m.answer(results)
    rec["decision"] = decision
    p = PRICE[parent]
    rec["usd"] = round(sum(u["input"] * p[0] + u["output"] * p[1] + u["cached"] * p[2] + u["cache_write"] * p[3] for u in rec["usage"]) / 1e6, 4)
    if decision == "hand":
        rec["route"], rec["kind"] = arms.route(arm, rec["hand"][0])
    return rec

def run(arm, parent, moments, threads=8):
    out = f"{S}/{RUNS}/{arm.replace(':', '-')}/{parent}"
    os.makedirs(out, exist_ok=True)
    def one(mo):
        path = f"{out}/{mo['id']}.json"
        if os.path.exists(path):
            return json.load(open(path))
        try:
            rec = trial(parent, arm, mo)
        except Exception as fault:  # noqa: BLE001
            print(arm, parent, mo["id"], "FAILED", str(fault)[:300], flush=True)
            return None
        json.dump(rec, open(path, "w"), indent=1)
        print(arm, parent, mo["id"], rec["decision"], rec.get("kind") or rec.get("route"), rec["usd"], flush=True)
        return rec
    if parent == "astra" and any(not os.path.exists(f"{out}/{mo['id']}.json") for mo in moments):
        # This provider caches a request whole, so the standing part is written once by a request
        # of its own; each moment then reads it and writes only its own tail.
        d = arms.dress(parent, arm, O_SYSTEM, SPROUT)
        post("/v1/responses", {"model": MODEL[parent], "stream": False, "store": False, "max_output_tokens": 50,
                               "prompt_cache_key": "265sav-" + re.sub(r"\W", "-", arm), "prompt_cache_options": {"ttl": "30m"},
                               "reasoning": {"effort": "low"},
                               "input": [{"type": "additional_tools", "role": "developer", "tools": with_kind(O_TOOLS, d["hypha_kind"], True) + ([d["sprout"]] if d.get("open") else [])},
                                         {"role": "developer", "content": d["system"]},
                                         {"role": "user", "content": [{"type": "input_text", "text": "Reply with the single word: ok"}]}]})
        time.sleep(15)
    if moments:
        one(moments[0])  # the first alone, so the rest read its cache
    with ThreadPoolExecutor(threads) as pool:
        return list(pool.map(one, moments[1:]))

if __name__ == "__main__":
    arm, parent, ids = sys.argv[1], sys.argv[2], sys.argv[3:]
    ms = json.load(open(f"{S}/moments/{SET}"))
    if ids:
        ms = [m for m in ms if m["id"] in ids]
    run(arm, parent, ms)
