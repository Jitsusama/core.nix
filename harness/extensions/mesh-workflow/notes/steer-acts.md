# A Steer's Acts

In place of words ([Steer](steer.md)), a steer may carry an
`act`, with no text needed
([`pausing.ts`](../pausing.ts)):

- `stop` ends the run in progress at once; the session stays
  open and listening.
- `pause` lets the run finish the turn it is on, tools and
  all, then ends it, and holds the session until Resume, a talk
  or the person typing in the window. [Pause](pause.md) says
  what it holds, and what becomes of one left for a session
  that isn't running.
- `resume` clears the pause and has the session carry on
  where it left off; with text, the text is the turn instead.
- `park` (`{"act": "park", "at": "<ISO time>"}`) ends the session's process now
  if it is idle, or else once the turn it is on ends, as
  `pause` waits, so it holds no memory; it stays held, and a
  message, a key or a window wakes it, as after an idle hour
  ([park-workflow](../../park-workflow/README.md)). Idle time
  counts for nothing, but whatever else holds a park still
  does, and a refusal says why in the window and in a host's
  journal: where parking is off, and where neither a holder, a
  room's node nor a host that parks one conversation alone keeps
  it, since parking that one would only end it. On a room the
  node is asked first, so a refusal of its comes after the Park
  was answered, in the window. Where a message the session
  heard is not yet handed over, the Park waits for it, up to
  half a minute, and parks then, or after the turn the message
  gave it. Mid-run, it is asked as
  the Park arrives and again as the turn ends, so one that would
  be refused leaves the run going. A talk, `resume`, `stop`,
  `pause`, `close` or `carry` before it lands calls it off. A
  `park` doesn't wake a session already parked, so one written
  before the session last started, or before the person last
  talked to it, is dropped, and so is one with no `at` to say
  when it was written.
- `close` ends the session for good, as /exit does: any run in
  progress is ended, then pi shuts down, so its record reads
  closed rather than lost (in a host, the host closes it, and its
  journal names the steer's writer), and `restore.json` and Reopen Them
  All don't offer it back. Its hypha, trees and Needs You
  items stay, and for 24 hours `hypha reopen-sessions` can
  still reopen it by id.
- `carry`, with `to` naming a machine (`{"act": "carry", "to":
  "skiff"}`), takes the session's work to that machine, as
  `mycelium carry <quest> --to <machine>` asks of each of a
  hypha's sessions: any run in progress is ended and waited
  out, every tree the work broker holds for it, its own file, the
  fence its commands run under and its hypha's remembered facts
  go into its hypha's handover with its done file written last
  ([`carrying.ts`](../carrying.ts)), and then it closes as `close`
  does. A run that starts from then on is ended. A carry with no
  machine, or one that isn't a hostname, is no act; one that
  fails, as with no hypha loaded, leaves the session open and
  says why. A session still running a harness its install left
  over 15 minutes ago refuses at once, naming both versions, so
  it carries only once it has reloaded onto current code
  ([`current-code.ts`](../../../lib/internal/carry/current-code.ts)).
  A pi its mycelium holder runs itself keeps its window
  ([`carried-window.ts`](../carried-window.ts)): before it closes
  it names the carried join (`scripts/carried-join.ts`) as its
  holder's next command and goes quiet, and the join waits up
  to 20 minutes, and a minute more for each MiB the carry's done
  file sizes, for the session to arrive on that machine, then
  runs the words the node gives to join it there, so the window
  shows the session where it runs now. One that doesn't arrive
  in time is said; the window then parks under its holder and
  looks again once woken, or waits for a key where no holder
  runs the join itself. One whose carry its node says failed
  before anything started there is taken up here again by its
  node: the join says so and ends, starting nothing, so no hold
  names the session and the node starts it here under the fence
  it kept for it
  ([`carry-failed.ts`](../../../lib/internal/carry/carry-failed.ts)).
  A join that finds that word once the node's wait for its start
  is over says what opens the session here, and under no holder
  waits for a key before it ends.
  One whose close failed, so it stayed open here, is let in by
  its own carry once that word stands
  ([`carrying.ts`](../carrying.ts)): it takes prompts again,
  its runs are no longer stopped and a later order is taken.
  A carry steered in looks at that mark before it is weighed,
  so its node's next order finds the word with no prompt first.
  A close that
  fails takes the join back and the window draws again; a pi no
  holder runs itself closes as before. A host's conversation
  leaves a carried note naming the machine instead
  ([`carried-note.ts`](../../../lib/internal/session/carried-note.ts)),
  and each window viewing it, once its attach ends, reads the
  note and runs the same join. A note is read only for the five
  minutes a carry's close may still be landing in, so a session
  carried back and hosted here again closes its views as before.
  The work integration's README says what the handover holds.
- `fill`, with `text`, puts the text in the session's prompt
  without sending it, for the person to read and send: what a
  to-do's act fills as it brings the session forward, as Joel
  asked on 8 November. A prompt with words in it already is left
  alone, and the text is shown beside it instead. A fill with no
  text is no act.
- `move`, with `to` naming `attended`, `background` or `pi`,
  ends the session the first moment nothing holds it, for a host
  to take its file up, or, from a host, for plain pi to
  ([`moving.ts`](../moving.ts)). Nothing is lost: it waits out
  a run, messages queued for it, background jobs, an open prompt
  and text typed but unsent, which park weighs too
  ([`lib/internal/session/free.ts`](../../../lib/internal/session/free.ts)).
  Until then presence says `moving`, with what holds it, and
  runs go on as ever, so nothing is left unanswered in its log.
  A move back to plain pi waits out a run only 5 minutes
  (`RELEASE_WAIT_MS`): then it ends the run at its turn's end,
  its tools done, and records that the move stopped it, so
  plain pi tells the conversation to carry on from where its log
  stops ([`job-workflow/cut-off.ts`](../../job-workflow/cut-off.ts)).
  Any other hold, and a move into a host, waits up to 45
  minutes before the move is called off.
  Before it ends it writes a move note
  ([`lib/internal/session/move.ts`](../../../lib/internal/session/move.ts))
  naming its file, where it goes and its addresses, which
  `scripts/host-cutover.ts` reads to adopt it and the restore
  file reads to offer a released one back. Resume, a talk or
  the person typing cancels it. A pi its mycelium holder runs
  itself moves into a host in its own window instead
  ([`in-place.ts`](../in-place.ts)): it waits for 5 s with no key
  pressed, resting 5 minutes when a minute passes without one,
  and typing defers it rather than cancelling. Then it names the
  join (`scripts/host-join.ts`) as its holder's next command and
  exits drawing nothing, so the window keeps its place, size,
  focus and last frame until the host's viewer takes it over.
  A move with no valid `to` is no act. A pi in a terminal ends the moment it asks, as a host's
  conversation does; one over RPC ends when its client next
  sends it a command, as pi's RPC mode holds every shutdown for.
- `answer`, with `want` naming a want by its id and either
  `value`, one of its choices, or `other`, the person's own
  words, answers the open ask the want stands for, as if picked
  or typed in the window: the prompt comes down, its record says
  the answer came from outside the window, and the want ends. It
  is how Needs You answers a question where Joel is, as he
  asked on 11 November. Only a question asked through one prompt
  says its choices on its want (`ask`, with `choices`,
  `recommended` and `allowOther`); a tabbed one says only its
  words. An answer for a want that has ended, with a value it
  doesn't offer, or with words where it takes none answers
  nothing, and the window says so in a line. The inbox reads no
  answer a cell or the machine signed, and the session gives one
  to no ask should it ever be handed one, since an ask takes an
  answer as the person's: the window says it as one for a
  question no longer asked, and its talk is said failed. In
  place of `value` and `other` it may say `cleared`, only as
  `true`: the person cleared the ask from their list, giving no
  yes and no no (`lib/internal/session/given.ts`). It is no
  answer, so no ask reads it as a pick or as words. An ask
  whose open panel takes one says `clears` in its `ask`, and
  the clearing, which must name the `raised` it read, takes
  the panel down: the ask tool's call returns that the person
  cleared it, and a guard's gate refuses its call and reports
  it unanswered, by no road that says they answered, so a
  clearing never grants. One said beside a `value` or an
  `other` says two things and is no steer. It is taken only
  where the node vouched it was given at a window of the
  person's own, as a gate's pick is, a question's too; any
  other fails its talk saying nothing was cleared and it still
  waits
  (`peer/steer-cleared.ts`), as does one for an ask that says no
  `clears`: a gate kept to its window, several questions at
  once, a look that still waits, a row held for their word, a
  reply that ends on an ask. A pick or a second clearing that
  lands behind a clearing came for an ask that was over. A
  session reloaded onto this copy keeps the wants of the copy
  before it, whose rows say no `clears` and which take no
  clearing, until it starts again. A steer that says none of
  the three is no steer and is set aside, as one a node from
  before the word let through with the key dropped would be,
  and a harness from before it sets a clearing aside the same
  way, so its ask stands. A want
  keeps its id
  as asks are raised over one another, so each ask says which
  raising it is (`raised`, a count, in `ask`), and an answer
  may name the one it read as `raised`: it is then taken only
  while the want still says that raising, so an ask raised
  since, offering the same value, never takes it as its own. An
  answer naming none, the key left out or null, goes to
  the ask the want says where it has said one ask, and to none
  where it has said more ([Steer](steer.md)). One whose `raised` is anything
  else answers nothing, as an answer for a want that has ended,
  and its words are dropped. The count begins at the moment a
  session's wants are made, so wants made anew after a park or
  a restart repeat no raising said before. A session reloaded
  onto this from before it keeps the wants it holds, which say
  no raising and read none named, until it starts again. An
  answer with
  `look` naming a look by its id in place of `want`, and `value`
  one of its choices, answers that look instead: it resolves
  with what he picked, and the agent is told what he answered and
  to what. It goes to the look's session's inbox, or its hypha's
  when that session has ended, and a session answers only a look
  of its own or of its hypha's. A look no longer waiting answers
  nothing, and the window says so. A look keeps its id when it is
  pointed at again, so its record says which showing it is
  (`raised`, a count from one, one more at every pointing), and
  an answer may name the one it read as `raised` beside `look`:
  it is then taken only while the record still says that showing,
  asked at the listing and again at the read that takes it, so a
  pointing between the two is not answered by the earlier pick.
  Otherwise it answers nothing, is kept as no late pick, the
  window says so, and its talk fails saying the look was shown
  again and still waits, where a look that is gone says nothing
  waits for it. Words for a look that takes only its choices
  fail its talk saying so, and that it still waits for a pick.
  An answer to a session that is being carried, or was, which
  takes nothing here, fails its talk saying the session is
  moving or has moved and that what it answers still waits with
  it, to be answered again in a moment where it now shows: both
  once said nothing waited, while the row stood. An answer to
  an act held for the person's word, read where no load is
  there to tell its session, fails its talk the same way
  (`ANSWER_UNTOLD`): it was once said taken, over a row that
  stood and an act never done. So does one whose ask was over
  by the time it came (`ANSWER_OVER`: answered already, or its
  act done, ended or asked anew) and one its ask read as none
  of its own (`ANSWER_UNREAD`): an ask's take names what became
  of the answer (`lib/internal/session/took.ts`), and only one
  it took is said taken. A gate said as an approval with no
  screen of pi's takes a pick only where the node vouched it
  was given at a window of the person's own, and says
  `ANSWER_UNVOUCHED` of any other, the approval read standing
  as it turned the pick away; a row held for their word asks
  no such vouch. A pick nothing took, while the session asks
  an approval, says that one still waits and to answer the row
  that shows now (`ANSWER_ASKED_ANEW`). Their own words to
  an approval that took none, such a gate's or a row held for
  their word, answer none and run no call, so they go to the
  session as their line whatever vouched them, under a frame
  that says they were written to an approval and approve
  nothing: one that still waits for their pick where the
  session asks one (`asking: "approval"`), and one that was
  over where it asks none (`asking: "approval-over"`), as a
  session opened anew from its log does of every approval it
  asked before. Where the approval the session asks goes by
  another id than the one they wrote to, the frame says theirs
  was over and another waits, each by when it began
  (`asking: "approval-other"`, with `over` and `stands`), and
  never that the one they wrote to still waits. Such a line
  lifts no pause of theirs and ends
  nothing the session asks, the approval it was written to
  least of all. Their own words to an ask
  that was
  over are not lost with it: they go to the session as their
  line, under a frame that says they were written to an ask
  over by then and answer nothing it asks now, and are counted
  with the words to an earlier asking (`asking: "over"`). A
  pick to such an ask stays failed.
  The second is said of nothing else (`ANSWER_CARRIED`), so the
  talks under an inbox's `replies/` whose `failed` line holds it
  are the person's answers turned back at a carry, to be
  counted. An answer naming none is taken by whichever
  showing stands: what a want holds such an answer to
  ([Steer](steer.md)) is not held on this road. A look kept before looks counted says none, as
  does one whose file names anything but a whole number from
  one, so an answer naming one is not taken by it and the next
  pointing starts it at one. A look whose file was removed and
  that is pointed at again starts at one too, so two showings
  can then share a count: nothing in the ordinary path removes
  one. A `value` of `seen` for a look that offers no choices and
  takes none of his words is word that he saw it, from a reader
  of his list with no hand on the look's file: the look is marked
  opened, as the launcher that lists it marks one, so it leaves
  his list at the session's next tick, and the agent is told
  nothing. The word names the showing he saw as `raised` where
  what carries it passes that on, and is then held to it. One
  that names none opens the look as it stands: until 13 December
  2026 it opened nothing, no carrier passed a showing on, and
  every such word was refused. The cost is a look pointed at
  again between his press and the word's arrival, marked seen
  with its new words unread. A word for such a look already off
  his list is taken and said to nobody, since he saw it and a
  reader may send the word twice. For a look that still waits for
  a pick or his words it answers nothing, and the window and its
  talk say the look still waits. Only a session on this code
  takes the word: one started before it says the look no longer
  waits and fails the talk, until it starts again or reloads. An
  answer without a `want` or a `look`, with neither a `value` nor
  `other`, or with `other` for a look, is no act.

- `again` (`{"act": "again", "at": "<ISO time>"}`) asks the
  session to begin again on its own conversation: the same
  session, in a new process, started by its hold. Its seat's
  follower weighs it by the checks it weighs a harness laid by
  ([reload-workflow](../../reload-workflow/README.md)), and the
  session answers whoever signed it each time where it stands
  ([`peer/again.ts`](../peer/again.ts)): that it is leaving and
  what it has out, that it waits and on what, or that it stays,
  for which check and what would satisfy it; the start that
  follows says it is back and the seconds it was away. A session
  with no such follower answers that it stays. It wakes no parked
  session, and one whose pi started after `at` answers that it
  has begun again since.

Only the person may act, but for a cell's hold or ask: a steer from
anyone else that carries any other `act` is read for its text
alone. The person here is whom a steer's `from` names: Joel, the
person, or nobody. The inbox can't tell who wrote a file, and
[Steer](steer.md) says what keeps a sandboxed command from
writing one.

A cell may hold another or wake it: a `pause` or a `resume`
whose `from` is a cell's address, as `/cell` sends through the
node, which passes it as it was said, so the address is only whom
the steer claims. [Pause](pause.md) says how far each reaches,
and what wakes a session so held once it is parked. A cell may
also ask another to begin again, an `again` signed the same way
(`echo '{"act":"again","at":"<ISO time>","from":"<its
address>"}' | mycelium steer <address>`): the session's own
checks decide it, and the answer goes by mesh message to the
address that signed. Two things are no asker's to choose. The
answer says the ask's time as the harness writes one, and an
`at` that reads as no time is taken as the moment the ask was
read, so no answer carries words its asker wrote. And a session
leaves for cells' asks three times an hour at most: one more is
answered that it stays, with the time after which it would leave
again. The person's own ask is held to no count.

A run a steer ends leaves away mode on.
A steer naming nobody is read as the person's, and the node refuses
that from an agent's process as it does one naming them
(`claims_the_person` in mycelium's `src/steer.rs`).
