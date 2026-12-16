# A Regrown Session's Tests, Kept Apart

The tests of `../regrown.rs` kept apart from it, as modules of it,
since that file is long.

- `carried.rs`: a regrow of a session another machine keeps. The
  node asked carries it to that machine over the link with it and
  says what that machine's node answers, in its words; one that went
  and came back unanswered says so, and how to see whether the
  session regrew. And such an ask as a node answers one that no
  link's end hands it: refused in one fixed line, where its sessions
  run as its own account and where its asker holds no claim on the
  machine it names.
- `under_way.rs`: a regrow while it is under way. Its session is
  told as its new hold begins, before it is present, in a steer
  that says `regrown` as its act, and once; and a second ask for it
  is refused, beginning nothing, while the first still waits.
