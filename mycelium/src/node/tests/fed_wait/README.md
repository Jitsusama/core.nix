# The Fed Wait's Tests, Kept Apart

The tests of `../fed_wait.rs` kept apart from it, each a module of
it that shares its helpers. More cases of this wait are in
`../../mod.rs` still:

- `starts.rs`: the wait itself. A start a machine was started again
  for waits for it to be fed and goes on once it is; one that
  tolerates what the machine lacks, or that something else refuses
  too, waits for no feeding.
- `unfed.rs`: what the wait goes on through and what ends it, how
  long a machine left unfed is kept so, what has one waited for
  again, and that one watch stands for a machine however many
  starts waited.
- `anew.rs`: a machine kept as unfed anew and what watches it, a
  machine left unfed that links lacking other names, and the asking
  for a machine stopped as a start waited, stopped after it linked,
  or up before a start would ask.
