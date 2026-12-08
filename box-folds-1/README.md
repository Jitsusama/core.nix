# A Box of a Run Is a Fold Within It

Five screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-box-folds` at `cb06fb0185a4`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by `portal --realm
check --hold` with no cell named, on the cell that needs Joel,
against a stand-in node. That cell wrote two hundred numbered
lines, what it was told in a grey box of one row, what its tool
did in a green box of two rows a blank row under it, and an
answer. The two boxes are one run of four lines.

## Key by Key

| Picture                    | Keys since the last   | What it shows                        |
| -------------------------- | --------------------- | ------------------------------------ |
| `26-capital-g-z-capital-m` | `G`, `z` `M`          | The run closed: `+-- 4 lines`.       |
| `27-slash-a-word-return`   | `/`, `room-7`, Return | The green box open, the grey closed. |
| `28-z-a`                   | `z` `a`               | Both boxes closed, a row each.       |
| `28a-z-c`                  | `z` `c`               | The run closed over both.            |
| `28b-capital-v`            | `V`                   | The run's row lit whole, `4 lines`.  |

Key by key: before the first picture Shift+Escape takes the keys
from the cell, as in `folds-2`.

`G` goes to the cell's last line and `z` then `M` closes every
fold (picture 26). The run of both boxes is one row,
`+-- 4 lines: Does the gate run on a room yet?`, with two dashes:
the run is the outer fold.

`/`, `room-7` and Return search for a word that is in the green
box alone (picture 27). The run opens and so does the green box,
with the cursor on the word, lit. The grey box beside it stays
closed on a row of its own, `+--- 1 line: Does the gate run on a
room yet?`, with three dashes as Vim says a fold one deeper.
Before this change the search opened both boxes.

`z` then `a` closes the fold the cursor is in, which is the green
box and no more (picture 28). Both boxes are closed now, each on
its row: `+--- 1 line: Does the gate run on a room yet?`, a blank
row, `+--- 2 lines: $ gate --on room-7`. The cursor is on the
green box's closed row. The check holds that both rows are shown
and that the run's own row is not.

`z` then `c` from a closed box's row closes the run it is in
(picture 28a). The two rows and the blank between them are one
row again, `+-- 4 lines`, with the cursor on it.

`V` selects by lines (picture 28b). The run's row is lit from
edge to edge and the portal's line says `V-L` and `4 lines`, as
in `fold-takes-1`: a closed run holds its boxes' lines whether
the boxes in it are closed or not.

After the last picture `y` copies those four lines, which the
check holds the clipboard to, and `z` then `R` opens every fold.
Neither has a picture.

## What This Run Doesn't Show

`z` then `o` on a closed run after `z` `M`, which opens the run
onto its boxes closed still; `z` then `c` on an open box between
others; a move along a line with `]]` that opens only the box it
lands in; and two boxes that part where the ground changes with
no blank row between are held by the crate's unit tests alone.
The cursor between two boxes of a run, where the run is the fold,
is held there too. No run here was against Joel's desktop or a
live node.
