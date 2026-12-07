# A Key Pressed While a Cell Draws Its Talk Again

Four screens from one real run of the portal built from core's branch
`jitsusama/portal-keeps-its-place` at `65f84bd08af1` (pull request
8637), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node and
the cell are the stand-ins of `keeps-1`.

This is the case that was reported: `w` pressed on a working cell. The
script clears its screen and all that scrolled off it, as in `keeps-1`,
but draws its talk again in two parts, as a long redraw reaches a
screen: thirty lines, then, told to by a second file, the rest with
one row more. `w` is pressed between the two. The run's log says the
second part was told to come 2.4 seconds after the clear; the portal
waits three.

## Key by Key

| Picture                                     | Keys since the last                    | What it shows                                                                 |
| ------------------------------------------- | -------------------------------------- | ----------------------------------------------------------------------------- |
| `01-shift-escape-ctrl-y-8-k-20-w-w`         | Shift+Escape Ctrl+Y ×8 `k` ×20 `w` `w` | NOR, "8 lines back": line 9 on the top row, the block on "gate" in line 49.   |
| `02-the-cell-clears-and-draws-thirty-lines` | none: the cell clears, draws thirty    | The thirty lines and nothing more; the block on "gate" in line 1; no "back".  |
| `03-w-and-the-cell-draws-the-rest`          | `w`, then the cell draws the rest      | Line 9 on the top row again, "9 lines back", the block on "reads" in line 49. |
| `04-shift-g`                                | `G`                                    | The cell's newest, with the row it added above the prompt.                    |

In the third picture the block is one word on from where the first has
it: the `w` moved it over the thirty lines that were there, and the
column it reached is kept when the view goes back to its lines.

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- All that `keeps-1` says isn't shown.
- A redraw whose second part comes more than three seconds after the
  clear: the view is left at the newest, and so is a session that had
  filled the 10,000 lines the screen keeps. Tests only.
- `G` or another key meant for the screen as it stands mid-redraw: the
  view still goes back to its lines once they're drawn, and the key
  has to be pressed again.
