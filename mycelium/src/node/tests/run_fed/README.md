# The Fed Runs' Tests, Kept Apart

The tests of `../run_fed.rs` kept apart from it, each a module of
it that shares its helpers:

- `linked.rs`: a fed run placed on another machine. One placed on a
  machine this node dialled is fed across the link and kept by both
  nodes by its count; an asker that hangs up before its input ended
  and a link that drops while the run is fed each stop the command
  there, which reads no end. One placed on a machine that dialled
  this node, whose link here carries no input, is refused in words
  that name which machine dialled which, and that link is handed
  nothing. A piece that waits at the node, the far end of a link it
  dialled having said no word that it takes one, is none of the
  count its record ends with; one that end said it takes is
  counted as it goes on to the link, though no command there reads
  it.
- `waited.rs`: the wait that holds a fed run's asker, with what an
  asker says of how far it came, and the cases of that wait by
  itself, each of an asker that is a task under a paused clock. One
  that stands still fails its wait after a patience, in words that
  say where it stood; one that comes further is waited on past a
  patience; one that comes further and never ends fails it at the
  ceiling on the whole, twenty patiences, in the ceiling's words;
  one that says no more is waited on a patience for its end; and
  what a command says on its errors is counted beside its output.
