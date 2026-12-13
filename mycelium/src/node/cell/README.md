# A Cell's Cases

What `../cell.rs` keeps apart from itself:

- `tests.rs`: the cases of a cell's `footer`, the status line a
  session's presence says in parts for a viewer to draw. Each goes
  through `records`, the road a watch on the `cell` kind reads: the
  footer is said whole where it holds its shape, each side of every
  bound (twelve parts a side, eighty characters a part, a rank from 0
  to 255, text a terminal draws as plain text, a tone of `warning` or
  `alert` or none, no other key), one past a bound costs its cell
  nothing else, and the networks are read again when it moves. Its
  last case is of a cell's `mission`: said whole as its session's
  record says it, by no cell whose record says one in another shape,
  and the networks read again when it moves.
