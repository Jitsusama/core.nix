# Ctrl+^ Over a List

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-alternate-over-a-list` at
`b9e510e68106`, in the account's kitty under niri at scale 1.5.
The window is opened by `portal --realm check --hold` with no
cell named, against a stand-in node that holds eight cells. It
starts on The Mirror Builds Every Hour, and by these pictures
the run has opened The Steward Keeps What Waits on Joel from
the finder and gone back to the Mirror with `[ b`: two buffers,
the Mirror shown and the Steward the one shown before it.

## Step by Step

| Picture               | Keys since the last |
| --------------------- | ------------------- |
| `29c-ls`              | :ls Return          |
| `29c1-ctrl-6-over-ls` | Ctrl+6              |

`:ls` floats a list titled Buffers, `2 of 2` (picture 29c):

    1 %a The Mirror Builds Every Hour             2 h  MIRROR
    2 #h The Steward Keeps What Waits on Joel     1 d  STEWRD

The row marked `#` is the cell shown before this one. Ctrl+6,
which is how this terminal says Ctrl+^, is pressed over that
list. In picture 29c1 the list is gone, a band across the cell's
screen names the cell the window has turned to, The Steward
Keeps What Waits on Joel and under it `STEWRD`, and the
portal's line reads `NOR` at its left: the keys are still the
window's. Before this change the list stayed and the line said
`Ctrl+^ not here`.

After that picture the run presses Ctrl+6 again, which comes
back to the Mirror, and lists the buffers once more before it
goes on; no picture is kept of those two steps.

## What This Run Doesn't Show

The key after a count, the list staying up with a note where no
cell is shown before or the count names no buffer, `:bn`, `:b`
and `:e` typed over a list that open nothing leaving the list
up, and the number of the buffer already shown leaving the list
for it. The crate's tests hold each of those.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
