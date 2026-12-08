# The Search Across Cells Lists What Each Cell Did

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/portal-lane-sources` at `925f06bd5b25`, in the
account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell
that needs Joel, against a stand-in node that holds eight cells.
Seven of them have a session that keeps three lines above its
prompt; the eighth has ended and keeps none. One session, that of
the cell ROOMS1, also says four things it did: a commit, a push,
a change proposed and that change merged.

## Key by Key

| Picture                | Keys since the last   | What it shows                            |
| ---------------------- | --------------------- | ---------------------------------------- |
| `17a-minus-j-j-return` | `-`, `j`, `j`, Return | Each cell's lines, then what it did.     |
| `17b-slash-a-word`     | `/`, `again`          | The two cells that say the word, as was. |

Key by key: the steps before these take the keys from the cell
with Shift+Escape, float the finder with Space then `f`, and go
through its other lists, ending in the list of what he said.

`-` comes out of that list to the Portal's lists, the choice on
Said. `j` twice goes down past Outline to Search, the eighth and
last. Return goes in (picture 17a). Each cell is a row with its
lines under it, as before this change. Under `Rooms Link to
Rooms`, after `landed`, `now` and `waits on`, are three rows
more, the newest first:

```text
  merged    Link the Rooms a Pair at a Time  core.nix
  proposed  Link the Rooms a Pair at a Time  core.nix
  pushed    rooms-link-in-pairs  core.nix
```

Each says what the cell did, its title and the repository by its
name alone. The cell's fourth thing, a commit, is older than the
latest three and is not listed while nothing is typed. The title
says `32 of 33`: seven cells, their 22 lines and these three are
shown, and the commit is the one row more a word could find. The
check holds on the `merged` row, on that count and on the commit
not being shown before it takes the picture.

`/` then `again` types a word (picture 17b). The two cells that
say it in what they do now are kept, each with that one line, and
the title says `4 of 33`. Nothing the cell did holds the word, so
none of those rows is kept.

After the picture Escape gives the keys back to the list, and
`:q` and Return put the finder away.

## What This Run Doesn't Show

A word typed that only an older thing done holds, which lists
that thing; Return on a thing done opening its cell; a thing done
by a word the rows have no name for, shown as the node says it;
and one that doesn't say what it was, left out, are held by the
crate's unit tests, not by this run.

No row says when the thing was done. The stand-in node answers at
once and says what its one session did; whether the sessions of a
live node say what they did is not shown here. No run here was
against Joel's desktop or a live node.
