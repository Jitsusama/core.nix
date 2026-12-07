# Cells by the Command Line: :ls, :b, :bn and :bp

Thirteen screens from one real run of the portal built from core's
branch `jitsusama/portal-commands` at `99f6007f87b6` (pull request
8618), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
a stand-in fed the realm's cells, 190 of them sessions; each cell
joined is a stand-in script that prints a session's talk and says at
its foot which address it was joined as.

The window opens on `LA40W9`, "Room Successor of 981CAFFC: the Product
Hub on a Take-Key Room". By name, the two cells after it are `IXKF2I`
("Room Successor Of C176DD06…") and `XP8NAU` ("Room Successor of
C80DF8AD…").

## Key by Key

| Picture                    | Keys since the last | What it shows                                                                |
| -------------------------- | ------------------- | ---------------------------------------------------------------------------- |
| `01-shift-escape-colon`    | Shift+Escape `:`    | CMD; the menu at the right: q, noh, ls, b, bn and bp, each with what it does.  |
| `02-ls-return`             | `ls` Return         | The finder's list, 190 of 190, the keys its own, the choice on `LA40W9`.     |
| `03-return`                | Return              | The list gone, as past his editor's; still on `LA40W9`, in Normal.           |
| `04-colon-bn-return`       | `:bn` Return        | Joined as `IXKF2I`, the next cell by name; NOR, the keys still the window's. |
| `05-colon-bn-return`       | `:bn` Return        | Joined as `XP8NAU`, the one after that.                                      |
| `06-colon-bp-return`       | `:bp` Return        | Joined as `IXKF2I` again: one back.                                          |
| `07-colon-b-u30bt9-return` | `:b u30bt9` Return  | Joined as `U30BT9`: an address, typed in small letters.                      |
| `08-colon-b-hash-return`   | `:b#` Return        | Joined as `IXKF2I`: the cell shown before.                                   |
| `09-colon-b-trains-return` | `:b trains` Return  | Joined as `Z3U3FS`: the one cell whose name holds "trains".                  |
| `10-colon-b-aquifer-return`| `:b aquifer` Return | "more than one cell matches aquifer · :ls lists them"; nothing opened.       |
| `11-colon-b-zzz-return`    | `:b zzz` Return     | "no cell matches zzz"; nothing opened.                                       |
| `12-colon-bx`              | `:bx`               | CMD :bx, and at the right "no command starts so".                            |
| `13-return`                | Return              | NOR, "no command bx · :q closes".                                            |

The run ends with Shift+Escape, `:q`, Return, which closes the window.

## Not Shown

- The portal against the live node in Joel's own kitty: the room can't
  reach it, so the names of his real cells are untried.
- `:bn` going on past a cell that can't be opened, `:bN`, `:ls` typed
  over the finder's list, a figure after `:b`, a silent node, and the
  menu in a narrow window: tests only.
- Tab on the command line. It completes nothing yet; that is the next
  change.
