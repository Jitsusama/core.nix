# The Finder Lists Receptors

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/finder-receptors` at `e87bf48ce121` (pull request
8834), in the account's kitty under niri at scale 1.5, each taken
after the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named. The node is the
check's stand-in: eight cells and three receptors on a machine called
kestrel, of which mail is failing, slack is reading and calls is
quiet.

## Key by Key

| Picture                   | Keys since the last     | What it shows                            |
| ------------------------- | ----------------------- | ---------------------------------------- |
| `8-minus`                 | Space f, Escape, `-`    | A level out: Portal, naming four lists.  |
| `12-minus-minus-j-return` | (see below) Return      | In to Receptors: three, mail first.      |
| `13-return`               | Return                  | The line says there is nothing to open.  |
| `14-a-cell-chosen`        | `:q`, Space f, a name   | The steward's cell, the keys its own.    |

Key by key: Space f floats the finder on Cells with the caret at its
prompt, and Escape leaves the prompt for the list. `-` goes out a
level (picture 8): the list is titled Portal and counts "4 of 4", its
rows are Cells with 8, Needs you with 1, Quests with 3 and, new in
this run, Receptors with 3. The check then goes in to Needs you, out,
in to Quests and in to a quest, as in the runs before this one. From
the quest's cells `-`, `-` comes out to Portal with the choice on
Quests, the row he left; `j` moves it to Receptors and Return goes in
(picture 12). The list is titled Receptors and counts "3 of 3". Each
row is a receptor: a mark for how it stands, its name, and what it
brought in today with how much of that is to him. Mail, which fails,
is first and wears the mark a stuck cell wears; calls and slack
follow by name, calls marked as a quiet cell and slack as one that
moves. The preview says the chosen one's name, "failing" and its
machine, then today's count, this hour's, and that one unit is wanted
of it. Return on that row (picture 13) changes nothing in the list;
the line at the foot says "nothing to open: mail@kestrel is a
receptor". `:q`, Return puts the finder away; Space f floats it again
on Cells, where `steward`, Return opens the steward's cell
(picture 14).

## What This Run Doesn't Show

Return on a receptor from the find line, and that note leaving at
his next key; typing in Receptors, which finds one by its name or by
how it stands; a receptor's row keeping its place as it goes between
reading and quiet, and moving to the head when it fails; one whose
record has no counts, which ends in how it stands; one that is off;
and `-` back out onto the Receptors row with what he typed kept. The
crate's own tests hold those. A receptor whose name is wider than its
row is drawn by no test. The node on Joel's machine wasn't asked, so
that its receptors' records read as the stand-in's do is taken from
the node's own description of them, and the launcher's Portal row
wasn't pressed: the room can reach neither.
