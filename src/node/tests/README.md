# The Node's Tests, by Area

The node's tests past those in `../mod.rs`, one file to an area, each a
module of its `tests` that shares its helpers:

- `carried.rs`: what a node hands the link another machine dialled,
  by what that link said it carries as it connected.
- `from_demand.rs`: machines made from demand. A room is kept while
  cells run there and let go once it stands empty a while, makes are held
  to a budget, starts pack onto a room before any make, and a machine's
  world marks come from its maker, never from the machine.
- `nowhere.rs`: a line that reached nobody. Its sender is told a minute
  after the node kept it, and which it is; one that reached a session
  here or a far end, a group's and the node's own are never told; a
  sender is told once a minute, of every line; and a line passed over
  at a bound is said in the log.
