"""Checks that kitty draws another machine in the theme's colours, for checks.nix.

kitty's ssh kitten draws a window that's on another machine in the colours of
ELSEWHERE.CONF, and gives every colour that file leaves out kitty's own rather
than the one the window had. So this reads both files as kitty reads them, and
fails unless ELSEWHERE.CONF's page and words are PAGE and WORDS, the two the
theme holds to be read there (`#rrggbb`), and its selection, its cursor and
its sixteen numbered colours are THEME.CONF's.

usage: kitty +launch keeps-the-theme-on-another-machine-test.py \
           THEME.CONF ELSEWHERE.CONF PAGE WORDS
"""

import sys

from kitty.config import load_config

# What a window is drawn in beside its page, its words and its numbered
# colours, which another machine's page keeps as the theme has it.
KEPT = ("selection_foreground", "selection_background", "cursor")
# The colours a program asks for by number.
NUMBERED = 16


def main() -> None:
    """Read both files and say every colour of another machine's page that's wrong."""
    theme_file, elsewhere_file, page, words = sys.argv[1:]
    theme = load_config(theme_file)
    elsewhere = load_config(elsewhere_file)
    wrong = [
        f"{name} is {getattr(elsewhere, name).as_sharp}, where the theme holds {held}"
        for name, held in (("background", page.lower()), ("foreground", words.lower()))
        if getattr(elsewhere, name).as_sharp != held
    ]
    wrong += [
        f"{name} is {getattr(elsewhere, name)}, where the theme's is {getattr(theme, name)}"
        for name in KEPT
        if str(getattr(elsewhere, name)) != str(getattr(theme, name))
    ]
    wrong += [
        f"color{number} is #{there:06x}, where the theme's is #{here:06x}"
        for number, (there, here) in enumerate(
            zip(elsewhere.color_table[:NUMBERED], theme.color_table[:NUMBERED], strict=True)
        )
        if there != here
    ]
    if wrong:
        sys.exit("another machine's page isn't drawn in the theme's colours: " + "; ".join(wrong))


main()
