"""Hold Qt's build to compiling each QML file only once what the file imports is made.

modules/quickshell/checks/qt.nix runs this over the build graph (build.ninja) of the shell's
own qtdeclarative, configured and not built. Qt compiles each of its QML files ahead of time
(qmlcachegen), and that step reads two things of every module the file imports: the module's type
file (its .qmltypes, which says its C++ types) and its QML files as copied beside it. With either
not made yet the step fails nothing and says nothing: it compiles fewer of the file's functions.
Qt's graph made a module wait only for the modules it links, so a file importing any other saw it
in one build and not in the next, and the libraries built differed from build to build
(NixOS/nixpkgs issue 463706).

For each step this follows the file's imports, and the module every file imports unasked,
through each module's qmldir as qmlcachegen's
importer does (its `import`, `depends` and `default import` lines, never a plain `optional
import`), and through the imports written in each such module's own QML files, which the
importer reads with a file once a type of it is used. Every file is followed, used or not, so
this asks for a wait the step may not need and never misses one it does. It asks, of each thing
a module built in this tree makes, whether the step waits for it. A wait is any path through
the graph, an order-only one included, which is the kind a target's dependency gives each of
its commands and all a build from nothing needs. A thing that itself waits for the step is
passed by: the step never sees it, the same in every build, which is Qt's own circle between a
style and its implementation. Any other the step doesn't wait for is refused, with the line
that would name the wait in
modules/quickshell/qtdeclarative-qml-compiled-after-what-it-imports.patch.

A graph this can't read is refused as well, since one it found nothing in would otherwise pass
as one in order: one with no step, a step compiling other than one file or naming no qmldir, a
compiled file its own module's copy step doesn't name, no module's type file or copied files
found, a module with no qmldir written, or a module imported whose type file nothing found
makes.
"""

from __future__ import annotations

import re
import sys
from collections import defaultdict
from pathlib import Path

# Where Qt's build puts each module: its qmldir, its type file and its copied QML files.
MODULES = "lib/qt-6/qml/"
# The folder a step's output is in, which with its ending, the QML file's name and _qml.cpp,
# is how a step is told from every other command.
COMPILED = "/.rcc/qmlcache/"
# The targets Qt's build names for the two things a module makes.
TYPES = "_qmltyperegistration"
COPIES = "_copy_qml"
# The two things, as a refusal names them.
KINDS = ("type file", "QML files")
# The qmldir lines the importer follows, and the words of such a line that aren't the module.
# The module holding the types of the language, which the importer reads for every file.
BUILTIN = "QML"
FOLLOWED = {"import", "depends", "default"}
WORDS = {"import", "depends", "default", "optional"}

type Graph = dict[str, set[str]]


def words(text: str) -> list[str]:
    """Split one side of a ninja build line into its paths, a `$ ` being a space in a path."""
    return [word.replace("\0", " ") for word in text.replace("$ ", "\0").split()]


def graph(build: Path) -> Graph:
    """Give each output of build.ninja with everything it names as built before it.

    What a line names after `|@` is only asked for along with its outputs and never waited for.
    """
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
                if word not in {"|", "||"}
            ]
            for side in (found[1], found[2].split(" |@ ")[0])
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
    never for the target that only names it. A target naming other than one type file is passed
    by here, and refused once a step imports the module nothing was then found to make.
    """
    things = {}
    for target, inputs in before.items():
        if not target.endswith(TYPES) or "/CMakeFiles/" in target:
            continue
        files = [one for one in inputs if one.startswith(MODULES) and one.endswith(".qmltypes")]
        if len(files) != 1:
            continue
        module = module_of(files[0])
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


def module_of(file: str) -> str:
    """Give the module whose folder of the build a file is in, as an import names it."""
    return str(Path(file).parent)[len(MODULES) :].replace("/", ".")


def named(source: Path) -> list[str]:
    """Give the modules a QML file imports by name."""
    return re.findall(r"^\s*import\s+([A-Za-z][\w.]*)", source.read_text("utf-8"), re.MULTILINE)


def copied(before: Graph, things: dict[tuple[str, str], tuple[str, str]]) -> dict[str, set[str]]:
    """Give each module its own QML files, which the step that copies them names as its inputs."""
    files = {}
    for (module, thing), (copies, _) in things.items():
        if thing == "QML files":
            near = {copies, *before.get(copies, ())}
            files[module] = {
                one for node in near for one in before.get(node, ()) if one.endswith(".qml")
            }
    return files


def written(build: Path, files: dict[str, set[str]]) -> dict[str, list[str]]:
    """Give each module the modules its own QML files import by name."""
    return {
        module: sorted({name for one in found for name in named(build / one)})
        for module, found in files.items()
    }


def strays(steps: list[tuple[str, str, list[str]]], files: dict[str, set[str]]) -> list[str]:
    """Say each compiled QML file that its own module's copy step doesn't name.

    A module's files are known only by its copy step, so a graph that names them elsewhere would
    give a module no files, and what those files import would go unfollowed without a word.
    """
    return [
        f"{Path(source).name} isn't among the QML files {module} copies"
        for _, source, own in steps
        for module in map(module_of, own)
        if source not in files.get(module, ())
    ]


def imported(build: Path, first: list[str], files: dict[str, list[str]]) -> set[str]:
    """Give each of the modules named first that this tree holds, and each module those bring.

    A module brings what its qmldir imports and what its own QML files import.
    """
    names = list(first)
    seen: set[str] = set()
    while names:
        name = names.pop()
        qmldir = build / MODULES / name.replace(".", "/") / "qmldir"
        if name in seen or not qmldir.exists():
            continue
        seen.add(name)
        names += files.get(name, [])
        for line in qmldir.read_text("utf-8").splitlines():
            said = line.split()
            if len(said) > 1 and said[0] in FOLLOWED and (said[0] != "default" or "import" in said):
                names += [word for word in said if word not in WORDS][:1]
    return seen


def compiles(before: Graph) -> tuple[list[str], list[tuple[str, str, list[str]]]]:
    """Say which steps can't be read, and give each other's output, QML file and own qmldir."""
    unread, steps = [], []
    for output, inputs in sorted(before.items()):
        if COMPILED not in output or not output.endswith("_qml.cpp"):
            continue
        sources = sorted(one for one in inputs if one.endswith(".qml"))
        own = sorted(one for one in inputs if one.startswith(MODULES) and one.endswith("/qmldir"))
        if len(sources) != 1:
            unread.append(f"{output} compiles {len(sources)} QML files")
        elif not any(one.endswith("/qmldir") for one in inputs):
            unread.append(f"{output} names no qmldir")
        else:
            steps.append((output, sources[0], own))
    if not steps:
        unread.append("no ahead-of-time compile of one QML file found")
    return unread, steps


def unwaited(build: Path) -> tuple[list[str], int, dict[tuple[str, str], list[str]]]:
    """Say what of the graph can't be read, count its steps, and give each wait they lack."""
    before = graph(build)
    after: Graph = defaultdict(set)
    for output, inputs in before.items():
        for one in inputs:
            after[one].add(output)
    things = made(before)
    waiting = {read: reached(read, after) for read, _ in things.values()}
    needs = {read: reached(read, before) for read, _ in things.values()}
    modules = owners(before)
    found = {thing for _, thing in things}
    unread = [f"no module's {thing} found" for thing in KINDS if thing not in found]
    # A module is followed by its qmldir, so one not written by now would be passed by unseen.
    unread += [
        f"{module} has no qmldir yet"
        for module, _ in things
        if not (build / MODULES / module.replace(".", "/") / "qmldir").exists()
    ]
    kept = copied(before, things)
    files = written(build, kept)
    odd, steps = compiles(before)
    lacking = defaultdict(list)
    for output, source, own in steps:
        folder = output.split(COMPILED)[0]
        first = [BUILTIN, *named(build / source), *(module_of(one) for one in own)]
        for module in sorted(imported(build, first, files)):
            if (module, "type file") not in things:
                unread.append(f"nothing found makes the type file of {module}")
            for thing in KINDS:
                read, target = things.get((module, thing), ("", ""))
                if read and output not in waiting[read] and output not in needs[read]:
                    wait = (modules.get(folder, folder), target)
                    lacking[wait].append(f"{Path(source).name} reads {module}'s {thing}")
    return sorted({*unread, *odd, *strays(steps, kept)}), len(steps), lacking


def main() -> int:
    """Say each wait Qt's build graph lacks, and fail on any, or on a graph it can't read."""
    build = Path(sys.argv[1]).resolve()
    unread, steps, lacking = unwaited(build)
    if unread:
        print("\n".join(["Qt's build graph isn't as this reads it:", *unread]), file=sys.stderr)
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
