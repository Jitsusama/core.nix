# Buffers Apart From the List of Every Cell

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-buffers-apart` at `cd2ab1266eca`, in the
account's kitty under niri at scale 1.5. The window is opened by
`portal --realm check --hold` with no cell named, against a
stand-in node that holds eight cells. It starts on The Mirror
Builds Every Hour, and by these pictures the run has opened one
more cell from the finder, The Steward Keeps What Waits on Joel:
two cells opened, so two buffers.

## Step by Step

| Picture         | Keys since the last   |
| --------------- | --------------------- |
| `29b-bracket-b` | Shift+Escape [ b      |
| `29c-ls`        | :ls Return            |
| `29d-bd`        | :bd 2 Return          |
| `29e-explore`   | :Ex Return            |

The window shows the Steward's cell and the cell has the keys.
Shift+Escape takes them, and `[b` goes to the buffer before it:
the window shows the Mirror's cell, its name large over its
screen as a window names the cell it comes to show, and the
keys stay in Normal (picture 29b).

`:ls` floats a list titled Buffers, `2 of 2`, that holds the
two cells he opened and none of the other six (picture 29c):

    1 %a The Mirror Builds Every Hour             2 h  MIRROR
    2 #h The Steward Keeps What Waits on Joel     1 d  STEWRD

Each row opens with its buffer's number and vi's own marks: `%a`
on the one the window shows, `#` on the one he was in before it,
`h` on one not shown. The row chosen is the one shown, and the
preview at the right is its cell's.

`:bd 2` takes the second off the list. The list stays up with
one row, `1 of 1`, and the portal's line says at the right
(picture 29d):

    buffer 2 deleted · its cell runs on

`:Ex` puts the list of every cell in the Buffers list's place:
it is titled Cells, `8 of 8`, no row carries a number, and The
Steward Keeps What Waits on Joel is among its rows, since
taking a buffer off the list closed nothing (picture 29e).

## What This Run Doesn't Show

`:b` by number and by name, `:bn`, `:bp`, `:bf` and `:bl`,
`] b`, a count before Ctrl+^, `:e` by name, `:bd` of the buffer
shown, a buffer whose cell the node let go, numbers of more
than one figure ending in one column, and Return in the browse
making a buffer. The crate's tests hold each of those.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
