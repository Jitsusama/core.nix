# A Cell That Ended Leaves Changed Once He Asks for It

Three screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/changed-ended` at `c1304a96df8e` (pull request
8894), in the account's kitty under niri at scale 1.5, each taken
after the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell that
needs Joel, against a stand-in node that says eight cells, one of
which has a session that ended.

## Key by Key

| Picture                       | Keys since the last                           | What it shows                      |
| ----------------------------- | --------------------------------------------- | ---------------------------------- |
| `10-minus-j-return`           | `-`, `j`, Return                              | Changed, holding two cells.        |
| `11-j-return`                 | `j`, Return                                   | The line says why it can't open.   |
| `12-space-f-minus-j-j-return` | Space, `f`, Escape, `-`, `j`, `j`, Return     | Changed again, holding one cell.   |

Key by key: the steps before these float the finder with Space
then `f`, stop its typing with Escape, go out a level with `-`
and in and out of Needs you, which leaves the choice on that row.

`-`, `j`, then Return comes out, goes one row down to Changed and
in (picture 10). The title says `2 of 2`. The rows are
`Rooms Link to Rooms` and `An Old Room Nobody Has Opened Since
Spring`, the second marked as dormant: both are cells a window
showed an hour before the turn each last took.

`j` then Return asks for the old room (picture 11). Its session
has ended, so there is nothing to join: the finder is put away,
the window stays on the cell it showed, and the portal's line
says `OLDONE has nothing to join · its session has ended`. The
`1 of 1` before those words is which match the cursor is on of
the search made earlier in the run, as Normal says it at rest.

Space then `f` floats the finder again, Escape stops the typing,
`-` goes out, `j` twice goes down to Changed and Return goes in
(picture 12). The title says `1 of 1` and the one row is
`Rooms Link to Rooms`. The old room is off the list: he asked for
it, was told there is no more of it to show, and so it has
changed no more.

## What This Run Doesn't Show

The stand-in node is still: no cell of it takes a turn or ends
while the check runs. The check writes the realm's file itself,
as a window would have at nine for the two cells, and the old
room's session is said as ended from the start. What the pictures
prove is that a cell on the list, refused as having nothing to
join, is off it the next time the list is found.

Three things are held by the crate's unit tests alone. A cell
refused as out of reach stays on the list. A cell no window has
shown, refused the same way, isn't entered as seen. And the
sighting is written to the realm's file as any other is. No run
here was against Joel's desktop or a live node.
