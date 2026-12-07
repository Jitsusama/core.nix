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
# The module whose file is compiled, the one that file imports, and one only that one brings.
SHOWN = "Shown"
DRAWN = "Drawn"
DEEP = "Deep"
# The two things a module makes, as the patch names the wait for each.
DRAWN_THINGS = {(SHOWN, "Drawn_copy_qml"), (SHOWN, "Drawn_qmltyperegistration")}
DEEP_THINGS = {(SHOWN, "Deep_copy_qml"), (SHOWN, "Deep_qmltyperegistration")}
# The waits for all of a module, as a step names them after its inputs.
ON_DRAWN = "src/drawn/Drawn_qmltyperegistration src/drawn/Drawn_copy_qml"
ON_DEEP = "src/deep/Deep_qmltyperegistration src/deep/Deep_copy_qml"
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

    Its type file waits for whatever after names.
    """
    folder = name.lower()
    made = root / "build" / MODULES / name
    made.mkdir(parents=True)
    (made / "qmldir").write_text(f"module {name}\n{qmldir}\n", "utf-8")
    sources = []
    for file, text in (files or {}).items():
        source = root / "src" / folder / file
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(text, "utf-8")
        sources.append(str(source))
    types = f"{MODULES}/{name}/{folder}.qmltypes"
    return (
        f"build {types}: CUSTOM_COMMAND src/{folder}/types.json {after}\n"
        f"build src/{folder}/{name}_qmltyperegistration: phony {types}\n"
        f"build src/{folder}/.qt/{name}_qml.txt: CUSTOM_COMMAND {' '.join(sources)}\n"
        f"build src/{folder}/{name}_copy_qml: phony src/{folder}/.qt/{name}_qml.txt\n"
    )


def step(root: Path, waits: str = "", more: str = "") -> str:
    """Give the line compiling Shown's file, which waits for its own module as Qt's does.

    It waits for the order alone of whatever waits names, and compiles more beside its file.
    """
    own = "src/shown/Shown_qmltyperegistration src/shown/Shown_copy_qml"
    source = root / "src" / "shown" / MAIN
    inputs = f"{source} {more} {MODULES}/{SHOWN}/qmldir"
    return f"build {COMPILED}: CUSTOM_COMMAND {inputs} || {own} {waits}\n"


def shown(root: Path) -> str:
    """Write the module whose one file imports Drawn, and give its lines of the graph."""
    return module(root, SHOWN, files={MAIN: "import Drawn\nThing {}\n"})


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
        ("import Deep auto", DEEP_THINGS),
        ("depends Deep", DEEP_THINGS),
        ("default import Deep auto", DEEP_THINGS),
        ("optional import Deep auto", set()),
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
        module(tmp_path, DRAWN, files={"Thing.qml": "import Deep\nDeeper {}\n"}),
        module(tmp_path, DEEP),
        step(tmp_path, ON_DRAWN),
    ]
    assert read(tmp_path, *lines) == ([], DEEP_THINGS), "a module's file importing another"


def test_a_file_waiting_for_all_it_is_brought_passes(tmp_path: Path) -> None:
    lines = [
        shown(tmp_path),
        module(tmp_path, DRAWN, qmldir="import Deep auto"),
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
