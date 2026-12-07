# Moving Through the Finder as Vim Moves Through a List

Sixteen screens from one real run of the portal built from the branch
`jitsusama/portal-finder-modal` at `ed8f0460a23c`, in kitty under niri
at scale 1.5, each taken after the keys named beside it. The node is a
stand-in fed the realm's cells, a hundred and ninety of them; the cell
under the finder is a stand-in script.

These replace `finder-1`, taken of the change's first head, in which
Escape in the list closed the finder. It closes nothing now, as it
closes nothing of his: `:q` and `ZZ` close the finder.

## Key by Key

| Picture            | Keys since the last    | What it shows                                                              |
| ------------------ | ---------------------- | -------------------------------------------------------------------------- |
| `01-at-rest`       | open the portal        | The cell has the keys.                                                     |
| `02-space-f`       | Shift+Escape Space `f` | The finder floats, a bar in its prompt: the keys type.                     |
| `03-escape`        | Escape                 | The float stays; the line says `NOR` and a block stands at the chosen row. |
| `04-3-j`           | `3j`                   | The choice three cells down.                                               |
| `05-capital-g`     | `G`                    | The last cell, on the list's last page.                                    |
| `06-g-g`           | `gg`                   | The first cell again.                                                      |
| `07-ctrl-d`        | Ctrl+D                 | Half a page down: twenty-one cells.                                        |
| `08-g-g-capital-n` | `gg` `N`               | Round the top to the last cell: "search hit TOP, continuing at BOTTOM".    |
| `09-n`             | `n`                    | Round the bottom to the first: "search hit BOTTOM, continuing at TOP".     |
| `10-slash-room`    | `/` `room`             | Finding afresh: thirty-seven cells answer, the bar back in the prompt.     |
| `11-escape`        | Escape                 | The list again, still narrowed to `room`.                                  |
| `12-2-j`           | `2j`                   | Two cells down in the narrowed list.                                       |
| `13-x`             | `x`                    | A key that isn't the list's: "x not here", "i types", ":q closes".         |
| `14-escape`        | Escape                 | Nothing closes: the list as it was, the note gone.                         |
| `15-colon-q`       | `:q`                   | The command line over the list, which stays beneath it: "q closes".        |
| `16-return`        | Return                 | The finder gone, the window still on its cell; the line says `NOR`.        |

The run ends with Shift+Escape, `:q`, Return, which closes the window.
