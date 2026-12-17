"""Hold each sentence the launcher journals to quoting what it was handed.

The shell's journal lines that open `launcher: ` are copied off the machine
each hour for the cells that read how the launcher fared, through a filter
that keeps a line's bare words as the launcher's own and passes a quoted
string only where it is one of the kinds it lists. So a text the shell was
handed (a session's title, a daemon's why, a machine's or a program's name)
may stand in such a line only quoted whole as JSON, by `Presented.quoted` or
`JSON.stringify`, where no quote or line break in it ends the string early;
bare, a word of Joel's would be read as the launcher's and leave with it.
A search by hand for the bare ones found a dozen of forty (2026-12-16), so
the tree is read (every-launcher-sentence-quotes-what-it-was-given).

Reads every .qml and .js under the folder given, but its tests', and takes
as a sentence each string or template that opens `launcher: ` with what is
joined to it by `+`. Each part a sentence works out, a template's `${}` or
an operand that is no string, must be one of:

- quoted: a call of `quoted`, `Presented.quoted` or `JSON.stringify` that is
  the whole part, never sliced after;
- a number by its shape: a call of `Math`'s, a `.length`, a `.toFixed()`, a
  subtraction, a product, a quotient or a number written out;
- words written out: a string, or a choice (`?:`, `||`, `??`) or a joining
  (`+`, a template) of parts that each pass;
- listed in the ledger given, a line `PATH KIND TIMES PART` for the file it
  stands in, its kind one of KINDS below, which says why it needs no
  quotes, and its times how many of the file's sentences' parts it is.

It fails, naming each line, on a part that is none of these, and on a
listed part said more times or fewer than its line counts, so a new
sentence can't say a text bare under a name an older one was listed by,
and the ledger holds only what is said bare now; a ledger line of another
shape or kind fails too. And it
fails on a part that stands between quotes the sentence wrote by hand, as
`"${name}"` does, whatever the ledger says of it: such quotes escape
nothing, so a quote in the text ends the string early.

Read as text, so it doesn't see:

- whether a listed part is of its kind: the ledger is taken at its word,
  and what says a part's kind true is the reading it was listed by;
- a sentence's later pieces where it is built in more than one statement,
  as one whose opening is named and joined to its ends afterwards;
- what a listed part's own making quotes, as a sentence made by a function
  of another file and said after `launcher: `;
- a line that reaches the journal by another opening than `launcher: `.

Usage: every-launcher-sentence-quotes-what-it-was-given.py FOLDER LEDGER
"""

import re
import sys
from collections import Counter
from pathlib import Path

# How every sentence held here opens, inside its string.
OPENS = "launcher: "

# Why a part may stand bare, as the ledger names it: a count, a size or a
# length of time; a time of day the shell wrote; a session's address, six
# letters and digits; a key of the launcher's own vocabulary, as a place's
# name in the Nix config or a kind's word; a file of the shell's own; words
# the shell's own code wrote, each handed text within them quoted; a name
# or a call whose own making quotes it whole, which this reading can't
# follow; and, owed, one of the few that escape a handed text and then cut
# its quotes off, listed until each says it whole, and never added to.
KINDS = ("number", "clock", "address", "key", "file", "words", "quoted", "owed")
# A ledger line's fields, its part last and holding what spaces it likes,
# and how its times are written: a number from 1.
FIELDS = 4
TIMES = re.compile(r"[1-9]\d*")

# A call that is a whole part and quotes it.
QUOTES = re.compile(r"(?:Presented\.quoted|quoted|JSON\.stringify)\(")
# A call or a read that is a whole part and makes a number.
NUMBERS = re.compile(r"(?:Math\.\w+|Number)\(")
COUNTED = re.compile(r"(?:\.length|\.toFixed\(\d*\)|^\d+(?:\.\d+)?)$")
# How many pieces a part splits into at its closing brackets where one bracket
# closes the whole of it: what stands before that bracket, and nothing after.
CLOSED_ONCE = 2
# What may stand before a `/` that opens a pattern rather than divides.
BEFORE_PATTERN = "(,=:[!&|?{};+-*%<>~^"

Token = tuple[str, int, int]


def quote_end(text: str, at: int) -> int:
    """Give the index past the string whose quote stands at `at`."""
    end = at + 1
    while end < len(text) and text[end] != text[at] and text[end] != "\n":
        end += 2 if text[end] == "\\" else 1
    return end + 1


def template_end(text: str, at: int) -> int:
    """Give the index past the template whose backtick stands at `at`."""
    end = at + 1
    while end < len(text) and text[end] != "`":
        if text[end] == "\\":
            end += 2
        elif text.startswith("${", end):
            end = worked_end(text, end + 2)
        else:
            end += 1
    return end + 1


def worked_end(text: str, at: int) -> int:
    """Give the index past the `}` closing a `${` whose inside opens at `at`."""
    depth = 1
    while at < len(text) and depth > 0:
        letter = text[at]
        if letter in "\"'":
            at = quote_end(text, at)
        elif letter == "`":
            at = template_end(text, at)
        else:
            depth += (letter == "{") - (letter == "}")
            at += 1
    return at


def pattern_end(text: str, at: int) -> int:
    """Give the index past the pattern whose slash stands at `at`."""
    end = at + 1
    classed = False
    while end < len(text) and text[end] != "\n" and (classed or text[end] != "/"):
        if text[end] == "\\":
            end += 1
        classed = (classed or text[end] == "[") and text[end] != "]"
        end += 1
    return end + 1


def tokens(text: str) -> list[Token]:
    """Give each string, template, comment and pattern of the code, with where it stands."""
    found: list[Token] = []
    at = 0
    last = ""
    while at < len(text):
        letter = text[at]
        end = at + 1
        kind = ""
        if text.startswith("//", at):
            kind, end = "comment", text.find("\n", at) % (len(text) + 1)
        elif text.startswith("/*", at):
            kind, end = "comment", (text.find("*/", at + 2) + 2) % (len(text) + 3)
        elif letter in "\"'":
            kind, end = "string", quote_end(text, at)
        elif letter == "`":
            kind, end = "template", template_end(text, at)
        elif letter == "/" and (last == "" or last in BEFORE_PATTERN):
            kind, end = "pattern", pattern_end(text, at)
        if kind:
            found.append((kind, at, min(end, len(text))))
        if kind != "comment" and not letter.isspace():
            last = '"' if kind else letter
        at = min(end, len(text))
    return found


def template_parts(source: str) -> list[str]:
    """Give what a template works out, each `${}` of it, from its source with its backticks."""
    parts: list[str] = []
    at = 1
    while at < len(source) - 1:
        if source[at] == "\\":
            at += 2
        elif source.startswith("${", at):
            end = worked_end(source, at + 2)
            parts.append(source[at + 2 : end - 1])
            at = end
        else:
            at += 1
    return parts


def signs_at(part: str, signs: tuple[str, ...]) -> list[tuple[int, str]]:
    """Give where each of `signs` stands in a part, outside its strings and brackets."""
    spans = {start: end for _, start, end in tokens(part)}
    found: list[tuple[int, str]] = []
    depth = 0
    at = 0
    while at < len(part):
        if at in spans:
            at = spans[at]
            continue
        letter = part[at]
        depth += (letter in "([{") - (letter in ")]}")
        sign = next((sign for sign in signs if depth == 0 and part.startswith(sign, at)), "")
        if sign and at > 0:
            found.append((at, sign))
        at += max(len(sign), 1)
    return found


def split(part: str, signs: tuple[str, ...]) -> list[str]:
    """Give the pieces of a part that any of `signs` joins, outside its strings and brackets."""
    pieces: list[str] = []
    begun = 0
    for at, sign in signs_at(part, signs):
        pieces.append(part[begun:at])
        begun = at + len(sign)
    return [*pieces, part[begun:]]


def choice(part: str) -> tuple[str, str] | None:
    """Give the two a `?:` chooses between, where the part is one, and never what it asks."""
    # `?.` and `??` are read as themselves, so only a choice's own `?` is left.
    asks = [(at, sign) for at, sign in signs_at(part, ("?.", "??", "?", ":")) if len(sign) == 1]
    if not asks or asks[0][1] != "?":
        return None
    depth = 0
    for at, sign in asks:
        depth += 1 if sign == "?" else -1
        if depth == 0:
            return part[asks[0][0] + 1 : at], part[at + 1 :]
    return None


def whole_call(part: str, opening: re.Pattern[str]) -> bool:
    """Say whether the part is one call that `opening` opens, nothing standing after it."""
    found = opening.match(part)
    if not found:
        return False
    return len(split(part[found.end() - 1 :], (")",))) == CLOSED_ONCE and part.endswith(")")


def unwrapped(part: str) -> str:
    """Give the part without brackets that stand around the whole of it."""
    part = part.strip()
    while part.startswith("(") and part.endswith(")") and len(split(part, (")",))) == CLOSED_ONCE:
        part = part[1:-1].strip()
    return part


def made_of(part: str) -> list[str]:
    """Give the sides of a part that is a choice or a joining; none where it is neither."""
    chosen = choice(part)
    if chosen:
        return list(chosen)
    for signs in (("??", "||"), ("+",)):
        pieces = split(part, signs)
        if len(pieces) > 1:
            return pieces
    return []


def bare(part: str) -> list[str]:
    """Give what of a part is neither quoted, a number by its shape, nor words written out."""
    part = unwrapped(re.sub(r"\s+", " ", part))
    if part == "" or whole_call(part, QUOTES) or whole_call(part, NUMBERS):
        return []
    sides = made_of(part)
    if sides:
        return [left for side in sides for left in bare(side)]
    counted = len(split(part, ("-", "*", "/", "%"))) > 1 or COUNTED.search(part) is not None
    if counted or (part[0] in "\"'" and quote_end(part, 0) == len(part)):
        return []
    if part.startswith("`") and template_end(part, 0) == len(part):
        return [left for piece in template_parts(part) for left in bare(piece)]
    return [part]


def sentence(text: str, spans: dict[int, Token], opened: Token) -> list[str]:
    """Give the string or template a sentence opens with and each thing joined to it by `+`."""
    joined = [text[opened[1] : opened[2]]]
    at = opened[2]
    while True:
        rest = between(text, spans, at)
        if not text.startswith("+", rest):
            return joined
        begun = between(text, spans, rest + 1)
        at = operand_end(text, spans, begun)
        joined.append(text[begun:at])


def between(text: str, spans: dict[int, Token], at: int) -> int:
    """Give where code next stands at or after `at`, past space and comments."""
    while at < len(text) and (text[at].isspace() or spans.get(at, ("",))[0] == "comment"):
        at = spans[at][2] if at in spans else at + 1
    return at


def operand_end(text: str, spans: dict[int, Token], at: int) -> int:
    """Give where the operand opening at `at` ends: at a `+`, or where what holds it does."""
    depth = 0
    while at < len(text):
        if at in spans:
            at = spans[at][2]
            continue
        letter = text[at]
        if depth == 0 and letter in ")]},;+":
            return at
        depth += (letter in "([{") - (letter in ")]}")
        at += 1
    return at


def template_words(source: str) -> list[str]:
    """Give a template's own words, each run of them between what it works out."""
    words = [""]
    at = 1
    while at < len(source) - 1:
        if source.startswith("${", at):
            at = worked_end(source, at + 2)
            words.append("")
        else:
            words[-1] += source[at]
            at += 1
    return words


def hand_quoted(joined: list[str]) -> bool:
    """Say whether a sentence's pieces set a worked-out part between quotes written by hand.

    A quote written by hand stands against a part where a template's own words end on one
    before a `${` or open on one after its `}`, or a string joined by `+` ends or opens on
    one beside what it is joined to.
    """
    # The sentence's own words in runs, a new one begun at each part it works out.
    runs = [""]
    for piece in (each.strip() for each in joined):
        if piece[0] == "`" and template_end(piece, 0) == len(piece):
            words = template_words(piece)
            runs[-1] += words[0]
            runs += words[1:]
        elif piece[0] in "\"'" and quote_end(piece, 0) == len(piece):
            runs[-1] += piece[1:-1]
        else:
            runs.append("")
    for at, run in enumerate(runs):
        if at + 1 < len(runs) and run.endswith('"'):
            return True
        if at > 0 and run.removeprefix("\\").startswith('"'):
            return True
    return False


def sentences(text: str) -> list[tuple[int, list[str], bool]]:
    """Give each sentence of a file's text: its line, what it leaves bare, if it quotes by hand."""
    found = tokens(text)
    spans = {start: (kind, start, end) for kind, start, end in found}
    said: list[tuple[int, list[str], bool]] = []
    for kind, start, end in found:
        if kind not in ("string", "template") or not text.startswith(OPENS, start + 1):
            continue
        joined = sentence(text, spans, (kind, start, end))
        parts = [left for piece in joined for left in bare(piece)]
        said.append((text.count("\n", 0, start) + 1, parts, hand_quoted(joined)))
    return said


def ledger(path: Path) -> tuple[dict[tuple[str, str], tuple[str, int]], list[str]]:
    """Read the ledger: each part's kind and times by its file and itself, and the lines misread."""
    listed: dict[tuple[str, str], tuple[str, int]] = {}
    misread: list[str] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.strip() == "" or line.startswith("#"):
            continue
        fields = line.split(" ", FIELDS - 1)
        shaped = len(fields) == FIELDS and fields[1] in KINDS and TIMES.fullmatch(fields[2])
        if not shaped or (fields[0], fields[3]) in listed:
            misread.append(f"{path.name}:{number}: {line}")
        else:
            listed[(fields[0], fields[3])] = (fields[1], int(fields[2]))
    return listed, misread


def miscounted(
    listed: dict[tuple[str, str], tuple[str, int]], said: Counter[tuple[str, str]]
) -> list[str]:
    """Give each listed part its sentences say more times, or fewer, than its line counts."""
    return [
        f"{name} {kind} {times} {part}: said {said[(name, part)]} times"
        for (name, part), (kind, times) in sorted(listed.items())
        if said[(name, part)] != times
    ]


def main(folder: Path, listing: Path) -> int:
    """Check every sentence under the folder against the ledger; 1 if any strays."""
    listed, misread = ledger(listing)
    used: Counter[tuple[str, str]] = Counter()
    strays: list[str] = []
    by_hand: list[str] = []
    read = 0
    for path in sorted(folder.rglob("*")):
        name = str(path.relative_to(folder))
        if path.suffix not in (".qml", ".js") or "tests" in path.relative_to(folder).parts:
            continue
        for line, parts, hand in sentences(path.read_text(encoding="utf-8")):
            read += 1
            by_hand += [f"{name}:{line}"] if hand else []
            used.update((name, part) for part in parts)
            strays += [f"{name}:{line}: {part}" for part in parts if (name, part) not in listed]
    said = [
        (
            strays,
            (
                "The sentences above work out a part that is neither quoted nor listed; quote "
                "what was handed with Presented.quoted, or list what is the launcher's own by "
                "its kind."
            ),
        ),
        (
            by_hand,
            (
                "The sentences above set a part between quotes written by hand, which escape "
                "nothing; quote it with Presented.quoted, which writes the quotes itself."
            ),
        ),
        (
            miscounted(listed, used),
            (
                "The file's sentences say each part above another number of times than the "
                "ledger counts. Said more, a sentence new or changed says it: quote what was "
                "handed with Presented.quoted, and count again only what is the launcher's own. "
                "Said fewer, lower its count, or take its line off at none."
            ),
        ),
        (
            misread,
            (
                f"The ledger's lines above aren't `PATH KIND TIMES PART`, the kind one of "
                f"{', '.join(KINDS)}, the times a number from 1, each part listed once."
            ),
        ),
        ([] if read else [f"{folder} holds no sentence opening `{OPENS}`."], "Nothing was read."),
    ]
    for lines, why in said:
        for each in lines:
            print(each)
        if lines:
            print(why)
    return 1 if any(lines for lines, _ in said) else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), Path(sys.argv[2])))
