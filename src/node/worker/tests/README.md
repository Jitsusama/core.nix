# The Worker Socket's Tests, by Area

The worker socket's tests past those in `../tests.rs`, one file to an
area, each a module of `tests.rs` that shares its helpers:

- `lend.rs`: a builder a worker's session borrows of the machine that
  made it. The node relays exactly the start that machine's gate admits,
  over the link it dialled, answers as it started it, and refuses a lend
  for another quest, one asked wrongly, or one where it borrows from no
  machine.
