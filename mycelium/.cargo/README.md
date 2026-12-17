# Cargo's Own Folder

What cargo reads of itself before it builds anything from the crate's
folder or one under it. A build run from elsewhere, as one that names
the crate by `--manifest-path` from the repository's top, reads none
of it.

- `config.toml`: the words cargo puts in the environment of every
  build: how the command's own allocator is built to keep what a node
  frees.
