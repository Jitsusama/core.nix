# Starting a Hold, Its Parts

The parts of `../start.rs` kept apart from it:

- `ends.rs`: a hold started under an id its caller made, the wait on
  its holder for as long as it holds, and who is told as it ends. A
  start may name who is told its hold's end, once, by the hold's id,
  how its holder ended and how long after it held; a node's log says
  beside that what one of its holds failed early with.
