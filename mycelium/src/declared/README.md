# What a Machine Declares, in Parts

What `../declared.rs` keeps apart from itself for its length:

- `keeper.rs`: one kept reading of a file, for a thread that must not
  wait on a disk, and its cases.
- `raw.rs`: one reading of a machine's file in two steps, what its
  disk gave and what that declares.
- `tests/`: cases of its own, each in a file of its own.
