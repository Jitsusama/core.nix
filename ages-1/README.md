# Say on Each Row How Long Ago Its Cell Took a Turn

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-rows-say-turn-age` at `332efebd8112`,
in the account's kitty under niri at scale 1.5. The window is
opened by `portal --realm check --hold` with no cell named, on
the cell that needs Joel, against a stand-in node that holds
eight cells: one that needs him, two stuck, three moving, one
quiet and one dormant. The stand-in now says a turn of its own
for each, counted back from when it started.

## Step by Step

| Picture                   | Keys since the last  | What it shows             |
| ------------------------- | -------------------- | ------------------------- |
| `6-space-f`               | Shift+Escape Space f | Each row with its age.    |
| `7a-escape-capital-v-j-j` | Escape V j j         | Its first three rows.     |
| `29-a-cell-chosen`        | (a later window)     | A cell with the keys.     |
| `29a-page-up`             | Page Up              | The key as it reached it. |

Step by step: Shift+Escape takes the keys from the cell, and
Space then f floats the finder over it (picture 6). The first
row is the cell that needs him, The Mirror Builds Every Hour,
with how long it has waited, `2 h`. Each row under it says, in
the same place and the same words, how long ago its cell last
took a turn: `3 min`, `12 min`, `45 min`, `1 h`, `5 h`, `1 d`
and, on the dormant one, `9 d`. Read down, the ages only grow,
which is the order: the newest turn first. Keys for Rooms, Cut
by the Node is stuck and A Drawer Draws in Time While Joel
Types is stuck too, and each stands where its turn puts it,
among the moving cells.

Escape leaves the typing, and V, j and j select the first three
rows (picture 7a): the Mirror, then Gate on a Room, Run in the
Sandbox It Builds and Rooms Link to Rooms, the two whose turns
were the newest. The check copies them with y and holds that
the three read so, each a name and an address with no age: a
copied row leaves the age out, as it leaves a wait out.

In a later window of the same run a cell is chosen in the
finder and has the keys (picture 29). That stand-in cell asked
for kitty's keyboard protocol and reads no keys, so its
terminal echoes what reaches it. Page Up, pressed and let go
(picture 29a), shows at its prompt as `^[[5~^[[5;1:3~`: the
press and the release as kitty spells them, each ended once.
Before the mend that landed as `6246fa720ad2` the portal wrote
`^[[5~u` for the press, and pi typed the stray `u`.

## What This Run Doesn't Show

A row's age moving while the list floats. The check holds one
row to its hours, `5 h`, since ages in minutes count up as the
run goes. The crate's tests hold the rest: that the age is as
of now, that a cell which takes a turn while the list floats
says the new age and keeps its row, and that a cell which has
said no turn says nothing.

Ctrl+Page Up and Page Down reaching a cell: the crate's tests
hold the 96 spellings, and the walk presses the one key.

The ring under `]b` and `[b` and what `:b` offers still go by
name. That is the next change.

No run here was against Joel's desktop, a live node or a real
pi.
