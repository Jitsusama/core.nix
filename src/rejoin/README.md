# A Join's Parts, a File Each

`../rejoin.rs` holds the command `mycelium rejoin`: the loop that
joins a session, tries again where its link drops and waits where
its session went, the words it runs, the `Joining` it is tested
through, and the tests. Its parts that stand by themselves are
here, a file each, so that file grows no further:

- `listed.rs`: what this machine's node lists of the session a join
  joins: the seat a waiting join follows, where it moved, the watch
  of the node that says so, and the words that reach it now.
- `windows.rs`: the terminals joined to the hold a join is the
  program of, and what such a join keeps while none is joined.

The tests stay in `../rejoin.rs` and reach each part through that
file's names.
