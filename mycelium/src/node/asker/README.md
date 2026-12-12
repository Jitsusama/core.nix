# The Asker's Parts

What `../asker.rs` keeps apart from itself:

- `one.rs`: what backs a claim that a process is a session's own,
  short of the log it holds open, as the proof by the kernel and the
  proof by a listing both judge it; and the proof of one session's
  claim alone, which reads the names of the files that session's
  process holds open and counts the claims beside it by what backs
  them, reading no file their processes hold. The names a process
  holds, where the kernel tells them, are read here, to the most a
  look reads.
