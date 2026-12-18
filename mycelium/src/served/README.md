# The Files a Node Serves

The files of other programs that a node serves as kinds of its daemon
interface: it reads each whole when a change reaches its folder and
says, to whoever watches the kind, only the records that differ.
`mod.rs`'s opening comment says what a served file is and why the node
never learns its shape.

- `mod.rs`: the kinds a node serves and the task that keeps each one
  read, with what that task still leans on here: one read of a kind's
  records, and the watch of their folder. Each of those two goes to a
  file of its own, and the tests after them.
- `kept.rs`: what a source held when last read, as it is kept between
  reads: each record as the bytes it is sent as, held once for the
  node's builds and every asker, and never as a parsed copy.
- `source.rs`: where a kind's records lie, as the node's configuration
  names it.
- `folder_made.rs`: the wait for a served folder that isn't there to be
  made.
- `done/`: whether what a served record waits on is already done.
