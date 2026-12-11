"""Print what Joel's kitty measures under a window's last row, for checks.nix.

It reads the kitty.conf given, with the files it includes, and for each
number of dots to the inch given prints one line of three numbers, in
pixels as kitty rounds them there: how tall a row of its face is, by kitty's
own font code; the padding it keeps under a window; and the padding given
in points, which is the one its files tell the portal to ask for its own
window (portal-band).

usage: kitty +launch row.py KITTY.CONF POINTS DOTS...
"""

import sys

from kitty.config import load_config
from kitty.fonts import render


def pixels(points: float, dots: float) -> int:
    """Points as the pixels kitty pads by, rounded as kitty rounds them."""
    return int(points * dots / 72 + 0.5)


def main() -> None:
    """Load the configuration, then measure it at every number of dots."""
    config, band, *every = sys.argv[1:]
    options = load_config(config)
    # As in shape.py: made from the configuration, the faces are kitty's
    # own for the account.
    render.defaults = options
    family = options.font_family.created_from_string
    for dots in map(float, every):
        with render.setup_for_testing(family, options.font_size, dots) as (_, _, row):
            padding = pixels(options.window_padding_width.bottom, dots)
            print(row, padding, pixels(float(band), dots))


main()
