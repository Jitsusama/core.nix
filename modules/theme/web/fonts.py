"""Cut one of the theme's fonts into a small WOFF2 file for a website.

A site ships its own fonts, since a font from anyone else's server costs a
connection and tells them who read the page. The installed files are far too
big to send: each holds every script the face draws and every width and slant
it has. So each is cut to the characters a page in English uses, its marks
and arrows and box drawing among them, with every OpenType feature kept,
since the theme turns many on; and any axis the web never moves is pinned,
such as Monaspace's width.

A cut is a Modified Version under the SIL Open Font License, which may not
carry a Reserved Font Name. So a face whose licence reserves its name is
renamed, given as --rename=OLD=NEW: every name record that spells OLD,
with or without its spaces, or OLD's first word alone, spells NEW instead,
but for the copyright, the trademark, the makers, the description and the
licence, which stay as released; a PostScript name spells NEW without its
spaces. A cut takes one rename. --reserved=WORD,WORD names every name the
licence reserves, subfamilies included; a record outside those kept that
still spells one, in any case, refuses the cut.

--names reads a cut back instead, for a check: it fails unless the font's
family holds FAMILY and no record outside those kept spells a reserved word.

usage: fonts.py <font> <out.woff2> <unicodes> [--rename=OLD=NEW]
                [--reserved=WORD,...] [<tag=value>...]
       fonts.py --names <font> <family> <word,...>
"""

import io
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

# The name records a rename leaves as released: the copyright (0), the
# trademark (7), the makers and their addresses (8, 9, 11, 12), the
# description (10), which says where the face comes from, and the licence
# (13, 14).
KEPT = {0, 7, 8, 9, 10, 11, 12, 13, 14}


def family(font: TTFont) -> str:
    """Read the font's family, its typographic one where it gives one."""
    return font["name"].getDebugName(16) or font["name"].getDebugName(1) or ""


def still_named(font: TTFont, reserved: list[str]) -> list[str]:
    """Each record outside the kept ones that spells a reserved word, in any case."""
    return sorted(
        {
            f"{record.nameID} {record.toUnicode()!r} ({word})"
            for record in font["name"].names
            if record.nameID not in KEPT
            for word in reserved
            if word.casefold() in record.toUnicode().casefold()
        }
    )


# The PostScript name and its prefix for instances, which may hold no space.
POSTSCRIPT = {6, 25}
# What an instance gives for its PostScript name when it names none.
NONE = 0xFFFF


def postscript(font: TTFont) -> set[int]:
    """Name the records that spell a PostScript name: its own and each instance's."""
    instances = font["fvar"].instances if "fvar" in font else []
    return POSTSCRIPT | {i.postscriptNameID for i in instances if i.postscriptNameID != NONE}


def renaming(font: TTFont, old: str, source: str) -> None:
    """Refuse a font whose family isn't old, since the rename would miss it."""
    if old not in family(font):
        sys.exit(
            f"{source}: its family is {family(font)!r}, not {old!r}, so the rename would miss it"
        )


def renamed(font: TTFont, old: str, new: str) -> list[str]:
    """Spell new for old in every name record but the kept ones.

    Answers the words the rename must leave no record spelling: the old
    name's family root and each of its words.
    """
    root = old.split(maxsplit=1)[0]
    spaceless = postscript(font)
    for record in font["name"].names:
        if record.nameID in KEPT:
            continue
        spaced = new.replace(" ", "") if record.nameID in spaceless else new
        # The whole name, then its PostScript spelling, then the bare family a
        # sample line may use. The first renames every record that spells the
        # old name with its space; in a PostScript record it writes the new
        # name without one. A released PostScript record, such as
        # MonaspaceNeonVar-Regular, has no space, so the second renames it.
        spellings = [(old, spaced), (old.replace(" ", ""), new.replace(" ", "")), (root, spaced)]
        text = record.toUnicode()
        for was, now in spellings:
            text = text.replace(was, now)
        record.string = text
    return [root, *old.split()]


def pinned(axes: list[str], source: str) -> dict[str, float]:
    """Read the axes to pin, each written as tag=value."""
    location = {}
    for axis in axes:
        tag, _, value = axis.partition("=")
        try:
            location[tag] = float(value)
        except ValueError:
            sys.exit(f"{source}: an axis is written tag=value, not {axis!r}")
    return location


def names(source: str, expected: str, reserved: str) -> None:
    """Fail unless a cut's family holds expected and it spells no reserved word."""
    font = TTFont(source)
    if expected not in family(font):
        sys.exit(f"{source}: its family is {family(font)!r}, not {expected!r}")
    left = still_named(font, [word for word in reserved.split(",") if word])
    if left:
        sys.exit(f"{source}: still names a reserved word in name records {', '.join(left)}")


def flags(rest: list[str], source: str) -> tuple[list[list[str]], list[str], list[str]]:
    """Read a cut's renames as old and new, its reserved words, and its axes."""
    renames = [arg.removeprefix("--rename=") for arg in rest if arg.startswith("--rename=")]
    reserved = [
        word
        for arg in rest
        if arg.startswith("--reserved=")
        for word in arg.removeprefix("--reserved=").split(",")
        if word
    ]
    axes = [arg for arg in rest if not arg.startswith(("--rename=", "--reserved="))]
    unknown = [arg for arg in axes if arg.startswith("-")]
    if unknown:
        sys.exit(f"{source}: no such flag: {', '.join(unknown)}")
    for rename in renames:
        if rename.count("=") != 1 or not all(side.strip() for side in rename.split("=")):
            sys.exit(f"{source}: a rename is written --rename=OLD=NEW, not --rename={rename}")
    if len(renames) > 1:
        sys.exit(f"{source}: a cut takes one rename, not {len(renames)}")
    if reserved and not renames:
        sys.exit(f"{source}: reserved names are given, but no rename to replace them")
    return [rename.split("=") for rename in renames], reserved, axes


def main() -> None:
    """Pin the axes named, cut the font to the characters given, and write it."""
    if sys.argv[1:2] == ["--names"]:
        try:
            _, cut, expected, words = sys.argv[1:]
        except ValueError:
            sys.exit(__doc__)
        names(cut, expected, words)
        return
    try:
        source, out, unicodes, *rest = sys.argv[1:]
    except ValueError:
        sys.exit(__doc__)
    pairs, reserved, axes = flags(rest, source)
    location = pinned(axes, source)
    options = subset.Options()
    options.layout_features = ["*"]
    options.flavor = "woff2"
    options.name_IDs = ["*"]
    # Read whole, not as each table is asked for: Fraunces' variations, read
    # lazily, lose glyphs the cut keeps.
    font: TTFont = subset.load_font(source, options, lazy=False)
    for old, _ in pairs:
        renaming(font, old, source)
    if location:
        tags = {axis.axisTag for axis in font["fvar"].axes}
        if not set(location) <= tags:
            sys.exit(f"{source}: no such axis: given {sorted(location)}, has {sorted(tags)}")
        # Written out and read back, since the instancer leaves the glyphs'
        # variations keyed by names the cut can no longer find.
        buffer = io.BytesIO()
        instantiateVariableFont(font, location).save(buffer)
        buffer.seek(0)
        font = TTFont(buffer, lazy=False)
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=subset.parse_unicodes(unicodes))
    cutter.subset(font)
    spelled = [word for old, new in pairs for word in renamed(font, old, new)]
    left = still_named(font, [*spelled, *reserved])
    if left:
        sys.exit(
            f"{source}: still names a reserved word in name records {', '.join(left)};"
            " spell that form in renamed(), or, if the licence keeps the record,"
            " add its ID to KEPT"
        )
    subset.save_font(font, out, options)


if __name__ == "__main__":
    main()
