# A Run's Parts

What `../run.rs` keeps apart from itself for its length:

- `tests.rs`: its tests kept out of that file. A run's line in the
  record and the log, a long word kept by its start, length and
  hash, the words a run goes through, what a run is told and what
  it starts without, its output a piece at a time, its end, and a
  run stopped once its reader lets go, with all it started.
