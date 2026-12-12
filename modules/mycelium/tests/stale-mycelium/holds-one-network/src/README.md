# The `holds-one-network` Stand-in's Source

A mycelium source that holds one network by itself, by name, and names
`--guards` in no shape core reads, laid out as mycelium's own is, since
`placement/guards.nix` reads both files at their paths there:

- `main.rs`: a node's words with no line of code naming `guards`, only
  a comment and a longer name that opens the same.
- `guarded.rs`: what a node guards, with `const ALWAYS: &str` naming
  the network `moor` as a line of code.
