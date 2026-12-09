# Scroll What Is Looked at With the Wheel in the Portal

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-wheel-scrolls` at `6b8fca0a07dd`, in the
account's kitty under niri at scale 1.5. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node. The cell is a shell
that has printed two hundred numbered lines and then what a pi
cell ends in, on its own screen, and has asked its terminal for
no mouse.

## Step by Step

| Picture                    | Done since the last        | What it shows                    |
| -------------------------- | -------------------------- | -------------------------------- |
| `1-opened`                 | Nothing                    | The cell, its newest line shown. |
| `1a-the-wheel-turned-back` | The wheel, turned back     | Nine lines back, the keys taken. |
| `1b-the-wheel-turned-on`   | The wheel, turned on       | The newest line again.           |

Step by step: the window opens with the keys the cell's, and
the portal's line at the foot says so (picture 1). No key is
pressed before the wheel.

The pointer is put over the cell with `wlrctl pointer move`,
and the wheel is turned back with `wlrctl pointer scroll -60
0`. Kitty counts that as three lines of travel and says
each to the portal as a turn of the wheel, since the portal
has asked it for the mouse. The portal scrolls the cell's own
lines three for each (picture 1a): the line reads `NOR` at its
left and `9 lines back` beside it, the cell's last nine lines
are off the foot of the screen, and the keys are the window's,
as after Shift+Escape. The check holds both: `NOR` on the
line, and the cell's newest line gone from the screen.

The wheel is turned on as far with `wlrctl pointer scroll 60
0` (picture 1b). The nine lines are back, the line says
`NOR` and no count, and the keys are still the window's. The
check holds the newest line shown. After the picture `i` gives
the keys back to the cell and the steps go on as they did.

Before this change the same turn, with no mouse asked for,
came from kitty as three presses of the Up key, which the
portal passed to the cell as keys.

## What This Run Doesn't Show

A cell that asked for the mouse, as pi does: the wheel is sent
to it where it turned, spelt as its terminal would spell it,
whether the keys are the cell's or the window's. A cell on its
other screen that asked for none, as a pager: one arrow a turn.
The wheel in a finder moving the choice a row, and over a line
being typed doing nothing. A button going to the cell only
while the keys are the cell's and the cell asked, and one on
the portal's own line going nowhere. The window asking for
drags only once the cell does, asking nothing twice, and
giving the mouse back. Each is held by the crate's tests, not
by this run.

A touchpad's kinetic scroll, and kitty's own selection by a
drag, which needs Shift held while the portal has the mouse.

No run here was against Joel's desktop, a live node or a real
pi.
