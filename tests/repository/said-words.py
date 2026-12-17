"""Hold every copy of the words a hypha's record is said in to one.

A hypha's record keeps the words it was first written with (a kind of
quest, a priority of driving), and each program that shows a record says
them in the mycelium's words (hypha, apical). A program's build reads no
other program's folder, so each keeps its own copy of the pairs, and a
copy that drifts makes two programs say one record two ways.

The first file named is the one the others are held to. Each other is
named as `json:PATH`, a file equal to it as JSON, as
`python:PATH:NAME:GROUP`, a Python file whose dict `NAME`, written as a
literal, equals the group `GROUP` of it, or as `keyed:PATH:GROUPS`, a
JSON file with one object whose keys are a group, a dash and the kept
word (`priority-driving`), held to the groups named, with commas
between. Each copy that differs is printed with the pairs it lacks, adds
or says otherwise.
"""

import ast
import json
import sys
from pathlib import Path

Pairs = dict[str, object]


def literal(source: str, name: str) -> Pairs | None:
    """Read the dict a Python file assigns to `name` as a literal, or nothing."""
    for node in ast.parse(source).body:
        if not isinstance(node, ast.Assign):
            continue
        if any(isinstance(to, ast.Name) and to.id == name for to in node.targets):
            held = ast.literal_eval(node.value)
            return held if isinstance(held, dict) else None
    return None


def keyed(tree: object, groups: list[str]) -> Pairs | None:
    """Read the one object whose keys are `GROUP-KEPT` as its groups, or nothing."""
    found: list[Pairs] = []

    def walk(under: object) -> None:
        if isinstance(under, dict):
            pairs: dict[str, dict[str, str]] = {}
            for key, said in under.items():
                group, dash, kept = str(key).partition("-")
                if dash and group in groups and isinstance(said, str):
                    pairs.setdefault(group, {})[kept] = said
            if pairs:
                found.append(dict(pairs))
            for inner in under.values():
                walk(inner)
        elif isinstance(under, list):
            for inner in under:
                walk(inner)

    walk(tree)
    return found[0] if len(found) == 1 else None


def differs(where: str, held: object, copy: object) -> list[str]:
    """Say each pair a copy lacks, adds or says otherwise, under where it sits."""
    if isinstance(held, dict) and isinstance(copy, dict):
        found: list[str] = []
        for key in sorted(held.keys() | copy.keys()):
            under = f"{where}.{key}" if where else str(key)
            if key not in copy:
                found.append(f"lacks {under}")
            elif key not in held:
                found.append(f"adds {under}")
            else:
                found.extend(differs(under, held[key], copy[key]))
        return found
    if held != copy:
        return [f"says {where} as {copy!r}, not {held!r}"]
    return []


def read(named: str, held: Pairs) -> tuple[str, object, object]:
    """Read one named copy: its path, what it is held to, and what it says."""
    form, _, rest = named.partition(":")
    if form == "json":
        return rest, held, json.loads(Path(rest).read_text())
    if form == "python":
        path, name, group = rest.split(":")
        return f"{path} {name}", held.get(group), literal(Path(path).read_text(), name)
    if form == "keyed":
        path, _, listed = rest.partition(":")
        groups = listed.split(",")
        to = {group: held.get(group) for group in groups}
        return path, to, keyed(json.loads(Path(path).read_text()), groups)
    why = f'"{named}" is no copy this reads: json:PATH, python:PATH:NAME:GROUP or keyed:PATH:GROUPS'
    raise SystemExit(why)


def drift(held: Pairs, copies: list[str]) -> list[str]:
    """Say each copy that differs from what it is held to, with how."""
    found: list[str] = []
    for named in copies:
        where, to, copy = read(named, held)
        if copy is None:
            found.append(f"{where} holds no such words.")
            continue
        found.extend(f"{where} {how}." for how in differs("", to, copy))
    return found


# A stand-in for what is held and one for each way a copy drifts, so the
# check is seen to refuse each before it passes the real copies.
HELD: Pairs = {"priority": {"driving": "apical", "bench": "sclerotial"}}
DRIFTS: list[tuple[str, Pairs, str]] = [
    ("a pair left out", {"priority": {"driving": "apical"}}, "lacks priority.bench"),
    (
        "a pair added",
        {"priority": {"driving": "apical", "bench": "sclerotial", "someday": "latent"}},
        "adds priority.someday",
    ),
    (
        "a word said otherwise",
        {"priority": {"driving": "leading", "bench": "sclerotial"}},
        "says priority.driving as 'leading', not 'apical'",
    ),
    ("a group left out", {}, "lacks priority"),
]


def refuses() -> list[str]:
    """Say each stand-in drift the check lets by, and a stand-in copy it wrongly refuses."""
    found = [
        f"the check lets by {what}."
        for what, copy, how in DRIFTS
        if differs("", HELD, copy) != [how]
    ]
    if differs("", HELD, json.loads(json.dumps(HELD))):
        found.append("the check refuses a copy equal to what it is held to.")
    source = 'SAID = {"driving": "apical", "bench": "sclerotial"}\n'
    if literal(source, "SAID") != HELD["priority"] or literal(source, "OTHER") is not None:
        found.append("the check misreads a Python file's dict.")
    rows = {
        "said": {
            "open": "{open} open",
            "priority-driving": "apical",
            "priority-bench": "sclerotial",
        }
    }
    twice = {"things": [rows, rows]}
    if keyed({"things": [rows]}, ["priority"]) != HELD or keyed(twice, ["priority"]) is not None:
        found.append("the check misreads a file's keyed words.")
    return found


def main(argv: list[str]) -> None:
    """Fail, printing each difference, where a copy differs from the first file."""
    held = json.loads(Path(argv[0]).read_text())
    found = refuses() + drift(held, argv[1:])
    for line in found:
        print(line)
    if found:
        sys.exit(1)


if __name__ == "__main__":
    main(sys.argv[1:])
