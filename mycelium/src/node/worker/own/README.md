# A Session's Own Hold, in Parts

What `../own.rs` keeps apart from itself:

- `started.rs`: who started the hold a session runs in, as the
  node's book of starts keeps it, and the answer a session that
  asks is given. Finding the hold a process runs in stays in
  `../own.rs`.
