# The Command's Parts

The files of `../main.rs`, the command, kept apart from it. Each
file of code here is a module of the program alone, named there by
its path, since the crate's own modules sit beside `../main.rs`.

- `sprouting.rs`: what `mycelium sprout` takes.
- `starting.rs`: what `mycelium start` takes, and the start it asks
  the node for.
- `tests/`: the command's cases that stand in files of their own.
