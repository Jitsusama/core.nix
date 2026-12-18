# Damping

What a message is worth is held to what the receiving peer can
afford, so no sender and no conversation wears it out:

- **Questions:** none of these limits holds back a question
  that would start a turn: on 2026-10-25 one put to an idle
  peer sat unstarted as too deep in its thread while Joel
  watched it wait. A hold or pivot put to the peer passes
  depth too.
- **First answer:** an fyi or finding answering this peer's
  own question by `re` passes depth and repeats until an answer
  gets a turn. A yes five replies down once left an idle peer
  waiting 39 minutes. A pause or stop still holds. A proposal
  answers nothing. A question in reply keeps its own rule above.
- **Depth:** other replies more than 4 deep get no turn under
  this rule. The limit keeps two peers from waking each other
  by answering answers. Later replies to the same question
  still face it, even after a reload.
- **Repeats:** what a sender already said, word for word,
  within the hour, is a glance. The same message handed again,
  as a question let go comes back, is no repeat.
- **News:** once a sender has had 10 of its messages handed
  over in full within the hour, its next fyi is a glance,
  since a note read mid-run costs as much reading as a turn.
  An fyi its sender put to this peer by address is handed
  over in full all the same, up to thirty in the hour, and
  starts no turn: it wakes no peer blocked on its sender.
- **Room:** once an hour has handed a peer 15 messages it had
  not asked for, an fyi that bears on nothing it holds is a
  glance until the hour ends. Every other limit here is on one
  sender, and the 99 messages one cell was handed in an hour of
  15 December came from many, none past its own. What answers
  the peer, is put to it by address among at most five, or bears
  on its work is handed over whatever the hour took; so is a
  finding. More than 6 runs started by others in the hour leave
  no room either. See Load, below.
- **Catch-up:** a peer starting with more than 20 messages to
  take in is handed in full only the newest 20, with whatever
  is addressed to it, answers it or holds; the rest are
  glances, so a session back from a night away does not start
  under a night of other peers' news.
- **Awaited:** an awaited fyi is never glanced for its
  sender's news.

A damped message is never dropped: one that would have started
a turn is noted instead. The model is never told; the screen
says what was held back. The hour survives a reload, read back
from the session's own deliveries, and the room left in it from
the load the peer's presence says.

The mesh also held a peer to 12 turns an hour, and 6 from any
one sender, until 2026-11-03. Once a finding stopped starting
turns, nothing those limits applied to could start one, so
they went.

## Load

No cell is interrupted past what lets it work. Attention weighs
one message and damping one sender; load counts the whole of
what the mesh takes of a cell's hour, where it lands, so the
cell itself knows when that is too much, sheds what does not
bear on it, and says so to whoever would send it more.

### What Is Counted

Each note handed into a cell's context, each run it begins and
each model call of that run is one mark, and an hour's marks
add up to its load (`lib/mesh/load.ts`):

- **heard:** messages handed over in full, each read whole;
- **unasked:** those of them the cell had not asked for: all
  but an answer to what it sent and word from the cell it
  rests blocked on. This is what interrupts;
- **beside:** those of them that bear on nothing the cell
  holds: news or a finding that answers nothing of its own,
  was not put to it alone or among at most five addresses, and
  that neither the classifier nor its words tie to its work or
  the whole machine;
- **shed:** fyis cut to a glance because the hour had no room;
- **runs for others**, and the model calls made in them: a run
  a note of the mesh started. One steered into a run under way
  begins none, so the share of calls for others is a floor.

An hour is over a bar at more than 15 unasked messages or more
than 6 runs started by others. In the logs of the 50 cells on
one cloud machine from 9 to 15 December (2,517 cell-hours), 40
cells never passed 15 unasked in any hour, the other ten passed
it in 888, and 37,603 of the 46,451 messages handed over in
full were unasked. The bars are constants beside those figures.

### Where It Is Said

A cell's presence says its `load`: `now`, the UTC hour under
way and what it took so far; `today`, the hours of that day
that ended, with how many were over a bar and its `peak` hour;
and `last`, the day before, whole. It carries across a reload
and a restart. It is said with the next presence written, and
at once when the hour passes a bar or a new hour puts the cell
back within them. A presence reaches every machine of the
realm, so any cell reads any other's load there.

A session's log says the same, since it keeps each note: a
note's details name the messages handed over, why each was,
and under `beside` the ids of those that bear on nothing the
cell holds; an entry `mesh-shed` names the ids cut to a glance
for want of room.

A count that only moved lays no presence. The hour under way
is said when it tells a reader something it acts on: a cell's
first word of a load, an hour that turned, its room run out or
back, a bar passed or come back within. A run's end says it as
it stands, in the record that end lays anyway. Between those,
`now` is as last told, and a record laid for any other reason,
a step or a footer, carries it unmoved: on 17 December `load`
differed in 15 of 29 writes of one busy session that followed
each other, so every copy of its record read as changed at each.
A day read from presences can so trail a cell gone quiet by what
it heard at rest since its last run. On 16 December a cell
at rest laid its whole record again for each message it heard,
and every session on its machine parsed it again: 87 of 225
records at rest on one machine moved that way in 65 seconds.
The log holds every mark, so a day read from the logs is whole.

### What Is Shed

Once the hour has no room left, an fyi that bears on nothing
the cell holds is a glance, by the Room rule above: one line,
with `mesh_read` holding it whole, so the cell can still know
what it missed. Nothing else is shed, and nothing of
what a cell starting catches up on, which is held to its
newest 20 by its own rule. A cell past a bar
on what was put to it by address, answers it or bears on its
work is not helped by reading less of its own work: it has
outgrown one cell, and its presence says so for whatever
splits it.

News that names only a repository the cell works in bears on
nothing it holds, since every cell working there owns that
name alike. Sent to the repository's group and no other it
waits for no full hour: it is a glance from the first, and is
counted as glanced, never as shed (`attention.md`). Sent to a
group the cell joined as well, or spelled out to a long list of
addresses, it is shed as above.

### What a Sender Is Told

`mesh_send` answers an fyi with where it lands as a line: the
cells it reaches that are past what their hour takes, and, for
one naming more than five addresses, that each takes it as
news to a group, with what each address holds, so the sender
names the few it is for or sends `to: need`, which reaches
only the cell that holds what it is about. An fyi to
repositories' groups and no other is answered with how many
cells it reaches there, each of which reads it as one line
unless its words bear on what that cell holds, and that the few
whose work it changes read it whole when it is put to them by
address; a full cell among them is not said again. An fyi put by
address to a cell past a bar is still read whole, and its
sender is told that the cell has been sent more this hour
than lets it work, since only its senders can spare it that.
No message is sent back for a shed one.

### Reading a Day

`scripts/cell-load.ts` reads a UTC day back from the session
logs on the machine it runs on: per cell and hour, the day's
worst ten cell-hours, and four counts to read each day: the
most messages one cell heard in an hour, the cell-hours over a
bar, the messages handed over that bear on nothing the cell
holds, and the share of all talk the busiest five cells carry.
With `--realm` it reads the same day from every presence this
machine holds instead, so cells on other machines are counted
too, by what each said of its own day.
