#!/usr/bin/env python3
"""What counts as an act in a session's passes, and what the session is for.

<data>/about.json says both, for the judges and the counting:

  {"act": "mesh" | "wide", "name": "<what the cell is for, in a line>", "title": "<the passes, for a table's heading>",
   "week": <passes a week, for the dollars>}

`mesh` is the nine-minute watch's act, as 7681IF and WZ6MKH counted it: an answer acts
when it sends a message over the mesh, itself or from inside a script. `wide` is for a
session whose acts are not all messages (a review posted, a file changed, a job started
that does work): an answer acts when it sends a message over the mesh, or when Haiku
labels it work or reach and it calls a tool (03JP96's own act, in its replay of the week).
"""
import json
import os

ACTS = ("WORK", "REACH")


def about(data):
    return json.load(open(os.path.join(data, "about.json")))


def sends(blocks):
    """Whether an answer sends a message over the mesh, itself or from inside a script."""
    return any(b["type"] == "tool_use" and (b.get("name") == "mesh_send" or "mesh_send" in json.dumps(b.get("input")))
               for b in blocks)


def load(data):
    labels = {}
    for line in open(os.path.join(data, "labels.jsonl")):
        d = json.loads(line)
        # An answer that calls no tool can only say something: the reader sometimes takes its
        # report of an earlier act for the act.
        said_only = not d.get("calls") and d["class"] in ACTS
        labels[(d["id"], d["arm"])] = "SAY" if said_only else d["class"]
    return labels


def acting(data):
    """A function (turn id, arm or "real", the answer's blocks) -> whether the answer acts."""
    if about(data)["act"] == "mesh":
        return lambda tid, arm, blocks: sends(blocks)
    labels = load(data)

    def wide(tid, arm, blocks):
        return sends(blocks) or (labels.get((tid, arm)) in ACTS and any(b["type"] == "tool_use" for b in blocks))

    return wide
