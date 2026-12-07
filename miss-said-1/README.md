# A Note Too Long for the Line Is Cut, Not Left Unsaid

Five screens from one real run of the portal built from core's branch
`jitsusama/portal-miss-is-said` at `e8254fca329e` (pull request 8731),
in kitty under niri at scale 1.5 with the account's own kitty
configuration. For the first four the window's column is set 700
wide, which gives the portal some 72 columns, and for the fifth 330
wide, some 31 columns. The folder `before` holds the same five from
the same keys on core's main at `12048f0562cc`. The node and the cell
are the stand-ins of `visual-1`.

`lines.png` is the bottom two rows of the ten, stacked: the five
before, then the five after.

Each thing typed makes a note longer than the window has room to
say. Before, the line then said nothing of it and went back to its
counts, so Return looked like a key the portal had ignored. After,
the note is said as far as the line has room, cut at a whole word.
A note that fits is said whole, as it was.

## Key by Key

| Picture                                  | Keys since the last                                                     | The line after                                                             | The line before               |
| ---------------------------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------- | ----------------------------- |
| `01-shift-escape-slash-a-long-pattern`   | Shift+Escape, `/the gate that builds on a room was never here at all`   | CMD; the pattern being typed, whole.                                       | The same.                     |
| `02-return`                              | Return                                                                  | NOR; "Pattern not found: the gate that builds on a room was never here at…" | NOR; the counts, and no note. |
| `03-colon-a-long-unknown-command-return` | `:write the whole of this screen down to a file somewhere safe`, Return | NOR; "no command write the whole of this screen down to a file somewhere…"  | NOR; the counts, and no note. |
| `04-colon-q-and-a-long-tail-return`      | `:q and then a good deal more than fits on a line this narrow`, Return  | NOR; "trailing characters: and then a good deal more than fits on a line…"  | NOR; the counts, and no note. |
| `05-narrow-slash-a-pattern-return`       | The window narrowed to 31 columns, `/the gate was never`, Return        | NOR; "Pattern not found:…"                                                  | NOR; the bare counts.         |

The run ends with Escape, then Shift+Escape, `:q`, Return, which
closes the window.

## Not Shown

- The portal against the live node in Joel's own kitty: the room
  can't run one. The cell is a script, and the node a stand-in.
- A window wide enough for one of these notes, where it is said
  whole as it was before: a test holds it at 100 columns.
- A pattern Vim can't read, which says "Not a pattern:" and is cut
  the same way: a test holds it.
- A window under 19 columns, where a dozen squares of the note have
  no room and the line reads as with none: tests hold it.
- The leader's verbs on the line of a window too small for their
  float, which are still said whole or not at all: tests hold it.
- The other notes a narrow line now says cut where it said nothing:
  a selection the screen changed under, a search gone round an end,
  a cell that has yet to draw. Tests hold the last two.
- A cell that can't be opened, in a narrow window. Its note now
  says "can't open" and then the cell's name, where it named the
  cell first, so that cut from its end it still says what failed:
  the stand-in node refuses nothing, and a test holds it at 30
  columns.
