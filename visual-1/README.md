# Selecting and Yanking: v, V and y

Twelve screens from one real run of the portal built from core's
branch `jitsusama/portal-visual` at `ae49458097fa` (pull request
8608), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The node is
a stand-in fed the realm's cells; the cell joined is a stand-in script
that prints a session's talk.

After each copy the run asked the desktop what its clipboard held
(`wl-paste`), and wrote the answer beside the pictures: `clipboard-1.txt`
after `y`, `clipboard-2.txt` after Ctrl+C. What the portal copied went
through kitty to the desktop's clipboard both times.

## Key by Key

| Picture                     | Keys since the last        | What it shows                                                                  |
| --------------------------- | -------------------------- | ------------------------------------------------------------------------------ |
| `01-shift-escape-6-k-0-w`   | Shift+Escape `6k` `0` `W`  | Normal; the block on the `~` that starts the path on the "see" line.           |
| `02-v`                      | `v`                        | The line says VIS 1 character.                                                 |
| `03-e`                      | `E`                        | VIS 47 characters: the path lit to its comma, in the selection's ground.       |
| `04-y`                      | `y`                        | NOR; nothing said of a copy under three lines; the block back on the `~`.      |
| `05-v-lines`                | `V`                        | V-L 1 line: the "see" line lit to its end and one square on.                   |
| `06-3-k`                    | `3k`                       | V-L 4 lines; the block back in its column past the empty line.                 |
| `07-question-gate-return`   | `?gate` Return             | V-L 5 lines: the search took the end up to "gate", each match lit over it.     |
| `08-v`                      | `v`                        | VIS 5 lines: the other kind where it stands, from "gate" to the `~`.           |
| `09-ctrl-c`                 | Ctrl+C                     | NOR, "5 lines yanked" at the right; the block at the start of what was copied. |
| `10-dollar-v-j`             | `$` `v` `j`                | VIS 2 lines; the block on the shorter line's last letter, not past it.         |
| `11-i`                      | `i`                        | "i not here · y yanks · Esc ends"; the selection stands, the cell got no key.  |
| `12-escape`                 | Escape                     | NOR; nothing lit.                                                              |

The run ends with Shift+Escape, `:q`, Return, which closes the window.

What was copied stays lit for a fifth of a second, which is over
before a picture is taken: a picture waits for the screen to stop
changing. The tests hold it lit for that moment.

## Not Shown

- The portal against the live node in Joel's own kitty: the room can't
  reach it.
- A terminal that refuses a program its clipboard. kitty's default
  grants it, and the account's configuration leaves the default.
- A cell that draws over a selection, and a window resized under one:
  tests only.
