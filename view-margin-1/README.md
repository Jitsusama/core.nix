# His Neovim's Margin Kept About the Cursor

Four screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/view-margin` at `479540565939` (pull request
8881), in the account's kitty under niri at scale 1.5, each taken
after the keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell that
needs Joel. That cell is the check's stand-in for a session: two
hundred numbered lines on the plain ground, then a question it was
asked and what a tool did, each boxed on a ground of its own, then
an answer, its pinned lines and its prompt. The window shows
sixty-one rows over the portal's own line, so most of the session
has scrolled off, which is what lets a key move the view.

## Key by Key

| Picture                 | Keys since the last     | What it shows                        |
| ----------------------- | ----------------------- | ------------------------------------ |
| `19-brackets-back-99-j` | `[`, `[`, `99j`         | Line 100 on the middle row.          |
| `20-z-t`                | `z`, `t`                | Line 100 with four lines over it.    |
| `21-z-z-z-b-j`          | `z`, `z`, `z`, `b`, `j` | Line 101 with four lines under it.   |
| `22-ctrl-f-capital-v-y` | Ctrl+F, `V`, `y`        | A page on, the cursor on line 108.   |

Key by key: the steps before these end with `y`, which leaves the
window in Normal with the cursor on the question's first line, at
the newest end of the screen.

`[` then `[` goes back to where the part before begins. That part
is the two hundred numbered lines, so the cursor goes to `line 1`,
the oldest line the screen keeps, far over the view; the view goes
after it, and the check holds the first row shown to that line.

`99j` goes ninety-nine lines down, to `line 100`, which is far
under the view. A line that far off is brought to the middle, as
his editor brings it, and not only just into view (picture 19):
lines 70 to 130 are shown with `line 100` on the thirty-first row
of sixty-one. The check holds it to a middle row.

`z` then `t` puts that line at the top, less his margin (picture
20): lines 96 to 99 are over it and the cursor is still on it.
Before this change the line was the very first row.

`z` then `z` puts it on the middle row again. The check holds it
there and takes no picture.

`z` then `b` puts it at the bottom, less his margin: four lines
are under it. `j` then goes a line down, and since that would
leave three lines under the cursor, the view goes a line on with
it (picture 21): the cursor is on `line 101` and lines 102 to 105
are under it.

Ctrl+F turns a page, two rows short of a whole screen as his
editor turns it, so the last two lines read are the first two
shown, and the cursor is left his margin from the top: the view
starts at `line 104` and the cursor is on `line 108`. `V` then `y`
copies that line (picture 22), and the check reads the clipboard
and holds it to line 108's words.

## What This Run Doesn't Show

A short window. The check's kitty is sixty-one rows high, where
every rule has room. Under nine rows the two margins meet or
cross, and what the keys do there is held by the crate's own
tests to what Neovim 0.12.6 itself answered, at windows of six
to twenty rows, and by a port of the rules run against his
editor's answers at four rows to twenty. One case differs still:
at six rows Ctrl+B from the first screenful leaves the cursor a
line from where his editor's would.

Also the tests' alone: Ctrl+E and Ctrl+Y, which move the view a
line and push the cursor only once it is within the margin;
Ctrl+D and Ctrl+U, which take the cursor as many lines as the
view; Ctrl+B; the column, which every one of these keys keeps;
a line a little out of view, which the view follows by the least
that shows it with its margin; and a cell that takes the other
screen while the cursor is far back.

Unlike his editor still: the view stops at the screen's two ends,
so Ctrl+E on the newest screenful moves nothing where his editor
scrolls on past the last line; `gg` and `G` go to a line's first
letter where his keep the column; a count before Ctrl+D is
dropped. Nothing tests a row that wraps against his editor, and
nothing pins how many rows the check's kitty has.

The stand-in is no real session. The node on Joel's machine wasn't
asked and no live session was gone through: the room can reach
neither.
