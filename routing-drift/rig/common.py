"""Shared paths, the week's labels folded to the eight kinds and the table's rows."""
import json
import os
import sqlite3

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MONEY = "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-03JP96"
SWITCH = "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D"

# The week's fourteen labels (the money helper's classify.py) as the starting tool's eight kinds.
KIND_OF = {"BUILD": "build", "REVIEW": "build", "PLAN": "build", "EXPERIMENT": "study",
           "CAUSE": "find", "CODEQ": "find", "PRODQ": "find", "LEAD": "lead",
           "CONFIG": "chore", "SCREEN": "chore", "TALK": "chore", "REPORT": "report",
           "LIST": "list", "WATCH": "watch"}
# Each kind's row of the machine's table (lib/roles/kinds.ts in #14636).
ROW_OF = {"build": "build", "study": "build", "find": "find", "lead": "lead", "chore": "config",
          "report": "report", "list": "list", "watch": "watch"}
KINDS = list(ROW_OF)
# Rows that run on something weaker than the build row: find (Astra, else Opus), lead, report
# (Opus high), config (Opus medium), list (Fable medium). Watch is the machine's default.
WEAK = {"find", "lead", "config", "report", "list"}
BUILDLIKE = {"BUILD", "REVIEW", "PLAN", "EXPERIMENT"}


def db():
    return sqlite3.connect(f"file:{MONEY}/db/week.db?mode=ro", uri=True)


def paths():
    return json.load(open(f"{MONEY}/db/paths.json"))


def index():
    return json.load(open(f"{MONEY}/db/session-index.json"))
