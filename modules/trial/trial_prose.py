"""Counts over a piece of prose, which need no reader: its length, its sentences, its shape.

What is counted is running prose: a fenced block of code is left out, since it isn't read as
speech. A sentence is what ends in a full stop, a question mark or an exclamation mark and
holds more than two words. An id is a quest's or a document's id, a change's number, a commit's
hash or a six-character address; a path is a file's path or a file's name by its ending, and a
span of code in backticks counts with them, since each is a thing the reader has to look up.
"""

from __future__ import annotations

import re
import statistics

ID = re.compile(
    r"\b(?:QEST|PLAN|RSCH|BRIF|RPRT)-\d{8}-[A-Z0-9]{6}\b|#\d{3,}|\b[0-9a-f]{7,40}\b"
    r"|\b(?=[A-Z0-9]*\d)(?=[A-Z0-9]*[A-Z])[A-Z0-9]{6}\b"
)
PATHS = re.compile(
    r"(?:~|\.{0,2})/[\w.\-]+/[\w.\-/]+|\b[\w\-]+\.(?:rs|ts|nix|md|py|sh|json|toml|qml)\b"
)
# A list's mark is followed by a space: a line that opens in bold, or with 3.5, is prose.
LISTED = re.compile(r"\s*(?:[-*+]\s|\d+[.)]\s|\|)")
# A sentence past this many words is counted as long.
LONG_WORDS = 30
# A run of words this short isn't a sentence: a heading's end, a label.
FEW_WORDS = 2

# A paragraph that is one line of heading and nothing else, which says nothing by itself.
HEADING = re.compile(r"\s*#+ .*")


def first_paragraph(text: str) -> str:
    """Give a piece's first paragraph, the one a reader who stops early has read.

    A heading standing alone above it isn't one: the paragraph is the first that says
    something. None where the piece holds no paragraph at all.
    """
    for part in re.split(r"\n\s*\n", text.strip()):
        if part.strip() and not HEADING.fullmatch(part.strip()):
            return part.strip()
    return ""


# How an item's piece is cut from another's, by the name an item gives under `cut`.
CUTS = {"first-paragraph": first_paragraph}

# Each count's name, and what a table's column says of it.
COLUMNS = (
    ("words", "words"),
    ("first", "first paragraph"),
    ("sentence", "words a sentence"),
    ("long", "% sentences over 30"),
    ("ids", "ids per 100 words"),
    ("paths", "paths and code per 100"),
    ("listy", "% lines in lists or tables"),
)
# The counts a table gives as the median of its pieces; the rest it gives as their mean.
MEDIANS = ("words", "first")


def counts(text: str) -> dict[str, float]:
    """Count a piece's words, its first paragraph, its sentences, its ids, paths and lists."""
    prose = re.sub(r"```.*?```", " ", text, flags=re.DOTALL)
    lines = [line for line in prose.split("\n") if line.strip()]
    words = prose.split()
    sentences = [
        len(sentence.split())
        for sentence in re.split(r"(?<=[.!?])\s+", re.sub(r"\s+", " ", prose))
        if len(sentence.split()) > FEW_WORDS
    ] or [0]
    first = next((part for part in re.split(r"\n\s*\n", text.strip()) if part.strip()), "")
    spans = prose.count("`") // 2
    return {
        "words": len(words),
        "first": len(first.split()),
        "sentence": statistics.mean(sentences),
        "long": 100 * sum(1 for length in sentences if length > LONG_WORDS) / len(sentences),
        "ids": 100 * len(ID.findall(prose)) / max(1, len(words)),
        "paths": 100 * (len(PATHS.findall(prose)) + spans) / max(1, len(words)),
        "listy": 100 * sum(1 for line in lines if LISTED.match(line)) / max(1, len(lines)),
    }
