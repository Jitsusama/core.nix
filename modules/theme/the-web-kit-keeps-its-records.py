"""Fail unless a renamed cut keeps the records the licence keeps, and spaceless PostScript names.

The licence keeps a face's copyright (0), trademark (7), makers and their
addresses (8, 9, 11, 12), description (10) and licence (13, 14) as released.
This check writes that set itself, so fonts.py keeping fewer fails here, as
does a cut that changes or drops one. A record the cut kept must read as
released; every kept ID the face has must survive in some record. And no
PostScript name, the face's own or an instance's, may hold a space: this
check finds those records itself, so fonts.py missing one fails here too.

usage: the-web-kit-keeps-its-records.py <fonts.py> <released.ttf> <cut.woff2>
"""

import importlib.util
import sys
from typing import TYPE_CHECKING

from fontTools.ttLib import TTFont

if TYPE_CHECKING:
    from types import ModuleType

LICENCE_KEEPS = {0, 7, 8, 9, 10, 11, 12, 13, 14}
POSTSCRIPT_NAMES = {6, 25}
NO_NAME = 0xFFFF


def load(path: str) -> ModuleType:
    """Load fonts.py, which is a script rather than a package."""
    spec = importlib.util.spec_from_file_location("fonts", path)
    if spec is None or spec.loader is None:
        sys.exit(f"{path}: not a Python file to load")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def kept(font: TTFont) -> dict[tuple[int, int, int, int], str]:
    """Each kept record's text, by its ID, platform, encoding and language."""
    return {
        (r.nameID, r.platformID, r.platEncID, r.langID): r.toUnicode()
        for r in font["name"].names
        if r.nameID in LICENCE_KEEPS
    }


def postscript(font: TTFont) -> set[int]:
    """Find the records spelling a PostScript name: the face's own and each instance's."""
    instances = font["fvar"].instances if "fvar" in font else []
    return POSTSCRIPT_NAMES | {
        i.postscriptNameID for i in instances if i.postscriptNameID != NO_NAME
    }


def main() -> None:
    """Compare the cut's kept records with the released face's."""
    fonts_path, released_path, cut_path = sys.argv[1:]
    fonts = load(fonts_path)
    if fonts.KEPT != LICENCE_KEEPS:
        sys.exit(f"fonts.py keeps {sorted(fonts.KEPT)}, not {sorted(LICENCE_KEEPS)}")
    cut_font = TTFont(cut_path)
    released, cut = kept(TTFont(released_path)), kept(cut_font)
    changed = sorted(key for key, text in cut.items() if released.get(key) != text)
    if changed:
        sys.exit(f"the cut changed its kept records {changed}")
    lost = sorted({key[0] for key in released} - {key[0] for key in cut})
    if not released or lost:
        sys.exit(f"the cut lost its kept records {lost or 'all'}")
    spaced = sorted(
        f"{r.nameID} {r.toUnicode()!r}"
        for r in cut_font["name"].names
        if r.nameID in postscript(cut_font) and " " in r.toUnicode()
    )
    if spaced:
        sys.exit(f"the cut spells a PostScript name with a space: {', '.join(spaced)}")


if __name__ == "__main__":
    main()
