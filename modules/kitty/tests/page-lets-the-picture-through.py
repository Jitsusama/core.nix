"""Picture the account's kitty on niri, and hold its page to how clear the theme makes it.

    page-lets-the-picture-through.py THROUGH OPAQUE TEXT CELL PICTURE

Starts a kitty on the niri in NIRI_SOCKET, whose backdrop the check has
made white where the desktop's picture would be, with rows of full blocks
in the page's own text colour and rows of blank cells coloured CELL, and
pictures the screen with grim until it holds in two looks running, since
niri fades a window in as it opens and a look late in the fade can pass
for the page it settles on. Each colour is one the theme gives, as
`#rrggbb`. It fails unless, by its deadline:

- the page, the most of the window, is THROUGH, the terminal's background
  with white let through it as far as the theme's `window.opacity` says,
  which takes kitty clearing its page and niri drawing nothing behind the
  window: a border drawn as a slab behind it tints the page instead;
- next to none of the screen is OPAQUE, the terminal's background drawn
  whole;
- the blocks are TEXT and the coloured cells CELL, each drawn whole, which
  takes kitty clearing its page alone, where a window made clear by niri
  lets the white through its letters too.

The screen is written to PICTURE as a PNG, for a person to look at. A
failure says the colours the screen held most of, since a failed build
keeps no picture.
"""

import re
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

type Colour = tuple[int, int, int]

# How long, in seconds, kitty has to draw and grim to answer: both draw in
# software here, on a builder that may be running many builds beside this.
DEADLINE = 120
# How long, in seconds, between looks at the screen.
LOOK = 0.5
# How many rows of blocks, and of coloured cells, are drawn, and how many
# cells across each is.
ROWS = 6
ACROSS = 20
# The fewest pixels the blocks, and the coloured cells, cover: a cell is
# over 100 pixels at the smallest size the theme's type is drawn, and there
# are 120 of each.
MARKED = 6000
# The fewest pixels of page: the window is half a screen of 1280 by 800.
PAGE = 200_000
# How far each of a pixel's three levels may stand from the colour it's
# held to, for the rounding of two programs mixing in turn.
NEAR = 2
# What a picture's file opens with, as grim writes a PPM: its kind, its
# width, its height and its deepest level, and one blank before its pixels.
OPENING = re.compile(rb"P6\s+(\d+)\s+(\d+)\s+255\s")


def colour(code: str) -> Colour:
    """Give the three levels a `#rrggbb` names."""
    return (int(code[1:3], 16), int(code[3:5], 16), int(code[5:7], 16))


def named(levels: Colour) -> str:
    """Give the `#rrggbb` that names three levels."""
    red, green, blue = levels
    return f"#{red:02x}{green:02x}{blue:02x}"


def asked(*words: str) -> bytes:
    """Give what a program printed, or fail where it refused or hadn't ended by the deadline."""
    try:
        said = subprocess.run(words, capture_output=True, check=False, timeout=DEADLINE)
    except subprocess.TimeoutExpired:
        sys.exit(f"after {DEADLINE} s, {words[0]} hadn't answered {' '.join(words[1:])}")
    if said.returncode != 0:
        sys.exit(f"{words[0]} refused {' '.join(words[1:])}: {said.stderr.decode()}")
    return said.stdout


def pictured() -> Counter[Colour]:
    """Give how many of the screen's pixels are each colour."""
    seen = asked("grim", "-t", "ppm", "-")
    opening = OPENING.match(seen)
    if opening is None:
        sys.exit(f"grim's picture opens with {seen[:20]!r}, not a PPM's opening")
    pixels = seen[opening.end() :]
    return Counter(zip(pixels[0::3], pixels[1::3], pixels[2::3], strict=True))


def near(screen: Counter[Colour], wanted: Colour) -> int:
    """Give how many pixels stand within NEAR of a colour in each level."""
    return sum(
        count
        for seen, count in screen.items()
        if all(abs(level - other) <= NEAR for level, other in zip(seen, wanted, strict=True))
    )


def most(screen: Counter[Colour]) -> str:
    """Say the six colours the screen holds most of, and how many pixels of each."""
    return ", ".join(f"{named(seen)} in {count}" for seen, count in screen.most_common(6))


def wrong(screen: Counter[Colour], through: Colour, opaque: Colour, marks: list[Colour]) -> str:
    """Say what the screen holds that it shouldn't, or nothing where it holds."""
    for mark in marks:
        drawn = near(screen, mark)
        if drawn < MARKED:
            return (
                "the text and the coloured cells aren't each drawn whole, as a window niri "
                f"cleared would leave them: {drawn} pixels are {named(mark)}, under {MARKED}"
            )
    page, whole = near(screen, through), near(screen, opaque)
    if page < PAGE or whole * 100 > page:
        return (
            f"the page isn't the picture let through as far as the theme says: {page} "
            f"pixels are {named(through)} and {whole} are {named(opaque)}, the background whole"
        )
    return ""


def held(
    kitty: subprocess.Popen[bytes],
    through: Colour,
    opaque: Colour,
    marks: list[Colour],
) -> None:
    """Look until the screen holds twice running, or fail at the deadline."""
    deadline = time.monotonic() + DEADLINE
    before = "unseen"
    while True:
        screen = pictured()
        said = wrong(screen, through, opaque, marks)
        if not said and not before:
            return
        before = said
        if kitty.poll() is not None:
            sys.exit(f"kitty ended with {kitty.returncode} before it drew")
        if time.monotonic() > deadline:
            said = said or "the screen held in one look and never in two running"
            sys.exit(f"after {DEADLINE} s, {said}: the screen held {most(screen)}")
        time.sleep(LOOK)


def main() -> None:
    """Draw the page and hold what niri shows of it to the theme's colours."""
    through, opaque, text, cell = (colour(code) for code in sys.argv[1:5])
    picture = Path(sys.argv[5])
    red, green, blue = cell
    # The cursor is hidden, since it fades in and out over a second and no
    # two pictures would be the same.
    rows = Path("rows")
    rows.write_text(
        "\x1b[?25l\x1b[2J\x1b[H"
        + ("\u2588" * ACROSS + "\n") * ROWS
        + (f"\x1b[48;2;{red};{green};{blue}m" + " " * ACROSS + "\x1b[0m\n") * ROWS,
        encoding="utf-8",
    )
    kitty = subprocess.Popen(["kitty", "sh", "-c", f"cat {rows}; sleep {4 * DEADLINE}"])
    try:
        held(kitty, through, opaque, [text, cell])
        asked("grim", str(picture))
    finally:
        kitty.terminate()
        kitty.wait()


if __name__ == "__main__":
    main()
