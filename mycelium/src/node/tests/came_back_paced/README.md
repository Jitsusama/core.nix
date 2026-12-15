# The Paced Carries' Tests, Kept Apart

The tests of `../came_back_paced.rs` kept apart from it, each a
module of it: four hold the count on the roads past a session's
own carry, twelve hold when a return is noted and when its note is
taken back, four ask the count by itself: the order it keeps
them in, what it keeps as a note is taken back and of a carry
dated ahead of the clock, the minute it says a wait ends at, and
what it answers once the clock is set back; and one holds which
machine a refusal names.

- `ahead.rs`: a return is noted ahead of the word its node leaves.
  Once a failure is kept, what the node does of it (`back_failed`)
  reads its record of carries before it says any word, so the case
  keeps the failure by hand and stands a pipe there: as the node
  opens it the third return is counted already. It holds the note's
  place by that read alone, so a `back_failed` that came to read
  the record earlier would fail it with its note still ahead of its
  word.
- `amid.rs`: a return its holder made while the node still said
  its words. Two sessions leave for one carry, and a thread sets
  the first's done file aside as soon as its word stands, while
  the node waits for the hold on the second's. The first's note
  stays, so whether the node said a word is judged by what it
  answered as it said it, and by no read of the handover after.
  A thread too slow for that wait leaves the note standing too,
  so the case fails by no load: such a run holds nothing of the
  rule and says so where its output is shown.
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
- `aside.rs`: a return a session's own holder made inside its
  node's wait, which the node didn't see. The done file goes, as
  where a harness sets it aside as a log opens. Where the node's
  wait ends on the hold that still names the session, the word
  stands and the node reads nothing of the handover; where that
  hold ended too, the node takes the word back and reads the done
  file as gone. In both the note stays and the return is counted.
- `closing.rs`: a session still running here as its node's first
  wait for it ends. Its word is left all the same, and the note
  laid for it stays, so the return that word allows is counted. No
  case has it end after and its holder run it.
- `counted.rs`: what the count keeps of one session's carries,
  asked of it by itself, with no node. A note never laid, wherever
  its time falls among those that were, or of another session, is
  taken back from nothing; one that is not the last is taken back
  alone, a carry noted after telling which went; the one begun
  first of four kept is taken back as any other; a fourth begun
  before the three kept is kept behind them; of two notes of one
  time, one goes; two taken back with none noted between leave
  one fewer counted than stood, the count keeping one time more
  than it counts and no more; and a fifth begun before the four
  kept is itself the one let go, so a second taken back after
  leaves two. A carry dated ahead of the clock is counted with two
  begun within the hour, one begun outside it and noted after
  putting it behind nothing; it is counted until an hour past its
  date and no longer; three begun after it, each more than an hour
  ahead, put it behind the count, and one dated ten weeks ahead is
  counted as they are; and a fourth begun after it lets it go,
  where it stays as two of those are taken back. Each of those
  four cases holds a minute the wait ends at, worked out apart
  from the count.
  Last, every run of at most six notes and take-backs of three
  times, and every run of at most five notes of five times with at
  most two take-backs after, is held to answer as a small model of
  what is kept has it: none where fewer than three are kept, else
  the wait from the third last of them.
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
- `minute.rs`: the minute the count says a wait ends at, at times
  the cases write and not the clock's. A carry begun on a whole
  minute has the wait end an hour on to the minute; one begun a
  nanosecond, twenty seconds or forty past a whole minute has it
  end at the next whole minute after its hour, and one begun a
  nanosecond short of a whole minute, at the whole minute an hour
  on from that one. For each, an agent asking a minute before the
  minute said is told it still, and one asking at it is let.
  Last, an ask is judged by the time it is made at and not by its
  minute: for each of those carries, with the two beside it begun
  late enough to be within the hour throughout, an agent asking a
  nanosecond before its hour is up is held and told the minute,
  and one asking as the hour is up is let.
- `named.rs`: the machine a refusal names. Asked of osprey's node,
  a session's own carry, an agent's order and a program's carry of
  a session three failed carries brought back are each refused by
  osprey's name, held whole; the session's own is told that
  nothing it asks lifts the wait. An agent's look ahead of an order
  of that session is refused by osprey's name too, in an order's
  words, the session said by its id since the node's store keeps
  it as skiff's. The count is laid as the node keeps it and come
  by through no carry.
- `older.rs`: a return noted of a carry that began before ones
  noted already. Asked of the count by itself, with no node: three
  carries begun within the hour still hold an agent's carry once
  one begun two hours ago is noted after them, and until the
  minute they held it to without it. No case has a node's count
  turn on that order: where a node notes an older carry's return
  after a newer one's (`owed.rs`, `stopped.rs`), all are begun
  within the hour.
- `owed.rs`: a return whose start the limits pacing agents
  refused, made at a later look once they have room. The note laid
  ahead of the word is taken back as the start is refused, and the
  look that makes the owed start notes the return: once, so one
  return after it is let past the count and two wait. No case has
  a start the person's stop refused made once the stop is let go,
  nor one the limits pace again at the look.
- `second.rs`: the second session of one failed carry. As its
  word is first seen, the node still waiting on the first, its
  return is counted already. Its two returns before are laid as the
  node keeps them, with no carry made, and the count is read from
  the node's memory, by no carry asked.
- `set_back.rs`: what the count answers once the clock is set
  back, at times the cases write and not the clock's. Asked a
  week after the earliest of a session's three carries began, it
  holds nothing; asked after that half an hour after the earliest
  began, with another session's carry noted between, it holds an
  agent's carry again, until an hour past that earliest. With
  four kept, the earliest over an hour before the rest, that one
  is kept through a week; one of the other three taken back and
  the clock set back to within the hour of it have it counted. A
  clock set back ten weeks leaves a wait a little over that long:
  an agent is held to its end from then, at the minute it is told
  as that first comes round, and at that minute a day before the
  end.
  Last, and of no clock set back, where the hour past the
  earliest counted, or the whole minute at or after it, is past
  the last time a timestamp holds, the count answers as with
  nothing counted, and it holds where both are inside that time.
- `stopped.rs`: a return a node noted and then stopped before it
  left its word of. The record is laid as a node stopped after it
  kept the failure left it, with no word in the handover, and the
  node that looks has counted nothing, as one started again has:
  its look brings the session back and notes the return once. No
  case stops a node.
- `stuck.rs`: a word the node couldn't take back. The session is
  seen where its carry went, and its handover is closed to writes,
  so the word still stands: the note stays and the carry is
  counted. Run as root, which writes whatever a folder's mode
  says, the case returns at once and holds nothing, and says so
  where its output is shown, as a run with `--nocapture` shows it.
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
- `unbrought.rs`: a failed carry the node didn't bring its session
  back from. Where a hold still names the session as the node's
  wait ends, the word is left to the session's holder and the note
  stays: it is the one note of that return, whenever the session
  runs on that word. Where the start the node asks is refused, or
  the session is seen where its carry went so no word is said, the
  note is taken back and the carry is counted for nothing; and a
  note taken back from a session at its count leaves the three
  before it counted as they were. The start refused here is one the
  node asks no more. No case here has the sessions judged too late.
- `unopened.rs`: a failed carry whose every start was answered
  nowhere on its own machine, of a session whose harness never said
  it opens a log on the word of that. The word is left, nothing is
  started, and the carry is counted. No hold names the session by
  then, so a node that asked its start all the same would be
  refused it and take the note back.
- `unsaid.rs`: a word the node took back, or found gone, once its
  wait was over, beside a done file that stands: the word taken
  away as a carry that gathers takes it, the done file marked as
  started from, and the session seen where its carry went, its
  word standing then or gone already. Each carry is counted for
  nothing. No case has another carry hold the done file as the
  wait ends, where the node takes its word back too.
- `unseen.rs`: a session's own carry asked after its own holder
  took it back from a third failed carry and before its node saw it
  run here again. Asked then it waits, as it does once the node has
  seen it. It holds no order and no look: that either is answered
  so in that time is read from the one count they ask, and run by
  no case.
