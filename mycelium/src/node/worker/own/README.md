# A Session's Own Hold, in Parts

What `../own.rs` keeps apart from itself:

- `arriving.rs`: a carried session's arrival that presents while
  the machine it left is still heard to say it: that word is let
  go, where the hold its process runs in and the node's book of
  starts say that machine relayed the arrival.
- `started.rs`: who started the hold a session runs in, as the
  node's book of starts keeps it, and the answer a session that
  asks is given. Finding the hold a process runs in stays in
  `../own.rs`.
- `steers.rs`: which steers wake a session parked in a hold, told
  to that hold's holder as the node marks the hold parked: the
  inbox of each address its presence is judged by and the steers
  its harness names, in the file a program writes for itself
  where it may write beside its hold.
