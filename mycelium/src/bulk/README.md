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
- `tests/`: its cases.
