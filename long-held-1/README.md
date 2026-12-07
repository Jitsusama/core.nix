# Normal Holds His Lines in a Long Session

Five screens from one real run of the portal built from core's branch
`jitsusama/portal-long-holds` at `4a39338aaebf` (pull request 8677),
in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
the stand-in of `keeps-1`. The cell is the script of `holds-1` with a
talk of 10,200 lines rather than sixty, so that more has scrolled off
than the 10,000 lines the screen keeps before a key is pressed. Told
to by a file, it goes on with more lines three times: twelve, eight
and six.

The same run from the branch's later heads `547f5d3ed0ed` and
`dceb10f25d16` gave the same five pictures byte for byte.

The keys are those of `holds-1`, and so is what each picture should
show. Before this change the second picture would have shown the
twelve new lines, with line 10169 on the top row and all he was
reading twelve rows higher, and no "lines back"; the third would have
shown line 10177 on the top row.

## Key by Key

| Picture                         | Keys since the last              | What it shows                                                                      |
| ------------------------------- | -------------------------------- | ---------------------------------------------------------------------------------- |
| `01-shift-escape-k-6-w`         | Shift+Escape `k` ×6 `w`          | NOR; line 10157 on the top row, the block on "landed", four rows above the prompt. |
| `02-the-cell-adds-twelve-lines` | none: the cell adds twelve lines | The same rows and the block where they were; the line says "12 lines back".        |
| `03-the-cell-adds-eight-more`   | none: the cell adds eight more   | The same rows still; "20 lines back".                                              |
| `04-shift-g`                    | `G`                              | The cell's newest: the twenty lines it added, the block on the last; no "back".    |
| `05-the-cell-adds-six-more`     | none: the cell adds six more     | The six new lines shown, the block on the last of them: followed, not held.        |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- A real session: the cell is a script, and the node a stand-in. A
  session rewrites the rows it shows as well as adding to them.
- A selection, or a search being typed, on the newest screen of so
  long a talk while the cell goes on. Tests only.
- A cell that clears its talk and draws more than 10,000 lines of it
  again: he's left at its newest, the block on the row it was on,
  for three seconds, and held from his next key after them. Tests
  only.
