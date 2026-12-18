# A Session at Rest, Packed by Its Node: Its Parts

What `../packed.rs` keeps apart from itself for its length:

- `run.rs`: the run a node lays to pack a session it claimed, the
  words of its command, and the watch it keeps until that run has
  left the session's done file, with the wake that wins before it.
- `again.rs`: the claims a run of the node before this one laid,
  as a node started again takes each.
- `rest.rs`: whether a pack carried what no session of its hypha
  holds, as the carry asks before it runs a program for that.
- `run/`: the cases of `run.rs`.
