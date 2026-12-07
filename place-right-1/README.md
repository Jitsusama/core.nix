# Where He Is, Said at the Right of the Portal's Line

Six screens from one real run of the portal built from core's branch
`jitsusama/portal-place-at-right` at `2b13537c7a68` (pull request
8723), in kitty under niri at scale 1.5 with the account's own kitty
configuration, each taken after the keys named beside it. The folder
`before` holds the same six from the same keys on core's main at
`cc842edea8e4`. The node and the cell are the stand-ins of `visual-1`.

`lines-after.png` and `lines-before.png` are the bottom two rows of
each of the six, stacked in order, to read the portal's line in all
six at one look.

Before this change the line said which match the cursor is on, and
how much is selected, at the left after the mode, in the text's ink.
His editor's line says both at the right: muted, and first there.

## Key by Key

| Picture                            | Keys since the last          | The line after                                                 | The line before                              |
| ---------------------------------- | ---------------------------- | -------------------------------------------------------------- | -------------------------------------------- |
| `01-shift-escape-6-k-0-w-v-e`      | Shift+Escape `6k0W` `v` `E`  | VIS at the left; "47 characters", then the counts.             | "VIS 47 characters" at the left.             |
| `02-v-lines-3-k`                   | `V` `3k`                     | V-L at the left; "4 lines", then the counts.                   | "V-L 4 lines" at the left.                   |
| `03-escape-question-gate-return`   | Escape, `?gate` Return       | NOR at the left; "62 of 63", then the counts.                  | "NOR 62 of 63" at the left.                  |
| `04-n`                             | `n`                          | NOR; "61 of 63", then the counts.                              | "NOR 61 of 63" at the left.                  |
| `05-ctrl-y-3`                      | Ctrl+Y ×3                    | "NOR 3 lines back" at the left; "61 of 63", then the counts.   | "NOR 61 of 63 · 3 lines back" at the left.   |
| `06-x`                             | `x`                          | "61 of 63", then "x not here · i types · :q closes".           | The same words alone at the right.           |

In each "after" the place and the counts are parted by the line's
separator, and the place is in the muted ink. The run ends with
Escape, then Shift+Escape, `:q`, Return, which closes the window.

## Not Shown

- The portal against the live node in Joel's own kitty: the room
  can't run one. The cell is a script, and the node a stand-in.
- A window too narrow for both: the tests hold that the place
  outlasts the counts and a note there, and that the mode outlasts
  the place. No picture was taken at such a width.
- A count past 999, which is said with a "+" as his editor says it:
  the stand-in's talk has 63 matches.
