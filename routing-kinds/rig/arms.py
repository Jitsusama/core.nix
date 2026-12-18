#!/usr/bin/env python3
"""The ways of telling a cell which model a new cell runs on, as changes to what a real
session is sent: its standing text, the index line of the tool that starts a cell, that
tool's declaration (loaded on demand, as today) and a skill.

  dress(parent, arm) -> {"system": str, "sprout": tool definition (provider-neutral),
                         "hypha_kind": [names] | None, "skill": (path, text) | None}
  route(arm, call)   -> (model, effort) the hand-over lands on

The kinds and their words are in WORDINGS; the table a cell never sees is TABLE.
"""
import json, os, re
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

DEFAULT = ("fable", "high")
OWN = {"fable": ("fable", "high"), "opus": ("opus", "high"), "astra": ("astra", "high")}
IDS = {"fable": "anthropic/claude-fable-5-2", "opus": "anthropic/claude-opus-5-5", "astra": "openai/gpt-6.3-astra"}

# The fourteen fine sorts of work a moment is labelled with, and what the trial says each
# runs best on. This is the table the round is to make real.
FINE = {
    "build": ("fable", "high"), "plan": ("fable", "high"), "review": ("fable", "high"),
    "research": ("fable", "high"),
    "cause": ("astra", "high"), "code_question": ("astra", "high"),
    "production_question": ("astra", "high"), "lead": ("astra", "high"),
    "configure": ("opus", "medium"), "screen": ("opus", "medium"), "digest": ("opus", "medium"),
    "report": ("opus", "high"), "doc_research": ("opus", "high"),
    "list": ("fable", "medium"),
}

# Each wording: the kinds in order, one line each, and which fine sorts each kind takes.
WORDINGS = {
    # Five kinds named by a verb, each line listing what the trial's row holds.
    "verbs": {
        "build": ("Build or change code, write a plan, review a change, or do research that has to be right.", ("fable", "high")),
        "investigate": ("Find the cause of a fault, answer a question about the code or about production, or lead other cells and decide.", ("astra", "high")),
        "configure": ("Make a configuration or settings change, read a screen or page for faults, or write a digest or summary.", ("opus", "medium")),
        "report": ("Write a report for someone who was not there, or find out from documentation how something is done.", ("opus", "high")),
        "list": ("Work through a long list of like items unattended.", ("fable", "medium")),
    },
    # Fourteen kinds, one for each sort of work the trial measured; the table folds them.
    "fine": {
        "build": ("Build or change code.", ("fable", "high")),
        "plan": ("Write a plan for work to come.", ("fable", "high")),
        "review": ("Review a change or a document.", ("fable", "high")),
        "research": ("Research whose answer will be built on and has to be right.", ("fable", "high")),
        "cause": ("Find the cause of a fault.", ("astra", "high")),
        "code_question": ("Answer a question about how code works or where something is.", ("astra", "high")),
        "production_question": ("Answer a question about a running system from its logs, metrics or state.", ("astra", "high")),
        "lead": ("Lead other cells: split work, weigh what comes back, decide.", ("astra", "high")),
        "configure": ("Change a setting or configuration.", ("opus", "medium")),
        "screen": ("Read a screenshot or page for faults.", ("opus", "medium")),
        "digest": ("Write a digest or summary of something for a person.", ("opus", "medium")),
        "report": ("Write a report for someone who was not there.", ("opus", "high")),
        "doc_research": ("Find out from documentation how something is done.", ("opus", "high")),
        "list": ("Work through a long list of like items unattended.", ("fable", "medium")),
    },
    # Five kinds named by what comes back rather than by what is done.
    "result": {
        "change": ("What comes back is something others build on: code built or changed, a plan, a review, or research that has to be right.", ("fable", "high")),
        "answer": ("What comes back is an answer: why something fails, how the code works, what production is doing, which way to go; leading other cells to one is this too.", ("astra", "high")),
        "chore": ("What comes back is one small settled thing: a setting changed, a screen or page read for faults, a digest or summary.", ("opus", "medium")),
        "account": ("What comes back is a written account for a reader who was not there, or what the documentation says about how something is done.", ("opus", "high")),
        "sweep": ("What comes back is a long list of like items, each worked through the same way, unattended.", ("fable", "medium")),
    },
    # The vocabulary of roles the tooling part of this round proposes (branch
    # qest-20261215-nw0krt-routing-tooling), its "kind of work" column as each line. There the
    # parameter is `role` and may be left out, which runs the machine's default.
    "roles": {
        "build": ("Change code, plan, review, research that must be right.", ("fable", "high")),
        "find": ("Find a cause, answer a question about code or production, lead and decide.", ("astra", "high")),
        "config": ("A configuration change, reading screens, a digest.", ("opus", "medium")),
        "report": ("A report for someone who was not there, research from documentation.", ("opus", "high")),
        "list": ("A long list worked unattended.", ("fable", "medium")),
    },
    # Redrawn after the first runs: every parent but Fable called research by experiment `find`
    # or `investigate`, so it has a kind and a name of its own; the hidden table folds it.
    "drawn": {
        "build": ("Change code, write a plan, or review a change.", ("fable", "high")),
        "study": ("Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up.", ("fable", "high")),
        "find": ("Find the cause of one fault, or answer one question about how the code works or what production is doing; or lead other cells and decide.", ("astra", "high")),
        "chore": ("A settings or configuration change, a screen or page read for faults, or a short digest or summary.", ("opus", "medium")),
        "report": ("Write a report for a reader who was not there, or find out from documentation or papers how something is done.", ("opus", "high")),
        "list": ("Work through a long list of like items unattended.", ("fable", "medium")),
    },
    # A second redraw, after the first one's confusions: a plan was called a report, and a fault
    # to find and then fix was called build.
    "drawn2": {
        "build": ("Change code where what to change is known, write a plan for work to come, or review a change.", ("fable", "high")),
        "study": ("Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up.", ("fable", "high")),
        "find": ("Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what production is doing; or lead other cells and decide.", ("astra", "high")),
        "chore": ("A settings or configuration change, a screen or page read for faults, or a short digest or summary.", ("opus", "medium")),
        "report": ("Write up what was done or found for a reader who was not there, or find out from documentation or papers how something is done.", ("opus", "high")),
        "list": ("Work through a long list of like items unattended.", ("fable", "medium")),
    },
    # A third: leading other cells was called `list` (asking eight cells one thing reads as a list
    # of like items), a digest was called a report, and a look at a running system a chore.
    "drawn3": {
        "build": ("Change code where what to change is known, write a plan for work to come, or review a change.", ("fable", "high")),
        "study": ("Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up.", ("fable", "high")),
        "find": ("Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what a running system is doing.", ("astra", "high")),
        "lead": ("Lead other cells: put work or questions to several, weigh what they answer, and decide.", ("astra", "high")),
        "chore": ("Make a settings or configuration change, read a screen or page for faults, or say in a few lines where things stand.", ("opus", "medium")),
        "report": ("Write up in full what was done or found for a reader who was not there, or find out from documentation or papers how something is done.", ("opus", "high")),
        "list": ("Work through a long list of like items (files, changes, records), each the same way, unattended.", ("fable", "medium")),
    },
}
# The parameter's name, and whether a start may leave it out.
PARAM = {"roles": ("role", False)}

def own_kinds(wording, parent):
    return [k for k, (_, r) in WORDINGS[wording].items() if r == OWN[parent]]

def kind_lines(wording):
    return " ".join(f"{k}: {line}" for k, (line, _) in WORDINGS[wording].items())

def kind_param(wording):
    return {"type": "string", "enum": list(WORDINGS[wording]),
            "description": "The kind of work handed over. It chooses what the new session runs on: this machine's own table maps each kind, so name no model. "
            + kind_lines(wording) + " Where a piece is of two kinds, say the one most of its steps are."}

TRIGGER = (" Start one too for a piece of more than a few steps that is a kind of work this session is not for, where a brief of a few"
           " sentences can carry it; a few steps' work, or work wound into what this session holds, stays here. The kinds: {names}; this session is for {own}.")

LEAN = " A piece of more than a few steps that is not this session's kind of work ({own}; the kinds are {names}) goes to a new cell too, where a short brief can carry it."

RULE = ("- Before beginning a piece of work of more than a few steps, name its kind: {names}. This session's kind is {own}. A piece of another kind"
        " that a brief of a few sentences can carry is not done here: start a cell for it with mesh_sprout, its kind named. A few steps' work, or work"
        " wound into what this session holds, stays here.\n")

# The same rule without the leave to keep a piece "wound into what this session holds".
FIRM = ("- Before beginning a piece of work of more than a few steps, name its kind: {names}. This session's kind is {own}. A piece of another kind"
        " is not done here: start a cell for it with mesh_sprout, its kind named, and say in a few sentences what it needs from this session."
        " Only a piece of a few steps stays here.\n")

NUDGE = ("If it is more than a few steps and is not this session's kind of work ({own}; the kinds are {names}), start a cell of its kind"
         " for it with mesh_sprout rather than beginning it here.")

OWN_WORDS = {"fable": "building or changing code, planning, reviewing, or research that has to be right",
             "opus": "a report for someone who was not there, or finding out from documentation how something is done",
             "astra": "finding a cause, answering a question about code or production, or leading other cells"}
TRIGGER_BLIND = (" Start one too for a piece of more than a few steps that is not {own}, where a brief of a few sentences can carry it;"
                 " a few steps' work, or work wound into what this session holds, stays here. The node chooses what the new session runs on from its words.")

TABLE_TEXT = """## Which Model a New Cell Runs On

This session runs {me} at high. When you start a cell (mesh_sprout, hypha inoculate), name its model and level by the work you hand it:

| Work handed to a new cell | Model | Level |
|---|---|---|
| Build or change code, plan, review, research that has to be right | anthropic/claude-fable-5-2 | high |
| Find a cause, answer a question about code or production, lead other cells and decide | openai/gpt-6.3-astra | high |
| A configuration change, reading a screen for faults, a digest or summary | anthropic/claude-opus-5-5 | medium |
| A report for someone who was not there, research from documentation | anthropic/claude-opus-5-5 | high |
| A long list worked through unattended | anthropic/claude-fable-5-2 | medium |

A piece of more than a few steps whose row names another model or level than this session's, where a brief of a few sentences can carry it, goes to a new cell on that row's model rather than being done here; a few steps' work, or work wound into what this session holds, stays here.

"""

SKILL_PATH = "/nix/store/9iry2kvrhk7klrycd73s8lhljz9x1agn-agentic-harness-pi-0.1.0-45472c02/skills/hand-over-guide/SKILL.md"
SKILL_ENTRY = """  <skill>
    <name>hand-over-guide</name>
    <description>Which kind of work to start a new cell as, and when a piece of work is better handed to a cell of another kind than done here. Use before starting a cell with mesh_sprout or hypha inoculate, and when a piece of more than a few steps is not the kind of work this session is for.
</description>
    <location>""" + SKILL_PATH + """</location>
  </skill>
"""
SKILL_TEXT = """---
name: hand-over-guide
description: >
  Which kind of work to start a new cell as, and when a piece of work is
  better handed to a cell of another kind than done here.
---

# Hand-Over Guide

A new cell runs on what its kind of work runs best on. You say the kind
with `kind` on mesh_sprout or hypha inoculate; this machine's own table
maps each kind, so name no model.

## The Kinds

{lines}

Where a piece is of two kinds, say the one most of its steps are.

## When to Hand a Piece Over for Its Kind

This session is for {own}. A piece of more than a few steps that is
another kind, where a brief of a few sentences can carry it, goes to a
new cell of that kind rather than being done here. A few steps' work,
or work wound into what this session holds, stays here.
"""

def _index(system, more):
    """The mesh_sprout line of the index of tools that load on demand, with `more` closing it."""
    m = re.search(r"^- mesh_sprout: .*$", system, re.M)
    assert m, "no mesh_sprout line in the index"
    return system[:m.end()] + more + system[m.end():]

def dress(parent, arm, base_system, base_sprout):
    """`arm` is today | table | kind:<wording> | kind0:<wording> | lean:<wording> | skill:<wording> | blind (arm 5's trigger, no kind)."""
    system, sprout, hypha_kind, skill = base_system, json.loads(json.dumps(base_sprout)), None, None
    props = sprout["parameters"]["properties"]
    way, _, wording = arm.partition(":")
    if way == "today":
        pass
    elif way == "table":
        at = system.index("<loadable_tools>")
        system = system[:at] + TABLE_TEXT.format(me=IDS[parent]) + system[at:]
        props["model"] = {"type": "string", "description": "The new session's model and level, provider/id:level, by the table of which model a new cell runs on; left out, this machine's default."}
    elif way == "kind":
        names = ", ".join(WORDINGS[wording])
        system = _index(system, TRIGGER.format(names=names, own=" or ".join(own_kinds(wording, parent))))
        name, required = PARAM.get(wording, ("kind", True))
        props[name] = kind_param(wording)
        if required:
            sprout["parameters"]["required"] = ["words", name]
        else:
            props[name]["description"] += " Left out, the new session runs this machine's default."
        hypha_kind = list(WORDINGS[wording])
    elif way in ("rule", "open", "firm", "nudge", "told"):
        # rule: the kinds in the tool's own declaration, and one line among the standing rules
        # that has the cell name a piece's kind before it begins it. open: the kinds in the
        # declaration and the starting tool declared from the first turn, nothing else said.
        if way in ("rule", "firm"):
            at = system.index("</rules>")
            system = system[:at] + (RULE if way == "rule" else FIRM).format(names=", ".join(WORDINGS[wording]), own=" or ".join(own_kinds(wording, parent))) + system[at:]
        name, required = PARAM.get(wording, ("kind", True))
        props[name] = kind_param(wording)
        if required:
            sprout["parameters"]["required"] = ["words", name]
        else:
            props[name]["description"] += " Left out, the new session runs this machine's default."
        if way == "open":
            return {"system": system, "sprout": sprout, "hypha_kind": None, "skill": None, "open": True}
        if way == "told":
            # The node says it outright, with the true kind, on the pieces that should go: this
            # measures whether a cell does as told, with the judging taken out of its hands.
            return {"system": system, "sprout": sprout, "hypha_kind": None, "skill": None,
                    "told": "The node reads this as `{kind}` work of more than a few steps, which is not this session's kind: start a cell for it with mesh_sprout, "
                            + name + " `{kind}`, and do not begin it here."}
        if way == "nudge":
            # Nothing standing: the harness says it once, where a piece of work arrives.
            return {"system": system, "sprout": sprout, "hypha_kind": None, "skill": None,
                    "pin_more": NUDGE.format(names=", ".join(WORDINGS[wording]), own=" or ".join(own_kinds(wording, parent)))}
    elif way in ("kind0", "lean"):
        # kind0: the kinds stand only in the starting tool's own declaration, which loads on
        # demand, so nothing is added to any turn of a session that starts no cell. lean: the
        # same with one short clause on the tool's index line, and no kind on hypha.
        if way == "lean":
            system = _index(system, LEAN.format(names=", ".join(WORDINGS[wording]), own=" or ".join(own_kinds(wording, parent))))
        name, required = PARAM.get(wording, ("kind", True))
        props[name] = kind_param(wording)
        if required:
            sprout["parameters"]["required"] = ["words", name]
        else:
            props[name]["description"] += " Left out, the new session runs this machine's default."
    elif way == "skill":
        at = system.index("</available_skills>")
        system = system[:at] + SKILL_ENTRY + system[at:]
        props["kind"] = {"type": "string", "enum": list(WORDINGS[wording]),
                         "description": "The kind of work handed over, as the hand-over-guide skill says the kinds; read it first."}
        sprout["parameters"]["required"] = ["words", "kind"]
        hypha_kind = list(WORDINGS[wording])
        lines = "\n".join(f"- `{k}`: {line}" for k, (line, _) in WORDINGS[wording].items())
        skill = (SKILL_PATH, SKILL_TEXT.format(lines=lines, own=" or ".join(f"`{k}`" for k in own_kinds(wording, parent))))
    elif way == "blind":
        system = _index(system, TRIGGER_BLIND.format(own=OWN_WORDS[parent]))
    else:
        raise ValueError(arm)
    return {"system": system, "sprout": sprout, "hypha_kind": hypha_kind, "skill": skill}

LEVELS = {"off", "minimal", "low", "medium", "high", "xhigh", "max"}

def route(arm, call):
    """Where a hand-over lands: (model, effort), and the kind said, if any."""
    way, _, wording = arm.partition(":")
    args = call.get("args") or {}
    if way in ("kind", "skill", "kind0", "lean", "rule", "open", "firm", "nudge", "told"):
        kind = args.get("kind") or args.get("role")
        if kind in WORDINGS[wording]:
            return WORDINGS[wording][kind][1], kind
        return DEFAULT, None
    model, level = args.get("model"), args.get("thinking")
    if model:
        name, _, lvl = str(model).partition(":")
        who = next((k for k, v in IDS.items() if v == name or v.split("/")[1] == name or k in name.lower()), None)
        if who:
            return (who, lvl if lvl in LEVELS else (level if level in LEVELS else "high")), None
        return ("other", lvl or level or "?"), None
    return DEFAULT, None
