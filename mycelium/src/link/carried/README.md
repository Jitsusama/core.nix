# A Carried Link, in Parts

What `../carried.rs` keeps apart from itself for its length:

- `again.rs`: when the link asks its node again, having asked it
  once. How long it waits after a node that wasn't there or hung
  up, and after one that refused it, and that it asks no more once
  its end let its machine's claim go.

- `readers.rs`: a link's reading, for its node, of what each lend,
  each run and each ask for a session's entries answers.
- `says.rs`: what a link of this build says to its node as it
  connects, each kind of ask it carries among it.
