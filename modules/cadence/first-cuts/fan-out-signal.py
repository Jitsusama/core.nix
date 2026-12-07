#!/usr/bin/env python3
"""Tells a lead when a machine slows the sessions it leads.

A first cut, run each ten minutes on the machine whose node sees every
room. It joins two reads the node already answers, how each machine
carries its work (`mycelium balance -o json`) and where each session is
(`mycelium cells --all --json`), and speaks only when a machine holding
working sessions under one lead reads over, or with no room, for two
reads running. Each such spell is said once: to the session that leads
each working session there, to the lead of them all only where the
machine costs three of its working sessions or more, and once to the
rooms' owner, in fields its own program can read.

Two more records are read the same way, each said once. A seat asked
for and not seated ten minutes on, from the record the rooms' owner's
queue keeps, is said to the lead that asked, and to the lead of them
all where three wait at once. A question a session under the lead put
to a session outside it, unanswered ten minutes on (`mycelium
unanswered -o json`), is said to that session's lead, and to the lead of
them all where three wait on the same one.

It reads records and asks no session anything. A read that fails three runs running is said
to the signal's keeper, once, so its silence isn't read as all being
well.

    fan-out-signal.py --show     says what it would send now, sends nothing
    fan-out-signal.py            one read: keeps its state, sends what is due
"""

import argparse
import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path

REALM = "work"
LEAD = "IKQ63G"
KEEPER = "CGFUHT"
ROOMS_KEEPER = "PUR3W9"
# Machines no room: the main machine is kept lively and reads over for
# hours by design, and the laptop holds none of the lead's sessions.
NOT_ROOMS = ("optimus", "equilibrius")
READS_RUNNING = 2
COSTS_THE_LEAD_AT = 3
FAILED_RUNNING = 3
# Facts older than this many seconds place nothing: neither over nor not.
TOO_OLD = 600
# A seat asked for, or an answer waited on, this many seconds costs its
# asker: one look of this signal.
WAITED = 600
SEATS = Path.home() / ".cache/pi/agentic-harness.pi/quest-workspace/QEST-20261201-PUR3W9/queues/seats-status.json"


def read(mycelium: str, *words: str) -> str:
    done = subprocess.run(
        [mycelium, "--realm", REALM, *words],
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    if done.returncode != 0:
        raise RuntimeError(f"`mycelium {' '.join(words)}` gave rc {done.returncode}: {done.stderr.strip()[:300]}")
    return done.stdout


def machines(text: str) -> dict:
    """Each machine's line of the balance, by its name."""
    line = next(l for l in text.splitlines() if l.strip())
    return {m["machine"]: m for m in json.loads(line)["machines"]}


def sessions(text: str) -> list:
    return [c for c in map(json.loads, filter(str.strip, text.splitlines())) if c.get("type") == "session"]


def led(cells: list, lead: str) -> dict:
    """Each session under `lead`, by its name, with the session that leads
    it: the lead of an orchestration it is in and doesn't lead itself,
    the nearest to it where it is in several; else the one before it on
    its quest's path, where that path passes through the lead; else the
    session that started it, where that one is under the lead."""
    by_name = {c["name"]: c for c in cells}
    under = {lead.lower()}
    grew = True
    while grew:
        grew = False
        for c in cells:
            inside = any(n.removeprefix("orchestration.") in under for n in c.get("networks", []) if n.startswith("orchestration."))
            for own in c.get("leads", []):
                name = own.removeprefix("orchestration.")
                if inside and name not in under:
                    under.add(name)
                    grew = True
    out = {}
    for c in cells:
        if c["name"] == lead:
            continue
        own = {n.removeprefix("orchestration.") for n in c.get("leads", [])}
        nets = [n.removeprefix("orchestration.") for n in c.get("networks", []) if n.startswith("orchestration.")]
        above = [n for n in nets if n in under and n not in own]
        hub = None
        if above:
            nearest = [n for n in above if n != lead.lower()] or above
            hub = nearest[0].upper()
        else:
            for n in c.get("networks", []):
                path = n.split(".")
                if path[0] == "quest" and lead.lower() in path[1:-1] and path[-1] == c["name"].lower():
                    hub = path[-2].upper()
        if hub is None:
            continue
        # A lead that runs no session hears nothing: the lead of all does.
        out[c["name"]] = hub if hub in by_name else lead
    grew = True
    while grew:
        grew = False
        for c in cells:
            starter = c.get("started_by")
            if c["name"] == lead or c["name"] in out or not (starter == lead or starter in out):
                continue
            out[c["name"]] = starter if starter in by_name else out.get(starter, lead)
            grew = True
    return out


def over(m: dict) -> bool | None:
    """Whether the machine is over or has no room; None where its facts
    place nothing, being too old or the machine not ready."""
    if not m.get("ready") or m.get("age", 0) > TOO_OLD:
        return None
    return bool(m.get("over")) or not m.get("room", True)


def percent(x) -> str:
    return "?" if x is None else f"{round(100 * x)}%"


def lines(balance: dict, cells: list, state: dict, now: float, show: bool) -> list:
    """What is due this read, as (to, text), and `state` moved on."""
    leads = led(cells, LEAD)
    spells = state.setdefault("machines", {})
    due = []
    for name, m in sorted(balance.items()):
        if name in NOT_ROOMS:
            continue
        is_over = over(m)
        if is_over is None:
            continue
        if not is_over:
            spells.pop(name, None)
            continue
        spell = spells.setdefault(name, {"reads": 0, "since": now, "said": False})
        spell["reads"] += 1
        there = [c for c in cells if c.get("machine") == name and c["name"] in leads]
        working = [c for c in there if c.get("standing") == "moving"]
        if not working or spell["said"]:
            continue
        if spell["reads"] < READS_RUNNING and not show:
            continue
        spell["said"] = True
        minutes = round((now - spell["since"]) / 60)
        past = ", ".join(m.get("past") or []) or "nothing named"
        short = f"…{name[-6:]}" if len(name) > 6 else name
        reads_as = "over" if m.get("over") else "no room"
        what = (
            f"{name} ({short}) has read {reads_as} for {spell['reads']} reads running"
            f" ({minutes} min): load {percent(m.get('load'))} (memory {percent(m.get('memory'))},"
            f" processors {percent(m.get('processor'))}, stall {percent(m.get('stall'))}; past: {past}),"
            f" with {m.get('busy', '?')} busy and {m.get('idle', '?')} idle sessions"
        )
        cure = (
            f"Cheapest cure: seat nothing more on {short} until it reads room again;"
            " the rooms' owner is told by this same signal."
        )
        by_hub = {}
        for c in working:
            by_hub.setdefault(leads[c["name"]], []).append(c["name"])
        for hub, names in sorted(by_hub.items()):
            if hub == LEAD and len(working) >= COSTS_THE_LEAD_AT:
                continue
            due.append(
                (
                    hub,
                    f"Cadence signal: {what}. {len(names)} of the sessions you lead work there"
                    f" ({', '.join(sorted(names))}). {cure} Said once for this spell.",
                )
            )
        hubs = ", ".join(f"{hub} {len(names)}" for hub, names in sorted(by_hub.items()))
        # One line a spell for the room, whoever leads the sessions there.
        due.append(
            (
                ROOMS_KEEPER,
                f"Cadence signal for the rooms' owner: room={name} reads={reads_as.replace(' ', '-')}"
                f" running={spell['reads']} minutes={minutes} load={percent(m.get('load'))}"
                f" memory={percent(m.get('memory'))} processors={percent(m.get('processor'))}"
                f" stall={percent(m.get('stall'))} past={past.replace(', ', '+').replace(' ', '-')}"
                f" busy={m.get('busy', '?')} idle={m.get('idle', '?')} working-under-{LEAD}={len(working)}"
                f" seated-under-{LEAD}={len(there)} by-lead={hubs.replace(', ', '+').replace(' ', ':')}."
                f" Its leads are told to seat nothing more there until it reads room again. Said once for this spell.",
            )
        )
        if len(working) >= COSTS_THE_LEAD_AT:
            due.append(
                (
                    LEAD,
                    f"Cadence signal: {what}. {len(working)} working sessions under you sit there"
                    f" of {len(there)} seated (by lead: {hubs}). {cure} Said once for this spell.",
                )
            )
    # A machine gone from the balance ends its spell with it.
    for name in [n for n in spells if n not in balance]:
        del spells[name]
    return due


def seconds(at) -> float | None:
    """A record's time in seconds since the epoch, written as a number
    or as an ISO time; None where it is neither."""
    if isinstance(at, (int, float)) and not isinstance(at, bool):
        return float(at)
    if isinstance(at, str):
        try:
            return datetime.fromisoformat(at.replace("Z", "+00:00")).timestamp()
        except ValueError:
            return None
    return None


def seats(record: dict, cells: list, state: dict, now: float) -> list:
    """The seats asked for and not seated `WAITED` on, each said once to
    the lead that asked, the lot once to the rooms' owner, and to the
    lead of them all while three or more wait at once."""
    live = {c["name"] for c in cells}
    said = state.setdefault("asks", {})
    # Each ask with when it was asked, in seconds; one whose time can't
    # be read is passed over, as its age can't be said.
    asks = [{**a, "asked_at": seconds(a.get("asked_at"))} for a in record.get("asks", [])]
    waiting = [
        a
        for a in asks
        if a["asked_at"] is not None
        and a.get("state") != "seated"
        and not a.get("seated_at")
        and now - a["asked_at"] >= WAITED
    ]
    for key in [k for k in said if k not in {f"{a['id']}:{a.get('state')}" for a in waiting}]:
        del said[key]
    fresh = [a for a in waiting if f"{a['id']}:{a.get('state')}" not in said]
    for a in fresh:
        said[f"{a['id']}:{a.get('state')}"] = now

    def one(a: dict) -> str:
        where = f" for {a['room'][-6:]}" if a.get("room") else ""
        return f"{a['id']} {a.get('state', 'in no state said')}{where} {round((now - a['asked_at']) / 60)} min"

    due = []
    by_hub = {}
    for a in fresh:
        by_hub.setdefault(a.get("by") or LEAD, []).append(a)
    for hub, asks in sorted(by_hub.items()):
        due.append(
            (
                hub if hub in live else LEAD,
                f"Cadence signal: {len(asks)} of the seats you asked for aren't seated ten minutes on:"
                f" {'; '.join(one(a) for a in asks)}. Cheapest cure: one that waits on a room is the rooms'"
                f" owner's, told by this same signal; one that failed is asked again once {ROOMS_KEEPER}'s"
                " record says why. Said once for each.",
            )
        )
    if fresh:
        states = {}
        for a in waiting:
            states[a.get("state", "unsaid")] = states.get(a.get("state", "unsaid"), 0) + 1
        oldest = max(round((now - a["asked_at"]) / 60) for a in waiting)
        due.append(
            (
                ROOMS_KEEPER,
                f"Cadence signal for the rooms' owner: seat-asks-waiting={len(waiting)} oldest-minutes={oldest}"
                f" by-state={'+'.join(f'{s}:{n}' for s, n in sorted(states.items()))}"
                f" new-this-read={'+'.join(a['id'] for a in fresh)}. Each asker is told its own, once.",
            )
        )
    many = len(waiting) >= COSTS_THE_LEAD_AT
    if many and not state.get("many_asks"):
        due.append(
            (
                LEAD,
                f"Cadence signal: {len(waiting)} seats asked for under you aren't seated ten minutes on:"
                f" {'; '.join(one(a) for a in waiting)}. Cheapest cure: the rooms' owner raises rooms ahead of"
                " them, and is told by this same signal. Said once while three or more wait.",
            )
        )
    state["many_asks"] = many
    return due


# Words by which a question closes itself: its asker says what silence
# means, so it stands waiting on nothing. The lead's own example, of
# twelve end lines said as waits at 05:47Z: "No answer means no".
CLOSES_ITSELF = re.compile(
    r"no (answer|reply|word) (back )?(means|is needed|needed|is wanted|wanted|is owed|owed)"
    r"|needs? no (answer|reply)"
    r"|silence (means|is|reads)"
    r"|unanswered (means|reads)"
    r"|answer only (if|where|when)",
    re.IGNORECASE,
)


def waits(unanswered: list, cells: list, state: dict, now: float) -> list:
    """The questions a session under the lead put to a session outside
    it, unanswered `WAITED` on, each said once to the asker's lead, and
    to the lead of them all while three or more wait on the same one. A
    question put to more than two is a call to many, which its asker
    doesn't stand waiting on, and the record doesn't say which of them
    it still waits for. One that says what silence means waits on
    nothing, and an asker working on something else meanwhile isn't
    stopped by it, so neither is counted."""
    leads = led(cells, LEAD)
    inside = set(leads) | {LEAD}
    working = {c["name"] for c in cells if c.get("standing") == "moving"}
    said = state.setdefault("questions", {})
    open_now = {}
    for q in unanswered:
        if q.get("kind") != "unanswered" or q.get("intent") != "question" or q.get("from") not in leads:
            continue
        if q["from"] in working or CLOSES_ITSELF.search(" ".join(q.get("text", "").split())):
            continue
        asked = [g[1:] for g in q.get("groups", []) if g.startswith("@")]
        outside = sorted(who for who in asked if who not in inside)
        age = now - q.get("heard", now * 1000) / 1000
        if outside and len(asked) <= 2 and age >= WAITED:
            open_now[q["id"]] = (q, outside, round(age / 60))
    for key in [k for k in said if k not in open_now]:
        del said[key]
    due = []
    # One entry for each session that waits, however many questions it
    # has open: its oldest, whom they wait on between them, and how many.
    fresh = {}
    for key, (q, outside, minutes) in sorted(open_now.items()):
        if key in said:
            continue
        said[key] = now
        fresh.setdefault(q["from"], []).append((minutes, outside, q))
    by_hub = {}
    for asker, theirs in sorted(fresh.items()):
        minutes, _, oldest = max(theirs, key=lambda one: one[0])
        on_whom = sorted({who for _, outside, _ in theirs for who in outside})
        opens = " ".join(oldest.get("text", "").split())[:90]
        count = f"{len(theirs)} questions, the oldest " if len(theirs) > 1 else ""
        by_hub.setdefault(leads[asker], []).append(
            f"{asker} has waited {minutes} min on {', '.join(on_whom)} ({count}\"{opens}…\")"
        )
    for hub, each in sorted(by_hub.items()):
        due.append(
            (
                hub,
                f"Cadence signal: {len(each)} of the sessions you lead wait on an answer from outside your"
                f" orchestration: {'; '.join(each)}. Cheapest cure: say whether each can go on without it, or ask"
                " the one waited on's own lead. Said once for each question.",
            )
        )
    on = {}
    for q, outside, minutes in open_now.values():
        for who in outside:
            on.setdefault(who, []).append((q["from"], minutes))
    crowd = state.setdefault("waited_on", {})
    for who in [w for w in crowd if len({f for f, _ in on.get(w, [])}) < COSTS_THE_LEAD_AT]:
        del crowd[who]
    for who, asked in sorted(on.items()):
        askers = sorted({f for f, _ in asked})
        if len(askers) >= COSTS_THE_LEAD_AT and who not in crowd:
            crowd[who] = now
            due.append(
                (
                    LEAD,
                    f"Cadence signal: {len(askers)} sessions under you wait on an answer from {who}, which is"
                    f" outside your orchestration ({', '.join(askers)}; the longest {max(m for _, m in asked)} min)."
                    " Cheapest cure: one ask from you to it or its lead for them all. Said once while three or"
                    " more wait on it.",
                )
            )
    return due


def send(mycelium: str, to: str, text: str, intent: str) -> None:
    done = subprocess.run(
        [mycelium, "--realm", REALM, "send", "--from", KEEPER, "--intent", intent, "--text", "-", f"peer.{to.lower()}"],
        input=text,
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    if done.returncode != 0:
        raise RuntimeError(f"sending to {to} gave rc {done.returncode}: {done.stderr.strip()[:300]}")


def main() -> int:
    args = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args.add_argument("--show", action="store_true", help="say what it would send now; send nothing, keep no state")
    args.add_argument("--mycelium", default="mycelium")
    args.add_argument("--state", type=Path, default=None)
    args.add_argument("--balance-file", type=Path, help="read the balance from a file, for a test")
    args.add_argument("--cells-file", type=Path, help="read the cells from a file, for a test")
    args.add_argument("--unanswered-file", type=Path, help="read the unanswered from a file, for a test")
    args.add_argument("--seats-file", type=Path, default=SEATS, help="the record of the seats asked for")
    args.add_argument("--now", type=float, default=None)
    a = args.parse_args()
    home = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state")
    path = a.state or home / "cadence" / "fan-out-signal.json"
    try:
        state = json.loads(path.read_text())
    except FileNotFoundError:
        state = {}
    now = a.now if a.now is not None else time.time()
    try:
        balance = machines(a.balance_file.read_text() if a.balance_file else read(a.mycelium, "balance", "-o", "json"))
        cells = sessions(a.cells_file.read_text() if a.cells_file else read(a.mycelium, "cells", "--all", "--json"))
    except Exception as why:  # noqa: BLE001 - whatever stopped the read is said, not guessed at
        print(f"fan-out signal: this read failed: {why}", file=sys.stderr)
        if a.show:
            return 1
        state["failed"] = state.get("failed", 0) + 1
        if state["failed"] == FAILED_RUNNING:
            send(
                a.mycelium,
                KEEPER,
                f"The fan-out signal's read has failed {FAILED_RUNNING} runs running, so it says nothing of any"
                f" room until it reads again. The last: {why}",
                "question",
            )
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(state))
        return 1
    state["failed"] = 0
    due = lines(balance, cells, state, now, a.show)
    rooms = [n for n in balance if n not in NOT_ROOMS]
    # Each of the two further records is read apart: one unread says so
    # and leaves the rest of the read standing.
    more = []
    try:
        record = json.loads(a.seats_file.read_text())
        written = seconds(record.get("at")) or 0
        if now - written > TOO_OLD:
            more.append(f"the seats' record is {round((now - written) / 60)} min old, so unread")
        else:
            due += seats(record, cells, state, now)
            more.append(f"{len(record.get('asks', []))} seat asks read")
    except FileNotFoundError:
        more.append("no seats' record yet")
    except Exception as why:  # noqa: BLE001 - said, and the read goes on
        more.append(f"the seats' record went unread: {why}")
    try:
        text = a.unanswered_file.read_text() if a.unanswered_file else read(a.mycelium, "unanswered", "-o", "json")
        questions = [json.loads(line) for line in text.splitlines() if line.strip()]
        due += waits(questions, cells, state, now)
        more.append(f"{len(questions)} unanswered read")
    except Exception as why:  # noqa: BLE001 - said, and the read goes on
        more.append(f"the unanswered went unread: {why}")
    print(
        f"fan-out signal: {len(rooms)} rooms read, {len(led(cells, LEAD))} sessions under {LEAD},"
        f" {len(state['machines'])} rooms over or with no room, {'; '.join(more)}; {len(due)} lines due",
        file=sys.stderr,
    )
    for to, text in due:
        if a.show:
            print(f"to {to}: {text}")
            continue
        try:
            send(a.mycelium, to, text, "fyi")
        except Exception as why:  # noqa: BLE001 - one line unsent stops no other
            print(f"fan-out signal: a line to {to} went unsent: {why}", file=sys.stderr)
    if not a.show:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(state))
    return 0


if __name__ == "__main__":
    sys.exit(main())
