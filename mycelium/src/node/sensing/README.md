# What the Node's Gathering of Senses Keeps Apart

What `../sensing.rs` keeps apart from itself, each a module of it:

- `moved.rs`: the lines saying what moved of a cell's senses from one
  gathering to the next. A sense taken that a look then leaves out
  waits and is said by the look's line alone, and taken again is said
  in one line of its cell's.
- `parked.rs`: parked cells held as they were while they ran. One whose
  park stands keeps its senses at the fence it was last judged at, and
  is what `rousing.rs` wakes.
- `rousing.rs`: parked cells woken by what they sense. A cell the
  gathering holds as parked is asked once by the node when a record of
  its own moves, and woken by its park's wake file: 0 to 30 s after the
  move, and at most once in 120 s, naming every unit that moved since.
- `tests/`: cases of `../sensing.rs`'s tests kept apart from it, each a
  module of them that reads their helpers.
