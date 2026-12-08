# A Cell's Window Goes Past Its End

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-bare-rows` at `92acb77dd31c`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by `portal --realm
check --hold` with no cell named, on the cell that needs Joel,
against a stand-in node. That cell wrote two hundred numbered
lines, two boxes, an answer, what it landed and waits on, a
prompt and a status line, which is its last line.

## Key by Key

| Picture                    | Keys since the last | What it shows                           |
| -------------------------- | ------------------- | --------------------------------------- |
| `25-ctrl-f-capital-v-y`    | Ctrl+F, `V`, `y`    | Before: a page on, the window filled.   |
| `25a-capital-g-z-t`        | `G`, `z` `t`        | The last line fifth, bare rows under.   |
| `26-capital-g-z-capital-m` | see below, `z` `M`  | The window filled again, a fold closed. |

Key by key: before the first picture Shift+Escape takes the keys
from the cell and the check has gone to line 100 and a page on,
as in `place-right-1`.

`G` goes to the cell's last line, the status line
`~/src/core.nix  opus  41%  38 cents`, and fills the window to
it: that line is on the last row. The check holds that, and it
has no picture.

`z` then `t` puts the cursor's line first in view but for the
four lines of the margin (picture 25a). The status line is on
the fifth row with the four lines over it, and every row under
it is bare, as Neovim's window shows the end of a buffer after
`zt` on its last line. Before this change `z` `t` here moved
nothing.

Ctrl+E then takes the view one line on: the status line is on
the fourth row, the cursor on it still. `z` then `b` puts it on
the last row again and the window is filled. The check holds
both and neither has a picture.

`G` and `z` `M` then close the cell's boxes into one row, the
window filled from over it (picture 26), as before this change.

## What This Run Doesn't Show

`z` `z` near the end, Ctrl+F past the end, Ctrl+Y, Ctrl+U,
Ctrl+B and `g` `g` filling the window again, and `G`, `j` and
Ctrl+D leaving a window past the end where it is, are held by
the crate's unit tests against what Neovim 0.12.6 answered for
each. So are the rows filling as the cell adds lines, a cell
that cleared its lines, another size and the cell's other
screen. No run here was against Joel's desktop or a live node.
