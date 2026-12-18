# The Moves of the Last Hours, in Parts

What `../moves.rs` keeps apart from itself:

- `legs.rs`: the carries of one session to one machine, by when
  each was asked and ended, which say whose an arrival's file is
  where that session landed there more than once.
- `tests.rs`: its cases, each a carry's line laid beside an arrival's
  file: what is counted as a move, how long it took and by which
  step, how it landed, who began it, and what of another machine's
  claim is said on; with `tests/`, those it keeps apart.
- `told.rs`: the carries another machine's node told this machine's
  of, read as the lines that node would keep of them, and how a move
  said by two lines is counted once.
