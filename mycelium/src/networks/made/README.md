# What Makes a Mycelium, by Subject

Parts of `../made.rs` that stand out of it, one file to a subject,
each a module of it:

- `begun.rs`: when a session began, read off its id.
- `led.rs`: who leads a network, as each orchestration's team names
  its lead.
- `read.rs`: reading a node. What its socket is asked for the
  mycelium and what is made of its answer, by the node's own socket
  and by the worker socket a room's session is told.
- `session.rs`: a session's record made its cell. What the cell says
  of it, who started it and who asked for it, and each address it
  goes by.
- `titled.rs`: what a network is called: by its team, its quest or
  its repository's own name, and a network of ties' by what most of
  its cells share.
