# A View Back Stays on Its Lines Through a Cell's Redraw

Four screens from one real run of the portal built from core's branch
`jitsusama/portal-keeps-its-place` at `53ac5d6d7998` (pull request
8637), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
a stand-in fed the realm's cells; the cell joined is a stand-in script
that prints a session's talk: sixty numbered lines, some prose, three
status rows and a prompt.

The script does here what a pi session does when a line above its
screen has changed. Told to by a file the run makes between the first
picture and the second, it clears its screen and all that scrolled off
it, then prints the whole of its talk again with one row more
("drawn all of it, a second time"). Before this change the second
picture would be the fourth with the block on its top row.

## Key by Key

| Picture                             | Keys since the last                    | What it shows                                                                   |
| ----------------------------------- | -------------------------------------- | ------------------------------------------------------------------------------- |
| `01-shift-escape-ctrl-y-8-k-20-w-w` | Shift+Escape Ctrl+Y ×8 `k` ×20 `w` `w` | NOR, "8 lines back": line 9 on the top row, the block on "gate" in line 49.     |
| `02-the-cell-draws-again`           | none: the cell clears and redraws      | The same rows and the same block; "9 lines back", the cell having a row more.   |
| `03-w`                              | `w`                                    | The block one word on, at "reads" in line 49: the key goes from where he was.   |
| `04-shift-g`                        | `G`                                    | The cell's newest, with the row it added above the prompt; nothing says "back". |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- The portal against the live node in Joel's own kitty, joined to a
  real pi session: the room can't reach it. The stand-in sends the
  bytes pi's full redraw sends, in one go; a live session's redraw of
  a thousand lines and more is untried.
- A redraw that changed lines above the view. The view is put back by
  count, not by what the lines say, so it's off by as many lines as
  were added or taken above it.
- The block on the cell's newest screen, not scrolled back, when the
  cell redraws: it still goes to the top row.
- A selection under `v` or `V` through a redraw: it's still put out.
- A cell that clears and draws fewer lines than were above the view,
  left at its newest after three seconds, and a key pressed while the
  lines aren't back yet: tests only.
