"""Hold what Joel's kitty tells the portal to one row of its face, for checks.nix.

It reads the kitty.conf given, with the files it includes, and the file
beside it that says, in points, the bottom padding the portal is to ask for
its own window. At the number of dots to the inch given it measures, in
pixels as kitty rounds them there: how tall a row of the face is, by kitty's
own font code; the padding kitty keeps under a window; and the padding the
file says. It ends well where the second less the third is the first, which
is a window that gains exactly a row, and says all three where it isn't.

usage: kitty +launch row.py KITTY.CONF PORTAL-BAND DOTS
"""

import sys
from pathlib import Path

from kitty.config import load_config
from kitty.fonts import render


def pixels(points: float, dots: float) -> int:
    """Points as the pixels kitty pads by, rounded as kitty rounds them."""
    return int(points * dots / 72 + 0.5)


def main() -> None:
    """Load the configuration, then measure it at the dots given."""
    config, band, dots = sys.argv[1], Path(sys.argv[2]).read_text(), float(sys.argv[3])
    options = load_config(config)
    # As in shape.py: made from the configuration, the faces are kitty's
    # own for the account.
    render.defaults = options
    family = options.font_family.created_from_string
    with render.setup_for_testing(family, options.font_size, dots) as (_, _, row):
        padding = pixels(options.window_padding_width.bottom, dots)
        asked = pixels(float(band), dots)
    if padding - asked != row:
        sys.exit(f"a row is {row} pixels, the padding {padding} and the portal's {asked}")


main()
