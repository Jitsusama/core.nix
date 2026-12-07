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
rooms' owner, in fields its own program can read. It reads records and
asks no session anything. A read that fails three runs running is said
to the signal's keeper, once, so its silence isn't read as all being
well.

    fan-out-signal.py --show     says what it would send now, sends nothing
    fan-out-signal.py            one read: keeps its state, sends what is due
"""

import argparse
import json
import os
import subprocess
import sys
import time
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
    print(
        f"fan-out signal: {len(rooms)} rooms read, {len(led(cells, LEAD))} sessions under {LEAD},"
        f" {len(state['machines'])} rooms over or with no room, {len(due)} lines due",
        file=sys.stderr,
    )
    for to, text in due:
        if a.show:
            print(f"to {to}: {text}")
        else:
            send(a.mycelium, to, text, "fyi")
    if not a.show:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(state))
    return 0


if __name__ == "__main__":
    sys.exit(main())
