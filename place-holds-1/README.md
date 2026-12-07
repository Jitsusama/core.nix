# A Refusal's Note Outlasts the Match Count in a Narrow Window

Two screens from one real run of the portal built from core's branch
`jitsusama/portal-place-holds` at `956dc443543b` (pull request 8728),
in kitty under niri at scale 1.5 with the account's own kitty
configuration, the window's column set 280 wide, which gives the
portal 26 columns. The folder `before` holds the same two from the
same keys on core's main at `73331c4fdda6`. The node and the cell are
the stand-ins of `visual-1`; the cell's talk wraps at that width.

The branch's last head, `184d8a0398d9`, adds tests and words to that
one and changes nothing the portal draws, so no picture was taken
again.

`lines.png` is the bottom two rows of the four, stacked: the two
before, then the two after.

At ordinary widths nothing differs from `place-right-1`: the count
and the note are both said. This is the one thing the change makes
differ on a screen.

## Key by Key

| Picture                                       | Keys since the last          | The line after                                       | The line before                             |
| --------------------------------------------- | ---------------------------- | ---------------------------------------------------- | ------------------------------------------- |
| `01-narrow-shift-escape-question-gate-return` | Shift+Escape, `?gate` Return | NOR; "63 of 63" and the bare count of who needs him. | The same.                                   |
| `02-x`                                        | `x`, which Normal refuses    | NOR; "x not here".                                   | As the first: the key seemed to do nothing. |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- The portal against the live node in Joel's own kitty: the room
  can't run one. The cell is a script, and the node a stand-in.
- A window narrower still, where the note has no room either and the
  line reads as with none: the tests hold it at 16 columns.
- The tests this change adds, which hold the count off a command
  line and off the line at rest and walk every width with a count:
  they draw nothing new.
