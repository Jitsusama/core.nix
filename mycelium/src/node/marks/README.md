# The Person's Marks, in Parts

What `../marks.rs`, the node's store of the person's marks, keeps
apart from itself:

- `own.rs`: the marks at the node's own socket. A line said typed is
  taken from the one process the node proves owns its session; a
  steer's mark is answered to the one it proves goes by the address
  the steer was sent to; a steer that crossed a link is marked for
  the end of the node's link with the machine that made it, by the
  surface that end says; a start's mark is answered to a process it
  proves owns the session it asks for, the first such session and
  that one again; and each refusal is said in the words the
  protocol's page says.
- `kept.rs`: the file the node keeps its marks in, so a node that
  starts again answers of each as it would have had it not stopped.
  One file of the node's state folder, for its account alone,
  written whole beside itself and renamed; a mark spent is written
  so before the answer that rests on it, and a write that fails
  answers none and spends nothing; the mark of a steer sent on is
  spent whatever is written, since the steer has crossed. It is
  read once, as the node
  starts, and believed only whole and only where no other account
  could have written it. The times of `written.rs` are in no file.
- `passed.rs`: a pick passed on. The person picks an answer on
  another machine, for a session that machine knows only by a stub
  this node told it, and the end of this node's link with that
  machine hands the pick here. What the node holds to before it
  sends the pick on to the session's machine as the person's own,
  the one line each other pick is refused in, and the words a pick
  for a machine out of reach is answered by. It lays no mark: the
  log says each pick vouched. A clearing of an ask is passed on as
  a pick is and no wider, only for an ask whose open panel takes
  one: the steer sent on bears the surface the node of the machine
  it was made on proved, another node's proof carried by the link
  this node dialled by name, since its session takes a clearing
  only on a mark that bears one, and the log says each clearing
  vouched, turned back or passed nowhere by its own word.
- `started.rs`: a start's mark, as a sprout lays it. The node lays
  it before it asks the start, for an asker it saw was the person's
  own login, by the sum of the first words the start hands its
  session, and takes it back where the start began nothing on this
  machine; and a sprout that says its words were typed where it was
  asked is refused of a link alone and of any asker but that login
  in a session signed in to at the machine itself, or as the
  program proved to ask for the surface the sprout names.
- `written.rs`: when the node last saw the person write to a
  session, by its address and its machine, for an act held to their
  line (`typed_within_s`). It is laid for a typed steer the node
  checked at its own socket and proved the launcher or the portal
  asked, and for no other surface's, once that steer was delivered
  here or told
  by its link; for a line a session's own pi said typed where its
  commands are fenced from it; and for the portal's word that their
  keys went to a cell (`keyed.rs`). It is kept in memory alone, one
  time an address, on the clock that never runs back and the time
  of day, the longer age the line's, and bounded as the marks are.
  One look answers a line's age and the time of day it was seen at,
  which the record of a run it let keeps.
  Beside each time it keeps how many runs the node began for that
  line of each act whose row counts them (`most_a_line`), gone
  with the line, and kept where the portal's word follows that
  line soon enough to be more of it. Its cases are in `../tests/acted/typed_within.rs`
  and `../tests/acted/most_a_line.rs`, and those of its two clocks
  and its bound in the file itself, with what ages a node's lines
  for a case elsewhere as a sleep would.
- `keyed.rs`: the portal's word that the person's keys went to a
  cell, at the node's own socket. It is taken from the one program
  the machine declares as `proves_keys`, run by the person's own
  login and still the process that connected, never on a machine no
  person works on, and kept by the address and the machine the node
  lists the cell under. Its asker is proved the portal by the one
  proof its word of the surface is taken by too
  (`../asker/surface/portal.rs`), on Linux and on a Mac, and each
  cause that fails is refused in this word's own sentence. The
  proof holds against habit and mistake alone. Its cases are in
  `../tests/acted/keyed.rs` and the folder beside it.

The marks at a worker socket are in `../worker/own/marks.rs`. The
store has no cases beside it: what its two bounds let go, that a
name said again takes its mark's place, that a steer's mark is
answered once, that a start's is answered to one session alone and
that a node begun again over the same state answers of each are
held through both sockets, in `../tests/persons_marks.rs` and the
folder beside it, where each is shown to fail on a node from before
what it holds.
