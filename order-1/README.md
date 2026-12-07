# The Finder Lists the Newest Turn First

Five screens from one real run of the portal built from the branch
`jitsusama/finder-newest-turn-first` at `1ed9f8149f31`, in kitty under
niri at scale 1.5, each taken after the keys named beside it.

## Key by Key

| Picture          | Keys since the last  | What it shows                                    |
| ---------------- | -------------------- | ------------------------------------------------ |
| `01-opened`      | open the portal      | The cell that needs him whose turn was last.     |
| `02-finder`      | Shift+Escape Space f | Every cell: needing, stuck, then newest turn.    |
| `03-typed-room`  | `room`               | The 37 that answer, in the same order.           |
| `04-next`        | Escape Space n       | The next that needs him by name: `1047D864`.     |
| `05-next-again`  | Space n              | The one after it by name: `TVK3I6`.              |

The run ends with Shift+Escape, `:q`, Return, which closes the window.

Next goes round the cells that need him by name, not by turn: the
cell he answers takes a turn, and by turns it would then be first, so
Next would start over at each answer. By name the three are
`1047D864` ("Aquifer V2"), `TVK3I6` ("Node Keeps") and `LA4OW9`
("Room Successor"), so from `LA4OW9` it goes round to the first.

## The Order to Read Off `02-finder`

The first twelve rows, with the turn each record says:

| Row | Stands    | Address    | Last turn                  |
| --- | --------- | ---------- | -------------------------- |
| 1   | needs you | `LA4OW9`   | `2026-12-07T03:54:19.309Z` |
| 2   | needs you | `TVK3I6`   | `2026-12-07T03:53:58.402Z` |
| 3   | needs you | `1047D864` | none said                  |
| 4   | stuck     | `ZB32WW`   | `2026-12-07T03:54:16.148Z` |
| 5   | stuck     | `3ZKUY6`   | `2026-12-06T18:31:01.508Z` |
| 6   | moving    | `FOQY7C`   | `2026-12-07T03:54:19.622Z` |
| 7   | moving    | `5UTLKM`   | `2026-12-07T03:54:15.567Z` |
| 8   | moving    | `Z3U3FS`   | `2026-12-07T03:54:14.925Z` |
| 9   | moving    | `255TVW`   | `2026-12-07T03:54:14.587Z` |
| 10  | moving    | `AUOTN2`   | `2026-12-07T03:54:14.535Z` |
| 11  | moving    | `A4B5FA9F` | `2026-12-07T03:54:14.457Z` |
| 12  | moving    | `8T92WO`   | `2026-12-07T03:54:13.450Z` |

Row 13 is this seat's own cell, `U30BT9`, by its turn at
`03:54:13.342Z`. By name, as the list was before, the moving cells
began with "A Launcher That Fits Joel's Brain".

## What the Pictures Don't Say

- The node is a stand-in, fed the realm's own 190 session records as
  `mycelium cells --all --json` said them at 03:54Z on 7 December,
  with each record's last turn. A room can't reach the live node.
- No real cell needed him or was stuck then, so five were said to:
  `LA4OW9`, `TVK3I6` and `1047D864` need him, `ZB32WW` and `3ZKUY6`
  are stuck. Their turns are their own.
- Every cell is the one stand-in, a shell script that looks like pi
  and says at its foot which address it was joined as. That is how
  `04-next` and `05-next-again` show where Next went: the portal's
  own line names no cell.
- The list holds its order while he moves along it and lays it anew
  when he types. Tests prove that; a still picture can't.
- The cells he typed to most recently are not first of all: no record
  carries when he last typed to a cell.
