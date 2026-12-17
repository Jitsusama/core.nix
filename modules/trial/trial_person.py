"""The person as a reader: a small blind set for them to pick from, and who agrees with them.

A panel of models is trusted only as far as it agrees with the reader it stands in for. So a
trial lays a few pairs of its pieces out blind, under letters, for the person to pick the
one they would rather have been sent; their picks are kept, and the report says how often
each model reader, in every order it read, chose as they did, beside what clears a coin.

Half the pairs are drawn evenly from every pair that stands, and the rest from the pairs the
model readers split on, where a person's word tells most. Only the evenly drawn half says
how often a reader agrees overall, so it is tabled apart. Which arm stands under which letter
is kept in the trial's records and nowhere in what is laid out. A pick is counted only while
both pieces it chose between are the ones that stand, of arms still read side by side: a
piece made again is another piece. Picks are of one set, named by when it was drawn, and
count for no other.
"""

from __future__ import annotations

import itertools
import json
import math
import statistics
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING

import trial_makes as makes
import trial_panel as panel
import trial_records as records
import trial_run as run
import trial_says as says
from trial_report import SHARE, Column, Drawn, Narrowed

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path

    from trial_folder import Measure, Trial

# How many pairs a set holds unless the line says: about what a person reads in one sitting.
PAIRS = 24
SIDES = ("A", "B")
# What a pick may be: a side, or no choice between them.
NEITHER = "="
EVEN = 0.5
# A reader agrees more often than a coin where so many agreements had this chance or less.
CLEARS = 0.05

Candidate = tuple[str, str, int, str, str]


@dataclass(frozen=True)
class Within:
    """What a set is drawn from: one group, one rung and some arms, each every one if unsaid."""

    group: str = ""
    rung: str = ""
    arms: tuple[str, ...] = ()


@dataclass(frozen=True)
class Pair:
    """One pair of the set: an item's two pieces, which arm is under which letter, how drawn."""

    number: int
    item: str
    group: str
    repeat: int
    sides: dict[str, str]
    drawn: str
    sha: dict[str, str]


def _folder(trial: Trial, measure: Measure) -> Path:
    """Give where a measure's set and the person's picks from it are kept."""
    return trial.records / "person" / measure.name


def measure_of(trial: Trial, said: str) -> Measure:
    """Give the panel the person reads for: the one named, or the primary, or the only one."""
    panels = [one for one in trial.measures.values() if one.kind == "panel"]
    named = said or (trial.primary if trial.measures[trial.primary].kind == "panel" else "")
    found = next((one for one in panels if one.name == named), None)
    if found is None and not said and len(panels) == 1:
        found = panels[0]
    if found is None:
        says.fail(
            says.NOT_FOUND,
            f"the trial has no panel called {said}" if said else "the trial names no one panel",
            f"its panels are {', '.join(one.name for one in panels) or 'none'}",
            "name one with --measure",
        )
    return found


def _cells(trial: Trial, measure: Measure) -> dict[str, panel.Cell]:
    """Give each group's readings that stand, of every item."""
    sound = frozenset(run.stands(run.steps(trial), trial.records))
    return {
        group: panel.gather(trial, measure, (_read(trial, measure, group), group), sound)
        for group in trial.groups()
    }


def _read(trial: Trial, measure: Measure, group: str) -> list[str]:
    """Give the items a panel reads a group on."""
    return [
        item
        for item in trial.items
        if trial.covers(measure, item, group) and trial.read_on(group, item)
    ]


def _candidates(trial: Trial, measure: Measure, of: Within) -> list[Candidate]:
    """Give every pair of pieces that could be shown: two arms' pieces of one item, both made.

    Only of the items and groups the panel reads, and within what the set is drawn from.
    Two pieces that stand side by side in several groups are one pair, of the first group
    taken that reads them: shown twice, one judgment would count twice.
    """
    found = []
    seen = set()
    for group in trial.groups():
        if of.group not in {"", group}:
            continue
        for item in _read(trial, measure, group):
            if of.rung not in {"", trial.items[item].rung}:
                continue
            for repeat in range(1, trial.repeats + 1):
                made = [
                    arm
                    for arm in trial.candidates(group, item)
                    if (not of.arms or arm in of.arms)
                    and makes.read_text(trial, measure, makes.Of(item, arm, repeat))
                ]
                for pair in itertools.combinations(made, 2):
                    if (item, repeat, frozenset(pair)) not in seen:
                        seen.add((item, repeat, frozenset(pair)))
                        found.append((item, group, repeat, *pair))
    return found


def _split(cells: dict[str, panel.Cell], every: list[Candidate]) -> set[Candidate]:
    """Give the pairs the model readers didn't agree on: sides taken both ways, or a flip."""
    split = set()
    said: dict[tuple[str, str, str], dict[tuple[str, int, str], float]] = {}
    for item, group, repeat, one, other in every:
        if (group, one, other) not in said:
            said[(group, one, other)] = panel.verdicts(cells[group], one, other)
        own = {
            verdict
            for (of, again, _), verdict in said[(group, one, other)].items()
            if (of, again) == (item, repeat)
        }
        if len(own) > 1 or EVEN in own:
            split.add((item, group, repeat, one, other))
    return split


def _sha(trial: Trial, measure: Measure, of: makes.Of) -> str:
    """Give the mark of what is shown of a piece, by which one made again is told from this."""
    return records.sha(makes.read_text(trial, measure, of) or "")


def _within(of: Within) -> dict[str, object]:
    """Give what a set is drawn from as its record keeps it, the arms in one order."""
    return {"group": of.group, "rung": of.rung, "arms": sorted(of.arms)}


def draw(trial: Trial, measure: Measure, count: int, of: Within) -> dict[str, object]:
    """Draw a blind set and keep it: half evenly from every pair, the rest from the split ones.

    The order is a hash of the trial's seed and each pair, so the same trial draws the same
    set, and a set once drawn is the one kept: picks made from it stay picks of it.
    """
    path = _folder(trial, measure) / "set.json"
    kept = records.read(path)
    if kept is not None:
        if any(_texts(trial, measure, pair) for pair in _pairs(kept)):
            was = records.table_in(kept, "drawn_from")
            arms = sorted(str(arm) for arm in records.list_in(was, "arms"))
            if of != Within() and _within(of) != {**was, "arms": arms}:
                # Laid again in silence, the set would pass for one of what is now named.
                says.fail(
                    says.FAILED,
                    f"the set drawn at {kept['drawn_at']} was drawn from something else",
                    "picks are of one set, so a set once drawn is the one laid",
                    f"name nothing to lay it again, or move {path} and its picks aside",
                )
            named = [f"{name} {was[name]}" for name in ("group", "rung") if was.get(name)]
            named += [f"arms {', '.join(arms)}"] if arms else []
            says.note(
                f"the set drawn at {kept['drawn_at']} is laid again, drawn from "
                + (", ".join(named) or "every pair there was")
            )
            return kept
        # No pair of it stands any more: it is kept under its time with the picks made from
        # it, which the next pick would write over, and another is drawn.
        # The picks go first: stopped between the two, the set is still theirs.
        stamp = records.stamp()
        picks = path.with_name("picks.json")
        if picks.is_file():
            picks.rename(path.with_name(f"picks.{stamp}.json"))
        path.rename(path.with_name(f"set.{stamp}.json"))
    every = _candidates(trial, measure, of)
    if not every:
        says.fail(
            says.NOT_FOUND,
            "no pair of pieces stands to be shown",
            "a pair is two arms' pieces of one item, of a group the panel reads on it",
            f"trial run {trial.folder}",
        )
    seed = f"{trial.seed}|person|{measure.name}"
    order = sorted(every, key=lambda one: records.sha(f"{seed}|{one}"))
    split = _split(_cells(trial, measure), every)
    count = min(count, len(order))
    # The even draw is a prefix of the order; where too few split pairs lie past it, it grows.
    even = (count + 1) // 2
    while True:
        chosen = [one for one in order[even:] if one in split][: count - even]
        if even + len(chosen) >= count:
            break
        even += 1
    drawn = [(one, "evenly") for one in order[:even]] + [(one, "split") for one in chosen]
    drawn.sort(key=lambda one: records.sha(f"{seed}|shown|{one[0]}"))
    pairs = []
    for number, ((item, group, repeat, one, other), how) in enumerate(drawn, start=1):
        first = int(records.sha(f"{seed}|side|{item}|{repeat}|{one}|{other}"), 16) % 2 == 0
        sides = dict(zip(SIDES, (one, other) if first else (other, one), strict=True))
        pairs.append(
            {
                "number": number,
                "item": item,
                "group": group,
                "repeat": repeat,
                "sides": sides,
                "drawn": how,
                "sha": {
                    side: _sha(trial, measure, makes.Of(item, arm, repeat))
                    for side, arm in sides.items()
                },
            }
        )
    held: dict[str, object] = {
        "schema": "trial.person-set/1",
        "measure": measure.name,
        "drawn_at": records.now(),
        # What it was narrowed to, each empty where it was drawn from all there is.
        "drawn_from": _within(of),
        "could_be_shown": len(order),
        "drawn_evenly": even,
        "pairs": pairs,
    }
    records.write(path, held)
    return held


def _pairs(held: dict[str, object]) -> list[Pair]:
    """Read a kept set's pairs."""
    pairs = []
    for one in records.list_in(held, "pairs"):
        if not isinstance(one, dict):
            continue
        pairs.append(
            Pair(
                number=int(records.number_in(one, "number") or 0),
                item=records.text_in(one, "item"),
                group=records.text_in(one, "group"),
                repeat=int(records.number_in(one, "repeat") or 1),
                sides={side: str(arm) for side, arm in records.table_in(one, "sides").items()},
                drawn=records.text_in(one, "drawn"),
                sha={side: str(mark) for side, mark in records.table_in(one, "sha").items()},
            )
        )
    return pairs


def _texts(trial: Trial, measure: Measure, pair: Pair) -> dict[str, str] | None:
    """Give a pair's two pieces by letter, or nothing where it is no longer the pair drawn.

    It isn't where a piece was made again, or where the item, the group or an arm of it is
    no longer declared to be read side by side: the records of what was dropped still lie
    there, and would be read by names the trial no longer knows.
    """
    declared = pair.item in trial.items and pair.group in trial.groups()
    if not declared or not set(pair.sides.values()) <= set(trial.candidates(pair.group, pair.item)):
        return None
    texts = {}
    for side, arm in pair.sides.items():
        text = makes.read_text(trial, measure, makes.Of(pair.item, arm, pair.repeat)) or ""
        if records.sha(text) != pair.sha.get(side):
            return None
        texts[side] = text
    return texts


def export(
    trial: Trial, measure: Measure, into: Path, count: int, within: Within | None = None
) -> list[str]:
    """Lay the blind set out in a folder for the person: each pair a page, and a list to fill."""
    if into.exists():
        says.fail(says.FAILED, f"{into} is already there", "a set is laid in a folder of its own")
    before = records.read(_folder(trial, measure) / "set.json") or {}
    held = draw(trial, measure, count, within or Within())
    if held.get("drawn_at") == before.get("drawn_at"):
        # Picks are of one set, so a set once drawn is laid again whatever is asked for.
        says.note(f"the set drawn at {held['drawn_at']} is laid again, as it was drawn")
    shown = []
    picks = {}
    for pair in _pairs(held):
        texts = _texts(trial, measure, pair)
        if texts is None:
            says.note(f"pair {pair.number} is left out: it is no longer the pair drawn")
            continue
        shown.append({"number": pair.number, "ask": trial.items[pair.item].ask, **texts})
        picks[str(pair.number)] = ""
    # What is laid is the pieces' own text, as private as the records: kept out of git.
    files = {".gitignore": "*\n"}
    for one in shown:
        files[f"{one['number']:02d}.md"] = (
            f"# Pair {one['number']}\n\n## The Person Wrote\n\n{one['ask']}\n\n"
            + "".join(f"## {side}\n\n{one[side]}\n\n" for side in SIDES)
        )
    of = {"measure": measure.name, "set": held["drawn_at"]}
    whole = {"schema": "trial.blind-set/1", "trial": trial.name, **of, "pairs": shown}
    files["set.json"] = json.dumps(whole, indent=1, ensure_ascii=False) + "\n"
    files["picks.json"] = json.dumps({**of, "picks": picks}, indent=1) + "\n"
    records.lay(into, {name: text.encode() for name, text in files.items()})
    return list(files)[1:]


def _given(source: Path, pairs: list[Pair], of: tuple[str, str]) -> dict[int, str]:
    """Read picks from a file: each pair's number against A, B or = for no choice.

    The file names the measure and the set it was laid for, and is taken for no other: a
    pair's number alone would count a pick against a pair the person never saw.
    """
    try:
        held = json.loads(source.read_text())
    except (OSError, ValueError) as why:
        says.fail(says.BAD_INPUT, f"{source} couldn't be read as picks", str(why))
    held = held if isinstance(held, dict) else {}
    if (held.get("measure"), held.get("set")) != of:
        says.fail(
            says.BAD_INPUT,
            f"{source} isn't the picks of {of[0]}'s set drawn at {of[1]}",
            "picks are counted only against the set they were made from",
            "lay the set again with trial export, and fill the picks.json it lays",
        )
    numbers = {pair.number for pair in pairs}
    picks = {}
    for number, pick in records.table_in(held, "picks").items():
        said = str(pick).strip().upper()
        if not said:
            continue
        if not str(number).isdigit() or int(number) not in numbers or said not in {*SIDES, NEITHER}:
            says.fail(
                says.BAD_INPUT,
                f"{source} gives pair {number} as {pick}",
                "a pick is a pair's number against A, B or = for no choice",
            )
        picks[int(number)] = said
    return picks


def _shown(text: str) -> str:
    """Give a text as a terminal may be sent it: its lines, and no letter that doesn't print."""
    return "".join(one if one.isprintable() or one in "\n\t" else " " for one in text)


def _asked(
    shown: tuple[Trial, Measure],
    pairs: list[Pair],
    done: dict[int, str],
    keep: Callable[[dict[int, str]], None],
) -> dict[int, str]:
    """Ask the person at the terminal for each pair not yet picked, until they stop.

    Each pick is kept as it is made, so a sitting cut short by Ctrl+C or a lost terminal
    keeps what it came to: a pair once read is never as blind again.
    """
    if not sys.stdin.isatty():
        says.fail(
            says.USAGE,
            "there is no terminal to ask at",
            "picks are asked for one pair at a time",
            "trial pick DIR --from picks.json",
        )
    trial, measure = shown
    picks: dict[int, str] = {}
    left = [pair for pair in pairs if pair.number not in done]
    for place, pair in enumerate(left, start=1):
        texts = _texts(trial, measure, pair)
        if texts is None:
            continue
        says.note(f"\n===== Pair {pair.number}, {place} of {len(left)} left =====")
        says.note(f"THE PERSON WROTE: {_shown(trial.items[pair.item].ask)}")
        for side in SIDES:
            says.note(f"\n----- {side} -----\n{_shown(texts[side])}")
        said = ""
        while said not in {"A", "B", NEITHER, "Q"}:
            sys.stderr.write("\nWhich would you rather have been sent? a, b, = for neither, q: ")
            sys.stderr.flush()
            try:
                line = sys.stdin.readline()
            except KeyboardInterrupt:
                line = ""
            said = line.strip().upper() if line else "Q"
        if said == "Q":
            break
        picks[pair.number] = said
        keep(done | picks)
    return picks


def pick(trial: Trial, measure: Measure, source: Path | None) -> dict[str, object]:
    """Keep the person's picks from the set: read from a file, or asked for at the terminal."""
    kept = records.read(_folder(trial, measure) / "set.json")
    if kept is None:
        says.fail(
            says.NOT_FOUND,
            "no blind set is drawn for the person yet",
            "",
            f"trial export {trial.folder} --into DIR",
        )
    pairs = _pairs(kept)
    of = (measure.name, records.text_in(kept, "drawn_at"))
    path = _folder(trial, measure) / "picks.json"
    before = records.read(path) or {}
    # Picks of a set since drawn again are of pairs this set doesn't hold. They cost the
    # person a sitting, so they are kept under their own set's time, not written over.
    if before and before.get("set") != of[1]:
        path.rename(path.with_name(f"picks.{records.stamp()}.json"))
    earlier = records.table_in(before, "picks") if before.get("set") == of[1] else {}
    done = {int(number): str(said) for number, said in earlier.items()}

    def keep(picks: dict[int, str]) -> None:
        held: dict[str, object] = {
            "schema": "trial.person-picks/1",
            "measure": of[0],
            "set": of[1],
            "at": records.now(),
            "picks": {str(number): said for number, said in sorted(picks.items())},
        }
        records.write(path, held)

    done |= _given(source, pairs, of) if source else _asked((trial, measure), pairs, done, keep)
    keep(done)
    return {"schema": "trial.pick/1", "picked": len(done), "of": len(pairs)}


def _chance(agreed: int, of: int) -> float | None:
    """Give the chance of at least so many agreements were the reader tossing a coin."""
    if not of:
        return None
    return sum(math.comb(of, most) for most in range(agreed, of + 1)) / (1 << of)


def _clears(of: int) -> str:
    """Say the fewest agreements, of so many pairs, that a coin seldom reaches."""
    for agreed in range(of + 1):
        chance = _chance(agreed, of)
        if chance is not None and chance <= CLEARS:
            return f"{agreed} of {of}"
    return "more pairs"


@dataclass
class _Tally:
    """How one reader's verdicts sit beside the person's picks."""

    agreed: int = 0
    decided: int = 0
    flipped: int = 0
    agreed_evenly: int = 0
    decided_evenly: int = 0

    def count(self, verdict: float, picked: float, *, evenly: bool) -> None:
        """Take one pair: a flip apart, else whether the reader chose as the person did."""
        if verdict == EVEN:
            self.flipped += 1
            return
        self.decided += 1
        self.agreed += 1 if verdict == picked else 0
        self.decided_evenly += 1 if evenly else 0
        self.agreed_evenly += 1 if evenly and verdict == picked else 0

    def row(self) -> dict[str, object]:
        """Give the tally as a row's figures."""
        return {
            "pairs": self.decided,
            "agreed": f"{self.agreed} of {self.decided}",
            "share": self.agreed / self.decided if self.decided else None,
            "flipped": self.flipped,
            "evenly": f"{self.agreed_evenly} of {self.decided_evenly}",
            # A coin is held only against the pairs drawn evenly: the rest were drawn because
            # the readers split on them, where no two readers can both agree with the person.
            "chance": _chance(self.agreed_evenly, self.decided_evenly),
            "clears": _clears(self.decided_evenly) if self.decided_evenly else None,
        }


def _picked(trial: Trial, measure: Measure, of: Within) -> list[tuple[Pair, str]]:
    """Give each pair the person picked from whose two pieces still stand, with the pick.

    Only the pairs of the group and rung a report is narrowed to. A pair is kept under the
    first group that reads both its pieces side by side, and is a pair of every group that
    does.
    """

    def reads(pair: Pair) -> bool:
        if of.group in {"", pair.group}:
            return True
        on = trial.covers(measure, pair.item, of.group) and trial.read_on(of.group, pair.item)
        return on and set(pair.sides.values()) <= set(trial.candidates(of.group, pair.item))

    folder = _folder(trial, measure)
    kept, said = records.read(folder / "set.json"), records.read(folder / "picks.json")
    if kept is None or said is None or said.get("set") != kept.get("drawn_at"):
        return []
    picks = records.table_in(said, "picks")
    return [
        (pair, str(picks[str(pair.number)]))
        for pair in _pairs(kept)
        if str(pair.number) in picks
        and _texts(trial, measure, pair) is not None
        and reads(pair)
        and of.rung in {"", trial.items[pair.item].rung}
    ]


def agreement(trial: Trial, measure: Measure, of: Within) -> Drawn | None:
    """Draw how often each model reader chose as the person did, beside what clears a coin."""
    picked = _picked(trial, measure, of)
    if not picked:
        return None
    cells = _cells(trial, measure)
    tallies = {reader: _Tally() for reader in measure.readers}
    together = _Tally()
    for pair, said in picked:
        if said == NEITHER:
            continue
        # Of the group a report is narrowed to: a reader's verdict is of one group's
        # reading, and another group's would make the table rest on readings not its own.
        cell = cells[of.group or pair.group]
        verdicts = panel.verdicts(cell, pair.sides["A"], pair.sides["B"])
        own = {
            reader: verdict
            for (item, repeat, reader), verdict in verdicts.items()
            if (item, repeat) == (pair.item, pair.repeat)
        }
        side = 1.0 if said == "A" else 0.0
        evenly = pair.drawn == "evenly"
        for reader, verdict in own.items():
            tallies[reader].count(verdict, side, evenly=evenly)
        if own:
            share = statistics.mean(own.values())
            together.count(EVEN if share == EVEN else float(share > EVEN), side, evenly=evenly)
    columns = (
        Column("reader", "reader"),
        Column("maker", "maker"),
        Column("pairs", "pairs decided"),
        Column("agreed", "chose as the person did"),
        Column("share", "share", SHARE),
        Column("flipped", "flipped with the order"),
        Column("evenly", "on the pairs drawn evenly"),
        Column("chance", "a coin's chance of that", "3"),
        Column("clears", "clears a coin at"),
    )
    drawn = Drawn("the person's picks", measure.name, columns, [])
    for reader, tally in tallies.items():
        drawn.rows.append({"reader": reader, "maker": trial.models[reader].maker, **tally.row()})
    drawn.rows.append({"reader": "the readers together", **together.row()})
    chose = sum(1 for _, said in picked if said != NEITHER)
    drawn.items = len(trial.items)
    drawn.rests(len(picked), "picks on", {pair.item for pair, _ in picked})
    drawn.notes = [
        (
            f"The person chose a side in {chose} of {len(picked)} pairs. A reader is counted "
            "on a pair its maker wrote neither side of and read in every order; only the "
            "pairs drawn evenly say how often it agrees overall, the rest being pairs the "
            "readers split on, so the coin is held against those alone. Pairs of one item "
            "aren't tosses apart, so with few items a coin is cleared more easily than it "
            "should be; and a pair with the piece really sent isn't blind to who was sent it."
        )
    ]
    return drawn


def chosen(trial: Trial, measure: Measure, of: Within) -> Drawn | None:
    """Draw how often the person picked each arm's piece, of the pairs it stood in."""
    picked = [(pair, said) for pair, said in _picked(trial, measure, of) if said != NEITHER]
    if not picked:
        return None
    stood: dict[str, list[float]] = {}
    for pair, said in picked:
        for side, arm in pair.sides.items():
            stood.setdefault(arm, []).append(float(side == said))
    columns = (
        Column("arm", "arm"),
        Column("pairs", "pairs it stood in"),
        Column("picked", "picked"),
        Column("share", "share", SHARE),
    )
    drawn = Drawn("the person's choice", measure.name, columns, [])
    for arm, won in sorted(stood.items(), key=lambda one: -statistics.mean(one[1])):
        drawn.rows.append(
            {
                "arm": arm,
                "pairs": len(won),
                "picked": f"{int(sum(won))} of {len(won)}",
                "share": statistics.mean(won),
            }
        )
    drawn.items = len(trial.items)
    drawn.rests(len(picked), "picks on", {pair.item for pair, _ in picked})
    drawn.notes = ["Half the pairs were drawn from those the readers split on, so this leans."]
    return drawn


def tables(trial: Trial, only: Narrowed | None = None) -> list[Drawn]:
    """Draw what the person's picks show, for each panel they picked from.

    Narrowed as the report is: one measure's picks, and of them one group's or one rung's.
    """
    only = only or Narrowed()
    of = Within(only.group, only.rung)
    drawn = []
    for measure in trial.measures.values():
        if measure.kind == "panel" and only.measure in {"", measure.name}:
            drawn += [agreement(trial, measure, of), chosen(trial, measure, of)]
    return [one for one in drawn if one]
