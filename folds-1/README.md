# A Cell's Boxes Fold Where They Are

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-folds` at `400e4d6c2048` (pull request
8902), in the account's kitty under niri at scale 1.5, each taken
after the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell that
needs Joel, against a stand-in node. That cell wrote two hundred
numbered lines, what it was told in a grey box, what its tool did
in a green box a blank row under it, and an answer.

## Key by Key

| Picture                    | Keys since the last        | What it shows                          |
| -------------------------- | -------------------------- | -------------------------------------- |
| `26-capital-g-z-capital-m` | `G`, `z`, `M`              | Both boxes as one row, where they are. |
| `27-slash-a-word-return`   | `/`, `room-7`, Return      | The search opened the fold it found.   |
| `28-z-a`                   | `z`, `a`                   | The fold the cursor is in, closed.     |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, so the line says `NOR`, and leave the cursor
among the two hundred lines, the boxes out of view under it.

`G` goes to the screen's last line, which brings the two boxes
into view as the cell drew them. `z` then `M` closes every fold
(picture 26). The two boxes and the blank row between them are
one row, `+-- 4 lines: Does the gate run on a room yet?`, in the
theme's muted ink, as Vim words a closed fold. The answer and the
rows under it are drawn up to it, and the three rows that leaves
at the window's foot hold nothing, as his editor's do at a page's
end. The `waits on` lit near the foot is the match of a search
made earlier in the run, lit on the row it was drawn up to.

`/`, `room-7` and Return searches for a word in the green box
(picture 27). The word is inside the closed fold, so the fold
opens and the cursor is on the match, as Vim's search opens a
fold it lands in. The line says `1 of 1` and that the search went
round the screen's end to find it.

`z` then `a` turns about the fold the cursor is in (picture 28):
it is closed again, the cursor at the start of its row.

After the picture, `z` then `R` opens every fold, which the check
holds to kitty's screen without a picture of it.

## What This Run Doesn't Show

The stand-in cell is still: it draws no box after the folds are
closed, so a fold closed with every other as a new box arrives is
held by the crate's unit tests alone. So are `z` then `c` and `z`
then `o`, `j` and `k` going over a closed fold as one line, a key
along the line opening it, and `No fold found` off a fold.

Placing and paging still count the screen's own lines, so with
folds closed `zt`, `zz`, `zb`, the margin and a page are off by
the lines the folds hide. No run here was against Joel's desktop
or a live node.
