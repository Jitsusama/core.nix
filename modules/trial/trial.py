"""Compare models, efforts and standing instructions on real work, by a trial declared in a folder.

    trial new DIR       lay down a trial's folder to fill in
    trial check DIR     say what is wrong with it and what a run would make, starting nothing
    trial run DIR       make every piece, key and reading still missing
    trial adopt DIR     take records another program laid there as the trial's own
    trial status DIR    how much is made, set aside and spent
    trial report DIR    the tables, as text, Markdown or JSON
    trial export DIR    lay a blind set of pairs out for the person to pick from
    trial pick DIR      keep the person's picks, from a file or asked at the terminal
    trial publish DIR   copy out the report and the declaration, and nothing private

README.md beside this file draws the folder and the records; SKILL.md teaches a session to
design a trial that isn't fooled. The files beside this one are its parts: trial_folder reads
the declaration and holds it to the rules, trial_held holds its files to each other, with
trial_work for what a session needs; trial_ask
makes one call to a model, trial_makes says what is asked and reads the answers,
trial_session runs a whole session in a fresh tree and scores what it left, trial_queue
gives heavy work its turn on the machine, trial_run works out what is owed and makes it,
trial_prose counts over a piece, trial_stats and trial_panel work the figures out,
trial_report draws the tables, trial_best says what good enough costs and who leads,
trial_person holds the person as a reader, trial_publish copies out what isn't private and
trial_says is how the command speaks.
"""

from __future__ import annotations

import json
import math
import shutil
import sys
import time
from pathlib import Path
from typing import TYPE_CHECKING

import trial_best as best
import trial_folder as folder
import trial_held as held
import trial_person as person
import trial_publish as publishing
import trial_report as report
import trial_run as run
import trial_says as says
from trial_says import Command, FailedError, Option

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1"
# The folder `trial new` lays down, kept beside the program as the files a trial is made of.
NEW = Path(__file__).resolve().parent / "new"
# What a new trial's folder keeps out of a repository it is kept in.
IGNORED = (
    "# What a run writes holds every piece's text and what a session worked on, so none of\n"
    "# it is committed with the trial unless somebody takes this out on purpose.\n"
    "records/\nwork/\n"
)

MODELS = Option("--models", "FILE", "Read the models from FILE, not the trial's own")
PANEL = Option("--measure", "MEASURE", "The panel the person reads for")
DIR = ("DIR", "The trial's folder")

ROOT = Command(
    "trial",
    "Compare models, efforts and standing instructions on real work",
    commands=(
        Command(
            "new",
            "Lay down a trial's folder to fill in",
            arguments=(("DIR", "The folder to make, which mustn't be there yet"),),
            examples=(("trial new replies", "Then fill it in and check it"),),
        ),
        Command(
            "check",
            "Say what is wrong with a trial and what a run would make",
            arguments=(DIR,),
            options=(MODELS,),
            examples=(("trial check replies", "Starts nothing, spends nothing"),),
        ),
        Command(
            "run",
            "Make every piece, key and reading still missing",
            arguments=(DIR,),
            options=(
                MODELS,
                Option("--measure", "MEASURE", "Make only this measure's keys and readings"),
                Option("--arm", "ARM", "Make only this arm's pieces"),
                Option("--item", "ITEM", "Make only what is of this item"),
                Option("--group", "GROUP", "Make only what this group's tables rest on"),
                Option("--usd-most", "USD", "Start nothing more once this run has spent it"),
                Option("--dry-run", "", "Say what would be made, and make nothing"),
            ),
            examples=(
                ("trial run replies --dry-run", "What a run would make"),
                ("trial run replies", "Make it; again fills what failed"),
                ("trial run replies --measure panel", "One measure's readings"),
                ("trial run replies --group new-model", "One group's pieces and readings"),
            ),
        ),
        Command(
            "adopt",
            "Take records another program laid there as the trial's own",
            arguments=(DIR,),
            options=(MODELS,),
            examples=(("trial adopt replies", "After an importer has laid its records"),),
        ),
        Command(
            "status",
            "How much of a trial is made, set aside and spent",
            arguments=(DIR,),
            options=(MODELS,),
            examples=(("trial status replies", "What is made, and what it cost"),),
        ),
        Command(
            "report",
            "The tables a trial's records give, each with what it rests on",
            arguments=(DIR,),
            options=(
                MODELS,
                Option("--rung", "RUNG", "Draw only this rung's tables"),
                Option("--group", "GROUP", "Draw only this group's tables"),
                Option("--measure", "MEASURE", "Draw only this measure's tables"),
            ),
            examples=(
                ("trial report replies", "Tables to read"),
                ("trial report replies --rung status --group guided", "One cell's"),
                ("trial report replies --format markdown", "Tables to quote"),
                ("trial report replies --json", "Rows as facts, for a script"),
            ),
        ),
        Command(
            "export",
            "Lay a blind set of pairs out for the person to pick from",
            arguments=(DIR,),
            options=(
                MODELS,
                PANEL,
                Option("--into", "OUT", "The folder to lay the set in, not there yet"),
                Option("--pairs", "COUNT", f"How many pairs to draw (default {person.PAIRS})"),
                Option("--group", "GROUP", "Draw only from this group's pieces"),
                Option("--rung", "RUNG", "Draw only from this rung's items"),
                Option("--arms", "ARMS", "Draw only from these arms' pieces, comma-separated"),
            ),
            examples=(
                ("trial export replies --into picks", "A page a pair, a list to fill"),
                ("trial export replies --into picks --pairs 12", "A shorter sitting"),
                ("trial export replies --into picks --rung status", "One rung's pairs"),
            ),
        ),
        Command(
            "pick",
            "Keep the person's picks from the blind set",
            arguments=(DIR,),
            options=(
                MODELS,
                PANEL,
                Option("--from", "FILE", "Read the picks from FILE, not asked at the terminal"),
            ),
            examples=(
                ("trial pick replies", "Asks pair by pair; q stops for now"),
                ("trial pick replies --from picks/picks.json", "Picks filled in by hand"),
            ),
        ),
        Command(
            "publish",
            "Copy out the report and the declaration, and nothing private",
            arguments=(DIR,),
            options=(
                MODELS,
                Option("--into", "OUT", "The folder to publish to, not there yet"),
                Option("--dry-run", "", "Say what would be laid, and lay nothing"),
            ),
            examples=(
                ("trial publish replies --into out --dry-run", "What would leave"),
                ("trial publish replies --into out", "Lay it, or refuse"),
            ),
        ),
    ),
)


def _trial(asked: says.Asked) -> folder.Trial:
    """Read the trial a line names."""
    # Named whole, since a script the trial runs is run from another folder than this one.
    return held.read(Path(asked.arguments[0]).resolve(), asked.options.get("--models"))


def _answer(asked: says.Asked, held: dict[str, object], lines: list[str]) -> None:
    """Give an answer on stdout: its record where JSON was asked for, else its lines."""
    print(json.dumps(held) if asked.form == "json" else "\n".join(lines))


def new(asked: says.Asked) -> int:
    """Lay down a folder holding a small trial to fill in."""
    into = Path(asked.arguments[0])
    if into.exists():
        says.fail(says.FAILED, f"{into} is already there", "a trial is laid in a folder of its own")
    shutil.copytree(NEW, into)
    # What is copied out of a store is read-only, and these are to be filled in and added to.
    for path in (into, *into.rglob("*")):
        path.chmod(0o755 if path.is_dir() else 0o644)
    (into / ".gitignore").write_text(IGNORED)
    laid = sorted(str(path.relative_to(into)) for path in into.rglob("*") if path.is_file())
    for name in laid:
        says.note(f"laid {into / name}")
    says.note(f"\n{len(laid)} files laid in {into}; fill them in, then run trial check {into}")
    _answer(asked, {"schema": "trial.new/1", "folder": str(into), "files": laid}, [str(into)])
    return says.DONE


def _owed(trial: folder.Trial, only: run.Only) -> list[dict[str, object]]:
    """Give how many records each stage wants and how many of them are made."""
    rows: list[dict[str, object]] = []
    every = run.steps(trial)
    sound = run.stands(every, trial.records)
    for stage in run.STAGES:
        steps = [step for step in every if step.stage == stage and only.takes(step)]
        made = sum(1 for step in steps if step.path in sound)
        rows.append(
            {"stage": stage, "wanted": len(steps), "made": made, "missing": len(steps) - made}
        )
    return rows


def _owed_lines(rows: list[dict[str, object]]) -> list[str]:
    """Say each stage's records as a line: how many are wanted, made and missing."""
    return [
        f"{row['stage']}s: {row['wanted']} wanted, {row['made']} made, {row['missing']} missing"
        for row in rows
    ]


def _group_lines(trial: folder.Trial) -> list[str]:
    """Say each group with its arms and the rungs it is read on, where the trial has several."""
    groups = trial.groups()
    if len(groups) == 1 and not any(arm.rungs for arm in trial.arms.values()):
        return []
    lines = []
    for group, arms in groups.items():
        rungs = dict.fromkeys(
            item.rung or "every item"
            for item in trial.items.values()
            if trial.read_on(group, item.name)
        )
        read = f"read on {', '.join(rungs)}" if rungs else "read nowhere"
        lines.append(f"group: {group} is {', '.join(arms)}, {read}")
    return lines


def check(asked: says.Asked) -> int:
    """Say whether a trial's folder is sound, what it argued and what a run would make."""
    try:
        trial = _trial(asked)
    except held.UnsoundError as unsound:
        found: dict[str, object] = {
            "schema": "trial.check/1",
            "sound": False,
            "problems": unsound.problems,
        }
        _answer(asked, found, unsound.problems)
        raise
    rows = _owed(trial, run.Only())
    unset = trial.keys_unset()
    # Each maker with its models, so two spellings of one maker are seen for what they are.
    makers: dict[str, list[str]] = {}
    for name in sorted(trial.asked()):
        makers.setdefault(trial.models[name].maker, []).append(name)
    sound = (
        f"{trial.name} is sound: {len(trial.arms)} arms, {len(trial.items)} items, "
        f"{len(trial.measures)} measures, {trial.repeats} of each piece"
    )
    lines = [
        sound,
        *_owed_lines(rows),
        *_group_lines(trial),
        *(f"asks: {said}" for said in trial.endpoints()),
        *(f"maker: {maker} made {', '.join(names)}" for maker, names in makers.items()),
        *(f"note: {name} holds no key here, so a run would be refused" for name in unset),
        *(f"argued: {where}: {rule}, because {why}" for rule, where, why in trial.argued),
        *(f"note: {said}" for said in trial.notes()),
    ]
    found = {
        "schema": "trial.check/1",
        "sound": True,
        "problems": [],
        "argued": [{"rule": rule, "where": where, "why": why} for rule, where, why in trial.argued],
        "notes": trial.notes(),
        "asks": trial.endpoints(),
        "makers": makers,
        "keys_unset": unset,
        "stages": rows,
    }
    _answer(asked, found, lines)
    return says.DONE


def _usd(said: str) -> float:
    """Read a ceiling of dollars, refusing what isn't an amount above nothing."""
    try:
        most = float(said)
    except ValueError:
        most = math.nan
    if not math.isfinite(most) or most <= 0:
        says.fail(says.USAGE, f"--usd-most takes no {said}", "it takes dollars, as 25 or 7.50")
    return most


def run_it(asked: says.Asked) -> int:
    """Make what a trial still lacks, saying each record as it's made and summing up."""
    trial = _trial(asked)
    named = {
        kind: asked.options.get(f"--{kind}", "") for kind in ("measure", "arm", "item", "group")
    }
    _known(trial, named)
    only = run.only(trial, **named)
    if "--dry-run" in asked.options:
        rows = _owed(trial, only)
        _answer(
            asked, {"schema": "trial.run/1", "dry_run": True, "stages": rows}, _owed_lines(rows)
        )
        return says.DONE
    unset = trial.keys_unset()
    if unset:
        says.fail(
            says.UNAVAILABLE,
            f"{unset[0]} holds no key",
            "a model is asked with the key it names, and every call would be refused",
            f"set {unset[0]}, or name the variable that holds the key in the models file",
        )
    began = time.monotonic()
    ceiling = asked.options.get("--usd-most")
    tally = run.run(trial, only, _usd(ceiling) if ceiling is not None else 0.0)
    stopped = ", stopped at its ceiling of dollars" if tally.stopped else ""
    stopped += ", stopped by Ctrl+C" if tally.interrupted else ""
    held_back = f", {tally.held} held back by the machine" if tally.held else ""
    says.note(
        f"\n{tally.made} made, {tally.aside} set aside, {tally.waiting + tally.held} left unmade"
        f"{held_back}, ${tally.usd:.2f} spent, in {run.elapsed(began)}{stopped}"
    )
    held: dict[str, object] = {
        "schema": "trial.run/1",
        "dry_run": False,
        "made": tally.made,
        "set_aside": tally.aside,
        "left_unmade": tally.waiting + tally.held,
        "held_back": tally.held,
        "usd": round(tally.usd, 5),
        "stopped_at_ceiling": tally.stopped,
        "interrupted": tally.interrupted,
    }
    if asked.form == "json":
        print(json.dumps(held))
    if tally.interrupted:
        return says.INTERRUPTED
    if tally.aside:
        return says.FAILED
    return says.TRY_AGAIN if tally.held else says.DONE


def adopt(asked: says.Asked) -> int:
    """Take records laid by another program as the trial's own, and say how many."""
    trial = _trial(asked)
    told = run.adopt(trial)
    waiting = (
        f"; {told['waiting']} more lie there untold, since a record each rests on doesn't stand"
        if told["waiting"]
        else ""
    )
    says.note(
        f"\n{told['adopted']} records adopted, {told['cut']} pieces cut from another's{waiting}"
    )
    _answer(asked, {"schema": "trial.adopt/1", **told}, [str(told["adopted"])])
    return says.DONE


def status(asked: says.Asked) -> int:
    """Say how much of a trial is made and what it has spent."""
    trial = _trial(asked)
    drawn = report.spend(trial)
    held: dict[str, object] = {"schema": "trial.status/1", "trial": trial.name, **drawn.record()}
    _answer(
        asked,
        held,
        [drawn.table().markdown() if asked.form == "markdown" else drawn.table().text()],
    )
    return says.DONE


def _known(trial: folder.Trial, named: dict[str, str]) -> None:
    """Refuse a measure, arm, item, group or rung a line names that the trial doesn't have."""
    have: dict[str, list[str]] = {
        "measure": list(trial.measures),
        "arm": list(trial.arms),
        "item": list(trial.items),
        "group": list(trial.groups()),
        "rung": sorted({item.rung for item in trial.items.values()} - {""}),
    }
    for kind, said in named.items():
        if said and said not in have[kind]:
            says.fail(
                says.NOT_FOUND,
                f"the trial has no {kind} called {said}",
                f"it has {', '.join(have[kind]) or 'none'}",
            )


def _reported(trial: folder.Trial, form: str, only: report.Narrowed) -> str:
    """Give a trial's report in one form: every measure's tables, then what they add up to.

    What good enough costs, who leads and what the person picked go before the spend, which
    closes every report.
    """
    return _formed(trial, _drawn(trial, only), form)


def _drawn(trial: folder.Trial, only: report.Narrowed | None = None) -> list[report.Drawn]:
    """Draw the tables of a trial's report, once, from the records as they stand."""
    drawn = report.tables(trial, only)
    drawn[-1:-1] = [*best.tables(trial, only), *person.tables(trial, only)]
    return drawn


def _formed(trial: folder.Trial, drawn: list[report.Drawn], form: str) -> str:
    """Give a report's tables in one form."""
    if form == "json":
        return json.dumps(report.record(trial, drawn))
    markdown = form == "markdown"
    blocks = ["\n\n".join(report.opening(trial)) if markdown else "\n".join(report.opening(trial))]
    blocks.extend(one.table().markdown() if markdown else one.table().text() for one in drawn)
    return "\n\n".join(blocks)


def report_it(asked: says.Asked) -> int:
    """Draw every table a trial's records give, or those of one rung, group or measure."""
    trial = _trial(asked)
    named = {
        "rung": asked.options.get("--rung", ""),
        "group": asked.options.get("--group", ""),
        "measure": asked.options.get("--measure", ""),
    }
    _known(trial, named)
    print(_reported(trial, asked.form, report.Narrowed(**named)))
    return says.DONE


def _into(asked: says.Asked) -> Path:
    """Read the folder a line lays its answer in, which it has to name."""
    into = asked.options.get("--into")
    if not into:
        says.fail(
            says.USAGE,
            f"{asked.typed()} needs --into",
            "it lays files in a folder of their own",
            f"{asked.typed()} {asked.arguments[0]} --into OUT",
        )
    return Path(into)


def export(asked: says.Asked) -> int:
    """Lay a blind set of pairs out for the person, keeping which arm is under which letter."""
    trial = _trial(asked)
    said = asked.options.get("--pairs", str(person.PAIRS))
    if not said.isdigit() or int(said) < 1:
        says.fail(says.USAGE, f"--pairs takes no {said}", "it takes a count of pairs, as 24")
    into = _into(asked)
    measure = person.measure_of(trial, asked.options.get("--measure", ""))
    arms = tuple(name for name in asked.options.get("--arms", "").split(",") if name)
    within = person.Within(asked.options.get("--group", ""), asked.options.get("--rung", ""), arms)
    _known(trial, {"group": within.group, "rung": within.rung})
    for arm in arms:
        # The piece really written at the time may be asked for by the name it is read under.
        _known(trial, {"arm": "" if arm == folder.REAL else arm})
    laid = person.export(trial, measure, into, int(said), within)
    for name in laid:
        says.note(f"laid {into / name}")
    says.note(
        f"\n{len(laid) - 2} pairs laid in {into}, each piece's text with them: fill in "
        f"picks.json, then trial pick {trial.folder} --from {into / 'picks.json'}"
    )
    _answer(asked, {"schema": "trial.export/1", "folder": str(into), "files": laid}, [str(into)])
    return says.DONE


def pick(asked: says.Asked) -> int:
    """Keep the person's picks from the blind set."""
    trial = _trial(asked)
    measure = person.measure_of(trial, asked.options.get("--measure", ""))
    source = asked.options.get("--from")
    held = person.pick(trial, measure, Path(source) if source else None)
    _answer(asked, held, [f"{held['picked']} of {held['of']} pairs picked"])
    return says.DONE


def publish(asked: says.Asked) -> int:
    """Copy out the report and the declaration, refusing a line of anything private."""
    trial = _trial(asked)
    into = _into(asked)
    dry = "--dry-run" in asked.options
    # Drawn once, so the three forms rest on the same records.
    drawn = _drawn(trial)
    reports = {
        "report.txt": _formed(trial, drawn, "text") + "\n",
        "report.md": _formed(trial, drawn, "markdown") + "\n",
        "report.json": _formed(trial, drawn, "json") + "\n",
    }
    shown = sorted(item.name for item in trial.items.values() if not item.private)
    if shown:
        # Said before anything is laid: a trial laid by an older scaffold says it of every item.
        says.note(
            f"{len(shown)} items say `private = false`, so what the person asked in each "
            f"goes out: {', '.join(shown)}"
        )
    laid = publishing.publish(trial, reports, into, dry_run=dry)
    for name in laid:
        says.note(f"{'would lay' if dry else 'laid'} {into / name}")
    says.note(
        f"\n{len(laid)} files {'would be ' if dry else ''}laid in {into}; every piece, record "
        "and item's material stays behind, and so does the models file"
    )
    held: dict[str, object] = {
        "schema": "trial.publish/1",
        "dry_run": dry,
        "folder": str(into),
        "files": laid,
    }
    _answer(asked, held, [str(into)])
    return says.DONE


LEAVES: dict[str, Callable[[says.Asked], int]] = {
    "new": new,
    "check": check,
    "run": run_it,
    "adopt": adopt,
    "status": status,
    "report": report_it,
    "export": export,
    "pick": pick,
    "publish": publish,
}


def main(words: list[str]) -> int:
    """Do what a line asks, and end with the table's code for how it went."""
    form = "json" if {"--json", "--format=json"} & set(words) else "text"
    if "--format" in words[:-1] and words[words.index("--format") + 1] == "json":
        form = "json"
    try:
        asked = says.read(ROOT, words)
        answered = says.answer_help(asked, VERSION)
        return answered if answered is not None else LEAVES[asked.command.name](asked)
    except FailedError as failure:
        says.say_failure(failure, form)
        return failure.code
    except BrokenPipeError:
        # Whoever read the answer stopped reading it, as `head` does: that isn't a failure.
        return says.DONE
    # Anything not foreseen is a bug, said as one rather than as a trace nobody asked for.
    except run.UNFORESEEN as why:
        bug = FailedError(
            says.BUG, "trial broke in a way it shouldn't", f"{type(why).__name__}: {why}"
        )
        says.say_failure(bug, form)
        return says.BUG


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
