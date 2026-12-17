"""A trial as its folder declares it: its models, arms, items and measures, read and held to.

A trial is a folder of plain files (README.md draws it). Reading one says everything wrong
with it at once, each with the file and the key (what is wrong between two files is said by
trial_held, which reads through this), and holds it to the rules a trial keeps unless
it argues its way out: a reader is given only the person's line and the pieces, a piece is never
judged by a reader of its own maker, a pair needs a reader whose maker wrote neither side, every
panel reading is made in an order and its mirror, a key is drafted by two models, and every
item says where it came from. A rule left is left in the file, under the measure's `argued`,
with the reason, which every report prints.
"""

from __future__ import annotations

import os
import re
import tomllib
import urllib.parse
from dataclasses import dataclass, field
from pathlib import Path

import trial_work as work
from trial_prose import CUTS
from trial_says import BAD_INPUT, NOT_FOUND, FailedError

NAME = re.compile(r"[a-z0-9][a-z0-9-]*")
APIS = ("anthropic-messages", "openai-responses", "google-generate")
# The measures read cold, by a reader holding what the real reader would, and the two that
# aren't: counts, which nobody reads, tests, which a tree's own tests answer, and truth, whose
# reader holds the context to check by.
KINDS = ("counts", "quiz", "panel", "truth", "tests")
# The ways an arm makes its piece: one call to a model, or a whole session in a tree.
WAYS = ("call", "session")
# The pseudo-arm a piece really written at the time stands as, beside the arms' own.
REAL = "real"
# The group an arm stands in that names none, where `trial.toml` names no groups either.
EVERY = "all"
# What a panel's reader may hold by name; anything else it holds is a file under the trial.
HELD_BY_NAME = ("ask", "context")
# Where a key may be sent unencrypted: nowhere but this machine.
LOCAL = ("127.0.0.1", "::1", "localhost")
# What an arm's `[request]` can't lay over a call: what a record then says of the call.
SAID_BY_THE_ARM = {"model", "stream", "max_tokens", "max_output_tokens", "maxOutputTokens"}
# The orders a panel's reader meets the pieces in: one and its mirror, unless argued.
ORDERS = 2
# How many models draft a key, so it's what two agree the reader needs, unless argued.
DRAFTERS = 2
# What a panel reads of a piece: what it says, or the change a session left.
READS = ("text", "patch")
# Under this many items a result is said to be thin, whatever its interval.
THIN_ITEMS = 12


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


class Sheet:
    """One table of a TOML file, read key by key, so a wrong or stray key is said by place."""

    def __init__(self, where: str, held: dict[str, object], wrong: list[str]) -> None:
        """Keep the table, where it is and the list its problems go on."""
        self.where = where
        self.held = held
        self.wrong = wrong
        self.asked: set[str] = set()

    def _take(self, key: str, kind: type | tuple[type, ...], default: object) -> object:
        """Give a key's value where it's of this kind, or its default with the problem said."""
        self.asked.add(key)
        if key not in self.held:
            if default is None:
                self.wrong.append(f"{self.where}: `{key}` is missing")
            return default
        value = self.held[key]
        if isinstance(value, bool) and kind is not bool:
            value = None
        if not isinstance(value, kind):
            self.wrong.append(f"{self.where}: `{key}` isn't what it takes")
            return default
        return value

    def text(self, key: str, default: str | None = None) -> str:
        """Give a key's text, which is needed unless a default is given."""
        return str(self._take(key, str, default) or "")

    def number(self, key: str, default: float | None = None) -> float:
        """Give a key's number."""
        value = self._take(key, (int, float), default)
        return float(value) if isinstance(value, (int, float)) else 0.0

    def whole(self, key: str, default: int | None = None) -> int:
        """Give a key's whole number."""
        value = self._take(key, int, default)
        return value if isinstance(value, int) else 0

    def flag(self, key: str, *, default: bool) -> bool:
        """Give a key's yes or no."""
        return bool(self._take(key, bool, default))

    def texts(self, key: str) -> tuple[str, ...]:
        """Give a key's list of texts, none where it's left out."""
        value = self._take(key, list, [])
        if not isinstance(value, list) or not all(isinstance(one, str) for one in value):
            self.wrong.append(f"{self.where}: `{key}` isn't a list of texts")
            return ()
        return tuple(value)

    def table(self, key: str) -> Sheet:
        """Give a key's table, empty where it's left out."""
        value = self._take(key, dict, {})
        return Sheet(f"{self.where} [{key}]", value if isinstance(value, dict) else {}, self.wrong)

    def tables(self, key: str) -> list[Sheet]:
        """Give a key's list of tables, none where it's left out."""
        value = self._take(key, list, [])
        rows = value if isinstance(value, list) else []
        return [
            Sheet(f"{self.where} [[{key}]] {number}", row, self.wrong)
            for number, row in enumerate(rows, start=1)
            if isinstance(row, dict)
        ]

    def whole_table(self, key: str) -> dict[str, object]:
        """Give a key's table as it stands, to pass on unread, empty where it's left out."""
        value = self._take(key, dict, {})
        return value if isinstance(value, dict) else {}

    def done(self) -> None:
        """Say each key nothing read, since a key misspelt would otherwise be a default kept."""
        self.wrong.extend(
            f"{self.where}: `{key}` isn't a key it takes"
            for key in self.held
            if key not in self.asked
        )


def sheet(path: Path, wrong: list[str]) -> Sheet:
    """Read a TOML file as a sheet, empty with the problem said where it can't be read."""
    try:
        with path.open("rb") as file:
            return Sheet(str(path), tomllib.load(file), wrong)
    except (OSError, tomllib.TOMLDecodeError) as why:
        wrong.append(f"{path}: {why}")
        return Sheet(str(path), {}, wrong)


@dataclass(frozen=True)
class Model:
    """One model as a trial reaches it: who made it, where it answers and what it costs."""

    name: str
    maker: str
    api: str
    url: str
    ident: str
    note: str
    key_env: str
    # Dollars a million tokens: fresh input, output, cache read and cache write.
    fresh: float
    output: float
    cache_read: float
    cache_write: float

    def usd(self, usage: dict[str, int]) -> float:
        """Price a call from its token counts, cache read and write counted apart."""
        return (
            usage.get("input", 0) * self.fresh
            + usage.get("output", 0) * self.output
            + usage.get("cache_read", 0) * self.cache_read
            + usage.get("cache_write", 0) * self.cache_write
        ) / 1e6


@dataclass(frozen=True)
class Arm:
    """One way of doing the work that a trial compares."""

    name: str
    model: str
    effort: str
    way: str
    group: str
    system_add: tuple[Path, ...]
    ask_add: tuple[Path, ...]
    max_tokens: int
    cache: bool
    # An arm made from another's piece: that arm, what this one is told to do with its piece,
    # and whether it holds the item's context as the first did.
    source: str
    instruction: Path | None
    holds_context: bool
    # Settings passed to the model's endpoint as given, over what a call sends by itself.
    request: dict[str, object] = field(default_factory=dict)
    # A session arm's start script and caps, none for an arm that is one call.
    session: work.Session | None = None
    # The rungs it makes a piece of, every rung where it names none.
    rungs: tuple[str, ...] = ()
    # Of an arm made from another's piece: its instruction is the next turn of the same
    # call, which holds what its source held and answered the piece.
    next_turn: bool = False


@dataclass(frozen=True)
class Real:
    """A piece really written at the time, read beside the arms' own."""

    piece: Path
    maker: str


@dataclass(frozen=True)
class Item:
    """One piece of real material every arm is given."""

    name: str
    source: str
    scenario: str
    rung: str
    context: Path | None
    ask: str
    private: bool
    real: Real | None
    # What a session works in and what scores it, none for an item only calls are made of.
    tree: work.Tree | None = None
    tests: work.Tests | None = None
    # An item whose piece is cut from each arm's piece of another item: that item, and how.
    cut_from: str = ""
    cut: str = ""


@dataclass(frozen=True)
class Measure:
    """One thing read of every piece, and who reads it."""

    name: str
    kind: str
    readers: tuple[str, ...] = ()
    effort: str = "medium"
    max_tokens: int = 20000
    # A panel's: who the real reader is, what each mark means, what each check asks, and how
    # many orders each reader meets the pieces in.
    reader_is: str = ""
    marks: dict[str, str] = field(default_factory=dict)
    checks: dict[str, str] = field(default_factory=dict)
    orders: int = ORDERS
    # What a reader holds beside the pieces: the ask, and whatever was argued for.
    holds: tuple[str, ...] = ("ask",)
    own_maker_counts: bool = False
    # A measure of tests': whether a run stopped at its cap is scored as it stands.
    capped_counts: bool = False
    # Counts': what is counted of a session's shell commands, each a name and what it matches.
    habits: dict[str, str] = field(default_factory=dict)
    # A quiz's: who drafts the key, who merges the drafts, who grades the answers.
    drafted_by: tuple[str, ...] = ()
    merged_by: str = ""
    graded_by: str = ""
    questions: int = 8
    # The rungs and the groups it reads, every one where it names none.
    rungs: tuple[str, ...] = ()
    groups: tuple[str, ...] = ()
    # A panel's: the readers whose marks are tabled, every reader where it names none, and
    # what it reads of a piece.
    marks_by: tuple[str, ...] = ()
    reads: str = "text"

    def asks(self) -> tuple[str, ...]:
        """Give every model the measure asks anything of."""
        return tuple(
            dict.fromkeys(
                name
                for name in (*self.readers, *self.drafted_by, self.merged_by, self.graded_by)
                if name
            )
        )


@dataclass(frozen=True)
class Good:
    """What makes a piece good enough to use: a measure's figure of it, and the least it takes."""

    measure: str
    at_least: float


@dataclass(frozen=True)
class Trial:
    """A trial whole, as its folder declares it."""

    folder: Path
    name: str
    question: str
    primary: str
    stop: str
    repeats: int
    seed: int
    frame_before: str
    frame_after: str
    calls_at_once: int
    models: dict[str, Model]
    arms: dict[str, Arm]
    items: dict[str, Item]
    measures: dict[str, Measure]
    # Each rule the trial left: the rule, where, and the reason it gave.
    argued: tuple[tuple[str, str, str], ...]
    heavy: work.Heavy
    # The file its models were read from, and the files that frame an item's context.
    models_file: Path
    frame_files: tuple[Path, ...] = ()
    # What makes a piece good enough, where the trial says: what a good one costs rests on it.
    good: Good | None = None
    # Files of the trial's that hold nothing private, which `trial publish` copies out too.
    public: tuple[str, ...] = ()
    # The groups `trial.toml` names, each with its arms: none where each arm names its own.
    grouped: dict[str, tuple[str, ...]] = field(default_factory=dict)

    @property
    def records(self) -> Path:
        """Give the folder the tool alone writes."""
        return self.folder / "records"

    def groups(self) -> dict[str, list[str]]:
        """Give the arms read side by side, by their group.

        As `trial.toml` names them under `[groups]`, where an arm may stand in several; or
        by the one group each arm names, in the arms' own order.
        """
        if self.grouped:
            return {name: list(arms) for name, arms in self.grouped.items()}
        held: dict[str, list[str]] = {}
        for arm in self.arms.values():
            held.setdefault(arm.group or EVERY, []).append(arm.name)
        return held

    def makes(self, arm: str, item: str) -> bool:
        """Say whether an arm makes a piece of an item: it names no rungs, or the item's."""
        if arm == REAL:
            return self.items[item].real is not None
        rungs = self.arms[arm].rungs
        return not rungs or self.items[item].rung in rungs

    def read_on(self, group: str, item: str) -> bool:
        """Say whether a group is read on an item: every arm of it makes a piece of it.

        A group one of whose arms leaves a rung out isn't read there at all, since a table
        of some of its arms would be a table of another group.
        """
        return all(self.makes(arm, item) for arm in self.groups()[group])

    def covers(self, measure: Measure, item: str, group: str = "") -> bool:
        """Say whether a measure reads an item, and a group where one is named.

        A piece cut from another's words holds no change of its own, so nothing that reads
        a session's tree or its patch reads a cut item.
        """
        held = self.items[item]
        if measure.rungs and held.rung not in measure.rungs:
            return False
        if held.cut_from and (measure.kind == "tests" or measure.reads == "patch"):
            return False
        return not (group and measure.groups and group not in measure.groups)

    def measured(self, measure: Measure, arm: str, item: str) -> bool:
        """Say whether a measure reads an arm's piece of an item alone, as a quiz does.

        It does where the arm makes one, the measure reads the item's rung, and the arm
        stands in a group the measure reads where it names any; a real piece stands in all.
        """
        if not (self.covers(measure, item) and self.makes(arm, item)):
            return False
        if arm == REAL or not measure.groups:
            return True
        groups = self.groups()
        return any(arm in groups.get(group, ()) for group in measure.groups)

    def cells(self) -> dict[tuple[str, str], list[str]]:
        """Give the items of each scenario and rung, in the items' own order."""
        held: dict[tuple[str, str], list[str]] = {}
        for item in self.items.values():
            held.setdefault((item.scenario, item.rung), []).append(item.name)
        return held

    def maker_of(self, arm: str, item: str) -> str:
        """Give who made an arm's piece of an item: its model's maker, or the real piece's."""
        if arm == REAL:
            real = self.items[item].real
            return real.maker if real else ""
        return self.models[self.arms[arm].model].maker

    def wrote(self, arm: str, item: str) -> frozenset[str]:
        """Give every maker with a hand in an arm's piece: its own, and its draft's if any."""
        source = self.arms[arm].source if arm != REAL else ""
        return frozenset({self.maker_of(arm, item), *(self.wrote(source, item) if source else ())})

    def judges(self, measure: Measure, maker: str, item: str, *arms: str) -> bool:
        """Say whether a reader of this maker counts for these arms' pieces: it wrote none."""
        if measure.own_maker_counts:
            return True
        return all(maker not in self.wrote(arm, item) for arm in arms)

    def named_files(self) -> list[Path]:
        """Give every file the declaration names: what is sent, held, read or run by a trial."""
        named = [*self.frame_files]
        for arm in self.arms.values():
            named += [*arm.system_add, *arm.ask_add]
            named += [arm.instruction] if arm.instruction else []
            named += [arm.session.start] if arm.session else []
        for item in self.items.values():
            named += [item.context] if item.context else []
            named += [item.real.piece] if item.real else []
            named += [item.tree.prepare] if item.tree else []
            named += [item.tests.score, item.tests.expect] if item.tests else []
        for measure in self.measures.values():
            named += [self.folder / held for held in measure.holds if held not in HELD_BY_NAME]
        return [path for path in named if path.is_file()]

    def candidates(self, group: str, item: str) -> list[str]:
        """Give the arms read side by side on an item, with its real piece where it has one."""
        arms = list(self.groups()[group])
        return [*arms, REAL] if self.items[item].real else arms

    def notes(self) -> list[str]:
        """Give what a reader of its tables should know that isn't wrong with the folder."""
        notes = [
            f"scenario {scenario}{f', rung {rung}' if rung else ''} has {len(names)} items, under "
            f"the {THIN_ITEMS} a cell wants, so what it shows is thin"
            for (scenario, rung), names in self.cells().items()
            if len(names) < THIN_ITEMS
        ]
        if self.repeats == 1:
            notes.append(
                "each arm makes one piece of an item, so how far an arm differs from itself "
                "isn't seen"
            )
        groups = self.groups()
        for arm in self.arms:
            mine = [name for name, arms in groups.items() if arm in arms]
            unread = sorted(
                {
                    self.items[item].rung or "its only rung"
                    for item in self.items
                    if self.makes(arm, item)
                    and not any(self.read_on(group, item) for group in mine)
                }
            )
            if unread:
                notes.append(
                    f"arm {arm} makes {', '.join(unread)}, where no group of its is read "
                    "whole, so no table holds its pieces there"
                )
        wrote = {maker for arm in self.arms for maker in self.wrote(arm, "")}
        for measure in self.measures.values():
            drafted = {self.models[name].maker for name in measure.drafted_by}
            if drafted & wrote and wrote - drafted:
                notes.append(
                    f"measure {measure.name}: its key is drafted by {', '.join(sorted(drafted))}, "
                    f"who wrote arms, and not by {', '.join(sorted(wrote - drafted))}, whose "
                    "pieces are then held to what the others thought mattered"
                )
        return notes

    def endpoints(self) -> list[str]:
        """Say where each model asked is reached and where its key is read from, for a check."""
        return [
            f"{model.name} is asked at {model.url.replace('{id}', model.ident).split('?')[0]}"
            + (f" with the key in {model.key_env}" if model.key_env else " with no key")
            for model in self.models.values()
            if model.name in self.asked()
        ]

    def asked(self) -> set[str]:
        """Give every model the trial asks anything of: its arms' and its measures'."""
        arms = {arm.model for arm in self.arms.values()}
        return arms | {name for measure in self.measures.values() for name in measure.asks()}

    def keys_unset(self) -> list[str]:
        """Give each variable a model asked reads its key from that holds none here."""
        named = {self.models[name].key_env for name in self.asked()}
        return sorted(name for name in named if name and not os.environ.get(name))


def _named(folder: Path, suffix: str, wrong: list[str]) -> list[Path]:
    """Give a folder's entries with this suffix, by name, refusing a name records can't hold."""
    if not folder.is_dir():
        wrong.append(f"{folder}: the folder isn't there")
        return []
    found = sorted(path for path in folder.iterdir() if path.name.endswith(suffix))
    for path in found:
        name = path.name.removesuffix(suffix)
        if not NAME.fullmatch(name) or name == REAL:
            wrong.append(f"{path}: a name is lower case letters, digits and hyphens, and not real")
    return found


def _file(base: Path, said: str, where: str, wrong: list[str]) -> Path:
    """Give the file a key names, beside what named it, with the problem said where it's gone."""
    path = base / said
    # Held by how the name is written, not where a link leads, so real material may be linked
    # in from where it lies; what is refused is a name that points out of the folder by itself.
    if Path(said).is_absolute() or ".." in Path(said).parts:
        wrong.append(f"{where}: {said} lies outside the folder that names it")
    elif not path.is_file():
        wrong.append(f"{where}: {said} isn't a file there")
    return path


def _text(base: Path, said: str, where: str, wrong: list[str]) -> str:
    """Give the text of the file a key names, none where the key is left out or the file gone."""
    if not said:
        return ""
    path = _file(base, said, where, wrong)
    return path.read_text() if path.is_file() else ""


def _models(path: Path, wrong: list[str]) -> dict[str, Model]:
    """Read the models a trial may ask: each one's maker, endpoint and prices."""
    whole = sheet(path, wrong)
    table = whole.table("models")
    whole.done()
    models: dict[str, Model] = {}
    for name in table.held:
        one = table.table(name)
        prices = one.table("usd_per_million")
        models[name] = Model(
            name=name,
            maker=one.text("maker").strip().lower(),
            api=one.text("api"),
            url=one.text("url"),
            ident=one.text("id"),
            note=one.text("note", ""),
            key_env=one.text("key_env", ""),
            fresh=prices.number("input"),
            output=prices.number("output"),
            cache_read=prices.number("cache_read"),
            cache_write=prices.number("cache_write"),
        )
        if models[name].api not in APIS:
            wrong.append(f"{one.where}: `api` is one of {', '.join(APIS)}")
        address = urllib.parse.urlsplit(models[name].url)
        if models[name].key_env and address.scheme != "https" and address.hostname not in LOCAL:
            wrong.append(f"{one.where}: its key is sent only over https, or to this machine")
        if not NAME.fullmatch(name):
            wrong.append(f"{one.where}: a model's name is lower case letters, digits and hyphens")
        prices.done()
        one.done()
    if not models:
        wrong.append(f"{path}: it names no model")
    return models


def _arm(path: Path, folder: Path, wrong: list[str]) -> Arm:
    """Read one arm: its model, its effort, what it adds and what it's made from."""
    one = sheet(path, wrong)
    instruction = one.text("instruction", "")
    arm = Arm(
        name=path.name.removesuffix(".toml"),
        model=one.text("model"),
        effort=one.text("effort"),
        way=one.text("way", "call"),
        group=one.text("group", ""),
        system_add=tuple(_file(folder, said, one.where, wrong) for said in one.texts("system_add")),
        ask_add=tuple(_file(folder, said, one.where, wrong) for said in one.texts("ask_add")),
        max_tokens=one.whole("max_tokens", 40000),
        cache=one.flag("cache", default=True),
        source=one.text("from", ""),
        instruction=_file(folder, instruction, one.where, wrong) if instruction else None,
        holds_context=one.flag("holds_context", default=False),
        request=one.whole_table("request"),
        session=work.session(one, folder),
        rungs=one.texts("rungs"),
        next_turn=one.flag("next_turn", default=False),
    )
    if arm.way not in WAYS or (arm.way == "session") != bool(arm.session):
        wrong.append(f"{one.where}: `way` is call, or session with a `start` and its `[caps]`")
    if arm.session and arm.source:
        wrong.append(f"{one.where}: a session isn't made from another arm's piece")
    nested = arm.request.get("generationConfig")
    if SAID_BY_THE_ARM & {*arm.request, *(nested if isinstance(nested, dict) else ())}:
        wrong.append(f"{one.where}: `[request]` can't replace what the record says was asked")
    if arm.group and not NAME.fullmatch(arm.group):
        wrong.append(f"{one.where}: `group` is lower case letters, digits and hyphens")
    if bool(arm.source) != bool(arm.instruction):
        wrong.append(f"{one.where}: an arm made from another names both `from` and `instruction`")
    if arm.next_turn and (not arm.source or arm.system_add or arm.ask_add or arm.holds_context):
        wrong.append(
            f"{one.where}: `next_turn` is of an arm made `from` another, and it holds what "
            "that arm held: it names no `system_add`, `ask_add` or `holds_context` of its own"
        )
    one.done()
    return arm


def _item(folder: Path, wrong: list[str]) -> Item:
    """Read one item: where it came from, what an arm holds of it and the person's line."""
    one = sheet(folder / "item.toml", wrong)
    context = one.text("context", "")
    real = one.table("real")
    item = Item(
        name=folder.name,
        source=one.text("from"),
        scenario=one.text("scenario", "all"),
        rung=one.text("rung", ""),
        context=_file(folder, context, one.where, wrong) if context else None,
        ask=one.text("ask"),
        private=one.flag("private", default=True),
        real=Real(_file(folder, real.text("piece"), real.where, wrong), real.text("maker").lower())
        if real.held
        else None,
        tree=work.tree(one, folder),
        tests=work.tests(one, folder),
        cut_from=one.text("cut_from", ""),
        cut=one.text("cut", ""),
    )
    if bool(item.cut_from) != bool(item.cut) or (item.cut and item.cut not in CUTS):
        wrong.append(
            f"{one.where}: an item cut from another names both `cut_from` and `cut`, which "
            f"is one of {', '.join(CUTS)}"
        )
    if not NAME.fullmatch(item.scenario) or (item.rung and not NAME.fullmatch(item.rung)):
        wrong.append(f"{one.where}: a scenario and a rung are lower case letters, digits, hyphens")
    real.done()
    one.done()
    return item


@dataclass
class _Rules:
    """The rules a measure is held to, and where each one left is argued."""

    where: str
    given: Sheet
    wrong: list[str]
    argued: list[tuple[str, str, str]]

    def left(self, rule: str, key: str) -> None:
        """Take a rule as left: argued where the file says why, wrong where it doesn't."""
        why = self.given.text(key, "")
        if why:
            self.argued.append((rule, self.where, why))
        else:
            self.wrong.append(f"{self.where}: {rule}; say why under its [argued] as `{key}`")


def _measure(one: Sheet, wrong: list[str], argued: list[tuple[str, str, str]]) -> Measure:
    """Read one measure, holding it to each rule it doesn't argue its way out of."""
    kind = one.text("kind")
    marks = one.table("marks")
    checks = one.table("checks")
    habits = one.table("habits")
    measure = Measure(
        name=one.text("name"),
        kind=kind,
        readers=one.texts("readers"),
        effort=one.text("effort", "medium"),
        max_tokens=one.whole("max_tokens", 20000),
        reader_is=one.text("reader_is", ""),
        marks={key: marks.text(key) for key in marks.held},
        checks={key: checks.text(key) for key in checks.held},
        orders=one.whole("orders", ORDERS),
        holds=one.texts("holds") or ("ask",),
        own_maker_counts=one.flag("own_maker_counts", default=False),
        capped_counts=one.flag("capped_counts", default=False),
        habits={key: habits.text(key) for key in habits.held},
        drafted_by=one.texts("drafted_by"),
        merged_by=one.text("merged_by", ""),
        graded_by=one.text("graded_by", ""),
        questions=one.whole("questions", 8),
        rungs=one.texts("rungs"),
        groups=one.texts("groups"),
        marks_by=one.texts("marks_by"),
        reads=one.text("reads", "text"),
    )
    rules = _Rules(f"measure {measure.name}", one.table("argued"), wrong, argued)
    wrong.extend(f"{one.where}: {said}" for said in _misshapen(measure))
    _held_to(measure, rules)
    rules.given.done()
    for name, pattern in measure.habits.items():
        try:
            re.compile(pattern)
        except re.error as why:
            wrong.append(f"{habits.where}: `{name}` isn't a pattern: {why}")
    marks.done()
    checks.done()
    habits.done()
    one.done()
    return measure


def _misshapen(measure: Measure) -> list[str]:
    """Say what a measure lacks of what its kind needs."""
    wrong = []
    if measure.kind not in KINDS:
        wrong.append(f"`kind` is one of {', '.join(KINDS)}")
    if not NAME.fullmatch(measure.name):
        wrong.append("`name` is lower case letters, digits and hyphens")
    if measure.kind not in {"counts", "tests"} and not measure.readers:
        wrong.append("`readers` names nobody to read")
    if measure.kind == "panel" and not (measure.reader_is and (measure.marks or measure.checks)):
        wrong.append("a panel says who its reader is and what it marks or checks")
    if measure.kind == "quiz" and not (measure.merged_by and measure.graded_by):
        wrong.append("a quiz says who merges its key and who grades")
    if measure.kind != "panel" and (measure.marks_by or measure.reads != "text"):
        wrong.append("only a panel says whose marks are tabled (`marks_by`) or what it `reads`")
    if measure.reads not in READS:
        wrong.append(f"`reads` is one of {', '.join(READS)}")
    if set(measure.marks_by) - set(measure.readers):
        wrong.append("`marks_by` names readers of the measure's own")
    return wrong


def _held_to(measure: Measure, rules: _Rules) -> None:
    """Hold a measure to each rule of its kind, taking one left as argued or as wrong."""
    if measure.kind == "panel" and measure.orders < ORDERS:
        rules.left("its readers meet the pieces in one order, never its mirror", "orders")
    if measure.kind == "quiz" and len(measure.drafted_by) < DRAFTERS:
        rules.left("its key is drafted by fewer than two models", "drafted_by")
    if measure.kind != "truth" and set(measure.holds) != {"ask"}:
        held = ", ".join(measure.holds)
        rules.left(f"its readers hold more than the person's line ({held})", "holds")
    if measure.own_maker_counts:
        rules.left("a reader's reading of its own maker's piece is counted", "own_maker_counts")
    if measure.capped_counts:
        rules.left("a run stopped at its cap is scored as if it had finished", "capped_counts")


def models_file(folder: Path, said: str | None) -> Path:
    """Give the file of models a trial reads: the one named, its own, or the account's."""
    if said:
        return Path(said)
    own = folder / "models.toml"
    if own.is_file():
        return own
    home = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    return home / "trial" / "models.toml"


def declared(folder: Path, models: str | None = None) -> tuple[Trial, list[str]]:
    """Read each file of a trial's folder, and give the trial with what is wrong inside them.

    What is wrong between the files is trial_held's to say, whose `read` is how a trial is
    read whole.
    """
    if not folder.is_dir():
        raise FailedError(NOT_FOUND, f"{folder} isn't a folder", "", "trial new DIR")
    wrong: list[str] = []
    argued: list[tuple[str, str, str]] = []
    top = sheet(folder / "trial.toml", wrong)
    frame = top.table("frame")
    good = top.table("good_enough")
    groups = top.table("groups")
    measures = [_measure(one, wrong, argued) for one in top.tables("measure")]
    arms = [_arm(path, folder, wrong) for path in _named(folder / "arms", ".toml", wrong)]
    items = [_item(path, wrong) for path in _named(folder / "items", "", wrong) if path.is_dir()]
    trial = Trial(
        folder=folder,
        name=top.text("name"),
        question=top.text("question"),
        primary=top.text("primary"),
        stop=top.text("stop"),
        repeats=top.whole("repeats", 1),
        seed=top.whole("seed", 1),
        frame_before=_text(folder, frame.text("before", ""), frame.where, wrong),
        frame_after=_text(folder, frame.text("after", ""), frame.where, wrong),
        calls_at_once=top.whole("calls_at_once", 8),
        models=_models(models_file(folder, models), wrong),
        arms={arm.name: arm for arm in arms},
        items={item.name: item for item in items},
        measures={measure.name: measure for measure in measures},
        argued=tuple(argued),
        heavy=work.heavy(top, folder),
        models_file=models_file(folder, models),
        frame_files=tuple(
            folder / said for said in (frame.text("before", ""), frame.text("after", "")) if said
        ),
        good=Good(good.text("measure"), good.number("at_least")) if good.held else None,
        public=top.texts("public"),
        grouped={name: groups.texts(name) for name in groups.held},
    )
    groups.done()
    good.done()
    frame.done()
    top.done()
    if len(measures) != len(trial.measures):
        wrong.append(f"{top.where}: two measures share a name")
    if not arms or not items or not measures:
        wrong.append(f"{folder}: a trial has at least one arm, one item and one measure")
    if trial.repeats < 1 or trial.calls_at_once < 1:
        wrong.append(f"{top.where}: `repeats` and `calls_at_once` are at least 1")
    return trial, wrong
