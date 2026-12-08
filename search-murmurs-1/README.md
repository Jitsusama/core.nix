# The Search Across Cells Lists What Each Cell Murmured

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-search-murmurs` at `fad877def45f`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node that holds eight cells.
Seven of them have a session that keeps three lines above its
prompt, and one of those says four things it did. The node also
holds three things Joel said from outside a cell's window, and
three things its cells murmured in their quests' webs: one by
the cell KEYS02 two minutes ago, and two by the cell ROOMS1,
nine and thirty-one minutes ago.

## Key by Key

| Picture                | Keys since the last          | What it shows                          |
| ---------------------- | ---------------------------- | -------------------------------------- |
| `17a-minus-j-j-return` | `-`, `j`, `j`, Return        | A `murmured` row last under two cells. |
| `17b-slash-escape-j`   | `/`, `occupied`, Escape, `j` | A word no murmur holds finds none.     |
| `17c-slash-a-word`     | `/`, `again`                 | A word a cell murmured keeps that row. |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, float the finder with Space then `f`, and go
through its other lists, ending in the list of what he said.

`-` comes out of that list to the Portal's lists, the choice on
Said. `j` twice goes down past Outline to Search, the eighth and
last, whose preview now reads "what each cell says, asks, did,
murmured and was told". Return goes in (picture 17a). The title
says `37 of 39`. The last row under the cell KEYS02, after what
he said to it, and the last under ROOMS1 are new:

```text
  murmured  Cut again, and handed to the rooms
  murmured  The first pair is linked
```

ROOMS1 murmured twice, and with nothing typed only the later is
a row; the earlier, "Linking waits on the keys", is one of the
two rows the title counts and the list holds back, with the
fourth thing that cell did. The check holds on the KEYS02 row
being on the screen before it takes the picture.

`/` then `occupied` types the last word of what he said to
ROOMS1. The title says `2 of 39`: that cell and that row, as
before this change, since no murmur holds the word. Escape gives
the keys back to the list and `j` goes down to the row (picture
17b), which the preview says whole.

`/` finds afresh, and `again` types a word two cells say
(picture 17c). The title says `6 of 39`, one more than before:
under KEYS02, what it does now, what he said to it and what it
murmured, and under ROOMS1 what it does now. The check holds on
that count and on the `murmured` row.

After the picture Escape gives the keys back to the list, and
`:q` and Return put the finder away.

## What This Run Doesn't Show

A murmur found only by a word of its own, one before a cell's
last; a cell that says nothing and murmured something being a
row; and a record with no writer or of another kind being no
row are held by the crate's unit tests, not by this run. That
the portal asks the node for the murmurs after its sessions, cut
to who said each and its words, is held by a test against
another stand-in.

No row says when a thing was murmured or in which quest's web,
and a murmur by a cell that is no longer here is no row. A node
from before it listed murmurs refuses the ask, and the list is
then as it was before this change; no run here shows that, and
none was against Joel's desktop or a live node.
