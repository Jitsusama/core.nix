# A Search Row Cut at the List's Width Reads Whole Beside It

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-search-whole` at `b087395b978d`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node that holds eight cells.
Seven of them have a session that keeps three lines above its
prompt, and one of those says four things it did. The node also
holds three things Joel said from outside a cell's window, one
each to the cells MIRROR, KEYS02 and ROOMS1; the one to ROOMS1
is 128 letters long.

## Key by Key

| Picture                | Keys since the last          | What it shows                        |
| ---------------------- | ---------------------------- | ------------------------------------ |
| `17a-minus-j-j-return` | `-`, `j`, `j`, Return        | A long `you said` row, cut.          |
| `17b-slash-escape-j`   | `/`, `occupied`, Escape, `j` | That row whole beside the list.      |
| `17c-slash-a-word`     | `/`, `again`                 | A cell's own row, previewed as ever. |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, float the finder with Space then `f`, and go
through its other lists, ending in the list of what he said.

`-` comes out of that list to the Portal's lists, the choice on
Said. `j` twice goes down past Outline to Search, the eighth and
last. Return goes in (picture 17a). The last row under the cell
ROOMS1 is what he said to it, cut where the list ends:

```text
  you said  Link the rooms two at a time, and say which pair you start…
```

`/` then `occupied` types the last word of what he said, which
is past the cut. The title says `2 of 36`: the cell and that
row, the row still cut and the choice on the cell. The check
holds on that count and on the word `anything,` being nowhere on
the screen. Escape gives the keys back to the list and `j` goes
down to the row (picture 17b). The preview beside the list now
says, under the cell's name and its standing:

```text
you said  Link the rooms two at a time, and say which pair you start with before
          you cut anything, since one of them may still be occupied
```

The check holds on `anything,` being on the screen before it
takes the picture. Before this change the preview there said the
cell's three lines, as it does on the cell's own row, and the
words past the cut were in no part of this list.

`/` finds afresh, and `again` types a word two cells say
(picture 17c). The choice is on a cell's own row, whose preview
is as it was: the three lines the cell keeps above its prompt.

After the picture Escape gives the keys back to the list, and
`:q` and Return put the finder away.

## What This Run Doesn't Show

Words longer than the preview's three rows, which are cut at the
third's end; a name the node gave that is longer than half the
preview, which is cut there; and a preview under the list on a
narrow window are held by the crate's unit tests, not by this
run.

A single word, path or link wider than the preview is still cut
in its middle. With a word typed, a chosen line's preview no
longer says its cell's three kept lines; the cell's own row, one
or more rows up, does. No run here was against Joel's desktop or
a live node.
