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
but for the copyright, the trademark, the makers and the licence, which
stay as released.

usage: fonts.py <font> <out.woff2> <unicodes> [--rename=OLD=NEW] [<tag=value>...]
"""

import io
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

# The name records a rename leaves as released: the copyright, the
# trademark, the makers and their addresses, and the licence.
KEPT = {0, 7, 8, 9, 10, 11, 12, 13, 14}


def renamed(font: TTFont, old: str, new: str) -> None:
    """Spell new for old in every name record but the kept ones.

    Refuses a font whose family isn't old, since the rename would miss it,
    or one that would still spell old outside the kept records.
    """
    family = font["name"].getDebugName(16) or font["name"].getDebugName(1) or ""
    if old not in family:
        sys.exit(f"its family is {family!r}, not {old!r}, so the rename would miss it")
    root = old.split(maxsplit=1)[0]
    # The whole name, then its PostScript spelling, then the bare family a
    # sample line may use.
    spellings = [(old, new), (old.replace(" ", ""), new.replace(" ", "")), (root, new)]
    for record in font["name"].names:
        if record.nameID in KEPT:
            continue
        text = record.toUnicode()
        for was, now in spellings:
            text = text.replace(was, now)
        record.string = text
    left = [
        record.nameID
        for record in font["name"].names
        if record.nameID not in KEPT and root in record.toUnicode()
    ]
    if left:
        sys.exit(f"still named {root} in name records {sorted(set(left))}")


def pinned(axes: list[str]) -> dict[str, float]:
    """Read the axes to pin, each written as tag=value."""
    location = {}
    for axis in axes:
        tag, value = axis.split("=")
        location[tag] = float(value)
    return location


def main() -> None:
    """Pin the axes named, cut the font to the characters given, and write it."""
    source, out, unicodes, *rest = sys.argv[1:]
    renames = [arg.removeprefix("--rename=") for arg in rest if arg.startswith("--rename=")]
    axes = [arg for arg in rest if not arg.startswith("--rename=")]
    options = subset.Options()
    options.layout_features = ["*"]
    options.flavor = "woff2"
    options.name_IDs = ["*"]
    # Read whole, not as each table is asked for: Fraunces' variations, read
    # lazily, lose glyphs the cut keeps.
    font: TTFont = subset.load_font(source, options, lazy=False)
    location = pinned(axes)
    if location:
        tags = {axis.axisTag for axis in font["fvar"].axes}
        if not set(location) <= tags:
            sys.exit(f"no such axis: given {sorted(location)}, has {sorted(tags)}")
        # Written out and read back, since the instancer leaves the glyphs'
        # variations keyed by names the cut can no longer find.
        buffer = io.BytesIO()
        instantiateVariableFont(font, location).save(buffer)
        buffer.seek(0)
        font = TTFont(buffer, lazy=False)
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=subset.parse_unicodes(unicodes))
    cutter.subset(font)
    for rename in renames:
        old, new = rename.split("=")
        renamed(font, old, new)
    subset.save_font(font, out, options)


if __name__ == "__main__":
    main()
