# Close a Cell From the Finder With dd

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-dd-closes-a-cell` at `302e65db7ca8`, in
the account's kitty under niri at scale 1.5. The window is opened
by `portal --realm check --hold` with no cell named, against a
stand-in node that holds eight cells. The stand-in answers the
steer that closes a cell as the node answers one it handed on,
and six seconds later says that cell has gone.

## Step by Step

| Picture                       | Keys since the last    |
| ----------------------------- | ---------------------- |
| `17d-slash-a-name-escape-d-d` | - g g Return /Launcher |
|                               | Escape d d             |
| `17e-escape-d-d-return`       | Escape d d Return      |
| `17f-no-key-pressed`          | none                   |

The finder is floated and in one of its lists. `-` goes out a
level, `gg` and Return go in to the list of every cell, and
`/Launcher` leaves the one row The Launcher Finds a Cell by Its
Name. Escape gives the list the keys, and `dd` asks on the
portal's line, at the right (picture 17d):

    close The Launcher Finds…? · its worktree and branch stay ·
    its turn is cut short · Return closes it · Escape keeps it

Nothing is closed yet. Escape keeps the cell: the line asks no
more and the row stays. `dd` asks again, and Return closes it
(picture 17e). The line says

    closing The Launcher Finds… · its row goes once it has ended

and the row is still there, since the node has only been told.
With no key pressed, the stand-in node says the cell has gone:
its row goes, the list is `0 of 7`, and the line says it closed
(picture 17f).

## What This Run Doesn't Show

A count before `dd`, `d` over rows `V` selected, an ask about
several let go once the list moves under it, a node that
refuses or doesn't answer, a row that is no cell, and `u`. The
crate's tests hold each of those.

No run here was against Joel's desktop, a live node or a real
pi, and no real session was closed.
