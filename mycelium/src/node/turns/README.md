# The Turns, Past the Queue Itself

What `../turns.rs` keeps apart from itself, each a module of it:

- `asked.rs`: the node's own asks of its turns, taken out of
  `../mod.rs`: a holder's ask for one, and the look a waiting holder
  makes at them, once a second however many wait.
- `held.rs`: a running turn's end as the hold that asked it ends,
  taken in at each judgement of the machine's sessions from what it
  listed as held, so a session woken and ended reads as coming back
  to nobody.
- `short.rs`: one turn at a time while the machine is short of
  memory, as the node's look to ease its machine last held it, and
  four again once that look reads it clear.
