"""Hold Qt's build to compiling each QML file only once what the file imports is made.

modules/quickshell/checks/qt.nix runs this over the build graph (build.ninja) of the shell's
own qtdeclarative, configured and not built. Qt compiles each of its QML files ahead of time
(qmlcachegen), and that step reads two things of every module the file imports: the module's type
file (its .qmltypes, which says its C++ types) and its QML files as copied beside it. With either
not made yet the step fails nothing and says nothing: it compiles fewer of the file's functions.
Qt's graph made a module wait only for the modules it links, so a file importing any other saw it
in one build and not in the next, and the libraries built differed from build to build
(NixOS/nixpkgs issue 463706).

For each step this follows the file's own module, by the qmldir its step names, whether that
is among Qt's modules or kept beside a tool, where the step compiling its files reads it
whether an import would find it or not, and the module every file imports unasked. A module
is followed through its qmldir as qmlcachegen's importer does (its `import`, `depends` and
`default import` lines, never an `optional import`), and through the imports written in its
own QML files, the compiled file among them, which the importer reads with a file once a type
of it is used; each module so reached is followed in turn. Every file is followed, used or
not, so this asks for a wait the step may not need and never misses one it does. It asks, of
each thing a module built in this tree makes, whether the step waits for it. A wait is any path
through the graph, an order-only one included, which is the kind a target's dependency gives
each of its commands and all a build from nothing needs. A thing made only after the step is
passed by: the step never sees it, the same in every build, which is Qt's own circle between a
style and its implementation. Any other the step doesn't wait for is refused, with the line
that would name the wait in
modules/quickshell/qtdeclarative-qml-compiled-after-what-it-imports.patch.

A graph this can't read is refused as well, since one it found nothing in would otherwise pass
as one in order: one with no step, a step compiling other than one file or naming no qmldir, a
compiled file its own module's copy step doesn't name, no module's type file or copied files
found, a module with no qmldir written, a module name two qmldirs give, since an import of it
is followed to one alone, a module imported that nothing found makes the type
file or the QML files of, the module of the language among those, a wait lacked in a folder
holding other than one module, a qmldir naming QML files no command found copies, a file
importing a folder by its path, its own folder aside while every file in it is its own
module's, an import written as neither a name nor a path in quotes, a file named that can't be
read, and, given ninja's order, compiles in it other than the steps read here. The order and
the steps are both found by the name of what a compile writes, so one Qt came to write under
another name is in neither; what holds the reader then is Qt as it comes, which it must refuse
for each wait the patch names (qt-as-it-comes.sh).
"""

from __future__ import annotations

import re
import sys
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable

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
# The module holding the types of the language, which the importer reads for every file.
BUILTIN = "QML"
# The words a qmldir line the importer follows opens with, the module coming after them. A
# line opening with `optional` is one the importer passes by.
FOLLOWED = {"import", "depends", "default"}
# Where a QML file's import opens: at the start of a line, or after the `;` or the comment
# that ends what came before it.
OPENS = r"(?:^|;|\*/)\s*import\b"
IMPORT = re.compile(OPENS, re.MULTILINE)
# Its import of a module by name, and of a file or folder by its path in either kind of quote.
NAMED = re.compile(OPENS + r"\s*([A-Za-z][\w.]*)", re.MULTILINE)
QUOTED = re.compile(OPENS + r"""\s*(?:"([^"]*)"|'([^']*)')""", re.MULTILINE)
# How ninja's order names a compile it would run: by what the step writes first.
RUN = re.compile(r"Generating (\S*\.rcc/qmlcache/\S*_qml\.cpp)(?:,|$)")

type Graph = dict[str, set[str]]
type Things = dict[tuple[str, str], tuple[str, str]]
type Step = tuple[str, str, list[str]]


class UnreadError(Exception):
    """What of the graph or a file it names can't be read, as the refusal says it."""


def text(file: Path, errors: str = "strict") -> str:
    """Give what a file the graph names holds, a byte-order mark at its start left out."""
    try:
        return file.read_text("utf-8-sig", errors=errors)
    except (OSError, UnicodeError) as error:
        message = f"{file} can't be read: {error}"
        raise UnreadError(message) from error


def words(side: str) -> list[str]:
    """Split one side of a ninja build line into its paths, a `$ ` being a space in a path."""
    return [word.replace("\0", " ") for word in side.replace("$ ", "\0").split()]


def graph(build: Path) -> Graph:
    """Give each output of build.ninja with everything it names as built before it.

    What a line names after `|@` is only asked for along with its outputs and never waited for.
    """
    here = f"{build}/"
    before: Graph = defaultdict(set)
    said = text(build / "build.ninja", errors="replace")
    for line in said.replace("$\n", "").splitlines():
        found = re.match(r"build (.*?): \S+(.*)$", line)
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


def made(before: Graph) -> Things:
    """Give each module built in this tree and thing it makes: what to wait for, and its target.

    A type file is waited for itself, since a module linking another waits for the file and
    never for the target that only names it. A target naming other than one type file is passed
    by here, and refused once a step reads the module nothing was then found to make.
    """
    things = {}
    for target, inputs in before.items():
        if not target.endswith(TYPES) or "/CMakeFiles/" in target:
            continue
        files = [one for one in inputs if one.endswith(".qmltypes")]
        if len(files) != 1:
            continue
        module = module_of(files[0])
        things[module, KINDS[0]] = (files[0], Path(target).name)
        copies = target.removesuffix(TYPES) + COPIES
        if copies in before:
            things[module, KINDS[1]] = (copies, Path(copies).name)
    return things


def owners(before: Graph) -> dict[str, list[str]]:
    """Give each folder of the build the modules it holds, each by the name of its target."""
    found = defaultdict(list)
    for target in before:
        if target.endswith(COPIES) and "/" in target and "/CMakeFiles/" not in target:
            found[str(Path(target).parent)].append(Path(target).name.removesuffix(COPIES))
    return found


def module_of(file: str) -> str:
    """Give the module whose folder of the build a file is in.

    One among Qt's modules is named as an import names it. A tool's own QML files are a module
    kept beside the tool, apart from where an import is looked for, and it is named here by
    the path of its qmldir.
    """
    folder = str(Path(file).parent)
    if file.startswith(MODULES):
        return folder[len(MODULES) :].replace("/", ".")
    return f"{folder}/qmldir"


def where(module: str) -> str:
    """Give where in the build a module's qmldir is written, however the module is named."""
    return module if module.endswith("/qmldir") else f"{MODULES}{module.replace('.', '/')}/qmldir"


def apart(build: Path, things: Things) -> tuple[dict[str, str], list[str]]:
    """Give each module kept apart from Qt's modules by the name its qmldir gives it.

    An import names a module by that name wherever its qmldir is kept, so should one find a
    tool's module it is followed there, and not passed by as a module this tree doesn't build.
    A name two qmldirs give is said, one of Qt's own modules among them, since an import of it
    followed to either would leave the other's things unasked for.
    """
    found: dict[str, str] = {}
    unread = []
    for module in sorted({module for module, _ in things if module.endswith("/qmldir")}):
        said = text(build / module).split("\n") if (build / module).exists() else []
        lines = [words for words in map(str.split, said) if words[:1] == ["module"] and words[1:]]
        for name in [words[1] for words in lines[:1]]:
            other = where(name) if (build / where(name)).exists() else found.get(name)
            if other:
                unread.append(f"{module} and {other} both name the module {name}")
            found[name] = module
    return found, unread


def named(source: Path) -> list[str]:
    """Give the modules a QML file imports by name."""
    return NAMED.findall(text(source))


def quoted(source: Path) -> tuple[list[str], list[str]]:
    """Give the paths a QML file imports, and say when it holds an import written another way."""
    said = text(source)
    paths = [one or other for one, other in QUOTED.findall(said)]
    if len(IMPORT.findall(said)) == len(NAMED.findall(said)) + len(paths):
        return paths, []
    return paths, [f"{source.name} holds an import that is neither a name nor a path in quotes"]


def beside(build: Path, modules: Iterable[set[str]]) -> list[str]:
    """Say each import by a path, among each module's files, that brings files nothing follows.

    A script brings no module. A file's own folder, imported as ".", brings the QML files in
    it, each followed already when it is a file of the same module, since a module's files are
    all followed for each of them. Any other folder is refused, since its files are read from
    where no module of the graph says.
    """
    unread = []
    for files in modules:
        known = {(build / one).resolve() for one in files}
        for source in sorted(build / one for one in files):
            paths, odd = quoted(source)
            unread += odd
            for path in paths:
                if path.endswith((".js", ".mjs")):
                    continue
                if path != ".":
                    said = f'{source.name} imports the folder "{path}", which nothing here follows'
                    unread.append(said)
                    continue
                unread += [
                    f"{source.name} imports its own folder, where {other.name} is no file of "
                    "its module"
                    for other in sorted(source.parent.glob("*.qml"))
                    if other.resolve() not in known
                ]
    return unread


def brought(qmldir: Path) -> list[str]:
    """Give the modules a qmldir brings: those its lines import as the importer follows them."""
    names = []
    for line in text(qmldir).splitlines():
        said = line.split()
        if len(said) > 1 and said[0] in FOLLOWED:
            names += [word for word in said if word not in FOLLOWED][:1]
    return names


def copiers(before: Graph, copies: str) -> set[str]:
    """Give the commands under a copy target that copy QML files: each naming one to copy."""
    near = {copies, *before.get(copies, ())}
    return {node for node in near if any(one.endswith(".qml") for one in before.get(node, ()))}


def copied(before: Graph, copies: str) -> set[str]:
    """Give the QML files the commands under a copy target name as theirs to copy."""
    return {one for node in copiers(before, copies) for one in before[node] if one.endswith(".qml")}


def kept(before: Graph, things: Things) -> dict[str, set[str]]:
    """Give each module its own QML files, which the step that copies them names as its inputs."""
    return {
        module: copied(before, copies)
        for (module, thing), (copies, _) in things.items()
        if thing == KINDS[1]
    }


def written(build: Path, files: dict[str, set[str]]) -> dict[str, list[str]]:
    """Give each module the modules its own QML files import by name."""
    return {
        module: sorted({name for one in found for name in named(build / one)})
        for module, found in files.items()
    }


def strays(steps: list[Step], files: dict[str, set[str]]) -> list[str]:
    """Say each compiled QML file that its own module's copy step doesn't name.

    A module's files are known only by its copy step, so a graph that names them elsewhere would
    give a module no files, and what those files import would go unfollowed without a word.
    """
    return [
        f"{Path(source).name} isn't among the QML files {module_of(one)} copies"
        for _, source, qmldirs in steps
        for one in qmldirs
        if source not in files.get(module_of(one), ())
    ]


def imported(
    build: Path, first: Iterable[str], files: dict[str, list[str]], tools: dict[str, str]
) -> set[str]:
    """Give each of the modules named first that this tree holds, and each module those bring.

    A module brings what its qmldir imports and what its own QML files import. One of those
    kept apart from Qt's modules is found by the name its qmldir gives it.
    """
    names = list(first)
    seen: set[str] = set()
    while names:
        name = names.pop()
        name = tools.get(name, name)
        qmldir = build / where(name)
        if name in seen or not qmldir.exists():
            continue
        seen.add(name)
        names += [*files.get(name, []), *brought(qmldir)]
    return seen


def compiles(before: Graph) -> tuple[list[str], list[Step]]:
    """Say which steps can't be read, and give each other's output, QML file and qmldirs."""
    unread, steps = [], []
    for output, inputs in sorted(before.items()):
        if COMPILED not in output or not output.endswith("_qml.cpp"):
            continue
        sources = sorted(one for one in inputs if one.endswith(".qml"))
        qmldirs = sorted(one for one in inputs if one.endswith("/qmldir"))
        if len(sources) != 1:
            unread.append(f"{output} compiles {len(sources)} QML files")
        elif not qmldirs:
            unread.append(f"{output} names no qmldir")
        else:
            steps.append((output, sources[0], qmldirs))
    if not steps:
        unread.append("no ahead-of-time compile of one QML file found")
    return unread, steps


def unfound(build: Path, things: Things, files: dict[str, set[str]]) -> list[str]:
    """Say what of the modules this tree builds wasn't found, before any step is asked of them.

    The module of the language is asked for by name, since every file imports it and one this
    looked for in the wrong place would be passed by for every file at once. A module is
    followed by its qmldir, so one not written by now would be passed by unseen. A module's
    files are those its copy commands name, so a qmldir naming QML files where no such command
    was found is a module whose files, and what they import, would go unfollowed.
    """
    found = {thing for _, thing in things}
    unread = [
        *(f"no module's {thing} found" for thing in KINDS if thing not in found),
        *(
            f"nothing found makes the {thing} of {BUILTIN}"
            for thing in KINDS
            if (BUILTIN, thing) not in things
        ),
    ]
    for module in sorted({module for module, _ in things}):
        qmldir = build / where(module)
        if not qmldir.exists():
            unread.append(f"{where(module)} isn't written yet")
        elif files.get(module) == set() and re.search(r"\.qml(?:\s|$)", text(qmldir)):
            unread.append(f"{where(module)} names QML files no command found copies")
    return unread


def settled(before: Graph, things: Things) -> dict[str, set[str]]:
    """Give each thing made every node that needs no wait for it named.

    Those are the nodes that wait for it already, by any path, and the nodes it is made only
    after. A type file is written by its own command. A module's QML files are copied by the
    commands under its copy target, which only gathers them, so a node is passed by only when
    every such command waits for it: the target reaching the node some other way says nothing
    of when the files are copied. A target with no such command copies nothing, and is read as
    itself.
    """
    after: Graph = defaultdict(set)
    for output, inputs in before.items():
        for one in inputs:
            after[one].add(output)
    found = {}
    for (_, thing), (read, _) in things.items():
        puts = (copiers(before, read) if thing == KINDS[1] else set()) or {read}
        late = set.intersection(*(reached(node, before) for node in puts))
        found[read] = reached(read, after) | late
    return found


def unwaited(build: Path) -> tuple[list[str], list[str], dict[tuple[str, str], list[str]]]:
    """Say what of the graph can't be read, what each step writes, and each wait they lack."""
    before = graph(build)
    things = made(before)
    holders = owners(before)
    own = kept(before, things)
    odd, steps = compiles(before)
    tools, clashes = apart(build, things)
    unread = [*odd, *unfound(build, things, own), *strays(steps, own), *beside(build, own.values())]
    unread += clashes
    files = written(build, own)
    done = settled(before, things)
    lacking = defaultdict(list)
    for output, source, qmldirs in steps:
        folder = output.split(COMPILED)[0]
        held = holders.get(folder, [])
        # What the file itself imports comes with its own module, whose files it is among. Its
        # own module is asked of whether its qmldir is found or not, so one this looked for in
        # the wrong place is refused for the things nothing was found to make.
        first = {module_of(one) for one in qmldirs}
        asked = imported(build, [BUILTIN, *first], files, tools) | first
        for module, thing in product(sorted(asked), KINDS):
            read, target = things.get((module, thing), ("", ""))
            if not read:
                unread.append(f"nothing found makes the {thing} of {module}")
            elif output in done[read]:
                continue
            elif len(held) == 1:
                lacking[held[0], target].append(f"{Path(source).name} reads {module}'s {thing}")
            else:
                unread.append(
                    f"{folder} holds {len(held)} modules, so which must wait for {target} "
                    "can't be named"
                )
    return sorted(set(unread)), [output for output, _, _ in steps], lacking


def disorder(order: Path, outputs: list[str]) -> list[str]:
    """Say when ninja's order, as `ninja -n` printed it, runs other than the compiles read.

    The graph is read here by its lines and by ninja as it would build it, so a compile either
    missed is said, by the name of the file it writes, which is all the order says of where:
    the same name written in two folders is told apart only by how often it is run. With none
    in the order its opening lines are said instead, since ninja asked for the order of a
    graph it would first write again gives none and fails nothing, and the lines tell that
    from compiles named some other way.
    """
    lines = text(order, errors="replace").splitlines()
    run = Counter(Path(found[1]).name for found in map(RUN.search, lines) if found)
    read = Counter(Path(output).name for output in outputs)
    if run == read:
        return []
    counts = f"{run.total()} compiles of a QML file, and its graph read here has {read.total()}"
    if not run:
        return [f"ninja would run {counts}", "ninja's order began:", *lines[:20]]
    return [
        f"ninja would run {counts}",
        *(f"ninja alone would write {name}" for name in sorted((run - read).elements())),
        *(f"the graph read here alone writes {name}" for name in sorted((read - run).elements())),
    ]


def main() -> int:
    """Say each wait Qt's build graph lacks, and fail on any, or on a graph it can't read.

    Given ninja's order as a second argument, the compiles in it are held to those read.
    """
    build = Path(sys.argv[1]).resolve()
    try:
        unread, steps, lacking = unwaited(build)
        for order in sys.argv[2:3]:
            unread += disorder(Path(order), steps)
    except UnreadError as error:
        unread, steps, lacking = [str(error)], [], {}
    if unread:
        print("\n".join(["Qt's build graph isn't as this reads it:", *unread]), file=sys.stderr)
        return 1
    if not lacking:
        print(f"each of Qt's {len(steps)} QML files is compiled after what it imports")
        return 0
    for (owner, target), files in sorted(lacking.items()):
        print(f"{owner} never waits for {target}: {min(files)}, as do {len(files) - 1} more")
    print("\nThe waits to name in qtdeclarative-qml-compiled-after-what-it-imports.patch:")
    for owner in sorted({owner for owner, _ in lacking}):
        targets = sorted(target for one, target in lacking if one == owner)
        print(f"qt_internal_qml_compiles_after({owner}\n    {'\n    '.join(targets)}\n)")
    print(f"\n{len(lacking)} waits are missing, so Qt's libraries differ from build to build.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
