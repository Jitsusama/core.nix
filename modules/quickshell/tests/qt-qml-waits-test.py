"""What of Qt's build graph is refused as a QML file compiled before its imports (qt_qml_waits.py).

The check of the shell's own Qt runs the reader over one graph, which it passes, so a reader
that had stopped following an import, or took a graph it found nothing in for one in order,
would pass there unseen; here it reads graphs written by hand, each lacking one thing.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import pytest
from qt_qml_waits import main, unwaited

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
# The waits for all of a module, as a step names them after its inputs.
ON_DRAWN = "src/drawn/Drawn_qmltyperegistration src/drawn/Drawn_copy_qml"
ON_DEEP = "src/far.deep/Far.Deep_qmltyperegistration src/far.deep/Far.Deep_copy_qml"
# A file importing nothing by name.
PLAIN = "Thing {}\n"
# How CMake names an output a second time, by the folder ninja runs in.
AGAIN = "${cmake_ninja_workdir}"
# The file compiled, and what its step writes.
MAIN = "Main.qml"
COMPILED = "src/shown/.rcc/qmlcache/Shown_Main_qml.cpp"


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
    root: Path, waits: str = "", more: str = "", qmldir: str = f"{MODULES}/{SHOWN}/qmldir"
) -> str:
    """Give the line compiling Shown's file, which waits for its own module as Qt's does.

    It waits for the order alone of whatever waits names, compiles more beside its file, and
    names the qmldir given as its own.
    """
    own = "src/shown/Shown_qmltyperegistration src/shown/Shown_copy_qml"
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
) -> str:
    """Write the module whose file is compiled, and give its lines of the graph.

    Its file imports Drawn unless main says other, and beside names its other files.
    """
    return module(root, SHOWN, qmldir=qmldir, files={MAIN: main, **(beside or {})})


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


def test_a_file_of_no_module_of_the_tree_is_held_to_what_it_names(tmp_path: Path) -> None:
    # A tool's files have a qmldir outside where Qt's modules are put, so only the file's own
    # words say what it imports.
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, qmldir="tools/Shown/qmldir")]
    assert read(tmp_path, *lines) == ([], DRAWN_THINGS), "a file whose qmldir is no module's"


def test_every_file_is_held_to_the_module_of_the_language(tmp_path: Path) -> None:
    lines = [shown(tmp_path, PLAIN), module(tmp_path, BUILTIN), step(tmp_path)]
    assert read(tmp_path, *lines) == ([], BUILTIN_THINGS), "a file importing nothing by name"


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
    assert read(tmp_path, *lines) == (["Drawn has no qmldir yet"], set()), "a qmldir not written"


def test_a_step_naming_no_qmldir_is_refused(tmp_path: Path) -> None:
    lines = [shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN, qmldir="")]
    unread, _ = read(tmp_path, *lines)
    assert f"{COMPILED} names no qmldir" in unread, f"of a step naming no qmldir it said {unread}"


def test_an_imported_module_whose_type_file_nothing_makes_is_refused(tmp_path: Path) -> None:
    module(tmp_path, DRAWN)
    unread, _ = read(tmp_path, shown(tmp_path), step(tmp_path))
    wanted = ["nothing found makes the type file of Drawn"]
    assert unread == wanted, "a module with a qmldir and nothing making its type file"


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
    monkeypatch.setattr("sys.argv", ["qt_qml_waits.py", str(tmp_path / "build")])
    failed = main()
    said = capsys.readouterr().out
    wanted = (
        "qt_internal_qml_compiles_after(Shown\n    Drawn_copy_qml\n    Drawn_qmltyperegistration\n)"
    )
    assert failed, "a graph lacking two waits passed"
    assert wanted in said, f"it said {said}"


def test_a_graph_in_order_passes(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN), step(tmp_path, ON_DRAWN))
    monkeypatch.setattr("sys.argv", ["qt_qml_waits.py", str(tmp_path / "build")])
    assert not main(), "a graph in order failed"


def test_a_graph_it_cannot_read_fails(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    read(tmp_path, shown(tmp_path), module(tmp_path, DRAWN))
    monkeypatch.setattr("sys.argv", ["qt_qml_waits.py", str(tmp_path / "build")])
    assert main(), "a graph with no step passed"
