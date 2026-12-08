# The Cursor's Line Put at a Row of the View

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/view-keys` at `744c0b13ad14` (pull request 8868),
in the account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell that
needs Joel. That cell is the check's stand-in for a session: two
hundred numbered lines on the plain ground, then a question it was
asked and what a tool did, each boxed on a ground of its own, then
an answer, its pinned lines and its prompt. Most of it has scrolled
off the window, which is what lets a key move the view.

## Key by Key

| Picture                     | Keys since the last          | What it shows               |
| --------------------------- | ---------------------------- | --------------------------- |
| `19-brackets-back-99-j-z-t` | `[`, `[`, `99j`, `z`, `t`    | Line 100 first in view.     |
| `20-z-z-z-b`                | `z`, `z`, `z`, `b`           | Line 100 last in view.      |

Key by key: the steps before these end with `y`, which leaves the
window in Normal with the cursor on the question's first line, at
the newest end of the screen.

`[` then `[` goes back to where the part before begins. That part
is the two hundred numbered lines, so the cursor goes to `line 1`,
the oldest line the screen keeps, far over the view; the view goes
after it, and the check holds the first row shown to that line.

`99j` goes ninety-nine lines down, to `line 100`, and the view
scrolls only as far as shows it.

`z` then `t` puts that line first in view, the cursor still on it
(picture 19): `line 100` is the top row, the lines after it fill the
window, and the line at the bottom says how many lines back the
view is.

`z` then `z` puts it on the middle row: of an even count of rows
the upper of the two, as Vim counts. The check holds it to that row
and takes no picture.

`z` then `b` puts it last in view (picture 20): `line 100` is the
bottom row with the lines before it over it, and the count of lines
back has grown by a window less a row.

## What This Run Doesn't Show

Where the view goes after `]]` and `[[` when the line gone to is
only a little out of it: the one `[[` here goes two hundred lines
back, where every rule would show the oldest line first. That rule
is held by the crate's own tests to what Neovim 0.12.6 itself
answered for every line of thirty at windows of six, four, twelve
and seven rows, with no `scrolloff`. Also the tests' alone: a line
near either end of the screen, which is put as near the row asked
for as the end lets it be, where his editor would show empty rows;
a count before `z`, which is dropped; `z` and any other key, which
says "not here"; the column that j and k want, which the three keys
keep.

Unlike his editor still: his Neovim keeps four lines over and under
the cursor (`scrolloff`) and the portal keeps none, so `zt` there
leaves four lines over the line; and after `n`, `N`, a counted j or
k and `y` the view goes only as far as shows the cursor, where his
editor's goes as it does after `]]`. Nothing tests a wide character
or a row that wraps.

The stand-in is no real session. The node on Joel's machine wasn't
asked and no live session was gone through: the room can reach
neither.
