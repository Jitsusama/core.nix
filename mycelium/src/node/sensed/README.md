# The Tray: What Each Cell Is Told of What It Senses

`mod.rs` holds the tray itself: what each change was last said to hold,
each sense's record, the one count records are numbered by, and who may
read a cell's records. Each module beside it keeps one part apart:

- `found.rs`: a receptor's saying taken in. Each line of a unit some
  sense or room is of is kept, and every sense that takes a move is
  told.
- `record.rs`: one sense's record, taken or refused, and what its cell
  was last told of each unit beneath it.
- `answer.rs`: what a reader is answered of a cell's records, and how
  many of its own it was kept from.
- `wait.rs`: an ask held open until a record of the cell's own moves.
- `asked.rs`: a place that is no cell sensing the cells and machines
  the node lists, told how they stand and then each move, while it
  stays.
- `kept_said.rs`: what the node reads of itself said to its tray, a
  line for each cell and machine it lists, as either moves and each
  minute, reading only what moved: no machine at a session's move,
  and the one machine a move names.
- `machine_said.rs`: what a machine's line says beside its reach and
  its sessions, from the record the node keeps of it: the commits
  its system and its harness were built from, how its holds follow
  the harness laid, its last update, its node's build and start,
  and each disk's hundredths in use, by
  fives that move only a whole step from the one last said, which
  a node that starts again reads from the line that rested.
- `moved.rs`: what moved of a cell's records after a count, read by the
  node to wake a parked cell, and the count a park newly held is
  woken after: below the oldest move its cell was never shown.
- `source.rs`: how each source is read, the node's own `changes` or
  one the machine's table of senses says.
- `retaken.rs`: the person's table of open units taken again, in place
  of the one read before, as its file is rewritten.
- `rest.rs`: the one file what changes hold rests in.
- `resting.rs`: when that file is written, at most once a minute,
  once an hour where it was only said the same again, and as the
  node stops.
- `moves.rs`: what moved since that file was written whole, appended
  beside it and laid over it as a node starts again.
- `again.rs`: what rested of a node before, until its sense is said
  again or has waited long enough.
- `aside.rs`: records set aside while no cell holds their sense.
- `rekeyed.rs`: records found under a key no sense stands at now.
- `rolled.rs`: what a session that went left, kept a minute for the
  session whose log rolled over from it.
- `senseable.rs`: what may be sensed here, answered to whoever
  asks, with the rows of the table open to the fence it is judged by.
- `unmet.rs`: what the sessions here want and are refused, read from
  the refused records and each session's presence as that is asked.
- `machines.rs`: what a room is told of the units its own cells sense.
- `staying.rs`: a unit its source says stays here, as a worker
  machine asks of it: open by its fence, each line of it judged.
- `fenced.rs`: how far what a unit holds is told where the machine
  that made this one read it: to cells held no stricter than the
  fence its line was asked for, a stricter cell's sense awaiting the
  unit until a line its cell may be told says it.
- `lanes.rs`: the tray on a room, where a reader running as the lanes'
  account says what it found, and every record is marked as their word;
  and a lane's read of its cell's records, judged at the fence the node
  says it started the lane's hold in.
- `tied.rs`: the ties a find makes, from a receptor to each cell it
  feeds, and in `tied/kept.rs` how many feedings each receptor
  counted in the day, kept through a start.
- `shut.rs`: the file each unit the machine that made this one shut
  to a cell here rests in through a start, `sensed/shut.json` beside
  the receptors' folder, mode 0600: who shut it, at which fence and
  to how strict a cell. Written as it moves, with no wait on the disk.
- `here.rs`: which units held a reading made on this machine said,
  and when, apart from what the machine that made this one told, and
  which a lane alone last moved that a parked cell senses, which only
  that machine's word of the same may wake the cell for.

- `unsensed.rs`: a unit nothing sensed, as narrowly as what comes
  to sense it, since a receptor last said it, told to no new asker
  until a receptor says it again, and then only to those that
  waited on it; a unit the machine that made this one newly shuts
  to cells here is held so too.
- `whole.rs`: a unit that holds a name lies beneath no unit but
  itself, for each road that weighs what is held against a sense
  or a worker machine's ask above it.

Its tests are `tests.rs`, and the cases in `tests/`.
