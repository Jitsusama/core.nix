# The Person's Marks, in Parts

What `../marks.rs`, the node's store of the person's marks, keeps
apart from itself:

- `own.rs`: the marks at the node's own socket. A line said typed is
  taken from the one process the node proves owns its session; a
  steer's mark is answered to the one it proves goes by the address
  the steer was sent to; a steer that crossed a link is marked for
  the end of the node's link with the machine that made it, by the
  surface that end says; and each refusal is said in the words the
  protocol's page says.

The marks at a worker socket are in `../worker/own/marks.rs`. The
store has no cases beside it: what its two bounds let go, that a
name said again takes its mark's place and that a steer's mark is
answered once are held through both sockets, in
`../tests/persons_marks.rs` and the folder beside it, where each is
shown to fail on a node from before the store.
