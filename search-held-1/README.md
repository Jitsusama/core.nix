# A Search Typed on a Working Cell Keeps Its Line

Five screens from one real run of the portal built from core's branch
`jitsusama/portal-search-holds` at `e9f13971cc2c` (pull request 8659),
in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
the stand-in of `keeps-1`. The cell is the script of `holds-1`: a
session's talk, a prompt and a status line, and then, told to by a
file, more lines under them twice: twelve and eight.

The same run from the branch's later heads `cf0582e51615`, which
finds the line a search began on from where the view is held rather
than by a count from the top of the talk, and `56555102ddc3`, the
last, gave the same five pictures byte for byte.

Before this change the search went from the row he had been on, which
by the third picture was one of the cell's twelve new lines: "link"
was reached by going round the end of the screen from there, the view
moved to bring it in. The fourth would have left him on the cell's
newest, the block among the new lines.

## Key by Key

| Picture                            | Keys since the last                             | What it shows                                                                                    |
| ---------------------------------- | ----------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `01-shift-escape-k-6-slash`        | Shift+Escape `k` ×6 `/`                         | CMD with the `/`; line 17 on the top row.                                                        |
| `02-the-cell-adds-twelve-lines`    | none: the cell adds twelve lines                | The same picture: the rows he was reading are where they were.                                   |
| `03-link-typed`                    | `l` `i` `n` `k`                                 | The same rows; "link" lit three rows under where he began, the nearest after it.                 |
| `04-escape`                        | Escape                                          | The same rows; the block back on the empty row above "landed"; NOR, "12 lines back".             |
| `05-slash-eight-more-link-return`  | `/`, the cell adds eight more, `link`, Return   | The same rows; the block on "link"; NOR, "1 of 1", "20 lines back".                              |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- A real session: the cell is a script, and the node a stand-in.
- The first two pictures are the same byte for byte: the line under
  the cell holds what's typed while a search is typed, so nothing on
  the screen says the cell has written until Escape.
- `?`, which goes back from the line it began on the same way. Tests
  only.
- A session with more than the 10,000 lines the screen keeps scrolled
  off: there nothing counts the lines it adds, and a search begins on
  a row as it did before.
- A cell that clears its lines while a search is typed: the search
  goes from the screen's last row until the lines are drawn again.
  Tests only.
