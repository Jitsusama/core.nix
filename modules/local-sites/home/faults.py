"""Says what is wrong in a row of sites.json, for the home's builder to leave it out by.

Each judge here reads a row as it was written and nothing else, never the
sites' folder: whether its path is one of the sites' own, whether it nests
deeper than a reader of rows.json takes, what it lacks or says wrongly that
the home's lists are built from, and what it holds that no strict reader
takes. Each says the fault in words for a line to say, or None, and quoted
writes a value of the row's for such a line, so it reads as one line
anywhere. home.py, beside this, judges each row with them as it reads it.
"""

import json
import re
import unicodedata
from typing import Any

# Each kind a row may say, of its site or of a page, and the word the home says it in.
KINDS = {
    "mock": "Mock",
    "record": "Record",
    "explainer": "Explainer",
    "test": "Test",
    "app": "App",
    "proposal": "Proposal",
}
# How deep a row may nest. One written by hand goes four deep, into a home's
# pattern; the strictest reader of rows.json stops at 128, and past some tens
# of thousands Python can't say or write a row at all, so one past this is left
# out before anything walks it.
DEEPEST = 100
# How much of a value a line quotes before it is cut, in characters as
# sites.json writes them, an escape being one.
QUOTED = 60
# One such character: an escape, whole, or any other character alone.
WRITTEN = re.compile(r"\\u[0-9a-f]{4}|\\.|.", re.DOTALL)
# The categories of character a line quotes as their escapes: the controls,
# the format characters, a bidi override among them, the line and paragraph
# separators, and the surrogates, of which a row holds only lone ones.
UNSEEN = frozenset({"Cc", "Cf", "Zl", "Zp", "Cs"})
# A step of a site's path the home links to: nothing a browser reads as a
# scheme, host, space or escape, and no dot first: the step system's homes keep,
# which home.nix's astray spells again for the rows Nix declares.
STEP = re.compile(r"[A-Za-z0-9_~-][A-Za-z0-9._~-]*")
# That rule in words, for whoever wrote a path it refuses.
PLAIN = "steps of letters, digits and -._~, none starting with a dot"


def ours(path: object) -> bool:
    """Whether a row's path names a page among the sites' own, as a link from the home.

    Only plain steps pass, after the ./ some sessions open with, so no
    scheme, host, backslash, step up or escape can ride in, nor whitespace a
    browser drops before reading the rest, nor a path that isn't a string.
    The system's homes take one ./ as well. A reader of rows.json sees it as written.
    """
    if not isinstance(path, str):
        return False
    steps = path.removeprefix("./").removesuffix("/")
    return bool(steps) and all(STEP.fullmatch(step) for step in steps.split("/"))


def deep(value: object) -> bool:
    """Whether a value nests past DEEPEST levels.

    It is walked a level at a time, never by a function calling itself, since
    the depth it looks for is the one that would exhaust that.
    """
    level = [value]
    for _ in range(DEEPEST):
        level = [
            inner
            for outer in level
            if isinstance(outer, (dict, list))
            for inner in (outer.values() if isinstance(outer, dict) else outer)
        ]
        if not level:
            return False
    return True


def quoted(value: object) -> str:
    """Write a value as sites.json would, for a line to quote.

    A character that would move, break or turn the line it is printed on, each
    of Unicode's categories Cc, Cf, Zl and Zp, is written as its escape, as a
    lone surrogate is, so the line reads as one line anywhere. A long value is
    cut between characters as written, never inside an escape.
    """
    units = WRITTEN.findall(json.dumps(value, ensure_ascii=False))
    said = "".join(
        json.dumps(unit)[1:-1] if unicodedata.category(unit[0]) in UNSEEN else unit
        for unit in units[:QUOTED]
    )
    return said + ("..." if len(units) > QUOTED else "")


def wordless(kind: object) -> str | None:
    """Say a kind the home has no word for, or None for one it has."""
    if isinstance(kind, str) and kind in KINDS:
        return None
    return f"the kind {quoted(kind)}, which is none of {', '.join(sorted(KINDS))}"


def unpaged(pages: object) -> str | None:
    """Say what in a row's pages no strip could be written by, or None."""
    if not isinstance(pages, dict):
        return f"has the pages {quoted(pages)}, not an object giving each page its kind"
    for page, kind in pages.items():
        if "\0" in page:
            return f"has the page {quoted(page)}, a name no file can have"
        if fault := wordless(kind):
            return f"has the page {quoted(page)} of {fault}"
    return None


def unlisted(row: dict[str, Any]) -> str | None:
    """Say what a row lacks, or says wrongly, that the home's lists are built from, or None."""
    if row.get("name") in (None, ""):
        return "has no name"
    if row.get("kind") is None:
        return "has no kind"
    if fault := wordless(row["kind"]):
        return f"has {fault}"
    # JSON's null is how many writers say none, so it is no pages, as an absent key is.
    return None if row.get("pages") is None else unpaged(row["pages"])


def unwritable(row: dict[str, Any]) -> str | None:
    """Say what a row holds that no strict reader of rows.json takes, nor any page draws.

    Python reads NaN, an infinity and a number too large to be anything else,
    and writes them back as no JSON; a lone surrogate it writes as no text.
    """
    try:
        json.dumps(row, ensure_ascii=False, allow_nan=False).encode("utf-8")
    except UnicodeEncodeError:
        return "holds a lone surrogate, which isn't text"
    except ValueError:
        return "holds NaN or an infinity, which isn't JSON"
    return None
