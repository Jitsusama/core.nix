# A Folded View Counts the Rows It Shows

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-fold-view` at `4bc68f2090dc` (pull
request 8915), in the account's kitty under niri at scale 1.5,
each taken after the keys named beside it. The window is opened
by `portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node. That cell wrote two
hundred numbered lines, what it was told in a grey box, what its
tool did in a green box a blank row under it, and an answer.

## Key by Key

| Picture                    | Keys since the last        | What it shows                          |
| -------------------------- | -------------------------- | -------------------------------------- |
| `26-capital-g-z-capital-m` | `G`, `z`, `M`              | Both boxes one row, the window full.   |
| `27-slash-a-word-return`   | `/`, `room-7`, Return      | The search opened the fold it found.   |
| `28-z-a`                   | `z`, `a`                   | The fold the cursor is in, closed.     |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, so the line says `NOR`, and leave the cursor
among the two hundred lines, the boxes out of view under it.

`G` goes to the screen's last line, which brings the two boxes
into view as the cell drew them. `z` then `M` closes every fold
(picture 26). The two boxes and the blank row between them are
one row, `+-- 4 lines: Does the gate run on a room yet?`, in the
theme's muted ink. The three rows that frees are filled from over
the view: the window's first row is line 152, where the same
keys in `folds-1` left it on line 155 with three bare rows at
its foot. The cell's last line is still the window's last, so
the cell is followed. The `waits on` lit near the foot is the
match of a search made earlier in the run.

`/`, `room-7` and Return searches for a word in the green box
(picture 27). The word is inside the closed fold, so the fold
opens and the cursor is on the match. The line says `1 of 1` and
that the search went round the screen's end to find it.

`z` then `a` turns about the fold the cursor is in (picture 28):
it is closed again, the cursor at the start of its row, and the
window is full to its foot again.

After the picture, `z` then `R` opens every fold, which the check
holds to kitty's screen without a picture of it.

## What This Run Doesn't Show

The stand-in cell is still: it writes nothing after the folds are
closed. That a view he reads with folds closed stays on its rows
while the cell writes, and goes on with the cell only from its
last line, is held by the crate's unit tests alone. So are `zt`,
`zz`, `zb`, the pages and the margin counted by rows, which one
test runs from every position at five window heights.

A search being typed with folds closed on the newest may still
slide as the cell writes. `V` and `y` on a closed fold's row
take one hidden line, not the fold. No run here was against
Joel's desktop or a live node.
