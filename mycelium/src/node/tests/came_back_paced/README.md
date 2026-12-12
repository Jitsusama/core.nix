# The Paced Carries' Tests, Kept Apart

The tests of `../came_back_paced.rs` kept apart from it, each a
module of it: four hold the count on the roads past a session's
own carry, and one holds what a session's own carry is answered
before a return is noted.

- `among.rs`: which session a look of several at their count names,
  and in whose words. With the asker's own session among them, the
  look is refused in its own carry's words where its own wait ends
  last, and in an order's where another's does; and of two whose
  waits end at one minute, the one whose id sorts last is named,
  though its carry began first. Each is asked in both orders.
- `asked.rs`: an agent's order of a session at its count, and the
  carry a program on a room's maker asks of a seat at its count. Two
  sessions of one quest at their count are each refused an order by
  their own name and minute, in an order's words, told nothing and
  kept in no carry, and a third below its count is let past it; a
  seat at its count is refused a program's carry in a program's
  words, told nothing and kept in no carry. The count is laid as the
  node keeps it, with no carry made, so no case here waits on a
  session's return, or holds that the roads back note one: those are
  the cases of the file above.
- `looked.rs`: the look a command asks before it tells any session,
  asked the count of every session an ordered carry would bring. An
  agent's look of three, two at their count, is refused in an
  order's words for the one whose wait ends last, whichever stands
  first among those asked; a session's own look is refused in its
  own carry's words; and a look nobody ordered, the person's look of
  a carry said ordered, and an agent's of sessions below their count
  are each answered word for word as with nothing counted, once
  that answer is held to take every start on tern. No case
  here runs the command: that a refused look tells no session is
  held by `src/carry/mod.rs`'s own cases.
- `told.rs`: the look a command says `told`, as it says the one
  it asks again of sessions it already told. Said `told`, a look of
  three with one at its count is answered word for word as with
  nothing counted, and a look of a carry to a machine the realm
  doesn't hold is refused for where it goes; not said so, each
  waits. Five looks the node refuses before it asks the count are
  refused in the same words with the word and without. A look not
  said `told` of a session the node itself told, by an order asked
  below its count, waits once a return brings it to its count: a
  look reads no record of whom its node told. No case here runs
  the command: that its look again says `told`, and its look
  before does not, is held by `src/carry/tests/told.rs`.
- `unnoted.rs`: a session's own carry asked after its own holder
  took it back from a third failed carry and before its node saw it
  run here again, which is when the node notes the return. Asked
  then it is let past the count, and asked once the node has noted
  the return it waits. It holds no order and no look: that either
  is answered so in that time is read from the one count they ask,
  and run by no case.
