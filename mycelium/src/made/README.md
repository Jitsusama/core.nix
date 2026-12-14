# The Book of Makes, in Parts

What `../made.rs` keeps apart from itself for its length:

- `agent_machines.rs`: the list of the machines made for agents to
  share, by either of its two names: how one list is read, and how
  it is written again under a lock of its own.
- `make.rs`: asking a provider's program to make a machine, and
  the one line it says of what it made.

`tests` holds the cases of `../made.rs` kept in files of their own.
