# A Node's Places

The parts of `../place.rs` kept apart from it:

- `harness.rs`: where the sessions' harness keeps its own things on
  the machine: its mesh's folders, the steer inboxes, its work trees
  with their records, pi's hosts' records and the sessions it parks.
- `records.rs`: what a node records in its own folder for every command
  on its machine to read, the name the machine goes by and the realm it
  belongs to.
- `unplaced.rs`: what a program is told where its login names no
  folder a node could serve in, a node that it serves no socket and
  a command that it looks for none, and the folder a command that
  names its socket then looks in: that socket's own.
