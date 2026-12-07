"""Hold Qt's build to compiling each QML file only once what the file imports is made.

modules/quickshell/checks/shell.nix runs this over the build graph (build.ninja) of the shell's
own qtdeclarative, configured and not built. Qt compiles each of its QML files ahead of time
(qmlcachegen), and that step reads two things of every module the file imports: the module's type
file (its .qmltypes, which says its C++ types) and its QML files as copied beside it. With either
not made yet the step fails nothing and says nothing: it compiles fewer of the file's functions.
Qt's graph made a module wait only for the modules it links, so a file importing any other saw it
in one build and not in the next, and the libraries built differed from build to build
(NixOS/nixpkgs#463706).

For each step this follows the file's imports through each module's qmldir as qmlcachegen's
importer does (its `import`, `depends` and `default import` lines, never a plain `optional
import`) and asks, of each thing a module built in this tree makes, whether the step waits for
it. A thing that itself waits for the step is passed by: the step never sees it, the same in every
build, which is Qt's own circle between a style and its implementation. Any other the step
doesn't wait for is refused, with the line that would name the wait in
modules/quickshell/qtdeclarative-qml-compiled-after-what-it-imports.patch.
"""

from __future__ import annotations

import re
import sys
from collections import defaultdict
from pathlib import Path

# Where Qt's build puts each module: its qmldir, its type file and its copied QML files.
MODULES = "lib/qt-6/qml/"
# What a step's output is named by, which is how a step is told from every other command.
COMPILED = "/.rcc/qmlcache/"
# The targets Qt's build names for the two things a module makes.
TYPES = "_qmltyperegistration"
COPIES = "_copy_qml"
# The qmldir lines the importer follows, and the words of such a line that aren't the module.
FOLLOWED = {"import", "depends", "default"}
WORDS = {"import", "depends", "default", "optional"}

type Graph = dict[str, set[str]]


def words(text: str) -> list[str]:
    """Split one side of a ninja build line into its paths, a `$ ` being a space in a path."""
    return [word.replace("\0", " ") for word in text.replace("$ ", "\0").split()]


def graph(build: Path) -> Graph:
    """Give each output of build.ninja with everything it names as built before it."""
    here = f"{build}/"
    before: Graph = defaultdict(set)
    text = (build / "build.ninja").read_text(encoding="utf-8", errors="replace")
    for line in text.replace("$\n", "").splitlines():
        found = re.match(r"build (.*?[^$]): \S+(.*)$", line)
        if not found:
            continue
        outputs, inputs = (
            [
                word.replace("${cmake_ninja_workdir}", "").removeprefix(here)
                for word in words(side)
                if word not in {"|", "||", "|@"}
            ]
            for side in found.groups()
        )
        for output in outputs:
            before[output].update(inputs)
    return before


def reached(start: str, edges: Graph) -> set[str]:
    """Give everything edges lead to from start, start included."""
    seen, left = {start}, [start]
    while left:
        for found in edges.get(left.pop(), ()):
            if found not in seen:
                seen.add(found)
                left.append(found)
    return seen


def made(before: Graph) -> dict[tuple[str, str], tuple[str, str]]:
    """Give each module built in this tree and thing it makes: what to wait for, and its target.

    A type file is waited for itself, since a module linking another waits for the file and
    never for the target that only names it.
    """
    things = {}
    for target, inputs in before.items():
        if not target.endswith(TYPES) or "/CMakeFiles/" in target:
            continue
        files = [one for one in inputs if one.startswith(MODULES) and one.endswith(".qmltypes")]
        if not files:
            continue
        module = str(Path(files[0]).parent)[len(MODULES) :].replace("/", ".")
        things[module, "type file"] = (files[0], Path(target).name)
        copies = target.removesuffix(TYPES) + COPIES
        if copies in before:
            things[module, "QML files"] = (copies, Path(copies).name)
    return things


def owners(before: Graph) -> dict[str, str]:
    """Give each folder of the build that holds one module, with that module's target."""
    found = defaultdict(list)
    for target in before:
        if target.endswith(COPIES) and "/" in target and "/CMakeFiles/" not in target:
            found[str(Path(target).parent)].append(Path(target).name.removesuffix(COPIES))
    return {folder: names[0] for folder, names in found.items() if len(names) == 1}


def imported(build: Path, source: Path, own: list[str]) -> set[str]:
    """Give every module a QML file imports, and each module those bring with them.

    Its own module is one of them, imported by every file in it without being named.
    """
    names = re.findall(r"^\s*import\s+([A-Za-z][\w.]*)", source.read_text("utf-8"), re.MULTILINE)
    names += [str(Path(one).parent)[len(MODULES) :].replace("/", ".") for one in own]
    seen: set[str] = set()
    while names:
        name = names.pop()
        qmldir = build / MODULES / name.replace(".", "/") / "qmldir"
        if name in seen or not qmldir.exists():
            continue
        seen.add(name)
        for line in qmldir.read_text("utf-8").splitlines():
            said = line.split()
            if len(said) > 1 and said[0] in FOLLOWED and (said[0] != "default" or "import" in said):
                names += [word for word in said if word not in WORDS][:1]
    return seen


def unwaited(build: Path) -> tuple[int, dict[tuple[str, str], list[str]]]:
    """Count the steps, and give each target and wait it lacks with the files that lack it."""
    before = graph(build)
    after: Graph = defaultdict(set)
    for output, inputs in before.items():
        for one in inputs:
            after[one].add(output)
    things = made(before)
    waiting = {read: reached(read, after) for read, _ in things.values()}
    needs = {read: reached(read, before) for read, _ in things.values()}
    modules = owners(before)
    steps = 0
    lacking = defaultdict(list)
    for output, inputs in list(before.items()):
        sources = [one for one in inputs if one.endswith(".qml")]
        if COMPILED not in output or not output.endswith(".cpp") or not sources:
            continue
        steps += 1
        folder = output.split(COMPILED)[0]
        own = [one for one in inputs if one.startswith(MODULES) and one.endswith("/qmldir")]
        for module in imported(build, build / sources[0], own):
            for thing in ("type file", "QML files"):
                read, target = things.get((module, thing), ("", ""))
                if read and output not in waiting[read] and output not in needs[read]:
                    wait = (modules.get(folder, folder), target)
                    lacking[wait].append(f"{Path(sources[0]).name} reads {module}'s {thing}")
    return steps, lacking


def main() -> int:
    """Say each wait Qt's build graph lacks, and fail on any, or on a graph with no step read."""
    build = Path(sys.argv[1]).resolve()
    steps, lacking = unwaited(build)
    if not steps:
        print("no ahead-of-time compile of a QML file was found in build.ninja", file=sys.stderr)
        return 1
    if not lacking:
        print(f"each of Qt's {steps} QML files is compiled after what it imports")
        return 0
    for (owner, target), files in sorted(lacking.items()):
        print(f"{owner} never waits for {target}: {min(files)}, as do {len(files) - 1} more")
    print("\nThe waits to name in qtdeclarative-qml-compiled-after-what-it-imports.patch:")
    owners = sorted({owner for owner, _ in lacking})
    for owner in owners:
        targets = sorted(target for one, target in lacking if one == owner)
        print(f"qt_internal_qml_compiles_after({owner}\n    {'\n    '.join(targets)}\n)")
    print(f"\n{len(lacking)} waits are missing, so Qt's libraries differ from build to build.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
