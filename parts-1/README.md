# From Part to Part of a Cell's Screen

Two screens from one run of the kept check
`portal-takes-keys-in-kitty-on-niri`, the portal built from the
branch `jitsusama/parts` at `e718464e887f` (pull request 8863), in
the account's kitty under niri at scale 1.5, each taken after the
keys named beside it. The window is opened by
`portal --realm check --hold` with no cell named, on the cell that
needs Joel. That cell is the check's stand-in for a session: forty
numbered lines on the plain ground, then a question it was asked and
what a tool did, each boxed on a ground of its own from edge to edge
with a blank row between, then an answer, its pinned lines and its
prompt on the plain ground again.

## Key by Key

| Picture                    | Keys since the last     | What it shows                   |
| -------------------------- | ----------------------- | ------------------------------- |
| `17-return-capital-v-y`    | Return, `V`, `y`        | Where he stands: in the fold.   |
| `18-brackets-back-…-on`    | `[`, `[`, `V`, `]`, `]` | Six lines selected, part on.    |

Picture 18's file is `18-brackets-back-capital-v-brackets-on.png`.

Key by key: picture 17 is the end of the outline's steps. The keys
are the window's, Normal, and the cursor is on `$ gate --on room-7`,
the second boxed line, inside the fold the outline lists as one row.

`[` then `[` goes back to where the part he is in begins: the
fold's first line that holds words, `Does the gate run on a room
yet?`. `V` selects that line. `]` then `]` goes on to the next part
that begins under the cursor, the answer, at its first line, `The
gate runs on a room now.`, and the selection follows (picture 18):
the line at the bottom reads V-L and "6 lines", and the lit rows run
from the question through the blank row, the tool's two lines and
the blank row under them to the answer's first line, the cursor on
its first letter.

`y` yanks them, and the check holds the desktop's clipboard to those
six lines in that order, which is how it knows `[[` went to the
fold's start and not the row over the cursor, and `]]` to the
answer's start and not the row under it.

## What This Run Doesn't Show

The view moving: the stand-in's screen has nothing scrolled off it,
so each line gone to was already shown, and that a part gone to is
the first row in view is held by the crate's own tests alone. Also
theirs alone: a count before the brackets, which goes that many
parts on or back and is said at the bottom as `3]` while the second
bracket is waited for; past the last part, which goes to the
screen's last row, and before the first, which goes to its first; a
box whose first row holds no words; `]` or `[` followed by the
other bracket, which says "not here"; a count before `g` or `Z`,
which is still dropped. Nothing tests a wide character, a row that
wraps, or a screen that keeps no more rows.

The stand-in is no real session. A part is told by its rows' ground
alone, so a session's own prompt and pinned lines read as the end
of its last answer, and what he said and what a tool did are one
part where they touch. A part gone to is put first in view where
his editor would only scroll it into sight, since the window has no
key yet that puts a line first. The node on Joel's machine wasn't
asked and no live session was gone through: the room can reach
neither.
