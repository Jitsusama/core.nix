# What a Node Asks Through a Link, in Parts

What `../starts.rs` keeps apart from itself for its length:

- `chemosense.rs`: the asking of a chemosense of another machine,
  through the link reaching it, and the bounds its answer is held to
  before a session reads any of it.
- `run_asked.rs`: the asking of a run of another machine, through
  the link reaching it.
- `steer_asked.rs`: the asking of a steer of another machine,
  through the link reaching it, whether one left unanswered went
  to that link first, and the asking of the node that told a
  session's stub to pass a steer on to the machine it lives on.
- `settle.rs`: the asking of another machine that it let go the
  trees a carry left there, and whether a carry would land there,
  each through the link reaching it, and how long the answer of
  each is waited on.
- `unsent.rs`: why a machine asked through its link answered
  nothing, and whether the ask went to the link first.
