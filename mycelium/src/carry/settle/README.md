# A Carry's Settling, in Parts

What `../settle.rs` keeps apart from itself, since that file is long
and takes no line more:

- `asks.rs`: `pi-carry` asked to settle a carry, run to its end
  with what it says beside sent to the node's log, and how it ended;
  and what the day's settling makes of each way it can end.
- `seen.rs`: what the node keeps, at its own look, of where it saw a
  carried session, waiting on the lines' lock only a little, since a
  look is made on the node's loop: a carry kept for good once its
  session is seen back, and a carry kept as arrived by the first look
  that finds it so with no line of it, which a node started afresh
  reads, so it settles a carry whose session was carried on since.
- `tests/`: the cases of `../settle.rs`, as modules of its tests.
