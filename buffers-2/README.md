# The Buffers Kept Between Windows

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-buffers-kept` at `b071f02d8a56`, in the
account's kitty under niri at scale 1.5. The first window is
opened by `portal --realm check --hold` with no cell named,
against a stand-in node that holds eight cells. It starts on The
Mirror Builds Every Hour, and by these pictures the run has
opened one more cell from the finder, The Steward Keeps What
Waits on Joel: two cells opened, so two buffers. The last
picture is of a second window of the same realm, opened after
the first was closed.

## Step by Step

| Picture            | Keys since the last           |
| ------------------ | ----------------------------- |
| `29c-ls`           | :ls Return                    |
| `29d-bd`           | j d d                         |
| `29e-explore`      | :Ex Return                    |
| `30a-buffers-kept` | (a new window) Shift+Escape   |
|                    | :ls Return                    |

`:ls` floats a list titled Buffers, `2 of 2`, that holds the
two cells he opened and none of the other six (picture 29c):

    1 %a The Mirror Builds Every Hour             2 h  MIRROR
    2 #h The Steward Keeps What Waits on Joel     1 d  STEWRD

`j` goes to the second row and `dd` takes it off the list with
nothing asked. The list stays up with one row, `1 of 1`, and
the portal's line says at the right (picture 29d):

    buffer 2 deleted · its cell runs on

Before this change `dd` there asked whether to close the cell,
as it still does over the list of every cell.

`:Ex` puts the list of every cell in the Buffers list's place:
it is titled Cells, `8 of 8`, no row carries a number, and The
Steward Keeps What Waits on Joel is among its rows, since
taking a buffer off the list closed nothing (picture 29e).

Between that picture and the last the run goes on through its
other steps, ends in the Steward's cell and closes the window.
A second window of the realm is then opened with no cell
named and comes up on the cell he left, the Steward's.
Shift+Escape takes the keys and `:ls` floats Buffers, `2 of 2`
(picture 30a):

    1  h The Mirror Builds Every Hour             2 h  MIRROR
    2 %a The Steward Keeps What Waits on Joel     1 d  STEWRD

The Mirror's cell is listed though this window never opened it:
the window before kept it. The numbers start from one again, the
kept buffer first and the cell this window opened on after it,
marked `%a` and chosen. No row carries `#`, since this window
has shown no cell before the one it shows.

## What This Run Doesn't Show

`d` over rows selected with `V`, `dd` on the buffer shown, `:bd`
with no name over the list, a kept buffer whose cell the node
no longer holds being left out, a window opened on a named cell
keeping the list, two windows of one realm open at once, and a
kept file with lines that could be no address. The crate's tests
hold each of those but two windows at once, which nothing runs:
of two, the one that changed its list last is the one read.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
