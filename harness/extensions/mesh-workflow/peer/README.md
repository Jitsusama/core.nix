# Peer

One session as a peer on the mesh, split by what each part answers
for. The extension's `index.ts` makes the peer's state once as it
loads, then hands it to each part in turn; a part reads and changes
that state and calls only the parts made before it, so none imports
another in a circle.

Many entries because each file is one thing the peer answers for that
changes for its own reason (its runs, its looks, its waits, its start),
and `index.ts` hands the one state to each by name; folders would only
add a level every import then names.

- `mesh.ts`: the paths and settings a peer runs with, its shared
  state (`MeshState`), and the shapes its parts pass along.
- `state.ts`: the state as the extension loads, before any session
  starts: transport, presences, leases, and the helpers that pause,
  move and talk for it.
- `worker-linked.ts`: the peer's link to its node's worker socket, on
  a machine that keeps no mesh of its own, and how what the node
  refuses or says of it is shown.
- `waits.ts`: the clocks over the holds a peer waits on and what it
  raised for the person.
- `own-checks.ts`: the checks nothing else judges, run by the
  session that wrote them as it starts and as each run ends.
- `handing.ts`: handing messages to the model, in full or as a
  glance, with a turn or without.
- `own-window.ts`: whether the session is its person's own window
  right now, where an agent's ask starts no turn.
- `steerer.ts`: the person's words and acts from outside the window,
  through the steer inboxes.
- `steer-handed.ts`: a steer's words handed to pi as a user's
  message, one beginning its run at a time, so none is refused as a
  run begins, and a steer given back to its inbox where pi takes no
  more.
- `answer-back.ts`: what the person's answer from away goes back to
  its inbox as where its words were never handed on: a talk of
  theirs, their words to an ask said written to that ask.
- `first-look.ts`: when a start first looks at its steer inboxes:
  once every extension has started, what was left is read and no
  first prompt of pi's is on its way, and on no clock.
- `no-turn.ts`: a steer's words that ask no turn, handed over with
  none, kept for the start after a process that ended holding them,
  and each said heard once a model call has read it.
- `room-wake.ts`: a cloud machine's pointer at a mesh message sent
  to the session, passed by once that message is read and handed
  with no turn into a run under way, so pi queues none of it.
- `fill-prompt.ts`: a steer's fill, the person's words put in the
  prompt unsent.
- `steer-counts.ts`: what the session's log counts of an answer
  from outside: the ask their words went on to, and an answer that
  named none.
- `to-do-cleared.ts`: what the session is told in words of an
  answer to a to-do that settled nothing: their clear on one, which
  is no done, and their done on one nothing here holds.
- `steer-unshown.ts`: what the session reads over their words that
  named no ask, where its question has said more than one, and over
  their words written to an ask that gave way.
- `steer-kept-told.ts`: what the session is told where an ask of
  its own took an answer kept before it could be handed on, and no
  line of the person's came with it, unless the take's own line said
  it.
- `again.ts`: an ask from outside that the session begin again,
  handed to whoever weighs it, and its answer sent to the asker.
- `hearing.ts`: who is still there, taking each message once, judging
  the attention it gets, and chasing what went unanswered.
- `bearing-heard.ts`: keeping a bearing a message lays in a group
  the peer hears, listing the peers only once a laying asks whether
  another's keeper stands.
- `elsewhere.ts`: what a landing is to the other peers here: a
  file its name gives to nobody here, passed by unread, and the
  parked peer a message carried in wakes.
- `vouched.ts`: what the machine's node vouches for of the messages
  heard, settled before any is routed: a receptor's signal, the
  node's own question, and a line that a session elsewhere holds
  this one's address.
- `heavy.ts`: leasing the files, checkouts and heavy work a session's
  tool calls change and run.
- `start.ts`: a session starting as a peer: what every start
  resets, then each piece of a start in its order.
- `start-presence.ts`: the presence a session starts with.
- `start-kept.ts`: what a start picks up again of what the
  session noted and kept before it.
- `start-hearing.ts`: a start hearing afresh, its watch on the
  transport and the hub its tells go to.
- `start-looks.ts`: the clock a start sets over the person's
  looks.
- `start-catch-up.ts`: a start's catch-up, behind the steer
  inbox's first look.
- `runs.ts`: the session through its runs, and letting go as it
  shuts down.
- `stuck.ts`: the session's own stuck word, weighed from its runs,
  its guards' refusals, its questions, its jobs and the calls held
  for its person, and said in its presence.
- `bus.ts`: what other extensions say over pi's bus that the peer
  keeps, and what will wake it. A sealer asking that what is parked
  on a hypha it sealed be woken to end is answered there by
  `lib/mesh/wake-sealed.ts`: each session whose presence says it is
  parked on one, on this machine or on another whose whole presence
  is held here, is sent the ask an ending session is sent, as a
  question at the address only it has: the one word a sealer on any
  machine may say that every node wakes a parked session for. One
  the sealer woke by its wake file is left to that, and one of this
  machine's with no marker of this boot is a park that ended with
  its boot.
- `sensing.ts`: the session's sense watcher, announced on pi's bus
  for the watches other extensions run, and ended with its load.
- `commands.ts`: how the peer draws on screen, and its `/host` and
  `/mesh` commands.
- `local.ts`: what the mesh tools see of the peer.
- `need-cell.ts`: the spend bound of a session a need started,
  held at its own tool calls and the start of its runs.
- `overlap/`: what a session is told of work it shares or clashes
  on with another cell, apart since each changes with what counts
  as an overlap and never with how a peer hears or sends; only
  `index.ts` imports them, so the folder adds a level to no other
  part. `overlap/overlaps.ts` is what a session is told, at each prompt,
  of the other live sessions on its hypha, and the line its
  hypha's record keeps of the telling. `overlap/heads.ts` is what
  a session is told of the cells whose pushed heads git can't join
  with its own, asked beside its runs. `overlap/neighbours.ts` is
  what a new hypha's session is told, once, of the live cells whose
  titles read closest to its own.
- `looks.ts`: asking hosts about the person's looks, and resolving
  those whose change or hypha ended.
- `looks-again.ts`: the looks a rollover's handing on left
  behind, tried again at each tick of the looks clock, and what
  the session is told of them.
- `looks-unread.ts`: how the looks clock says, once a day, that a
  carry's records couldn't be read, and where they lie.
- `carry-tells.ts`: how what a carry says reaches the session, as
  a note in its own conversation before that is carried.
- `refusal-kept.ts`: how a session keeps an ordered carry it
  refused, in its log at once and, idle, in its conversation. One
  refused for a background command starts the idle session's turn,
  once for the job in an hour, saying how a wait is said so a
  carry takes it: only the session knows whether the command just
  waits.
- `refusal-written.ts`: where a session's refusal of an ordered
  carry is written for its node to read, in its hypha's handover
  for this machine.
- `order-stands.ts`: how an ordered carry that says how long it
  stands is kept through its refusal, looked at again at each tick
  of the looks' clock, and let go at its time or once withdrawn.
- `order-bars.ts`: what an order that stands asks of the session's
  background commands: a new one that would hold it is not begun,
  and the order is looked at as the last one ends.
- `carry-stops.ts`: which background jobs a carry's close stops for
  good, an ordered one's or the person's own, the end it leaves of
  each, and which are named as stopped. The command that asked the
  session's own carry is stopped with the waits and its end left in
  words of its own; no note names it as a wait to start again.
- `own-landed.ts`: asking hosts how the changes a hypha's own
  sessions proposed stand, a session a hypha at a time and at once
  when one of them lands, for the count on the hypha's strip. One
  ask a hypha runs at a time in a session, with one more owed for a
  landing heard meanwhile, and a host that gives no answer has why
  kept beside the change. The same read is where a merge made by
  any road is heard: at each tick of the looks clock, a change found
  on trunk ten minutes or more that nobody said landed is said
  landed by the session that found it, once. It is said with the
  line a session that ended kept of queueing it, with the line a
  keeper's loop copied into the merge commit from its writer
  (`lib/internal/session/handed-landing.ts`), or else as
  `untold`, with what undoes it and no word of what changes for the
  person, and the session is told with its next turn so its reply
  can say what the merger didn't. Nothing is said of a merge a
  landing here already tells of, of one a session here heard said
  landed (`landing-heard.ts`), of one whose merge commit
  `review_offer merge` made, or of one more than a day old
  (`lib/mesh/looks/untold.ts`).
  As an ask ends the hypha's changes are shared with its other
  machines (`lib/mesh/looks/changes-shared.ts`): this machine's
  written beside the hypha's record as
  `attachments/changes-from-<machine>.json`, theirs read from it
  into a record apart from this machine's own, every five minutes a
  hypha, at once when a change is proposed or lands, and once a UTC
  day for every hypha the machine keeps changes for. What another
  machine said is asked of and counted with this machine's own, and
  its landing is never said from here.
- `left-quests.ts`: the same read and the same judging for a hypha
  no session is left on, which would otherwise be read by nobody.
  One session takes the machine's turn each ten minutes from its
  looks clock, once it has read who is there, asks the hosts of at
  most five such hyphae with a change due, the one asked longest
  ago first, and judges what each has on trunk. On a machine that
  keeps no record of any hypha's changes no turn is due and nothing
  more is read. It takes only a
  hypha no session that still runs is on, on any machine, a parked
  one counting as none, and only while a change the hypha put up
  in the last thirty days is neither merged onto trunk nor closed.
  A landing nobody said is kept straight into the machine's
  history under no session's name, marked `noSession`, before its
  judgement is, with the line a session that ended or parked kept
  of it or else one saying no session was left and how it is
  undone. Nothing is said on the asking session's bus or in its
  conversation, and nothing is told to the repository's network. A
  merge found past its day is kept as judged old by this read, so
  those can be counted, and said nowhere. A session whose turn
  reached no host leaves the next ones to the others. Still wrong:
  a session two links away is heard with no word of its hypha, so
  a hypha whose only session is there reads as left; and a squash
  or a rebase a tool made and said on another machine is kept here
  once more, as merged with no session left
  (`lib/mesh/looks/left-quests.ts`).
- `delivery-closes.ts`: the same turn concludes a hypha nobody is
  on once what it merged is on the person's machines, so no
  session stays to conclude it by hand and none is left open for
  good. It asks the node once what each machine is built from and
  holds a hypha against those builds once, by the functions the
  seal reads with. A hypha is concluded only where no session is
  heard on it on any machine, a parked one counting as on it;
  this machine keeps its record of what it proposed, with a
  landing and no change still to settle; a cell asked for it, or
  the person did and a conclude of it was held by the merge
  alone; nothing else is open on it and its record is whole; and
  every landing is on every machine whose build holds its
  repository, none of them undone on trunk. Its Journey says
  which build delivered which change. One with something else
  open, or with a landing undone, is left as it is, and the cell
  that asked for it is told once, from the machine; the person
  is told nothing. So is a hypha a cell asked for that they
  wrote in, which is theirs to close: the logs of the sessions
  its record names are read as a seal reads them
  (`lib/internal/quest/sessions/wrote-in-another.ts`), and a
  line of theirs in one, or one this machine can't read, leaves
  it open. A node or a host that gives no answer
  concludes nothing, and a hypha is tried three times against
  the same builds before it waits for others. All of it is read
  afresh just before the conclude, since the asks take a while.
  No scratch folder is removed, and `reopen` takes the conclude
  back, after which delivery never concludes that hypha again;
  it is journalled as no session's, so no session's `undo`
  takes it. A row an ended session held for the person's word
  over that hypha's conclude or retire is taken out of its kept
  rows, so no start raises one over a closed hypha. A hypha whose
  held conclude the person answered "Keep It Open" is passed
  over, whatever its session asked since: only a word of theirs
  is newer than theirs. One for whose conclude a row was raised
  is concluded only while that row stands unanswered. Still wrong: a machine of theirs that says no build
  is not held against; a machine that is ended before
  the update lands takes the record with it, so its hyphae stay
  open; a revert that names no commit is not read; and a revert
  of a revert still reads as undone
  (`lib/mesh/looks/delivered.ts`).
- `landing-heard.ts`: hearing that a change of the session's hypha
  landed, said on any machine. Every landing a tool says is told to
  its repository's network (`../landing-notes.ts`), and a session
  that hears that note for a change its hypha's record keeps writes
  the change as said, so a merge made on another machine, a squash
  or a rebase among them, is not told to the person as one that
  told them nothing. It is heard as each message is taken, live and
  at a start's catch-up, whether or not the note reaches the
  session, and it writes the change's judgement alone, so a note
  forged in a landing's form hides that one line from the person
  and says nothing landed. A note heard
  after the net already said the merge untold mends nothing, and a
  session that starts later than its catch-up reaches hears none.

## What Bounds the Read of a Hypha's Changes

Every clock and bound the read of what hyphae proposed runs on, and
the name that holds each in code.

| What | Bound | Name | In |
|---|---|---|---|
| The machine's turn at the hyphae no session is left on | one in ten minutes, taken by one session | `LEFT_TURN_MS` | `lib/mesh/looks/left-quests.ts` |
| A session whose turn reached no host leaving the turn to the others | twenty minutes | `SITS_OUT_MS` | `left-quests.ts` |
| Hyphae whose hosts one such turn asks | five with a change due, the one asked longest ago first | `LEFT_QUESTS_A_TURN` | `lib/mesh/looks/left-quests.ts` |
| Hyphae one such turn holds against the machines' builds | five, each once for the same builds | `MOST_HELD_A_TURN` | `delivery-closes.ts` |
| Times a hypha is tried against the same builds with no answer | three | `MOST_TRIES_A_BUILD` | `lib/mesh/looks/delivered.ts` |
| How long a hypha with no session is asked about | while a change it put up in the last thirty days is neither merged onto trunk nor closed | `LEFT_ASKED_FOR_MS` | `lib/mesh/looks/left-quests.ts` |
| Pull requests one ask of GitHub names | fifty, in one query | `MOST_PULLS_ASKED` | `lib/mesh/looks/own-landed.ts` |
| Changes on other hosts one ask reads | ten, a read each | `MOST_ASKED_ELSEWHERE` | `lib/mesh/looks/own-landed.ts` |
| How long past a merge before it is said by the net | ten minutes | `UNTOLD_WAIT_MS` | `lib/mesh/looks/untold.ts` |
| How long past a merge it is still said | a day | `UNTOLD_WITHIN_MS` | `lib/mesh/looks/untold.ts` |
| A change left to a running session's note, before it is judged again | five minutes | `LEFT_FOR_MS` | `own-landed.ts` |
