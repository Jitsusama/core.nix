# The Person's Marks, in Parts

What `../marks.rs`, the node's store of the person's marks, keeps
apart from itself:

- `own.rs`: the marks at the node's own socket. A line said typed is
  taken from the one process the node proves owns its session; a
  steer's mark is answered to the one it proves goes by the address
  the steer was sent to; a steer that crossed a link is marked for
  the end of the node's link with the machine that made it, by the
  surface that end says; a start's mark is answered to a process it
  proves owns the session it asks for; and each refusal is said in
  the words the protocol's page says.
- `started.rs`: a start's mark, as a sprout lays it. The node lays
  it before it asks the start, for an asker it saw was the person's
  own login, by the sum of the first words the start hands its
  session, and takes it back where the start began nothing on this
  machine; and a sprout that says its words were typed where it was
  asked is refused of a link alone and of any asker but that login
  in a session signed in to at the machine itself, or as the
  program proved to ask for the surface the sprout names.

The marks at a worker socket are in `../worker/own/marks.rs`. The
store has no cases beside it: what its two bounds let go, that a
name said again takes its mark's place and that a steer's mark is
answered once are held through both sockets, in
`../tests/persons_marks.rs` and the folder beside it, where each is
shown to fail on a node from before the store.
