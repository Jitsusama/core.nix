# The Kept Biddings' Cases

What `../kept.rs` keeps apart from itself:

- `tests.rs`: its cases, each on a folder of its own: what is kept
  across a restart, how one bid here is stamped, when one lapses,
  what goes past the most, what a file that can't be read, written
  or flushed under its name leaves standing, that no flush opens a
  folder that can't be read, what a watch is told, and what is
  handed on for the node's links to tell.
- `tests/`: the cases of one a link brought, kept with the machine
  that told it and handed on to none, in a file of their own.
