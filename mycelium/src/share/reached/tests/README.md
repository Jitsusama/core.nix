# The Wait's Tests, by Area

Tests of `../../reached.rs` past those in its own `tests`, one file
to an area, each a module of that `tests` that shares its helpers:

- `attached.rs`: a wait for a quest to reach a worker that is sent
  its attachments whole, one given them so and one given a session
  on the quest. Those past the size a reader is sent are counted,
  and the wait says how many they were and what they weigh.
- `cut_there.rs`: a wait for a quest to reach a worker that holds a
  file of its record cut to nothing. Cut from the very copy this
  machine holds, the file counts as held and is named, twenty at the
  most with how many there are; cut from a copy this machine changed
  since, or by another worker, it is lacked and the wait ends
  behind.
- `kept_no_longer.rs`: a wait for a quest to reach a worker where
  a quest kept above it says no longer that it is this machine's
  realm's. The link serves the worker no README from that quest
  up, so the wait counts none of them.
