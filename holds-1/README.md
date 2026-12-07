# Normal Holds a Working Cell's Lines Still

Five screens from one real run of the portal built from core's branch
`jitsusama/portal-holds-still` at `9eb6a7968c82` (pull request 8649),
in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
the stand-in of `keeps-1`. The cell is a script that draws a session's
talk, a prompt and a status line, and then, told to by a file, goes on
with more lines under them three times: twelve, eight and six.

The same run from the branch's later head `bfeb7cdfa702` gave the
same five pictures byte for byte.

Before this change the second picture would have shown the twelve new
lines, with line 29 on the top row and all he was reading twelve rows
higher; the third would have shown line 37 on the top row.

## Key by Key

| Picture                         | Keys since the last              | What it shows                                                                   |
| ------------------------------- | -------------------------------- | ------------------------------------------------------------------------------- |
| `01-shift-escape-k-6-w`         | Shift+Escape `k` ×6 `w`          | NOR; line 17 on the top row, the block on "landed", four rows above the prompt. |
| `02-the-cell-adds-twelve-lines` | none: the cell adds twelve lines | The same rows and the block where they were; the line says "12 lines back".     |
| `03-the-cell-adds-eight-more`   | none: the cell adds eight more   | The same rows still; "20 lines back".                                           |
| `04-shift-g`                    | `G`                              | The cell's newest: the twenty lines it added, the block on the last; no "back". |
| `05-the-cell-adds-six-more`     | none: the cell adds six more     | The six new lines shown, the block on the last of them: followed, not held.     |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- A real session: the cell is a script, and the node a stand-in. A
  session rewrites the rows it shows as well as adding to them; rows
  rewritten while they're on the cell's screen change under a view
  that holds them.
- A selection being made while the cell goes on, which holds its lines
  from the last line too, and a last line the screen wrapped. Tests
  only.
- A cell that draws all its talk again while he's on its newest: the
  block is on the row it was on, as `keeps-1` shows for a view that's
  back. Tests only.
- A session with more than the 10,000 lines the screen keeps scrolled
  off: there the view follows the newest and the block keeps its row.
