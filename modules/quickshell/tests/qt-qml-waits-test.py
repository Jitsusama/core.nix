"""What of Qt's build graph is refused as a QML file compiled before its imports (qt_qml_waits.py).

The check of the shell's own Qt runs the reader over one graph, which it passes, so a reader
that had stopped following an import, or took a graph it found nothing in for one in order,
would pass there unseen; here it reads graphs written by hand, each lacking one thing. The
graph Qt itself comes with, which lacks its waits, is read by
qt-as-it-comes-is-refused-for-its-waits.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import pytest
from qt_qml_waits import UnreadError, main, unwaited

if TYPE_CHECKING:
    from pathlib import Path

# Where Qt's build puts each module, as the reader finds one.
MODULES = "lib/qt-6/qml"
# The module whose file is compiled, the one that file imports, and one only that one brings,
# named in two parts as most of Qt's are, and the one every file imports unasked.
SHOWN = "Shown"
DRAWN = "Drawn"
DEEP = "Far.Deep"
BUILTIN = "QML"
# The two things a module makes, as the patch names the wait for each.
DRAWN_THINGS = {(SHOWN, "Drawn_copy_qml"), (SHOWN, "Drawn_qmltyperegistration")}
DEEP_THINGS = {(SHOWN, "Far.Deep_copy_qml"), (SHOWN, "Far.Deep_qmltyperegistration")}
BUILTIN_THINGS = {(SHOWN, "QML_copy_qml"), (SHOWN, "QML_qmltyperegistration")}
SHOWN_THINGS = {(SHOWN, "Shown_copy_qml"), (SHOWN, "Shown_qmltyperegistration")}
# The waits for all of a module, as a step names them after its inputs.
ON_DRAWN = "src/drawn/Drawn_qmltyperegistration src/drawn/Drawn_copy_qml"
ON_DEEP = "src/far.deep/Far.Deep_qmltyperegistration src/far.deep/Far.Deep_copy_qml"
ON_BUILTIN = "src/qml/QML_qmltyperegistration src/qml/QML_copy_qml"
ON_SHOWN = "src/shown/Shown_qmltyperegistration src/shown/Shown_copy_qml"
# Where a tool keeps the qmldir of its own files: beside the tool, among no modules.
TOOL = "tools/Shown"
# A file importing nothing by name.
PLAIN = "Thing {}\n"
# How CMake names an output a second time, by the folder ninja runs in.
AGAIN = "${cmake_ninja_workdir}"
# The file compiled, and what its step writes.
MAIN = "Main.qml"
COMPILED = "src/shown/.rcc/qmlcache/Shown_Main_qml.cpp"
# What `ninja -n` prints for the step compiling it, and for a step of another kind.
WRITTEN = ".rcc/qmlcache/Shown_Main_qml.cpp"
RUNS = f"[2/3] Generating {WRITTEN}, {WRITTEN}.aotstats\n"
OTHER = "[1/3] Generating .rcc/qmlcache/Shown_qmlcache_loader.cpp\n"


def module(
    root: Path,
    name: str,
    *,
    qmldir: str = "",
    files: dict[str, str] | None = None,
    after: str = "",
) -> str:
    """Write a module's qmldir and QML files, and give the graph's lines for what it makes.

    The lines are shaped as CMake writes them for Qt: each target with its node under
    CMakeFiles and its short name at the top, an output named a second time, and a file of the
    build named whole. Its type file waits for whatever after names.
    """
    folder = name.lower()
    path = name.replace(".", "/")
    made = root / "build" / MODULES / path
    made.mkdir(parents=True)
    (made / "qmldir").write_text(f"module {name}\n{qmldir}\n", "utf-8")
    sources = []
    for file, text in (files or {}).items():
        source = root / "src" / folder / file
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(text, "utf-8")
        sources.append(str(source))
    types = f"{MODULES}/{path}/{folder}.qmltypes"
    listed = f"src/{folder}/.qt/{name}_qml.txt"
    lines = [
        f"build {types} | {AGAIN}{types}: CUSTOM_COMMAND src/{folder}/types.json {after}\n",
        f"build {listed} | {AGAIN}{listed}: CUSTOM_COMMAND {' '.join(sources)}\n",
    ]
    holds = {"qmltyperegistration": f"{root}/build/{types}", "copy_qml": listed}
    for target, held in holds.items():
        node = f"src/{folder}/CMakeFiles/{name}_{target}"
        lines += [
            f"build {node} | {AGAIN}{node}: phony {held}\n",
            f"build src/{folder}/{name}_{target}: phony {node} {held}\n",
            f"build {name}_{target}: phony src/{folder}/{name}_{target}\n",
        ]
    return "".join(lines)


def step(
    root: Path,
    waits: str = "",
    more: str = "",
    qmldir: str = f"{MODULES}/{SHOWN}/qmldir",
    language: str = ON_BUILTIN,
) -> str:
    """Give the line compiling Shown's file, which waits for its own module as Qt's does.

    It waits for the order alone of whatever waits names, compiles more beside its file, and
    names the qmldir given as its own. It waits for the module of the language, as each of
    Qt's does by linking it, unless language says other.
    """
    own = f"{ON_SHOWN} {language}"
    source = root / "src" / "shown" / MAIN
    named = f"{root}/build/{qmldir}" if qmldir else ""
    inputs = f"{source} {more} {named} | libexec/qmlcachegen"
    return f"build {COMPILED} | {AGAIN}{COMPILED}: CUSTOM_COMMAND {inputs} || {own} {waits}\n"


def shown(
    root: Path,
    main: str = f"import Drawn\n{PLAIN}",
    *,
    qmldir: str = "",
    beside: dict[str, str] | None = None,
    language: bool = True,
) -> str:
    """Write the module whose file is compiled, and give its lines of the graph.

    Its file imports Drawn unless main says other, and beside names its other files. The
    module of the language is written with it, as every graph of Qt's holds one, unless
    language says not.
    """
    lines = module(root, SHOWN, qmldir=qmldir, files={MAIN: main, **(beside or {})})
    return lines + (module(root, BUILTIN) if language else "")


def tool(root: Path, lines: str, name: str = SHOWN, folder: str = "") -> str:
    """Move a module, Shown unless named, from among Qt's modules to beside a tool.

    A tool's own QML files are a module kept apart: its qmldir and type file are written
    beside the tool, in a folder named for the module unless another is given, and its files
    are copied by a target of the tool's folder. The module's lines of the graph are given as
    moved.
    """
    (root / "build" / "tools").mkdir(exist_ok=True)
    path = name.replace(".", "/")
    (root / "build" / MODULES / path).rename(root / "build" / "tools" / (folder or name))
    return lines.replace(f"{MODULES}/{path}/", f"tools/{folder or name}/")


def ran(root: Path, monkeypatch: pytest.MonkeyPatch, order: str | None = None) -> int:
    """Run the reader over the graph written under root as the check does, and say how it ended.

    Given what `ninja -n` printed, it is written beside the graph and named to the reader.
    """
    told = ["qt_qml_waits.py", str(root / "build")]
    if order is not None:
        (root / "order").write_text(order, "utf-8")
        told.append(str(root / "order"))
    monkeypatch.setattr("sys.argv", told)
    return main()


def read(root: Path, *lines: str) -> tuple[list[str], set[tuple[str, str]]]:
    """Write the graph and give what the reader couldn't read of it and each wait it lacks."""
    build = root / "build"
    build.mkdir(exist_ok=True)
    (build / "build.ninja").write_text("".join(lines), "utf-8")
    unread, _, lacking = unwaited(build)
    return unread, set(lacking)


def test_a_file_compiled_without_waiting_for_a_module_it_imports_is_refused(tmp_path: Path) -> None:
    unread, lacking = read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path))
    assert (unread, lacking) == ([], DRAWN_THINGS), "a step waiting for nothing it imports"


def test_a_file_waiting_for_the_order_alone_of_what_it_imports_passes(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    assert read(tmp_path, *lines) == ([], set()), "a step waiting for both things it imports"


@pytest.mark.parametrize(
    ("line", "lacked"),
    [
        (f"import {DEEP} auto", DEEP_THINGS),
        (f"depends {DEEP}", DEEP_THINGS),
        (f"default import {DEEP} auto", DEEP_THINGS),
        (f"optional import {DEEP} auto", set()),
    ],
    ids=["import", "depends", "default import", "optional import"],
)
def test_a_module_brings_what_its_qmldir_imports_unless_only_as_an_option(
    tmp_path: Path, line: str, lacked: set[tuple[str, str]]
) -> None:
    lines = [
        shown(tmp_path),
        module(tmp_path, DRAWN, qmldir=line),
        module(tmp_path, DEEP),
        step(tmp_path, ON_DRAWN),
    ]
    assert read(tmp_path, *lines) == ([], lacked), f"a qmldir saying {line}"


def test_a_module_brings_what_its_own_qml_files_import(tmp_path: Path) -> None:
    lines = [
        shown(tmp_path),
        module(tmp_path, DRAWN, files={"Thing.qml": f"import {DEEP}\nDeeper {{}}\n"}),
        module(tmp_path, DEEP),
        step(tmp_path, ON_DRAWN),
    ]
    assert read(tmp_path, *lines) == ([], DEEP_THINGS), "a module's file importing another"


def test_a_file_is_brought_what_its_own_modules_qmldir_imports(tmp_path: Path) -> None:
    lines = [shown(tmp_path, PLAIN, qmldir="import Drawn auto"), module(tmp_path, DRAWN)]
    assert read(tmp_path, *lines, step(tmp_path)) == ([], DRAWN_THINGS), "its own module's qmldir"


def test_a_file_is_brought_what_a_file_beside_it_imports(tmp_path: Path) -> None:
    beside = {"Other.qml": f"import Drawn\n{PLAIN}"}
    lines = [shown(tmp_path, PLAIN, beside=beside), module(tmp_path, DRAWN), step(tmp_path)]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a file of its own module importing"


@pytest.mark.parametrize(
    "main",
    [
        f"import Drawn as Draws\n{PLAIN}",
        f"import Drawn 2.15\n{PLAIN}",
        f"\ufeffimport Drawn\n{PLAIN}",
        f"import Elsewhere; import Drawn\n{PLAIN}",
        f"/* What draws. */ import Drawn\n{PLAIN}",
    ],
    ids=[
        "named again",
        "by version",
        "after a byte-order mark",
        "second on its line",
        "after a comment",
    ],
)
def test_an_import_is_followed_however_it_is_written(tmp_path: Path, main: str) -> None:
    lines = [shown(tmp_path, main), module(tmp_path, DRAWN), step(tmp_path)]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), f"a file saying {main!r}"


@pytest.mark.parametrize("script", ["script.js", "script.mjs"])
def test_a_script_imported_by_its_path_brings_nothing(tmp_path: Path, script: str) -> None:
    main = f'import "{script}" as Script\n{PLAIN}'
    lines = [shown(tmp_path, main), step(tmp_path)]
    assert read(tmp_path, *lines) == ([], set()), f"a file importing {script}"


@pytest.mark.parametrize("path", ['"parts"', "'parts'"], ids=["double quotes", "single quotes"])
def test_a_folder_imported_by_its_path_is_refused(tmp_path: Path, path: str) -> None:
    unread, _ = read(tmp_path, shown(tmp_path, f"import {path}\n{PLAIN}"), step(tmp_path))
    wanted = ['Main.qml imports the folder "parts", which nothing here follows']
    assert unread == wanted, f"a file importing the folder {path}, which no module names"


def test_an_import_written_as_neither_a_name_nor_a_path_is_refused(tmp_path: Path) -> None:
    unread, _ = read(tmp_path, shown(tmp_path, f"import <Drawn>\n{PLAIN}"), step(tmp_path))
    wanted = ["Main.qml holds an import that is neither a name nor a path in quotes"]
    assert unread == wanted, "an import no pattern of the reader's spells"


def test_a_files_own_folder_is_followed_by_the_files_its_module_copies(tmp_path: Path) -> None:
    beside = {"Other.qml": f"import Drawn\n{PLAIN}"}
    lines = [shown(tmp_path, f'import "."\n{PLAIN}', beside=beside), module(tmp_path, DRAWN)]
    assert read(tmp_path, *lines, step(tmp_path)) == ([], DRAWN_THINGS), "a file importing '.'"


def test_a_files_own_folder_holding_a_file_no_module_copies_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path, f'import "."\n{PLAIN}'), step(tmp_path)]
    (tmp_path / "src" / "shown" / "Loose.qml").write_text(f"import Drawn\n{PLAIN}", "utf-8")
    wanted = ["Main.qml imports its own folder, where Loose.qml is no file of its module"]
    assert read(tmp_path, *lines) == (wanted, set()), "a folder holding a file the graph doesn't"


def test_a_files_own_folder_holding_another_modules_file_is_refused(tmp_path: Path) -> None:
    # Shown never imports Drawn, so what a file of Drawn's imports is followed for no step of
    # Shown's, while the file is read from Shown's folder all the same.
    other = tmp_path / "src" / "shown" / "Other.qml"
    copies = f"{AGAIN}src/drawn/.qt/Drawn_qml.txt: CUSTOM_COMMAND"
    drawn = module(tmp_path, DRAWN).replace(copies, f"{copies} {other}")
    lines = [shown(tmp_path, f'import "."\n{PLAIN}'), drawn, step(tmp_path)]
    other.write_text(f"import {DEEP}\n{PLAIN}", "utf-8")
    wanted = ["Main.qml imports its own folder, where Other.qml is no file of its module"]
    assert read(tmp_path, *lines) == (wanted, set()), "a folder holding another module's file"


def test_a_tools_file_is_held_to_what_it_names(tmp_path: Path) -> None:
    lines = [tool(tmp_path, shown(tmp_path)), module(tmp_path, DRAWN)]
    unread, lacking = read(tmp_path, *lines, step(tmp_path, qmldir=f"{TOOL}/qmldir"))
    assert (unread, lacking) == ([], DRAWN_THINGS), "a file whose qmldir is beside a tool"


def test_a_tools_file_is_brought_what_the_tools_qmldir_imports(tmp_path: Path) -> None:
    moved = tool(tmp_path, shown(tmp_path, PLAIN, qmldir="import Drawn auto"))
    lines = [moved, module(tmp_path, DRAWN), step(tmp_path, qmldir=f"{TOOL}/qmldir")]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a tool's qmldir importing a module"


def test_a_tools_file_is_brought_what_a_file_beside_it_imports(tmp_path: Path) -> None:
    beside = {"Other.qml": f"import Drawn\n{PLAIN}"}
    moved = tool(tmp_path, shown(tmp_path, PLAIN, beside=beside))
    lines = [moved, module(tmp_path, DRAWN), step(tmp_path, qmldir=f"{TOOL}/qmldir")]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a file of the tool's importing"


@pytest.mark.parametrize("apart", [False, True], ids=["a module's", "a tool's"])
def test_a_file_is_held_to_the_things_of_its_own_module(tmp_path: Path, *, apart: bool) -> None:
    # The step is handed its own module's qmldir, so it reads that module's type file and
    # copied files whether an import could find the module or not.
    lines = shown(tmp_path, PLAIN)
    qmldir = f"{MODULES}/{SHOWN}/qmldir"
    if apart:
        lines, qmldir = tool(tmp_path, lines), f"{TOOL}/qmldir"
    compiled = step(tmp_path, qmldir=qmldir).replace(ON_SHOWN, "")
    assert read(tmp_path, lines, compiled) == ([], SHOWN_THINGS), "a step waiting for no own thing"


def test_a_tools_module_imported_by_its_name_is_followed(tmp_path: Path) -> None:
    # Drawn is kept beside a tool in a folder of another name, and its qmldir still names it
    # Drawn, which is how an import would find it were its folder among those searched.
    drawn = tool(tmp_path, module(tmp_path, DRAWN), DRAWN, "sketch")
    unread, lacking = read(tmp_path, shown(tmp_path), drawn, step(tmp_path))
    assert (unread, lacking) == ([], DRAWN_THINGS), "a file importing a tool's module by name"


def test_a_tools_module_found_by_its_name_brings_what_it_imports(tmp_path: Path) -> None:
    drawn = tool(tmp_path, module(tmp_path, DRAWN, qmldir=f"import {DEEP}"), DRAWN, "sketch")
    lines = [shown(tmp_path), drawn, module(tmp_path, DEEP), step(tmp_path)]
    held = DRAWN_THINGS | DEEP_THINGS
    assert read(tmp_path, *lines) == ([], held), "a tool's module, found by name, importing one"


def test_a_tools_qmldir_naming_no_module_is_found_by_no_name(tmp_path: Path) -> None:
    drawn = tool(tmp_path, module(tmp_path, DRAWN), DRAWN)
    (tmp_path / "build" / "tools" / DRAWN / "qmldir").write_text("module\n", "utf-8")
    unread, lacking = read(tmp_path, shown(tmp_path), drawn, step(tmp_path))
    assert (unread, lacking) == ([], set()), "a tool's qmldir whose module line names nothing"


def test_a_name_a_tool_and_a_module_of_qts_both_give_is_followed_to_both(tmp_path: Path) -> None:
    # Which of the two an import of Drawn finds is told by the folders searched, which the
    # graph doesn't say, so the file is held to the things of both.
    deep = tool(tmp_path, module(tmp_path, DEEP), DEEP, "sketch")
    (tmp_path / "build" / "tools" / "sketch" / "qmldir").write_text(f"module {DRAWN}\n", "utf-8")
    lines = [shown(tmp_path), module(tmp_path, DRAWN), deep, step(tmp_path)]
    held = DRAWN_THINGS | DEEP_THINGS
    assert read(tmp_path, *lines) == ([], held), "a tool's module named as one of Qt's is"


def test_a_name_two_tools_give_is_followed_to_both(tmp_path: Path) -> None:
    drawn = tool(tmp_path, module(tmp_path, DRAWN), DRAWN, "sketch")
    deep = tool(tmp_path, module(tmp_path, DEEP), DEEP, "sketched")
    (tmp_path / "build" / "tools" / "sketched" / "qmldir").write_text(f"module {DRAWN}\n", "utf-8")
    lines = [shown(tmp_path), drawn, deep, step(tmp_path)]
    held = DRAWN_THINGS | DEEP_THINGS
    assert read(tmp_path, *lines) == ([], held), "two tools' modules of one name"


@pytest.mark.parametrize("names", [(DEEP, DRAWN), (DRAWN, DEEP)], ids=["its last", "its first"])
def test_a_tools_module_is_followed_by_each_name_its_qmldir_gives(
    tmp_path: Path, names: tuple[str, str]
) -> None:
    deep = tool(tmp_path, module(tmp_path, DEEP), DEEP, "sketch")
    named = "".join(f"module {name}\n" for name in names)
    (tmp_path / "build" / "tools" / "sketch" / "qmldir").write_text(named, "utf-8")
    unread, lacking = read(tmp_path, shown(tmp_path), deep, step(tmp_path))
    assert (unread, lacking) == ([], DEEP_THINGS), "a file importing one name of a qmldir's two"


def test_a_type_file_named_outside_the_build_is_refused_in_a_sentence(tmp_path: Path) -> None:
    inside = f"{tmp_path}/build/{MODULES}/{SHOWN}/shown.qmltypes"
    moved = shown(tmp_path, PLAIN).replace(inside, f"{tmp_path}/apart/shown.qmltypes")
    unread, _ = read(tmp_path, moved, step(tmp_path))
    wanted = [
        f"{tmp_path}/apart/qmldir isn't written yet",
        "Main.qml isn't among the QML files Shown copies",
        "nothing found makes the QML files of Shown",
        "nothing found makes the type file of Shown",
    ]
    assert unread == wanted, "a registration target naming a type file outside the build"


def test_a_file_is_held_to_each_qmldir_its_step_names(tmp_path: Path) -> None:
    # The step waits for neither module's things, so reading only its first qmldir or only
    # its last would each lose one module's.
    second = f"{tmp_path}/build/{MODULES}/{DRAWN}/qmldir"
    compiled = step(tmp_path, "", second).replace(ON_SHOWN, "")
    lines = [shown(tmp_path, PLAIN), module(tmp_path, DRAWN), compiled]
    wanted = ["Main.qml isn't among the QML files Drawn copies"]
    held = SHOWN_THINGS | DRAWN_THINGS
    assert read(tmp_path, *lines) == (wanted, held), "a step naming a second module's qmldir"


def test_a_tool_whose_things_nothing_makes_is_refused(tmp_path: Path) -> None:
    moved = tool(tmp_path, shown(tmp_path, PLAIN)).replace(
        "Shown_qmltyperegistration", "Shown_types"
    )
    unread, _ = read(tmp_path, moved, step(tmp_path, qmldir=f"{TOOL}/qmldir"))
    wanted = [
        f"Main.qml isn't among the QML files {TOOL}/qmldir copies",
        f"nothing found makes the QML files of {TOOL}/qmldir",
        f"nothing found makes the type file of {TOOL}/qmldir",
    ]
    assert unread == wanted, "a tool whose registration target has another name"


def test_a_step_whose_own_qmldir_nothing_writes_is_refused(tmp_path: Path) -> None:
    gone = f"{MODULES}/Gone/qmldir"
    unread, _ = read(tmp_path, shown(tmp_path, PLAIN), step(tmp_path, qmldir=gone))
    wanted = [
        "Main.qml isn't among the QML files Gone copies",
        "nothing found makes the QML files of Gone",
        "nothing found makes the type file of Gone",
    ]
    assert unread == wanted, "a step naming a qmldir no module of the graph writes"


def test_a_tool_whose_qmldir_is_not_written_is_refused(tmp_path: Path) -> None:
    lines = [tool(tmp_path, shown(tmp_path, PLAIN)), step(tmp_path, qmldir=f"{TOOL}/qmldir")]
    (tmp_path / "build" / TOOL / "qmldir").unlink()
    wanted = [f"{TOOL}/qmldir isn't written yet"]
    assert read(tmp_path, *lines) == (wanted, set()), "a tool's qmldir not written"


def test_a_tools_file_its_copy_step_does_not_name_is_refused(tmp_path: Path) -> None:
    listed = "src/shown/files.rsp"
    further = f"_qml.txt: CUSTOM_COMMAND {listed}\nbuild {listed}: CUSTOM_COMMAND"
    moved = tool(tmp_path, shown(tmp_path, PLAIN)).replace(
        "Shown_qml.txt: CUSTOM_COMMAND", f"Shown{further}"
    )
    unread, _ = read(tmp_path, moved, step(tmp_path, qmldir=f"{TOOL}/qmldir"))
    wanted = [f"Main.qml isn't among the QML files {TOOL}/qmldir copies"]
    assert unread == wanted, "a tool whose files are named a step further from its copy step"


def test_every_file_is_held_to_the_module_of_the_language(tmp_path: Path) -> None:
    lines = [shown(tmp_path, PLAIN), step(tmp_path, language="")]
    assert read(tmp_path, *lines) == ([], BUILTIN_THINGS), "a file importing nothing by name"


def test_a_graph_without_the_module_of_the_language_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path, PLAIN, language=False), step(tmp_path)]
    wanted = [f"nothing found makes the {thing} of QML" for thing in ("QML files", "type file")]
    assert read(tmp_path, *lines) == (wanted, set()), "a graph the language's module isn't in"


def test_a_thing_only_asked_for_along_with_the_step_is_no_wait(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, f"|@ {ON_DRAWN}")]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a step naming its imports after |@"


def test_a_file_waiting_for_all_it_is_brought_passes(tmp_path: Path) -> None:
    lines = [
        shown(tmp_path),
        module(tmp_path, DRAWN, qmldir=f"import {DEEP} auto"),
        module(tmp_path, DEEP),
        step(tmp_path, f"{ON_DRAWN} {ON_DEEP}"),
    ]
    assert read(tmp_path, *lines) == ([], set()), "a step waiting for a module's module too"


def test_a_thing_that_waits_for_the_step_is_passed_by_and_the_other_still_asked(
    tmp_path: Path,
) -> None:
    # Drawn's type file is written only after Shown's file is compiled, so the step never
    # sees it, while its copied files wait for nothing and may or may not be there.
    lines = [shown(tmp_path), module(tmp_path, DRAWN, after=COMPILED), step(tmp_path)]
    wanted = {(SHOWN, "Drawn_copy_qml")}
    assert read(tmp_path, *lines) == ([], wanted), "a type file made after the step"


def test_copied_files_gathered_by_a_target_after_the_step_are_still_asked(
    tmp_path: Path,
) -> None:
    # Drawn's copy target names the step beside the command that copies, so the target is
    # made after the step while the files may be copied before it or not.
    drawn = module(tmp_path, DRAWN, files={"Thing.qml": PLAIN})
    gathers = "src/drawn/Drawn_copy_qml: phony"
    lines = [shown(tmp_path), drawn.replace(gathers, f"{gathers} {COMPILED}"), step(tmp_path)]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a copy target gathering the step"


def test_files_copied_only_after_the_step_are_passed_by(tmp_path: Path) -> None:
    drawn = module(tmp_path, DRAWN, files={"Thing.qml": PLAIN})
    copies = f"{AGAIN}src/drawn/.qt/Drawn_qml.txt: CUSTOM_COMMAND"
    lines = [shown(tmp_path), drawn.replace(copies, f"{copies} {COMPILED}"), step(tmp_path)]
    wanted = {(SHOWN, "Drawn_qmltyperegistration")}
    assert read(tmp_path, *lines) == ([], wanted), "a copy command waiting for the step"


def test_files_one_command_copies_after_the_step_and_another_may_not_are_still_asked(
    tmp_path: Path,
) -> None:
    # Drawn's files are copied by two commands, and only the second waits for the step.
    more = tmp_path / "src" / "drawn" / "More.qml"
    second = f"build src/drawn/.qt/More_qml.txt: CUSTOM_COMMAND {more} {COMPILED}\n"
    gathers = "src/drawn/Drawn_copy_qml: phony"
    drawn = module(tmp_path, DRAWN, files={"Thing.qml": PLAIN, "More.qml": PLAIN})
    drawn = drawn.replace(f" {more}", "").replace(gathers, f"{gathers} src/drawn/.qt/More_qml.txt")
    lines = [shown(tmp_path), drawn, second, step(tmp_path)]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "one copy command of two waiting"


def test_a_target_copying_nothing_that_waits_for_the_step_is_passed_by(tmp_path: Path) -> None:
    # Drawn has no file, so no command under its copy target names one, and the target is
    # read as itself: it waits for the step by way of the command that lists no file.
    copies = f"{AGAIN}src/drawn/.qt/Drawn_qml.txt: CUSTOM_COMMAND"
    drawn = module(tmp_path, DRAWN).replace(copies, f"{copies} {COMPILED}")
    wanted = {(SHOWN, "Drawn_qmltyperegistration")}
    assert read(tmp_path, shown(tmp_path), drawn, step(tmp_path)) == ([], wanted), "no files"


def test_a_qmldir_naming_files_no_command_copies_is_refused(tmp_path: Path) -> None:
    drawn = module(tmp_path, DRAWN, qmldir="Thing 1.0 Thing.qml")
    unread, _ = read(tmp_path, shown(tmp_path), drawn, step(tmp_path, ON_DRAWN))
    wanted = [f"{MODULES}/{DRAWN}/qmldir names QML files no command found copies"]
    assert unread == wanted, "a module whose qmldir names a file its copy target doesn't"


def test_a_wait_lacked_where_two_modules_share_a_folder_is_refused(tmp_path: Path) -> None:
    # The patch names a wait by the one module whose files a folder compiles, so a folder of
    # two would have this print a line the patch can't take.
    second = "build src/shown/Other_copy_qml: phony\n"
    lines = [shown(tmp_path), module(tmp_path, DRAWN), second, step(tmp_path)]
    unread, lacking = read(tmp_path, *lines)
    wanted = [
        f"src/shown holds 2 modules, so which must wait for Drawn_{thing} can't be named"
        for thing in ("copy_qml", "qmltyperegistration")
    ]
    assert (unread, lacking) == (wanted, set()), "a folder holding two modules' copy targets"


def test_a_wait_lacked_where_no_module_holds_the_folder_is_refused(tmp_path: Path) -> None:
    elsewhere = step(tmp_path).replace("src/shown/.rcc", "src/apart/.rcc")
    unread, lacking = read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), elsewhere)
    wanted = [
        f"src/apart holds 0 modules, so which must wait for Drawn_{thing} can't be named"
        for thing in ("copy_qml", "qmltyperegistration")
    ]
    assert (unread, lacking) == (wanted, set()), "a step writing where no module copies"


def test_a_graph_written_with_ninjas_line_breaks_reads_the_same(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    broken = [line.replace(" || ", " $\n    || ") for line in lines]
    assert read(tmp_path, *broken) == ([], set()), "a step whose waits are on its next line"


def test_a_graph_naming_a_path_with_a_space_reads_the_same(tmp_path: Path) -> None:
    root = tmp_path / "a place"
    lines = [shown(root), module(root, DRAWN), step(root, ON_DRAWN)]
    escaped = [line.replace(str(root), str(root).replace(" ", "$ ")) for line in lines]
    assert read(root, *escaped) == ([], set()), "files under a folder named in two words"


def test_a_graph_naming_no_modules_type_file_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    renamed = [line.replace("_qmltyperegistration", "_typesregistered") for line in lines]
    unread, _ = read(tmp_path, *renamed)
    assert "no module's type file found" in unread, f"with its targets renamed it said {unread}"


def test_a_graph_naming_no_modules_copied_files_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    unread, _ = read(tmp_path, *(line.replace("_copy_qml", "_qml_copied") for line in lines))
    assert "no module's QML files found" in unread, f"with its targets renamed it said {unread}"


def test_a_module_with_no_qmldir_written_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    (tmp_path / "build" / MODULES / DRAWN / "qmldir").unlink()
    wanted = [f"{MODULES}/{DRAWN}/qmldir isn't written yet"]
    assert read(tmp_path, *lines) == (wanted, set()), "a qmldir not written"


def test_a_step_naming_no_qmldir_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN, qmldir="")]
    unread, _ = read(tmp_path, *lines)
    assert f"{COMPILED} names no qmldir" in unread, f"of a step naming no qmldir it said {unread}"


def test_an_imported_module_whose_type_file_nothing_makes_is_refused(tmp_path: Path) -> None:
    module(tmp_path, DRAWN)
    unread, _ = read(tmp_path, shown(tmp_path), step(tmp_path))
    wanted = [f"nothing found makes the {thing} of Drawn" for thing in ("QML files", "type file")]
    assert unread == wanted, "a module with a qmldir and nothing making either thing of it"


def test_an_imported_module_whose_files_nothing_copies_is_refused(tmp_path: Path) -> None:
    drawn = module(tmp_path, DRAWN).replace("_copy_qml", "_qml_copied")
    unread, _ = read(tmp_path, shown(tmp_path), drawn, step(tmp_path, ON_DRAWN))
    wanted = ["nothing found makes the QML files of Drawn"]
    assert unread == wanted, "a module whose copy target has another name"


def test_a_step_compiling_two_files_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN, more="Other.qml")]
    unread, _ = read(tmp_path, *lines)
    assert f"{COMPILED} compiles 2 QML files" in unread, f"of a step naming two it said {unread}"


def test_a_compiled_file_its_modules_copy_step_does_not_name_is_refused(tmp_path: Path) -> None:
    # The copy step names a list of its files, and only the step writing the list names them.
    listed = "src/shown/files.rsp"
    further = f"_qml.txt: CUSTOM_COMMAND {listed}\nbuild {listed}: CUSTOM_COMMAND"
    moved = shown(tmp_path).replace("_qml.txt: CUSTOM_COMMAND", further)
    unread, _ = read(tmp_path, moved, module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    wanted = ["Main.qml isn't among the QML files Shown copies"]
    assert unread == wanted, "a module whose files are named a step further from its copy step"


def test_a_graph_with_no_step_is_refused(tmp_path: Path) -> None:
    unread, _ = read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN))
    wanted = ["no ahead-of-time compile of one QML file found"]
    assert unread == wanted, "a graph compiling no QML file"


def test_a_wait_lacked_fails_in_the_words_the_patch_takes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path))
    failed = ran(tmp_path, monkeypatch)
    said = capsys.readouterr().out
    wanted = (
        "qt_internal_qml_compiles_after(Shown\n    Drawn_copy_qml\n    Drawn_qmltyperegistration\n)"
    )
    assert failed, "a graph lacking two waits passed"
    assert wanted in said, f"it said {said}"
    # The words qt-as-it-comes.sh takes for the reader having named waits.
    assert "\n2 waits are missing" in said, f"it said {said}"


def test_a_graph_in_order_passes(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    assert not ran(tmp_path, monkeypatch), "a graph in order failed"


def test_a_graph_it_cannot_read_fails(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN))
    assert ran(tmp_path, monkeypatch), "a graph with no step passed"


def test_a_named_file_that_is_not_there_is_refused_in_a_sentence(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    (tmp_path / "src" / "shown" / MAIN).unlink()
    failed = ran(tmp_path, monkeypatch)
    said = capsys.readouterr().err
    assert failed, "a graph naming a file that isn't there passed"
    assert f"{MAIN} can't be read" in said, f"it said {said}"


def test_a_named_file_that_is_not_text_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN)]
    (tmp_path / "src" / "shown" / MAIN).write_bytes(b"import Drawn\n\xff\n")
    with pytest.raises(UnreadError, match=f"{MAIN} can't be read"):
        read(tmp_path, *lines)


def test_an_order_running_each_compile_read_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    assert not ran(tmp_path, monkeypatch, OTHER + RUNS), "an order of the one compile failed"


def test_an_order_running_a_compile_not_read_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    failed = ran(tmp_path, monkeypatch, RUNS + RUNS.replace("Main", "Other"))
    said = capsys.readouterr().err
    wanted = (
        "ninja would run 2 compiles of a QML file, and its graph read here has 1\n"
        "ninja alone would write Shown_Other_qml.cpp\n"
    )
    assert failed, "an order of two compiles passed over a graph of one"
    assert wanted in said, f"it said {said}"
    assert "ninja's order began" not in said, f"it showed an order that held compiles: {said}"


def test_an_order_running_as_many_compiles_and_another_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    failed = ran(tmp_path, monkeypatch, RUNS.replace("Main", "Other"))
    said = capsys.readouterr().err
    wanted = (
        "ninja alone would write Shown_Other_qml.cpp\n"
        "the graph read here alone writes Shown_Main_qml.cpp\n"
    )
    assert failed, "an order of one other compile passed over a graph of one"
    assert wanted in said, f"it said {said}"


def test_an_order_running_a_compile_twice_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    failed = ran(tmp_path, monkeypatch, RUNS + RUNS)
    said = capsys.readouterr().err
    assert failed, "an order running the one compile twice passed"
    assert "ninja alone would write Shown_Main_qml.cpp" in said, f"it said {said}"


def test_an_order_running_no_compile_shows_what_ninja_said(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    failed = ran(tmp_path, monkeypatch, "[1/1] Re-running CMake...\n" + OTHER)
    said = capsys.readouterr().err
    assert failed, "an order with no compile passed"
    assert "ninja's order began:\n[1/1] Re-running CMake..." in said, f"it said {said}"
