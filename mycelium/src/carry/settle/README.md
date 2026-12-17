# A Carry's Settling, in Parts

What `../settle.rs` keeps apart from itself, since that file is long
and takes no line more:

- `seen.rs`: what the node keeps, at its own look, of where it saw a
  carried session, waiting on the lines' lock only a little, since a
  look is made on the node's loop: a carry kept for good once its
  session is seen back.
- `tests/`: the cases of `../settle.rs`, as modules of its tests.
