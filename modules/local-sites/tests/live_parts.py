"""Runs one part in several of a live test's cases, and says which it ran.

A live test that runs long holds every road that builds it, so its check is
built as parts side by side. Each part is this plugin told `--part I/N`: it
keeps every Nth case from the Ith, in the order collected, and writes the ids
of those it kept to `--kept`, which the check holds against the whole test's.
"""

from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import pytest


def pytest_addoption(parser: pytest.Parser) -> None:
    """Take the part to run, and where to say what it holds."""
    parser.addoption("--part", default="0/1", help="I/N: every Nth case from the Ith")
    parser.addoption("--kept", default=None, help="write the ids of the cases kept here")


def pytest_collection_modifyitems(config: pytest.Config, items: list[pytest.Item]) -> None:
    """Keep this part's cases, in the order collected, and say them."""
    part, parts = (int(number) for number in str(config.getoption("--part")).split("/"))
    kept = items[part::parts]
    gone = [item for place, item in enumerate(items) if place % parts != part]
    if gone:
        config.hook.pytest_deselected(items=gone)
        items[:] = kept
    said = config.getoption("--kept")
    if said:
        ids = "".join(f"{item.nodeid}\n" for item in kept)
        Path(str(said)).write_text(ids, encoding="utf-8")
