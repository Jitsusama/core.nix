# The `reads-entries` Stand-in's Source

A mycelium source that names the flag a node is told its reader of a
session's entries by, laid out as mycelium's own is, since
`node-readers/told.nix` reads the file at its path there:

- `main.rs`: a node's words with `entries_with` and `guards` named as
  mycelium's own names each, and no `recalls_with`.
- `guarded.rs`: what a node guards with no network held by itself, so a
  node told the word is all that guards.
