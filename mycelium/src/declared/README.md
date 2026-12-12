# What a Machine Declares, in Parts

What `../declared.rs` keeps apart from itself for its length:

- `keeper.rs`: one kept reading of a file, for a thread that must not
  wait on a disk, and its cases.
- `raw.rs`: one reading of a machine's file in two steps, what its
  disk gave and what that declares.
- `standing.rs`: whether a machine is a worker by what it declares,
  as the two questions a judge that may hold no answer asks and the
  one a judge in a node's own process asks.
- `tests/`: cases of its own, each in a file of its own.
