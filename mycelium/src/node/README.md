# The Node

`mod.rs` holds the node: the one thread that keeps its store linked
with other machines' stores, holds the sessions and messages in
memory, and serves the socket every client reads. Each other file
here holds one thing the node keeps or answers, taken out of `mod.rs`
so that it is read and tested by itself, and its opening comment says
what.

Many entries because the node does many things and each has a file of
its own: a file a concern reads better than fewer, longer ones, and
`mod.rs` is long enough as it is. A concern that grows several files
gets a folder, as `starts`, `worker` and `tie` have, and the tests
that reach the node through its socket are in `tests`.
