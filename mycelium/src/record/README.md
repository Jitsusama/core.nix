# A Record's Parts, a File Each

`../record.rs` holds what a node's records are made of: a session,
what it wants of its person, what its plan is doing, a message, an
event. Its parts that stand by themselves are here, a file each, so
that file grows no further:

- `landing.rs`: what a session says it landed, a change merged, an
  item of its plan done, an approving review it posted on another's
  change or what else it posted on one, as its record keeps it.
- `want.rs`: what a session waits on its person for, as its presence
  says it: the want, its id and its marks, and what its ask may be
  answered by, each word past the want's own read leniently and held
  to its bound.
- `tests/`: the cases of these parts, a file each.
