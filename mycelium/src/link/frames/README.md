# The Frames a Link Says

The lines one end of a link says to the other: their kinds, reading
and writing them, the order waiting ones are heard in, which cross
to the machine that keeps copies, and what is counted of them.

- `copies.rs`: what crosses a link with the machine that keeps
  copies of the quests this machine shares. Which name and key let
  that machine in, what of its record is let go, which kinds of
  frame cross by the side and the way, and the words it and those
  that ask it are answered in.
- `kinds.rs`: every kind of frame one end sends the other, with what
  it carries. The words a frame carries that have a file of their
  own, such as a hello or a start, stay where they are. Whether a
  presence says its body alone is read in `kinds/alone.rs`, and
  its tests are in `kinds/`, as that folder's note says.
- `queued.rs`: the other end's frames taken off the link and yet to
  be heard. How many are looked through and heard ahead, what became
  of those held past their turn, and the taking of the next. A queue
  heard out lets go of the space a burst took.
- `read_and_sent.rs`: the reading of the other end's lines and the
  writing of this end's. The task that reads frames off a link until
  it ends, and the sending of one, which ends a link that takes none
  of it. The pace a share's files are written at is in
  `share_pace.rs` in the folder above.
- `tally.rs`: what a link sends, counted by the kind of frame. How
  many of each and how many bytes, whose shares and of which quest,
  and the bytes it took off the link as one number, counted where
  they are read, kept each minute and as the link ends. Its tests are in
  `tally/`, as that folder's note says.
- `turns.rs`: which frame waits its turn and which is heard ahead.
  What an asker waits for, what a share or facts are, what goes
  ahead of them or of a run kept behind them, and what asks
  something of the end that hears it.
- `unread.rs`: the frames this end can't read but the link carries
  on past. What such a line is, the kinds an enum reads, the two
  known kinds let go where their body can't be read, and what a
  link says of those it skips, each kind once.
- `with_copies.rs`: the frames an end lets cross its link with the
  machine that keeps copies. Which end of such a link this is, what
  that machine said that is let go, and why it is asked nothing.
  The rule itself, what crosses by kind, is in `copies.rs`.

Two files have tests beside them. Those of `tally.rs`, in `tally/`,
are of its counting alone: what a running link counts as sent on
between workers and what it holds back is proved by cases in the
folder above. Those of `kinds.rs`, in `kinds/`, read and write
`stuck`, `Away` and `Back`, and say how `tally.rs`, `turns.rs` and
`copies.rs` name, order and cross the two frames; what a running
end does with one it hears is proved in the folder above.
`queued.rs` holds cases of its own, in the file. The other
cases of these files are in the folder above, in the `tests`
module of `mod.rs` and in `tests/` beside it, until they move in.
And the repository's `tests/sources/links.rs` opens `copies.rs` and
`kinds.rs` by their paths, and holds the rule's opening line and
each kind that crosses letter for letter, so a move, or a new kind
that crosses, changes that case with it.
