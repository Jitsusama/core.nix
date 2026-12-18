#!/usr/bin/env python3
"""The standing tokens each way adds to every turn of every session, counted by the provider.

For the Anthropic models the count is the provider's own count of the request's system text
and tool declarations (count_tokens), arm against today. For Astra it is the input the
provider reports for a one-word request, arm against today. The on-load figure is what a
session that reaches for the starting tool then carries: the tool's declaration as the arm
has it, and for the skill way the skill's text.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms, sim

def anth(parent, system, tools):
    body = {"model": sim.MODEL[parent], "system": [{"type": "text", "text": system}], "tools": tools,
            "messages": [{"role": "user", "content": "ok"}]}
    return sim.post("/apis/anthropic/v1/messages/count_tokens", body, {"anthropic-version": "2023-06-01"})["input_tokens"]

def oai(system, tools):
    body = {"model": "gpt-6.3-astra", "stream": False, "store": False, "max_output_tokens": 50, "reasoning": {"effort": "low"},
            "input": [{"type": "additional_tools", "role": "developer", "tools": tools}, {"role": "developer", "content": system},
                      {"role": "user", "content": [{"type": "input_text", "text": "ok"}]}]}
    return sim.post("/v1/responses", body)["usage"]["input_tokens"]

def standing(parent, arm):
    openai = parent == "astra"
    d = arms.dress(parent, arm, sim.O_SYSTEM if openai else sim.A_SYSTEM, sim.SPROUT)
    tools = sim.with_kind(sim.O_TOOLS if openai else sim.A_TOOLS, d["hypha_kind"], openai)
    s = d["sprout"]
    if d.get("open"):  # declared from the first turn: the whole declaration stands
        tools = tools + [s if openai else {"name": s["name"], "description": s["description"], "input_schema": s["parameters"]}]
        base = oai(d["system"], tools) if openai else anth(parent, d["system"], tools)
        return base, 0, 0
    if openai:
        base = oai(d["system"], tools)
        loaded = oai(d["system"], tools + [s])
    else:
        base = anth(parent, d["system"], tools)
        loaded = anth(parent, d["system"], tools + [{"name": s["name"], "description": s["description"], "input_schema": s["parameters"]}])
    skill = 0
    if d["skill"]:
        skill = (oai(d["system"] + d["skill"][1], tools) if openai else anth(parent, d["system"] + d["skill"][1], tools)) - base
    return base, loaded - base, skill

if __name__ == "__main__":
    which = sys.argv[1:] or ["today", "table", "kind:verbs", "kind:fine", "kind:result", "skill:verbs", "blind"]
    out = {}
    for parent in ("fable", "opus", "astra"):
        zero = standing(parent, "today")
        for arm in which:
            base, tool, skill = standing(parent, arm)
            out[f"{parent} {arm}"] = {"standing_added": base - zero[0], "tool_on_load": tool, "tool_added_on_load": tool - zero[1], "skill_on_load": skill}
            print(parent, arm, out[f"{parent} {arm}"], flush=True)
    json.dump(out, open(os.path.join(sim.S, "runs", "standing-tokens.json"), "w"), indent=1)
