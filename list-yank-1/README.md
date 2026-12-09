# Copy a List's Rows as Lines From the Portal's Finder

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-list-yank` at `f0b14cd4a821`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node that holds eight cells.
The first three the finder lists are MIRROR, "The Mirror Builds
Every Hour", DRAWER, "A Drawer Draws in Time While Joel Types",
and KEYS02, "Keys for Rooms, Cut by the Node".

## Key by Key

| Picture                   | Keys since the last   | What it shows                |
| ------------------------- | --------------------- | ---------------------------- |
| `7a-escape-capital-v-j-j` | Escape, `V`, `j`, `j` | Three rows selected.         |
| `7b-y`                    | `y`                   | Copied, and the line says so |

Key by key: the steps before these take the keys from the cell
with Shift+Escape and float the finder with Space then `f`,
which lists every cell with its typing line open and the choice
on MIRROR, the one that needs him.

Escape stops the typing, so the keys are the list's. `V` begins
a selection of rows at the chosen one, and `j` twice takes its
end down two rows (picture 7a). The three rows are lit as the
chosen one is, the portal's line says `V-L` at its left and
`3 lines` at its right, and the preview beside the list is of
KEYS02, where the choice now is.

`y` copies them (picture 7b). The line is back to `NOR` and says
`3 lines yanked`, the choice is on MIRROR again, the first of
what was selected, as his editor leaves the cursor, and one row
is lit. The check reads the desktop's clipboard with `wl-paste`
before the picture and holds it to these three lines:

```text
The Mirror Builds Every Hour  MIRROR
A Drawer Draws in Time While Joel Types  DRAWER
Keys for Rooms, Cut by the Node  KEYS02
```

Each is its row as it reads: the cell's name, two spaces and its
address. How long MIRROR has waited, the `2 h` on its row, is of
the moment and is left out.

After the picture the steps go on as they did: `-` comes out to
the Portal's lists.

## What This Run Doesn't Show

The flash: the rows copied are drawn in the chosen row's colours
turned about for the key language's yank moment, and a picture
is taken only once the screen holds still, which is after it.
The crate's tests hold the flash to its moment and to a key
putting it out sooner.

`y y` on one row and a count before it; a count past the list's
end; a selection taken upward; `v` and Ctrl+C; a selection ended
by `V`, `v` or Escape, and by the keys leaving the list; rows
selected staying the rows he chose while the node lays the list
again; and a list with no row saying `no row to yank` are held
by the crate's tests, not by this run.

No run here was against Joel's desktop or a live node.
