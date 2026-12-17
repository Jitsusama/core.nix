"""A trial held to what its files say of each other, once each is read.

trial_folder reads every file of a trial and says what is wrong inside one. What is wrong
between them is said here: a name one file gives that no other declares, a group, a rung or
a cut that the arms and items don't bear out, and a measure with no reader who may judge a
piece or decide a pair. Reading a trial is asking this, which fails with everything wrong at
once or gives the trial sound.
"""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

import trial_work as work
from trial_folder import HELD_BY_NAME, NAME, declared
from trial_says import BAD_INPUT, FailedError

if TYPE_CHECKING:
    from trial_folder import Trial


class UnsoundError(FailedError):
    """A folder that doesn't read as a trial, with everything wrong with it."""

    def __init__(self, folder: Path, problems: list[str]) -> None:
        """Keep every problem, and say the first with how many more there are."""
        more = f", and {len(problems) - 1} more" if len(problems) > 1 else ""
        super().__init__(
            BAD_INPUT,
            f"{folder} doesn't read as a trial",
            f"{problems[0]}{more}",
            f"trial check {folder}",
        )
        self.problems = problems


def _makers_held(trial: Trial, wrong: list[str]) -> None:
    """Hold each measure to having a reader who may judge every piece and decide every pair."""
    for measure in trial.measures.values():
        makers = {trial.models[name].maker for name in measure.readers}
        markers = {trial.models[name].maker for name in measure.marks_by} or makers
        if measure.kind in {"counts", "tests"} or measure.own_maker_counts:
            continue
        every = {maker for arm in trial.arms for maker in trial.wrote(arm, "")}
        every |= {item.real.maker for item in trial.items.values() if item.real}
        if measure.graded_by and trial.models[measure.graded_by].maker in every:
            wrong.append(
                f"measure {measure.name}: {measure.graded_by} grades every answer and its maker "
                "wrote a piece; have a model of a maker that wrote none grade"
            )
        for group, arms in trial.groups().items():
            if measure.groups and group not in measure.groups:
                continue
            wrote = {maker for arm in arms for maker in trial.wrote(arm, "")}
            wrote |= {item.real.maker for item in trial.items.values() if item.real}
            alone = sorted(maker for maker in wrote if not makers - {maker})
            if alone:
                wrong.append(
                    f"measure {measure.name}: every reader is {alone[0]}'s, so nobody may judge "
                    f"{alone[0]}'s pieces in group {group}; add a reader of another maker"
                )
            if measure.kind != "panel" or alone:
                continue
            unmarked = sorted(maker for maker in wrote if not markers - {maker})
            if unmarked:
                wrong.append(
                    f"measure {measure.name}: every reader named in `marks_by` is "
                    f"{unmarked[0]}'s, so {unmarked[0]}'s pieces in group {group} would have "
                    "no mark; name a reader of another maker there"
                )
            pairs = sorted(
                f"{one} against {other}"
                for one in wrote
                for other in wrote
                if one < other and not makers - {one, other}
            )
            if pairs:
                wrong.append(
                    f"measure {measure.name}: no reader may decide {pairs[0]} in group {group}, "
                    "since each one's maker wrote a side; add a reader of a third maker"
                )


def _names_held(trial: Trial, wrong: list[str]) -> None:
    """Hold every name one file gives to the file that declares it."""
    for arm in trial.arms.values():
        if arm.model and arm.model not in trial.models:
            wrong.append(f"arm {arm.name}: no model called {arm.model} is declared")
        if arm.source and arm.source not in trial.arms:
            wrong.append(f"arm {arm.name}: it is made from {arm.source}, which is no arm")
        if arm.source and trial.arms.get(arm.source, arm).source:
            wrong.append(f"arm {arm.name}: it is made from an arm that is itself made from one")
    for measure in trial.measures.values():
        wrong.extend(
            f"measure {measure.name}: no model called {name} is declared"
            for name in measure.asks()
            if name not in trial.models
        )
        wrong.extend(
            f"measure {measure.name}: `holds` takes ask, context or a file under the trial, "
            f"not {held}"
            for held in measure.holds
            if held not in HELD_BY_NAME
            and (
                Path(held).is_absolute()
                or ".." in Path(held).parts
                or not (trial.folder / held).is_file()
            )
        )
        wrong.extend(
            f"item {item.name}: measure {measure.name} checks a piece against the item's "
            "`context`, and it has none"
            for item in trial.items.values()
            if measure.kind in {"quiz", "truth"}
            and not item.context
            and trial.covers(measure, item.name)
        )
    wrong.extend(
        f"item {item.name}: its real piece names no maker"
        for item in trial.items.values()
        if item.real and not item.real.maker
    )
    sessions = [arm.name for arm in trial.arms.values() if arm.session]
    wrong.extend(
        f"item {item.name}: arm {sessions[0]} is a session, which needs the item's `[tree]`"
        for item in trial.items.values()
        if not item.tree
        and not item.cut_from
        and any(trial.makes(arm, item.name) for arm in sessions)
    )
    for measure in trial.measures.values():
        if measure.kind != "tests":
            continue
        if not sessions:
            wrong.append(f"measure {measure.name}: tests score a session's tree; no arm is one")
        wrong.extend(
            f"item {item.name}: measure {measure.name} needs the item's `[tests]`"
            for item in trial.items.values()
            if not item.tests and trial.covers(measure, item.name)
        )
    if trial.primary not in trial.measures:
        wrong.append(f"trial.toml: `primary` names {trial.primary}, which is no measure")
    _groups_held(trial, wrong)
    _rungs_held(trial, wrong)
    _cuts_held(trial, wrong)
    _reported_held(trial, wrong)


def _groups_held(trial: Trial, wrong: list[str]) -> None:
    """Hold the groups `trial.toml` names to the arms, and each measure's groups to those."""
    here = "trial.toml [groups]"
    for name, arms in trial.grouped.items():
        if not NAME.fullmatch(name) or not arms:
            wrong.append(f"{here}: {name} is lower case letters, digits and hyphens, with arms")
        wrong.extend(
            f"{here}: {name} names {arm}, which is no arm" for arm in arms if arm not in trial.arms
        )
        if len(set(arms)) != len(arms):
            wrong.append(f"{here}: {name} names an arm twice, which a reader would mark twice")
    named = {arm for arms in trial.grouped.values() for arm in arms}
    for arm in trial.arms.values() if trial.grouped else ():
        if arm.name not in named:
            wrong.append(f"arm {arm.name}: it stands in no group of {here}, so no table holds it")
        if arm.group:
            wrong.append(f"arm {arm.name}: `group` is left out where {here} names the groups")
    groups = trial.groups()
    for measure in trial.measures.values():
        wrong.extend(
            f"measure {measure.name}: `groups` names {group}, which is no group"
            for group in measure.groups
            if group not in groups
        )
        calls = sorted(
            arm
            for group, arms in groups.items()
            for arm in arms
            if measure.reads == "patch"
            and (not measure.groups or group in measure.groups)
            and arm in trial.arms
            and not trial.arms[arm].session
        )
        if calls:
            wrong.append(
                f"measure {measure.name}: it reads the patch each piece left, and arm "
                f"{calls[0]} is no session, which leaves none"
            )


def _rungs_held(trial: Trial, wrong: list[str]) -> None:
    """Hold each rung an arm or a measure names to the items', and an arm to its source."""
    rungs = {item.rung for item in trial.items.values()}
    named = [(f"arm {arm.name}", arm.rungs) for arm in trial.arms.values()]
    named += [(f"measure {measure.name}", measure.rungs) for measure in trial.measures.values()]
    wrong.extend(
        f"{where}: `rungs` names {rung}, which is no item's rung"
        for where, said in named
        for rung in said
        if rung not in rungs
    )
    for arm in trial.arms.values():
        source = trial.arms.get(arm.source)
        if source is None:
            continue
        short = sorted(
            {
                item.rung or "the items of no rung"
                for item in trial.items.values()
                if trial.makes(arm.name, item.name) and not trial.makes(source.name, item.name)
            }
        )
        if short:
            wrong.append(
                f"arm {arm.name}: it is made from {source.name}, which makes no piece of "
                f"{', '.join(short)}"
            )
        if arm.next_turn and (source.model != arm.model or source.session):
            wrong.append(
                f"arm {arm.name}: a next turn is the same call's as {source.name}'s, so its "
                f"model is {source.model} and {source.name} is no session"
            )


def _cuts_held(trial: Trial, wrong: list[str]) -> None:
    """Hold each item cut from another to that item, and to the arms that make them both."""
    for item in trial.items.values():
        if not item.cut_from:
            continue
        source = trial.items.get(item.cut_from)
        if source is None or source.cut_from:
            wrong.append(
                f"item {item.name}: it is cut from {item.cut_from}, which is no item, or is "
                "itself cut from one"
            )
            continue
        short = sorted(
            arm
            for arm in trial.arms
            if trial.makes(arm, item.name) and not trial.makes(arm, source.name)
        )
        if short:
            wrong.append(
                f"item {item.name}: arm {short[0]} makes it and not {source.name}, which it "
                "is cut from"
            )
        if item.real:
            wrong.append(f"item {item.name}: an item cut from another has no real piece")
        whole = sorted(
            other.name
            for other in trial.items.values()
            if not other.cut_from and (other.scenario, other.rung) == (item.scenario, item.rung)
        )
        if whole:
            wrong.append(
                f"item {item.name}: a cut item is read as a rung of its own, and {whole[0]} "
                "is of its scenario and rung and is no cut"
            )


def _reported_held(trial: Trial, wrong: list[str]) -> None:
    """Hold what a trial says of its report to what it declares: good enough, and public."""
    judged = trial.measures.get(trial.good.measure) if trial.good else None
    if trial.good:
        kind = judged.kind if judged else ""
        wrong.extend(work.good_wrong(trial.good.measure, kind, trial.good.at_least))
    wrong.extend(
        f"trial.toml: `public` names {said}, {why}"
        for said in trial.public
        if (why := work.unpublishable(trial, said))
    )


def read(folder: Path, models: str | None = None) -> Trial:
    """Read a trial's folder whole, or fail with everything wrong with it."""
    trial, wrong = declared(folder, models)
    _names_held(trial, wrong)
    if not wrong:
        # Who may judge whom is asked only of names that stand, since it reads through them.
        _makers_held(trial, wrong)
    if wrong:
        raise UnsoundError(folder, wrong)
    return trial
