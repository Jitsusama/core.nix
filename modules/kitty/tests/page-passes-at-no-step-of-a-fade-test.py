"""Checks the page check's reading of a screen at every step of niri's fade.

    page-passes-at-no-step-of-a-fade-test.py CHECK THROUGH OPAQUE TEXT CELL

niri fades a window in as it opens, however slowly a loaded builder draws
it, and page-lets-the-picture-through.py, CHECK here, pictures the screen
while it does. A kitty that cleared nothing, faded in by niri, shows its
page for a moment as the very colour the theme's clear page settles on, so
this replays the fade by arithmetic, a step for each hundredth of it, with
no niri and no clock: the screen at each step is the window's colours over
the white backdrop, as far in as the fade is, and the check's own reading
of it is asked. It fails unless:

- the fade of a kitty that cleared nothing does pass through THROUGH, so
  that the step named next is among those replayed;
- a kitty that cleared nothing is refused at every step and settled, the
  step its page is THROUGH among them, since its text and its coloured cell
  are let through then too;
- a kitty that cleared its page as the theme says is refused at each step
  up to nine tenths of the fade, and passes settled.

Each colour is one the theme gives, as `#rrggbb`, the four the check itself
is run with.
"""

import importlib.util
import sys
from collections import Counter
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

type Colour = tuple[int, int, int]

# What the check makes of the backdrop, where the desktop's picture would be.
WHITE: Colour = (255, 255, 255)
# The screen the check pictures, and the half of it the window takes.
SCREEN = 1280 * 800
WINDOW = SCREEN // 2
# How many steps the fade is replayed in.
STEPS = 100
# The last step a rightly clear page must still be refused at: past it the
# fade is within the check's rounding of settled for some themes.
FADING = 90


def loaded(path: str) -> ModuleType:
    """Load the page check from its file."""
    spec = importlib.util.spec_from_file_location("page_check", path)
    if spec is None or spec.loader is None:
        sys.exit(f"{path} isn't a module Python can load")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def faded(drawn: Colour, step: int) -> Colour:
    """Give a colour of the window's as niri shows it a step into its fade, over white."""
    red, green, blue = (
        round((level * step + white * (STEPS - step)) / STEPS)
        for level, white in zip(drawn, WHITE, strict=True)
    )
    return (red, green, blue)


def screen(check: ModuleType, page: Colour, marks: list[Colour], step: int) -> Counter[Colour]:
    """Give the screen a step into the fade: the window's page and marks over white."""
    marked = check.MARKED * len(marks)
    seen: Counter[Colour] = Counter({WHITE: SCREEN - WINDOW})
    seen[faded(page, step)] += WINDOW - marked
    for mark in marks:
        seen[faded(mark, step)] += check.MARKED
    return seen


def main() -> None:
    """Replay the fade for a kitty that cleared nothing and for one that cleared its page."""
    check = loaded(sys.argv[1])
    through, opaque, text, cell = (check.colour(code) for code in sys.argv[2:6])
    marks = [text, cell]

    def said(page: Colour, step: int) -> str:
        return str(check.wrong(screen(check, page, marks, step), through, opaque, marks))

    if not any(check.near(Counter({faded(opaque, step): 1}), through) for step in range(STEPS + 1)):
        sys.exit(
            "no step of an opaque page's fade is the clear page's colour, "
            f"{check.named(through)}: the fade isn't over the backdrop the check is run with"
        )
    passed = [step for step in range(STEPS + 1) if not said(opaque, step)]
    if passed:
        sys.exit(
            f"a kitty that cleared nothing passes for a clear page at steps {passed} of its fade"
        )
    early = [step for step in range(FADING + 1) if not said(through, step)]
    if early:
        sys.exit(f"a clear page passes while it still fades in, at steps {early} of {STEPS}")
    settled = said(through, STEPS)
    if settled:
        sys.exit(f"a clear page, settled, is refused: {settled}")


if __name__ == "__main__":
    main()
