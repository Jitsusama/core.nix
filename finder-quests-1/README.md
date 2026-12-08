# The Finder Lists Quests and Goes in to a Quest's Cells

Six screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/finder-quests` at `cd1a5b5c7e36` (pull request
8823), in the account's kitty under niri at scale 1.5, each taken
after the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named. The node is the
check's stand-in: eight cells, of which seven say a quest, three
quests in all, and one, the mirror, needs him.

## Key by Key

| Picture             | Keys since the last        | What it shows                              |
| ------------------- | -------------------------- | ------------------------------------------ |
| `6-space-f`         | (the check so far) Space f | The finder on Cells, as before.            |
| `8-minus`           | Escape, `-`                | A level out: Portal, naming three lists.   |
| `9-j-return`        | `j`, Return                | In to Needs you: the mirror and its ask.   |
| `10-minus-j-return` | `-`, `j`, Return           | Out, down one, in to Quests: three quests. |
| `11-return`         | Return                     | In to the first quest: its two cells.      |
| `12-a-cell-chosen`  | `:q`, Space f, a name      | The steward's cell, the keys its own.      |

Key by key from picture 6: the finder floats over the mirror with
the caret at its prompt. Escape leaves the prompt for the list, where
the keys are a list's. `-` goes out a level (picture 8): the list is
titled Portal and counts "3 of 3", its rows are Cells with 8, Needs
you with 1 and Quests with 3, and the choice rests on Cells, the list
he left. `j`, Return goes in to Needs you (picture 9), as in the run
before this one. `-` comes out onto Needs you, the row he left; `j`
moves the choice to Quests and Return goes in (picture 10): the list
is titled Quests and counts "3 of 3". Each row is a quest: the mark
of the worst of its cells, the name that cell goes by, and how many
cells it has. The first is the mirror's quest, marked as needing him,
with 2; then one that is stuck, with 3; then one that works, with 2.
The preview says the chosen quest's standing, its id and its cells.
Return goes in to that quest (picture 11): the list is titled by the
quest's name, counts "2 of 2", and its rows are the mirror and the
drawer as the list of every cell shows them, the preview the
mirror's three lines. `:q`, Return puts the finder away; Space f
floats it again on Cells, where `steward`, Return opens the steward's
cell (picture 12).

## What This Run Doesn't Show

`-` from a quest's cells back onto that quest's row, and on out to
Portal with what he typed at each level kept; typing in Quests, which
finds a quest by its name, its id or a cell of its; a quest's name
changing as the node renames its cells; a name too long for the
title, which is cut to leave the count its squares; and a cell that
says no quest, which is under Cells alone. The crate's own tests hold
those. A quest is called what its cells are called, not its own
title: the finder doesn't ask the node for that yet. The node on
Joel's machine wasn't asked, and the launcher's Portal row wasn't
pressed: the room can reach neither.
