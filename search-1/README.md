# Searching a Cell's Screen as Vim Searches a Buffer

Fourteen screens from one real run of the portal built from the branch
`jitsusama/portal-searches` at `67a21faac8b6`, in kitty under niri at
scale 1.5, each taken after the keys named beside it. The node is a
stand-in fed the realm's cells; the cell's screen is a stand-in script
of some eighty lines, in which `room` stands sixty-six times.

## Key by Key

| Picture                | Keys since the last  | What it shows                                                                       |
| ---------------------- | -------------------- | ----------------------------------------------------------------------------------- |
| `01-at-rest`           | open the portal      | The cell has the keys.                                                              |
| `02-question-room`     | Shift+Escape `?room` | `CMD ?room` on the line; every `room` lit, the nearest one back in the accent.      |
| `03-return`            | Return               | `NOR 66 of 66`: the block on the last `room`.                                       |
| `04-capital-n`         | `N`                  | Round to the first: `1 of 66 · 16 lines back`, "search hit BOTTOM, continuing at TOP". |
| `05-n`                 | `n`                  | Round again to the last, "search hit TOP, continuing at BOTTOM".                    |
| `06-3-n`               | `3n`                 | Three back: `63 of 66`.                                                             |
| `07-colon-noh`         | `:noh`               | The menu names `noh unlights`; the matches still lit.                               |
| `08-return`            | Return               | Nothing lit, and no place said.                                                     |
| `09-n`                 | `n`                  | Lit again, on `62 of 66`.                                                           |
| `10-slash-the`         | `/the`               | Every `the` lit as it's typed, `The` too: no capital typed, so case doesn't count.  |
| `11-escape`            | Escape               | Given up: the block back on `62 of 66`, `room` lit as before.                       |
| `12-slash-capital-the` | `/The`               | Only `The` lit: a capital typed, so case counts.                                    |
| `13-return`            | Return               | `1 of 1`, reached round the bottom, which the line says.                            |
| `14-slash-zzz-return`  | `/zzz` Return        | "Pattern not found: zzz"; the block where it was.                                   |

The run ends with Shift+Escape, `:q`, Return, which closes the window.
