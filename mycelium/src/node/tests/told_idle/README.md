# The Cases of What a Node Told of Idle Lanes, Past the First

Cases of `../told_idle.rs` that stand out of it, each a module of it
that shares its helpers:

- `minute.rs`: the minute's work tells of idle lanes, and a running
  node's loop runs that work a minute after its first, though the
  node hears of a lane meanwhile. A node asks for the telling nowhere
  else, so a minute's work that leaves it out fails here, as does a
  loop that runs it well before or after that minute, or begins its
  minute over at what it hears.
