# Return on Portal's Row Goes to the Open Portal

No pictures, and no keys pressed: the room has no desktop, so the
launcher never ran here. This is the windows daemon itself, built from
core's main at `06c0bc9fb5cb` (before) and from its branch
`jitsusama/portal-row-switches` at `6d84e0cfb033` (after, pull request
8703), run over a stand-in for niri's socket that says the windows a
desktop would have as a portal comes and goes. After, the daemon is
started as its unit starts it, with the theme's mark for the portal
(`--portal ◉`), and says in its journal as it starts which mark it was
handed and whether Portal is listed: `a terminal titled ◉ counts for
Portal`. `drive.py` is the whole run.

Each step prints what the daemon tells a watch of the windows: each
window, its title and the program it counts for (`owner`). The last
line of a step is not the launcher running. It is what the launcher's
rule gives for that owner: Portal's row goes to the window Portal owns
that was looked at last, and starts a new terminal where it owns none.

## Step by Step

| Step | What niri says                                                  | Before, Return on Portal | After, Return on Portal |
| ---- | --------------------------------------------------------------- | ------------------------ | ----------------------- |
| 0    | A kitty with a shell (window 10), a pi session's window (11).   | Starts a new terminal.   | Starts a new terminal.  |
| 1    | `portal` typed in window 10: titled `◉ Gate on a Room`.         | Starts a new terminal.   | Goes to window 10.      |
| 2    | A second portal in a new kitty (12), titled `◉` alone at first. | Starts a new terminal.   | Goes to window 12.      |
| 3    | Window 12's portal joins a cell: titled `◉ Night Shift`.        | Starts a new terminal.   | Goes to window 12.      |
| 4    | `:q` in window 12: its title is the shell's `~` again.          | Starts a new terminal.   | Goes to window 10.      |
| 5    | The pi session's window (11) is titled `◉ Gate on a Room`.      | Starts a new terminal.   | Goes to window 10.      |
| 6    | The portal in window 10 ends: titled `~/src`.                   | Starts a new terminal.   | Starts a new terminal.  |

Before, every window is kitty's at every step, so Portal never has a
window to go to. After, a kitty window is Portal's exactly while its
title opens with the mark, the session's window never is, and with
two portals open Return goes to the one looked at last.

`before.txt` and `after.txt` are the runs as printed.

## Not Shown

Return was never pressed on Portal's row against this daemon on a
real desktop. On optimus, after the switch that carries it: open a
portal, open the launcher, select Portal and press Return. The open
portal should come to the front and no new terminal should open.
