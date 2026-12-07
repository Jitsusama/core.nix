# A Slow Terminal Holds No Key Behind a Frame

No pictures: nothing on the screen reads differently. This is a timed
run of the portal in a pseudo-terminal of 46 rows by 170 columns,
built from core's main at `e1f3c99c042c` (before) and from its branch
`jitsusama/portal-slow-terminal` at `12aa0e5fb895` (after, pull
request 8693). The node is the stand-in of `keeps-1`.

What stands in for a slow terminal reads the pseudo-terminal once
each pause and no oftener, which gives it at most 4095 bytes a read:
at a pause of half a second that is a link of 8 KB a second. It
watches for the portal's end every five milliseconds.

## Key by Key

| Step | Keys           | Then                                              |
| ---- | -------------- | ------------------------------------------------- |
| 1    | none           | The portal opens on the cell; three seconds pass. |
| 2    | Shift+Escape   | One second passes.                                |
| 3    | `:` `q`        | One second passes.                                |
| 4    | Return         | Timed from here to the portal's end.              |

## What It Took

A cell repainting all 44 rows by 168 columns in true colour, every
square another colour, twelve times a second: a frame of some 130 KB.
Before is one run at each pause; after is six.

| Terminal reads each | Before   | After, six runs            |
| ------------------- | -------- | -------------------------- |
| 5 ms                | 0.122 s  | 0.010 s five, 0.015 s one  |
| 100 ms              | 3.109 s  | 0.107 s two, 0.209 s four  |
| 500 ms              | 14.507 s | 0.51 s five, 1.007 s one   |

A cell repainting 44 rows of numbers in 256 colours, a frame under
4 KB, read each 500 ms: 0.005 s before and 0.005 s after.

Before, Return was heard only once the frame being written was
written, and the terminal took that at its own speed. After, it's
heard at once, and the portal ends at the terminal's next read or
the one after it: the part of a frame being written is taken, what
gives the terminal back follows it, and the rest of the frame is
never written. Which of the two reads it is turns on how much of
that part the terminal had room for when Return was struck.

## A Line Yanked, Then Closed

The same cell and terminal, read each 500 ms. Shift+Escape, one
second, and then `V` `y` `:` `q` Return written in one go, as keys
held up by a slow link arrive. Timed from there to the portal's end,
and what the terminal was given after those keys searched for the
copy to his clipboard, an OSC 52 from its opening to its terminator.

| Built from | To the portal's end, each run   | The copy           |
| ---------- | ------------------------------- | ------------------ |
| Before     | 15.507 s, one run               | Given whole.       |
| After      | 0.51 s three, 1.01 s three      | Given whole, each. |

Read each 5 ms: 0.041 s before and 0.031 s after, the copy given
whole in both.

The branch's first commit, `fbfaae05a66e`, dropped that copy where
no frame followed the yank: a review found it, and no run here was
made of that commit with these keys.

## Not Shown

- A real ssh link, and the portal against the live node on optimus.
- A terminal that takes nothing at all: closing waits on it after
  this change as it did before.
- Any key but these: that each is heard under a frame the terminal
  hasn't taken, and drawn once it has, is tested in the crate and
  not timed here.
