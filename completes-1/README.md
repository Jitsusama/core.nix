# Tab on the Command Line, with ]b and [b

Eighteen screens from one real run of the portal built from core's
branch `jitsusama/portal-completes` at `90920fba8266` (pull request
8624), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
a stand-in fed the realm's cells, 190 of them sessions; each cell
joined is a stand-in script that prints a session's talk and says at
its foot which address it was joined as.

The window opens on `LA40W9`, "Room Successor of 981CAFFC: the Product
Hub on a Take-Key Room". By name, the cell after it is `IXKF2I` ("Room
Successor Of C176DD06…"). Eight cells' names hold "tra" and one of
them starts with it, `A9AIGA` ("Track Tobi And The Channel Chatter On
Commit Signing"); fifty hold "aquifer" and twenty-three of those start
with it. No address starts with either.

## Key by Key

| Picture                     | Keys since the last    | What it shows                                                              |
| --------------------------- | ---------------------- | -------------------------------------------------------------------------- |
| `01-shift-escape-colon-tab` | Shift+Escape `:` Tab   | CMD :quit, the first command; the menu at the right as it stood.           |
| `02-tab`                    | Tab                    | :nohlsearch, the next; the menu holds still.                               |
| `03-shift-tab`              | Shift+Tab              | :quit again: one back.                                                     |
| `04-ctrl-e`                 | Ctrl+E                 | The line empty again, as typed before Tab wrote on it.                     |
| `05-b-tab-tab`              | `b` Tab Tab            | :bnext, the second of the four names that start with b.                    |
| `06-return`                 | Return                 | Joined as `IXKF2I`, the next cell by name; NOR.                            |
| `07-colon-b-tra-tab`        | `:b tra` Tab           | :b A9AIGA, the one name that starts with "tra", cut, and "1 of 8".         |
| `08-return`                 | Return                 | Joined as `A9AIGA`.                                                        |
| `09-colon-b-aquifer-tab`    | `:b aquifer` Tab       | :b S99IA2, "Aquifer Boxes As Machines On The Mycelium", "1 of 50".         |
| `10-tab`                    | Tab                    | :b WTDEBO, "Aquifer Delivery: the Hand-Over of Control…", "2 of 50".       |
| `11-ctrl-n`                 | Ctrl+N                 | :b ZE8KJE, "Aquifer Hosts: a Second Reader of Hosts Heads…", "3 of 50".    |
| `12-ctrl-p-ctrl-p-ctrl-p`   | Ctrl+P Ctrl+P Ctrl+P   | :b YSD6OO, "50 of 50": back past the first, round to the last.             |
| `13-ctrl-e`                 | Ctrl+E                 | :b aquifer, as typed; the menu says "b opens" again.                       |
| `14-escape-bracket-b`       | Escape `]b`            | Joined as `WOLE6K`, the cell after `A9AIGA` by name; NOR.                  |
| `15-open-bracket-b`         | `[b`                   | Joined as `A9AIGA` again: one back.                                        |
| `16-colon-b-zzz-tab`        | `:b zzz` Tab           | The line as typed, and at the right "no cell matches zzz".                 |
| `17-colon-ctrl-p-up`        | Escape `:` Ctrl+P Up   | The line still empty: neither key writes on a line with nothing typed.     |
| `18-return`                 | Return                 | NOR, still joined as `A9AIGA`: nothing ran.                                |

The run ends with Shift+Escape, `:q`, Return, which closes the window.

The last of the fifty, `YSD6OO`, is "World in a Sandbox as a Guest
Kernel Filesystem: Burke's Idea, Weighed for Aquifer v2": its name
holds "aquifer" without starting with it, so it comes after the
twenty-three that do.

## Not Shown

- The portal against the live node in Joel's own kitty: the room can't
  reach it, so the names of his real cells are untried.
- Ctrl+Y on the command line, a paste there, Tab over the finder's
  list, the note in a narrow window, `]b` pressed again after a cell
  that couldn't be opened, and Tab while the node is silent: tests
  only.
- A cell whose address starts with what's typed coming first: no
  address in the stand-in starts with "tra" or "aquifer". A test holds
  that order.
- A list of what Tab could write, as his editor's menu floats one. The
  line shows the one written and which of how many it is; the others
  are seen by pressing on.
- History on the command line. His editor's Up, Down, and Ctrl+P on an
  empty line recall what he typed before; this line keeps none, so
  those keys do nothing there.
