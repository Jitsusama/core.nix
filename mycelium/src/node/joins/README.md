# Joins, Past the Windows They Run In

What `../joins.rs` keeps apart from itself, a module of it:

- `back.rs`: a window joined back, as the node is asked it at its
  own socket. A window here, on a machine whose link another
  machine dialled, has the node ask that machine over the link; and
  the end of a link this node dialled hands it the ask of a window
  at its far end, which the node joins by a stream of its own: two
  commands, the output of each the other's input, of which it
  carries no byte.
