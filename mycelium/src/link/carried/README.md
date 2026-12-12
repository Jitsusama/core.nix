# A Carried Link, in Parts

What `../carried.rs` keeps apart from itself for its length:

- `again.rs`: when the link asks its node again, having asked it
  once. How long it waits after a node that wasn't there, and after
  one that refused it.
- `says.rs`: what a link of this build says to its node as it
  connects, each kind of ask it carries among it.
