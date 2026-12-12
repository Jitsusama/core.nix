# The Socket's Words, in Parts

What `../wire.rs` keeps apart from itself for its length:

- `none_joined.rs`: what a start says of the terminals that ever
  joined the session it brings in, and how that word is read.
- `sprout.rs`: new work to start a session on, as a socket is asked
  for it.
- `unattended.rs`: what a start says of who attends the session it
  starts, and how that word is read.
