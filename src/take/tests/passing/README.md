# The Passing's Tests, Past `../passing.rs`

The tests of a build a room passes on that `../passing.rs` has no room
for, each a module of it that shares its helpers:

- `turns.rs`: a build passed to one room at a time. A room is asked
  only once the one before it answered. A room whose trial of the
  build failed ends the passing and is named, and so does one seen
  to have failed it by its `taken` fact. Rooms whose turn never came
  are said as the five minutes end, and no room is asked after them,
  whatever answer came as they ended. A room whose ask never left
  waits for the machines to move. And a look that can't read asks
  nobody, the next look reading again.
