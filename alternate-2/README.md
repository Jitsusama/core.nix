# The Cell Before, Kept Between Windows

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-alternate-kept` at `f8cdb0237a04`, in
the account's kitty under niri at scale 1.5. Both are of the
run's SECOND window, opened by `portal --realm check --hold`
with no cell named, against a stand-in node that holds eight
cells. The first window had two buffers, The Mirror Builds Every
Hour and The Steward Keeps What Waits on Joel; it showed the
Mirror last, took the Steward off its list and closed at `:q`.
The second opens on the Steward, the cell he last gave the keys.

## Step by Step

| Picture                         | Keys since the last   |
| ------------------------------- | --------------------- |
| `30a-buffers-kept`              | Shift+Esc :ls Return  |
| `30b-ctrl-6-in-the-next-window` | :q Return Ctrl+6      |

`:ls` floats a list titled Buffers, `2 of 2` (picture 30a):

    1 #h The Mirror Builds Every Hour             2 h  MIRROR
    2 %a The Steward Keeps What Waits on Joel     1 d  STEWRD

The Mirror's row is marked `#` in a window that has opened no
other cell: it is the cell the window before showed last. Before
this change that row read `1  h`. `:q` puts the list away, and
Ctrl+6, which is how this terminal says Ctrl+^, is pressed. In
picture 30b a band across the cell's screen names the cell the
window has turned to, The Mirror Builds Every Hour and under it
`MIRROR`, and the portal's line reads `NOR` at its left. Before
this change the line said `no cell before this one`.

## What This Run Doesn't Show

A window that opens on the very cell the last one showed, which
goes back to the cell that window showed before it; a cell taken
off the list since, which is none to go back to; a window he
opened and went nowhere from; two realms, each with its own. The
crate's tests hold each of those.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
