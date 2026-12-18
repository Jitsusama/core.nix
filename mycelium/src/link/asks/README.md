# What One Node Asks of Another's

What one machine's node asks of another's over a link, a file or a
folder for each thing asked.

- `asked_back.rs`: the carries this end asked the other machine to
  make back to this one. What is kept of each until it is answered,
  how long one lets an arrival, and whether the name an arrival is
  asked under is one the other machine's own node sends.
- `arrangements.rs`: an arrangement the other end's node keeps,
  told for this machine's node to keep beside its own, as a bidding
  is: taken from the same machines, with a bound and a count of its
  own, and given the node at its socket the same way. What an end
  tells of its own node's is in `biddings/told.rs`, and its tests
  are in `biddings/tests/arranged.rs`.
- `asking.rs`: the asking of the other machine. What this machine's
  node asks of another's is taken for the link, framed, followed a
  piece at a time until it ends, and answered at this end where it
  can't cross or the other end is too old for it; and what the other
  end answers a start or says of a run is handed to its asker.
- `biddings.rs`: a bidding the other end's node keeps, told for
  this machine's node to keep beside its own. Whose is taken, how
  long one may be, how many wait on the node, what is said of one
  let go, the giving of each to the node at its socket, for a link
  the node keeps and for one the machine that made this one
  dialled, and the count of those the
  node keeps none of. What an end tells the other of the biddings
  its own node keeps is in `biddings/told.rs`, and the tests of both
  are in `biddings/`.
- `builds.rs`: a build one machine asks another to take, and an
  update asked of it. How a take is framed and when it is answered
  here instead, why an end is passed no build, how an end weighed as
  a worker is refused a take, and the handing of a take or an update
  to this machine's node.
- `carries.rs`: a carry of a quest's sessions from one machine to
  another. What the two ends tell each other of the carries their
  nodes ordered, the asking of one, the arrival of one asked back,
  the carrying of this machine's own sessions as the other end
  asks, and whether a take-back spent a carry, which `starting.rs`
  reads as it lets an arrival. Which end tells and which keeps over
  a link one of whose ends made the other stays in the end's file,
  and so does the line said of what an end asked, which `ends.rs`
  says by too.
- `chemosense.rs`: a chemosense the other end asks of this machine's
  node, which of its quests say a need's words. The ask as it
  crosses, from a node to the link it hands it and in its frame,
  and the end's answer, handed on with how the asking end stands to
  this one (`../hyphae/chemosense.rs`).
- `ends.rs`: the end of a session held here that the other machine
  asks. How one is refused an end weighed as a worker, and the
  handing of it to this machine's node.
- `feeding.rs`: a fed run's input over a link. What an asking end
  holds of a run it feeds and says a piece of only against the other
  end's word that it takes one, what the end asked hands its node of
  each piece without waiting on it, and how a piece out of turn stops
  its run. The node's end of a link the other machine dialled says
  a run's pieces by the same saying (`../carried/feeds.rs`).
- `from_beside.rs`: a carry asked by a machine beside this one, a
  program's or that of the cell that started the lane. When a
  worker's end lets each through to be judged, what holds such a
  machine to its name, and the handing of a starter's to this
  machine's node as an ask of its own.
- `given.rs`: a lane a worker machine beside this one sprouts here,
  of a quest its node says it gives this machine on its own word.
  When such a lane starts as any start of a machine beside does,
  when this end first keeps that it holds the quest on that
  machine's word, with no handover marked as taken, and the one
  sentence that refuses it, why going to the log alone.
- `joins_back.rs`: a window joined back, both halves. A machine's
  node asks it of the machine that dialled their link; and the end
  that dialled hands the other end's ask to its own node, naming
  that end as the window's machine, for no worker and only by words
  shaped as a machine's name, a hold's id and a window's token.
- `lay_ahead.rs`: a pass ahead asked laid over a link, both
  halves. The frame, the asking of the machine a session will land
  on with no bound on the wait, the handing of the other end's ask
  to this machine's node only over a link something proved and of
  names within their bounds, and what an asker is told of an end or
  a link from before the ask.
- `lends.rs`: a lend one machine asks of another. What this end
  lends and through whom, what it was handed to lend from, the
  answering of a lend asked of this machine, and why an end is asked
  none.
- `marks.rs`: the turns in which an end makes the marks that
  arrivals and lanes the other end asks are let on. Four are made
  at once and each asked meanwhile waits its turn, however many
  wait; one is refused untried only where the marks made since it
  was asked each found this machine's gifts stuck, and the words
  that say so are here.
- `measured.rs`: the measure of its machine a node's links share.
  A measure one link took at a keep, or as the node said a move,
  stands fifteen seconds for every link the node keeps in its own
  process; a link that opens, and one its node doesn't keep,
  measures for itself.
- `moves.rs`: the moves a machine holds, asked of it by a machine
  it made, both halves. A worker's end asks the machine that made
  it and waits thirty seconds on the answer; that machine's end
  hands the ask to its node only over the link it dialled to a
  machine it made, proved, for 1 to 336 hours, and passes back one
  answer within what a link carries in a line.
- `older.rs`: what an end is too old to be asked, by what it said
  in its hello, and the one ask no end is asked whatever it said:
  an end for an ended starter's orchestrator, with the words such
  an end is refused in. The end's file names it still, for the
  cases there and in `carried.rs` in the folder above.
- `own_word.rs`: a session's own arrival let on the word of the
  worker machine that asks it, where the machine that made this one
  said nothing of that machine and hypha: what holds that word (a
  quest this machine holds none of, so many held so, none a person
  took back), what the log says where it lets nothing, and the mark
  such an arrival is let on. `starting.rs` judges the arrival up to
  that word and hands it on.
- `passed_on.rs`: a steer for a session that lives on another
  machine than the one its link reaches, which the far end's node
  is to pass on. Why only a pick goes this way, or a clearing of
  an ask, which is held to all a pick is and said by its own word,
  and what the end
  that hears one does: nothing of it is written on its own
  machine, one for a session it told no stub of from that machine
  is refused, and any other is handed to its machine's node with
  what only the end knows of it, the node's answer said back as it
  came.
- `quests.rs`: a quest the other end asks of this machine's node.
  How an end that asks stands to this one, why one is answered no
  quest, and the end's answer, handed on to what answers by what
  each machine was given. That answering, and what bounds it, is in
  `hyphae.rs` in the folder above until it moves in. Of the asking
  half, `asking.rs` frames a quest this machine's node asks and
  answers one that is sent to no end; whether one is sent over a
  link stays in the end's file. One refusal of an asker stays there
  too, of an end whose asks are refused; that of a machine beside
  this one that waits on a way to bear its name out is in
  `unproved.rs`.
- `regrows.rs`: a regrow one machine's node asks of another's, of
  a session that machine keeps the line of. The one ask and its
  wait, made of no second link; what an end that never said it
  takes one is told instead; and the handing of one to this
  machine's node, only for an end something proved and within its
  bounds, a worker of this machine refused.
- `relayed_ends.rs`: how the holds a machine's relayed starts began
  on another ended. When the end on the machine that began them asks
  its node, at its socket or by the book the node handed its links,
  which end it tells and what of an answer, and the giving of what
  the other end tells to this machine's node, which counted the
  starts. Its tests are in `biddings/tests/ends.rs`.
- `roads.rs`: what works where an end refuses a worker's start or a
  run a room beside asked, and where the other end is too old for an
  ask. The words each such refusal ends by: what to ask in its
  place, or that no ask of its asker's does it and whom they tell.
- `run_said.rs`: what a run, a lend or a session's entries said,
  sent to the other end. Each piece the link's loop is told of,
  framed and written, and what an end lets go of as one ends.
- `running.rs`: the running of what another machine asks. The runs
  and lends an end carries, a run handed to this machine's node,
  what lets a machine beside this one run here, a run under a hypha
  it was given or an act under none, how a run a worker this
  machine dialled asks is handed on strictly fenced, and what a
  node's asks are told of a machine that knows no run.
- `senses.rs`: what a room asks to be told of an outside source its
  maker's machine reads, as the machine that reads it answers. The
  ask as it crosses, its bounds, what a link holds of the asks,
  whether the fences a room says are handed to the node, and the
  end's answer to one. Of the room's own half, `starts.rs` in the
  folder above sends the ask and waits on its answer, and
  `asking.rs` frames it and holds the asks made of an end too old to
  answer, which the link keeps here beside those it answers.
- `sprouts.rs`: a lane a worker sprouts on the machine that dialled
  it. Which of a worker's starts is one, how it is handed to this
  machine's node said proven, and the words a worker's other starts
  are refused in, which name it.
- `starting.rs`: the starting of a session another machine asks.
  Which starts an end answers and how each is let, the arrival of a
  carried session and the mark it is let on, a gate's start, and the
  handing of a start to this machine's node. Whether this end
  vouches that the other end made this machine, which other asks
  read too, here and in the folder above, and the writing of each
  answer that crosses as a start's does, are here as well.
- `steered.rs`: a steer the other end carries, as this end hears
  it. What may cross a link, the mark this machine's node is asked
  to lay of one the person asked on the machine that made this one,
  by the surface its frame says, before any of it is written, the
  writing of it into its session's inbox here, and the answer that
  it reached this machine. A steer a page asked is held closer:
  why one stays on this machine, and the refusal of one no mark
  was laid of.
- `talks.rs`: the talks one end follows and the other carries on
  with, as the end sees to them. Which talks a link opens telling of,
  the replies kept of one, the talks asked for again once they can
  be, whether a talk is a worker's own to reply in, and the following
  that waited on what the other end declares. The end's file still holds
  the taking of the frames that ask a following and bring replies, the
  refusal of a following, and the look that carries replies back. The
  rules of a steer and of a talk followed are in
  `steers.rs` in the folder above until it moves in.
- `told_home.rs`: what a machine tells the machine that made it of
  the carries that left it, and what that machine's end keeps of
  them: only over a link whose far end its own node held to its
  name before its hello, by a make's booking or by a dial at a
  place that is the name, and only lines that name that machine as
  where their session left. Which worker's telling is dropped is
  here too, and the carries a made machine's node owes that
  machine past their day, told after the day's and kept as told
  for its node.
- `sworn.rs`: the carries a worker swears to, as a link says them:
  the key the machine that made a worker says it, the lines a worker
  swears to the worker beside it, and those that worker tells the
  machine that made it, each said once and again as it changes,
  those with how each carry landed, which that machine keeps apart
  (`src/moves/landed.rs`). A key is said, and a telling kept, only
  for a worker that machine held to its name before its hello, by a
  make's booking or by a dial at a place that is the name.
- `unlike.rs`: the asks an end answers no because the other end is
  a worker's, counted on this machine as refusals a machine made for
  the person wouldn't meet, and the answer each such refusal is:
  this machine does nothing of the kind for the other end. Which
  ask is which kind, and the counting
  of one as it is refused, a start refused where gates are answered
  by why it was, and a run refused a worker this machine dialled or
  a worker machine beside; the count itself is the crate's
  `unlike.rs`.
- `unproved.rs`: the words an end nothing proved is told of the
  proof it wants: those of what would prove one a ways-written
  line's place alone reached, where there are any, which each
  refusal that carries them says for itself, and those of which
  proof a start wants, where `start_refused` in `starting.rs` says
  them.
- `unstarted.rs`: the words that open the refusal of a start this
  end handed nothing on for, those that promise nothing started,
  told only to an end whose hello says it reads them. The refusals
  in `starting.rs` and `given.rs` open by it.
- `uses.rs`: what sessions use on a machine, both halves. This
  machine's node asks it of another over the link that reaches it
  now, dialling nothing and waiting for no link; and an end hands
  the other end's ask to its own node by its own machine's name,
  only for an end something proved and within a node's bounds.

The node's own half of a start, a run, a carry and a lend, and the
asks that have a file of their own in the folder above, move in by
the map there.
