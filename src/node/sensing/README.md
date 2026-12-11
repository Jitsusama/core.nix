# What the Node's Gathering of Senses Keeps Apart

What `../sensing.rs` keeps apart from itself, each a module of it:

- `rousing.rs`: parked cells woken by what they sense. A cell the
  gathering holds as parked is asked once by the node when a record of
  its own moves, and woken by its park's wake file: 0 to 30 s after the
  move, and at most once in 120 s, naming every unit that moved since.
