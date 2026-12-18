# The Book of Makes, in Parts

What `../made.rs` keeps apart from itself for its length:

- `agent_machines.rs`: the list of the machines made for agents to
  share, by either of its two names: how one list is read, and how
  it is written again under a lock of its own.
- `make.rs`: asking a provider's program to make a machine, and
  the one line it says of what it made.
- `released.rs`: a make's release as the book keeps it: the line
  it writes, the name it takes off the lists of agents' machines,
  the reading of what was last released at a place, and that of
  each name's newest make, released or not; and the line of a
  machine made beside the book and released, by which the book
  lets go for good a machine it kept no make of.
- `stop.rs`: asking a provider's program to stop a machine it
  made, which keeps its disks, and to start again one it stopped.

`tests` holds the cases of `../made.rs` kept in files of their own.
