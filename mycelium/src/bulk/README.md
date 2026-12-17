# The Bulk Road

A byte stream of its own between two machines, beside the link and
the share, by which the parts of a carried session's scratch cross at
any size. `../../protocol/the-bulk-road.md` says what crosses and why;
`mod.rs` holds its bounds.

- `lines.rs`: the lines of a stream, a part and its chunks from the
  sender and each answer of the landing end, and how one is read and
  written.
- `landing.rs`: the landing end, the process a pinned key's `bulk`
  ask starts: what it takes, where it lays it, and what it refuses.
- `ground.rs`: what the landing end stands on: its machine's name,
  its scratch, how full its disk is, and folders opened through no
  link.
- `refusals.rs`: the words a stream is refused in, each under 240
  characters whatever names fill it.
- `done.rs`: the parts a done file names, read alike by both ends:
  the landing end from the machine a key proved, the sending end its
  own.
- `sending.rs`: the sending end over one stream: each part its own
  done file names, a chunk at a time from where the landing end says
  the part is staged, and how each fared as that end answered.
- `resumed.rs`: a send carried on over one stream after another:
  when an ended stream is dialled again, how long it waits, and what
  ends the send in words.
- `dialled.rs`: a stream dialled, SSH run with the words a way gives
  for the ask, and what its error output says of a node from before
  the ask.
- `unsent.rs`: the words a part is unsent in where no landing end
  refused it, each under the same bound.
- `tests/`: its cases.
