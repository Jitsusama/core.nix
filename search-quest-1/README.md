# A Word Typed Over a Quest's Cells Searches What They Say

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-search-quest` at `bc5c38dc1c06`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node that holds eight cells.
Two of them, MIRROR and DRAWER, work on the quest
`QEST-20261203-BLD7HR`. Joel said "Run it in the sandbox" to
MIRROR from outside its window. A cell of another quest, GATE01,
is called "Gate on a Room, Run in the Sandbox It Builds".

## Key by Key

| Picture            | Keys since the last | What it shows                          |
| ------------------ | ------------------- | -------------------------------------- |
| `14-return`        | Return              | A quest's two cells, nothing typed.    |
| `14a-slash-a-word` | `/`, `sandbox`      | The cell told the word, with that row. |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, float the finder with Space then `f`, come
out with `-` to the Portal's lists, and go in to Quests, whose
first row is the quest of the cell that needs him.

Return on that quest goes in to its cells (picture 14). The
title is the quest's name and `2 of 2`: MIRROR, which needs him,
and DRAWER. No line is under either, as before this change.

`/` types, and `sandbox` is a word neither cell goes by (picture
14a). The title says `2 of 10`: the quest's two cells and the
eight lines they say are what a word could find, and it found
MIRROR with one row under it:

```text
  you said  Run it in the sandbox
```

DRAWER says nothing that holds the word and is no row. GATE01,
which goes by the word, works on another quest and is no row
either. The check holds on that row and that count before it
takes the picture.

After the picture Escape gives the keys back to the list, and
the steps go on as they did: `-` comes out and the receptors are
gone in to.

## What This Run Doesn't Show

A cell's name typed finding that cell with nothing unfolded
under it; a name with a word finding that cell's lines that hold
the word; the quest's own name standing for no cell; a space
typed counting the cells alone; Return on a line joining the
cell that says it; and the float saying "no cell goes by that;
no lines have come" where a word is looked for before the node
has listed what the cells say, or after it failed to, are held
by the crate's tests, not by this run.

The lines are asked of the node again each time its cells change
while the list floats, typed in or not; no run here measures
what that costs a busy node, and none was against Joel's desktop
or a live node.
