# The Search Finds What a Cell on Another Machine Wrote

One screen from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-recalls-far-cells` at `67c69b143369`
with one two-line tidy of `levels.rs` not yet committed, in the
account's kitty under niri at scale 1.5. The window is opened by
`portal --realm check --hold` with no cell named, against a
stand-in node that holds eight cells.

One of them, Rooms Link to Rooms, goes by `ROOMS1` and runs the
session `id-ROOMS1`. The check writes no log for that session on
this machine, as a cell that runs on a room has none here. The
stand-in answers mycelium's `recall` for it as a node would that
asked a reader on the machine that holds the log: it holds three
lines, the newest first, "It answered on the second knock."
(the model's), "Knock twice on the far room" (typed to it) and
"The far room hears no knock yet." (the model's), and it says
two older lines hold the words too. It answers only lines that
hold what was asked, and only for a session it was asked of.
Nothing the node says of any cell holds the word `knock`.

## Key by Key

| Picture                               | Keys since the last |
| ------------------------------------- | ------------------- |
| `17c1-slash-a-word-it-wrote`          | see `wrote-1`       |
| `17c2-slash-a-word-a-far-cell-wrote`  | Escape, `/`, `knock` |

Picture 17c1 is where `wrote-1` ends: the finder floats over the
cell on its Search list with `stutter` typed, and the rows under
A Drawer Draws in Time While Joel Types are read from the log on
this machine. Its title says `3 of 42`: the node hasn't been
asked of the far cell yet, so nothing it wrote is counted.

Escape gives the keys back to the list. `/` finds afresh and
`knock` types a word no log here holds (picture 17c2). A fifth
of a second after the last letter the portal asks the node, and
the title says `4 of 45`: the cell and its three rows, of the
42 before and the three lines the node answered. Under the one
cell are three rows:

```text
Rooms Link to Rooms                       12 min  ROOMS1
  wrote     It answered on the second knock.
  you typed Knock twice on the far room
  wrote     … and 3 older lines hold knock
```

The first two are the two newest lines answered. The third
stands where the oldest line answered would: that line and the
two the reader counted are said as one row, so the cell lists
three rows for the three lines it holds and the count stays
true. The preview on the right is the cell's, as for any row of
it. The check holds on all three rows and on the count being on
the screen before it takes the picture.

After the picture Escape gives the keys back to the list.

## What This Run Doesn't Show

Return on one of those rows opening the cell, the same rows over
one quest's cells, a word typed with the cell's name, a node
that doesn't know `recall`, one that refuses or says nothing, a
session the node says went unread, more than 64 sessions in one
search, a search of more than eight words, and a log here
winning over the node's answer are held by the crate's tests and
not walked here.

Nothing on the screen says a far cell's words went unread. A
line a far cell writes after the word is typed is not asked for
until the word changes.

The stand-in is no node: no reader ran, no link carried the ask
to another machine, and nothing here shows that a node on Joel's
machines is given a reader. Until one is, and until links carry
a recall, this search finds on his machines what it found
before.

No run here was against Joel's desktop, his real shell, a live
node or a real pi.
