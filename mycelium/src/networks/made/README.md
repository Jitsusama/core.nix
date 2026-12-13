# What Makes a Mycelium, by Subject

Parts of `../made.rs` that stand out of it, one file to a subject,
each a module of it:

- `begun.rs`: when a session began, read off its id.
- `read.rs`: reading a node. What its socket is asked for the
  mycelium and what is made of its answer, by the node's own socket
  and by the worker socket a room's session is told.
