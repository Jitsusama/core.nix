# A Record's Parts, a File Each

`../record.rs` holds what a node's records are made of: a session,
what it wants of its person, what its plan is doing, a message, an
event. Its parts that stand by themselves are here, a file each, so
that file grows no further:

- `landing.rs`: what a session says it landed, a change merged or
  an item of its plan done, as its record keeps it.
