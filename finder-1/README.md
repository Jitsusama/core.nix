# Moving Through the Finder as Vim Moves Through a List

Fourteen screens from one real run of the portal built from the branch
`jitsusama/portal-finder-modal` at `e260d6235647`, in kitty under niri
at scale 1.5, each taken after the keys named beside it. The node is a
stand-in fed the realm's cells, a hundred and ninety of them; the cell
under the finder is a stand-in script.

## Key by Key

| Picture              | Keys since the last    | What it shows                                                                    |
| -------------------- | ---------------------- | -------------------------------------------------------------------------------- |
| `01-at-rest`         | open the portal        | The cell has the keys.                                                           |
| `02-space-f`         | Shift+Escape Space `f` | The finder floats, a bar in its prompt: the keys type.                           |
| `03-escape`          | Escape                 | The float stays; the line says `NOR` and a block stands at the chosen row.       |
| `04-3-j`             | `3j`                   | The choice three cells down.                                                     |
| `05-capital-g`       | `G`                    | The last cell, on the list's last page.                                          |
| `06-g-g`             | `gg`                   | The first cell again.                                                            |
| `07-ctrl-d`          | Ctrl+D                 | Half a page down: twenty-one cells.                                              |
| `08-g-g-capital-n`   | `gg` `N`               | Round the top to the last cell: "search hit TOP, continuing at BOTTOM".          |
| `09-n`               | `n`                    | Round the bottom to the first: "search hit BOTTOM, continuing at TOP".           |
| `10-i-room`          | `i` `room`             | Typing again: thirty-seven cells answer, the bar back in the prompt.             |
| `11-escape`          | Escape                 | The list again, still narrowed to `room`.                                        |
| `12-2-j`             | `2j`                   | Two cells down in the narrowed list.                                             |
| `13-x`               | `x`                    | A key that isn't the list's: "x not here", "i types", "Escape leaves".           |
| `14-escape`          | Escape                 | The finder gone; the line says `NOR` over the cell.                              |

The run ends with Shift+Escape, `:q`, Return, which closes the window.
