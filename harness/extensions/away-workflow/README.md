# Away Workflow

Keeps a run working while you are away, without anything waiting on
you and without anything going out that you did not approve.

## Going Away

Tell the agent, the way you would tell a person: "I'm going to bed,
keep working through the subquests", "I'll be out this afternoon,
finish the plan". The agent calls the `away` tool with your goal in
your words. The footer then shows a quiet moon, `☾`, which turns the
warning colour with a count beside it, `☾ 3`, once something is
waiting for you.

The harness never switches away mode on from a phrase alone, because
pasted logs and quotes are full of them. When a message you typed
reads like a departure, it adds a one-line hint to the turn, and the
agent decides in context. `/away` exists as a fallback.

You are away from the machine, not from one window, so saying it
once is enough: every interactive pi session on the machine goes
away with the same goal, including ones started while you are gone.
Hosted conversations follow the absence even without a viewer, but
keep their own goals rather than taking another session's. Each keeps
its own held calls, decisions and follow-up turns, since only that
session can make them again.

A room, a worker machine of the mycelium, has nobody at its screen,
and you reach its sessions from windows joined to them. So a session
there stands as one at your own machine does: here, unless your own
machine says you left. Your machine keeps a one-word mark beside its
word, `here` or `away`, written when the side changes or you leave
anew and dated by when you said so, and each room's node hears it
over its link. A session there still on a harness from before the
mark writes the word alone, and any session that keeps the mark
carries that word to it. A room's session asks its node
for the mark as it starts and every fifteen seconds after: it goes
away from when the mark says you left, with no goal of its own, and
comes back when the mark says you are here. A node that can't be
asked, holds no mark or says what doesn't read changes nothing, so
no session goes away or comes back on a guess.

A room keeps no word of its own, since seats of unrelated work share
it. Saying you are leaving or back in a room's session moves that
session at once. Where your word is behind it, which is your
`/away` there or a line you typed in the run, the session says so
in its presence with when you said it, and never with your goal,
which stays that seat's own. A call the agent made by itself, in a
run a peer's message or a finished job woke, moves its seat alone.
Your own machine reads its rooms' seats once a minute and writes
the newest such word as its own, where it was said in the last ten
minutes, after what the machine last said, and changes it: that
you left is taken only where the machine doesn't say so already,
and that you are back only over an absence. Each word is taken
once and leaves a line in `from-seats.log` beside the machine's
word, naming the seat and its machine, and from there every
session follows it as any word of your machine. Any seat's word is
taken, and a word wrongly said costs an absence you end by typing.
An absence you said in a seat stays there until your machine says,
later, that you are here, or you type in it. A line you type in a
room's seat says nothing to your machine: it brings that seat back
alone,
and it stays back while the same leave stands at home; the brief its
start hands pi and a line a peer wrote do not. The agent passing on
that you are back is taken in a seat you typed nothing in for one
absence only: one its own call began in a run no line of yours
began or joined, which nobody said. It ends where the seat's node,
asked then, says your own machine marks you here; where the mark
says you left, the node holds none or gives no word, it stays and
the answer says which. That mark says only that you never said at
your machine that you left, so an absence your line or command
began in the seat, or that you said again, still ends only with a
line you type there, `/away off` or a later `here` from home. A
session started
under the earlier rule, which sent every room's session away as it
started, comes back once your machine's mark says you are here,
however long ago it was written, and says what it held. A call held
on a room is said as one held at your own machine is: it shows
where you see what needs you, in that session's own name, and the
model is no longer told to pass it on. A gate that names no guard,
refused while you are away, and a panel taken back where nobody
could be seen keep nothing for you, on a room as at your own
machine.

## While You Are Away

- **Every session is told.** The session you told hears it in the
  tool's answer, and once more as its next run starts. Any other,
  sent away by the machine's word or by your own machine's where
  it runs on a room, is told as its next run starts, and each is
  told the same way, once, when you are back. One that has not yet
  talked when you leave has it in its prompt instead. Before, a
  session that didn't hear you leave was told nothing until a run
  of its ended unmarked and was sent back; a compaction that
  dropped the tool's answer left the session it was said in the
  same way. A run under way when the word comes still hears
  nothing until it ends. It costs one short message a session each
  time you leave or return, and a line in its log beside it.
- **Approvals that block are held.** A Slack message, an email, or
  any approval you switched to block with `/guards` is not sent and
  opens no panel. The agent is told it is held as `#N`, to carry on
  with other work, and not to look for a way round the gate. A call
  it no longer wants it takes back by that number (`away` with
  `withdraw`), which takes it off what waits on you. The same
  door takes back an act held for your word on a row, away or
  not, by the name its refusal quoted (`take-back.ts`): the row
  leaves your list and the act stays undone and unasked. It
  takes back a landing the session said by mistake too, by
  `landing:` and the landing's ref: the session's presence says
  the landing withdrawn, so it leaves your list of what landed
  with nothing marked read, and what merged stays merged. Only
  the session's own landings are in its reach, and never an
  approval or its posts on a change, which are your record of
  what went out in your name.
  Approvals that redirect (commits, PRs, the review tools by
  default) go ahead as they always do.
- **Sign-ins are held too.** If Slack or Google needs signing in,
  no sign-in panel or browser opens; the call fails, saying so,
  and the sign-in is listed for you.
- **Questions take the agent's recommendation.** `ask` opens no
  dialog; a question with a recommended option takes it, and one
  without is handed back for the agent to decide from the evidence.
  Every answer is kept for you.
- **The run keeps going until it is finished.** A run may end only
  with a last line starting `Done:` (the goal is met), `Blocked:`
  (everything left needs you) or `Waiting:` (everything left waits
  on a named peer, job, merge or machine, and nothing on you; on
  a time only as the bound of such a wait, or one you passed in).
  Any other ending, whether a summary,
  a question or an error, is sent back with your goal, the focused
  plan's progress and what is held. A `Done:` with plan items still
  open is sent back once. A reply to a peer or to background work
  while a `Blocked:` of the session's stands is not: it rests on the
  block ([below](#a-block-stands-through-a-reply-to-a-peer)).
- **A blocked or waiting run rests only with something set to wake
  it.** Its own background jobs and watched checks count, as do
  calls held for you and, from the mesh, a hold it waits on, a
  question of its own still unanswered, a Needs You item it
  filed and a peer here that its line names, whose next word wakes
  it. With none of these, nothing gives it a turn when a pull
  request merges, main goes green or a time comes: from 8 to 10
  November 20 such runs sat half an hour or more, 124 hours in all.
  So it is sent back once for each `Blocked:` or `Waiting:` line,
  naming a background poll, a question to the peer or a Needs You
  item, or the plan's next item. The same `Blocked:` line again
  rests, since it reaches you. A `Waiting:` line reaches nobody, so
  it rests only on a waker; the bounds below end it otherwise, with
  the quiet note that it rests.

Two bounds keep this from spending all night on nothing: three runs
in a row with no tool calls stop the nudging, and so do fifty nudges
in one absence. Either stop is said in the transcript. A `Blocked:`
run after a stop still rests as an ask, so it reaches you.

A reply that ends `Needs you:` while you are away reaches nobody,
and until 17 December 2026 nothing said so: the run was sent back in
words that named no ask, and once the sending back stopped the
session rested on an ask no list held, which did not rise when you
were back. So each send-back names the ask, says it has reached
nobody and that only a `Blocked:` line lists what needs you. A later
reply that ends `Done:`, `Waiting:`, `Blocked:` or `Needs you:
nothing` ends it. Where the session comes to rest with it still
asked, at either stop above or in a run after one, the ask is listed
from when its reply ended, without being sent back to be weighed,
and the note of the stop opens by saying the session rests with a
question for you. It is listed as the session rests, so the row is
there when you are back and nothing rings for it then. A session
nobody reads lists nothing, and is told its ask reached nobody.

Where your absence ends before the session rests on the ask,
nothing is listed as you return: a row raised then would ring for a
question hours old. The ask is judged as one made with you here.
While a run sent back over it is under way, it waits for that run,
which may yet end it, and is judged as it settles, as an earlier
reply's ask is. With no run under way it is sent back once to be
weighed, and reaches you only if the run that answers still asks
it, as an ask written with you there. It is listed as you return
only where it cannot be sent back: with `PI_SETTLE_FIRST=off`, or
while a move waits for the session. A line you wrote after it
leaves it to the reply to that line.

The absence keeps such an ask in memory alone, and a start of the
session holds none of it: a lay of the harness restarts every host,
and lays go on while you are away. So a session somebody reads
looks in its log as it starts (`forgotten-ask.ts`) for the newest
ask a send-back named, an `away` entry, that nothing since judged
or ended: no `raised`, `stood`, `told`, `sent-back`,
`weighed-at-return` or `at-return` entry and no taking-back after
it, no return the session saw, and no later reply that ended or
replaced it. While you are away it is listed as the session starts,
from when its reply ended, and the session is told it rests with a
question for you. Where you are back it is judged as at a return:
the session is sent back once as it starts to weigh the ask, and
the ask reaches you only as the run that answers still asks it. It
waits on no next run, which a session at rest may never have. The
log is read before the start follows the machine's word, since a
return the start itself hears of is written there at once and
would read as the ask judged. The send-back is a message and waits
on no job host, which may not be up as a session starts; the log
says `weighed-at-return`. It is listed as you return, `at-return`,
only where it can't be sent back: settling first is off, a move
waits for the session, or a question of its own stands.

A session that a host is releasing, or that is moving to a terminal,
is not sent back while the move waits for it. A move takes a session
only between runs, and each send-back started the next run as the
last settled, so a release could wait out its whole deadline. The
send-back is written into the session's log instead, and the move
finds it free. Whichever pi opens the log next, while you are still
away, sends it on as its first turn. If the move is called off, the
session sends it back itself within two seconds.

A session on a room that asked, with the `reload` tool, to be
started again on a tree is held for the same way. Its seat is started
again by its node as the run that asked ends, and stays where a run
is under way or a job is out by then, which each send-back made so: a
session asked for one while its person was away and it was never
made (3Y8S66, counted 18 December 2026). While such a start waits,
for its run's end, on its node or on its quit, the send-back is
written into the log and no job is started. The pi the start makes
sends it on as it opens, beside its own word of which code runs. A
start called off or refused leaves the session here, which sends it
back itself within two seconds, beside the word of why it stayed.
Known wrong: a run that ended `Waiting:` on the start is still told,
by the send-back sent on, that nothing was set to wake it. A reload
in place is not held for: the job workflow keeps the send-back's
turn a moment for it, and its landing starts a turn.

What needs you reaches your desktop. The first call held in an
absence puts a notification on your screen, naming the session's
plan, and the rest are listed when you are back. A run that ends
`Blocked:` shows what it is blocked on, once for each thing. A run
that ends `Waiting:` reaches nobody, and takes back a `Blocked:`
before it: on 30 November cells waiting only on a peer had written
"Blocked: nothing needs Joel", and showed as asks for him. It takes
none back where the block stood as a run no line of yours began
settled, unless its line says the block is over
([below](#a-block-stands-through-a-reply-to-a-peer)). A
session that stops being sent back says so quietly. Each session
carries on with what does not need you. This uses `notify-send` on
Linux and `osascript` on macOS, and does nothing where neither is
there. Where the mesh shows the session's wants in its presence, a
launcher posts the notice for each, so the session sends none of its
own for held calls, `Blocked:` or a question; only the quiet note
that it rests is still its own.

A notice leaves your screen once it no longer applies, so none sends
you to a session that has moved past it. Typing in the session takes
all of its notices back; coming back takes back what the absence
held; a run starting takes back the note that it rests; a call held
no longer takes back its notice; and the session ending, other than
by a reload, takes back everything it raised. An ending session waits
at most a second on the desktop for that, so a desktop that has stopped
answering, as in a reboot, never keeps it past the three seconds its
holder gives it. This works where the
desktop gives each notice an id (`notify-send` 0.7.10 or later, with
`busctl` or `gdbus` to close it); on macOS a notice stays until you
clear it.

Each session also says what it is waiting on you for, so a launcher
can mark it: calls held, a run ended `Blocked:`, a reply marked
`Needs you:`, or a panel left unanswered. A question a reply merely
ends on marks nothing. A panel counts
after five seconds where you may be at its window: a key, a click
or focus came there within the last minute, or the window holds
focus and one came within ten, or nothing watches the window, so
it can't tell. Elsewhere it counts at once.
They are said on the bus as `session:wants:v1`
(`lib/internal/session/wants.ts`), and the mesh writes the one
waiting longest into the session's presence file. Each ends when you
answer or type, and a held call when you come back; a `Blocked:`
outlives the absence it was said in, as below. The want for held
calls is an `approval` like a panel's, and says `held: true` beside
it, on the bus and in the presence, so a launcher that rings for an
approval open at a screen can leave one that nobody can answer
until you are back. It stands beneath an approval somebody can
answer now, so that one is what the want says while both stand. A
session that reloaded onto this code, not restarted, keeps the wants
it made before and says no `held` until its process starts again. A
run that ends
`Done:` or `Waiting:` asks
you nothing, even when its line ends in a question mark, and takes
back a question an earlier run asked, since a session you have no
window on would otherwise hold it for good.

A message saved as a draft for you to send asks you nothing, and
the model is taught so in a line of its own: on 8 December sessions
ended on `Needs you:` for a Slack draft and laid a row for it, and
a mail draft could end a run the same way. Whatever tool holds it,
it is yours to send when you like, so the run goes on by another
road and says it once, in the reply that ends the run, with where it
is and that nothing was sent; it is never a `Needs you:` line, a
`Blocked:` line or a closing question, and nothing asks later
whether you sent it. Work that needs its answer stays undone, and
the reply says so; an away run then ends `Done:`, naming what is
left, the one ending it rests on without asking you. A review's
draft is left out by name, and the line ends on its rule: one you
asked for is published once its session is confident, unless your
own line, said to it or passed on to it word for word, with its
time, by the session you said it to, asked to see it before it is
posted; one you did not ask for is said to you first. It is
taught, not refused: whether a reply's only ask is sending a draft
is a reading of prose, and a wrong reading would drop an ask you do
need to see.

A push of a branch asks you nothing either, and is taught in a
line of its own: on 8 December a session kept a commit back while
you were away and laid a wait on you over it, though no guard asks
before a plain push and the away hold keeps none. A branch pushed
to the remote its checkout fetches from needs nobody's word, away
or not, so it is pushed and said, and nothing is ended, asked or
laid over it. The line gives leave for that alone: a push a tool or
the remote refuses is done as its refusal says, and a push that
replaces what the remote holds, a push to trunk, a post in your
name and a go to production are as they were. It is taught, not
refused, for the draft's reason: a wait that names a push is told
from one that does not only by reading prose.

A step a session can undo asks you nothing, and is taught in a
line of its own: on 8 December a session held a merge for your
word, though no guard holds a merge of a change its own session
put up, and you said "stop blocking on me". The session takes the
step, and tells you after, in the reply that ends the run, what it
did and what undoes it; nothing is ended, asked or laid over it,
so nothing rings. A merge is such a step only for a
change the session put up itself, where a revert undoes it, it
goes through the repository's own gate (its checks, its required
reviews, its merge queue) and the session can show that merging
releases nothing to production. What still waits for your word,
asked as any ask is: a release to production, which a merge is
where the repository's guide or its pipeline says its trunk
deploys, and any merge where the session can't tell whether it
does; spending money, as a purchase or a paid plan, not what a
review round or a machine it starts costs; anything in your name,
as a post, a message or an act on a change another put up; and a
step nothing undoes. The line passes no gate, and a rule that
speaks of the step itself wins over it, narrower or wider: one of
yours, one in the repository's guide, or another line here, as a
review you asked for is published once its session is confident. It is
taught, not refused or let by: whether a merge deploys is read
from a repository's guide and its pipeline, which no code here
reads.

What counts as asking you, away or not (`here.ts`; your words
from the launcher, and a pick or words of your own on a look of the
session's, are heard on the bus by `from-away.ts`, and each answers
what the session asked as a line typed to it does, though the reply
to a pick is not listed as answering you):

- **A line marked `Needs you:`,** which the model is taught to end
  on when work of its own can't go on without your go, choice or
  answer, whether or not other work goes on meanwhile, and to say
  whole: what is being decided on that line, and under it, each on
  a line of its own that opens with its label, what led to it
  (`Led to it:`), what it holds up (`Holds up:`) and, where there is
  a choice, the options with where each leads (`Options:`) and the
  one it would choose (`I'd choose:`). Those lines are lifted into
  the want as its `parts` (`ledTo`, `options`, `recommended`,
  `holdsUp`), each one line of at most 300 characters, the options
  600, with its cut
  showing, so a card can show them where it shows the question and
  a count can tell which were missing: said in prose, none of sixty
  asks read from the week to 15 December held every part. A reply
  written without them asks as it always did and says no parts, and
  no ask is held back for its form. The labels are read in either
  case, through bold or italics, and wherever a paragraph that
  opens with one follows the mark's, blank lines or not, since a
  mark out of reach lists its ask nowhere; a line with no label
  under one that has it goes on from it, and a labelled line after
  a paragraph of prose is prose. It is
  not for a go on a step the session can undo, which it takes and
  tells you of after (below). It is read for
  certain, whatever the reply's prose (`asking.ts`): in its last two
  paragraphs, so a closing remark under it hides nothing, with what
  it needs on that line, on the lines under it or in the paragraph
  after it. A mark that says "nothing" asks nothing, and a quoted one
  is not the reply's own. As a reply's last line, `Needs you: nothing`
  is its word that nothing of it waits on you, and takes back a
  question an earlier reply left standing, as `Done:` and `Waiting:`
  do at the end of a reply to a line of yours; at the end of a reply
  to a peer, away or not, either takes it back only where it says so
  ([below](#a-question-stands-through-a-reply-to-a-peer)). On 9 December a seat's question was answered
  through a peer and its row stood on your list, since a session you
  are not away from is taught neither ending. It is read narrowly,
  since a model may close on it by habit:
  - Only a flat `nothing` or `none` counts, alone or with its reason
    set off after it ("nothing, a peer answered it."). "Nothing
    else", "nothing more", "nothing new" and "nothing yet" say the
    reply adds no ask and leave an earlier one standing, whatever
    is listed after them: of sixty asks read from the week to 15
    December, six opened "nothing new" and went on to list what
    already stood. So does a reason that
    only puts off ("nothing until the verdict is in"), which rings
    nothing either. A reason that holds something back ("nothing,
    but ...") or ends on a question asks after all, and so does a
    put-off that names you ("nothing until you say go"), waits on
    a yes or says please ("nothing pending approval of the plan")
    or goes on to another sentence. The words for a yes are a
    list: approval, a sign-off, a go-ahead, a green light, an
    authorisation, a yes and an OK. Known wrong: a put-off on a
    word it lacks lists no ask. "A decision", "permission" and
    "allowed" are left off it, being a gate's and a fence's words
    far more often than a wait on you, and a yes that is somebody's
    by name is theirs ("the judge's approval"), your own name's
    included ("until Joel's approval"), since the reader can't tell
    it from a reviewer's. Each fails quiet: it rings nothing, and
    takes back no question that stands. Known wrong the other way:
    a yes named after the word ("the OK from the gate", "approval
    from the council") is read as yours, and rings for nothing. A
    character nobody sees,
    as a zero-width space in the mark or in "you", changes nothing
    it reads. A reason no mark sets off
    ("nothing because a peer answered it") takes nothing back, and
    asks only as a put-off does or where it goes on.
  - Only the reply's last line counts, unquoted: a mark with a
    closing remark under it takes nothing back, and its row stands
    with no word why.
  - It ends no `Blocked:`, which costs most to lose, and no reply
    listed as answering you unseen, which the session never asked
    and cannot know stands.
  - What it takes back is written to the session's log as an
    `away-ask-taken-back` entry, with the line that took it.
  - A question taken back and asked again is the one that stood,
    dated from when it first did, so a launcher that knows an ask
    by its start rings nothing new. On 12 December a session took
    back a question ninety minutes old and asked it again twelve
    minutes on, as new. A run that ends `Done:` or `Waiting:`
    takes a question back as `Needs you: nothing` does, and is
    remembered the same way; in a reply to a peer, away or not,
    only where its line says `no longer asked`.
  - The two are one where their words are the same, case and
    marks aside; or where they open with the same whole words,
    through forty characters or through the whole of the shorter
    where that is sixteen at least, and half the longer's words
    at least are in the shorter. The opening alone would join two
    asks that begin with one formula and ask different things.
    Two asks in the very same words within the hour are still
    one, whatever each was about.
  - The ask taken back is kept in the session's file beside what
    stands, so it is known through a park as through a reload. It
    is remembered for an hour, and an ask keeps its first start
    for a day at most, however often it is taken back: past
    either, the ask is new. A word of yours while nothing stands
    ends the memory, and so does any other question the session
    asks, or a roll onto a fresh log.
  - A run that ends on another question while one stands, with
    no line of yours between, asks anew: the want keeps its start
    and its age and is never ended between the two, but the
    question is said under a count of its own (`ask.raised`). A
    launcher knows an asking by that count, so words you wrote to
    the first question, sent with the count you were shown, are
    never taken as answering the second; an answer that names no
    count is taken by neither, and your words in one reach the
    session as a line that names no ask, for it to judge which
    you answered. Words sent with a count reach the
    session as a line of yours all the same, and the frame they
    come under says what became of the asking you wrote to
    (mesh-workflow's [Steer](../mesh-workflow/notes/steer.md)).
    Where the same ask was only said again, they mark it as any
    line of yours does, and mark or end nothing beside it. Where
    the session asks something else now, or nothing, they settle
    nothing it asks now: no ask is marked or ended, and they are
    no typed line and lift no pause. An ask or a `Blocked:` an
    earlier reply of that run ended on is judged as the run ends
    all the same, as if no line came: listed, or sent back once
    to be weighed as any earlier ask is, where the reply to them
    ends on no mark of its own. The session is told to take
    them as your answer to the ask you wrote to only where
    nothing it has learned since you were shown that ask changes
    what the ask rested on, and otherwise to act on nothing, say
    so and ask you anew; as leave for nothing else; and to say
    to you, in one sentence, that your line came for an earlier
    ask and what it did with it. What can't
    be shown the same is read as another: a line too long for a
    launcher to show whole, or an asking from before the session
    last reloaded or started, whose line it no longer holds, so
    words to one are handed on as leave for nothing at all,
    though the ask may be the one you saw.
    The second question reaches you as a new ask does, whatever you put
    off of the first, and like any first ask it is sent back to
    its session once to be weighed before it does. "Another" is
    by the rule above: the same ask reworded, or said with other
    parts under it, keeps its count and rings nothing, so a
    question changed in substance past a shared opening keeps it
    too. Each such change is written to the session's log as an
    `away-ask-asked-again` entry that says `changed`, with the
    line that gave way, so how often a session changes what it
    asks can be counted. Where a line or a pick of yours came
    for the first question since it rose, or your key answered
    an approval of the session's while it stood, the second is
    a new ask in full: the first ends, the second begins at the
    second it changed, rings as a new ask does and says when
    yours came (`changedAfterPersonsWord`, a time and never your
    words, on the want and in that log entry), so a launcher can
    say on its row that it changed. Where nothing of yours came since
    it rose, it is a rewording of an ask you have not met: the
    row keeps its start, shows the new words and says no such
    time. Your key is read from the entry an approval's panel
    writes as it settles (`approval-key.ts`): a key in its
    window, a pick from your list, or a pick where pi draws no
    panel, whichever way you answered and whatever the approval
    was for. A panel a stop or its asker took is no key of
    yours, nor is one that never had a screen, which its entry
    calls rejected. Only the second your key was heard is kept,
    in the session's file (`heardAt`): it marks nothing on the
    row and nothing is said or logged of it until the question
    changes. A session reloaded in place onto this
    keeps saying another question under the old count until it
    starts again, though its log says `changed`; a `Blocked:`
    line said over another keeps its count; and a question
    raised anew is said over a look's ask raised since, which
    is said again once the question ends.
  - A line of yours ends no question the session itself asked.
    It marks the question as written to (`writtenTo`, when your
    line came, said on the want and kept in the session's file),
    so from that second it reads as answered then, and only the
    reply to your line settles it. Every reply ends it as of
    your line. One that ends on the same `Needs you:` line asks
    it again: a want raised anew as that reply ends, once, which
    reaches you as any ask does and says when the ask first
    stood (`firstSince`), so your list can say it is asked again
    after your answer. A reply that ends with no ask, on another
    ask, on `Blocked:` or saying nothing is left for you only
    ends it. A run that ends with no reply settles nothing: one
    stopped (by you, a steer, a roll or a compaction), one that
    ends with no words and a session that starts again leave the
    ask standing, marked, until the session next replies,
    whoever began that run. On 18 December an ask you had
    answered lost its mark as a compaction cut the run your
    answer began, and waited on you again with no bell; a reply
    that ended on the same ask did the same. The reply to
    your words from the launcher while you are away, and one in
    a session nobody reads, settle it by the same rule. On 16
    December a question with two choices left your list at a
    line asking where things stood, and rang as new twenty-two
    minutes on. A question a look asks, and an answer kept for
    you to read, end at your line as before.
  - A line of yours ends no `Blocked:` either. It is marked as
    written to the same way, and the reply to your line settles
    it: every reply with words ends it as of your line, and one
    that ends on that very `Blocked:` line, word for word,
    raises it anew, once, saying when it first stood, as
    another `Blocked:` line rises anew without that. A run that
    is stopped, one that ends with no words and a session that
    starts again leave it standing, marked. Your line once ended
    it at once, and such a run then put nothing back: your
    answer was spent, nothing had taken it, and the ask was off
    your list. A `Blocked:` that names nothing is the same as no
    other, since nothing tells two of those apart.
  - The session is told so with your line, each time one comes
    while its ask stands (`away-written-to`, `written-to.ts`):
    the ask's line, that a reply which leaves it unanswered ends
    on that line again, that one which answers it ends without
    it, and that another `Needs you:` line is a new ask. A
    session told by a peer on 16 December to say its line again
    said only that the choice was still yours, and the choice
    was off your list for forty minutes. A line of yours that
    starts no run leaves the note for the next run to read.
  - A reply that asks the ask you wrote to in other words asks
    it again too, where it is the same ask by its opening and
    its words (`same-ask.ts`) and no run since your line made a
    tool call that may have changed something: raised anew, once,
    its words the new ones, saying when it first stood however
    long ago that was. On 17 December a question rang, you typed
    a line asking it back, and the reply ended on the same ask
    reworded: a second row rose and rang, and said nothing of
    being the ask you had answered. A call changes nothing where
    its tool only reads or sets the session's own strip
    (`keep-going.ts`); a shell command, an edit, a message sent
    and any tool not listed may have, and a run nobody counted
    is read as one that did. Each ask read so is said in the
    session's log with both lines whole (`reworded`, `askedAs`),
    so one that was in truth a new question can be found. A
    session nobody reads asks again only on the very line. A
    reply that asks so with another reply after it before the
    session settled is held to the same rule, by what every
    reply of that settling may have changed.
  - A rewording after a run that may have changed something is
    another ask: it is
    raised anew and rings, at most once for each line you write.
    Within the hour and the bounds above it keeps when the ask
    first stood, said beside its new start as `firstSince`, so
    whatever orders your list by how long each thing has waited
    can count from the first asking. It is left out where the
    ask never stood before.
  - An ask taken for the one before is said in the session's log
    (`away-ask-asked-again`), with both lines and both times, so
    a launcher that stayed quiet can be explained afterwards.
    What became of an ask you wrote to is said there too. The
    mark itself, once for each ask (`away-ask-written-to`: its
    kind, line, start and when your line came). The reply that
    asked it again: when your line came and when that reply
    ended (`kept`, `cause`: `reply`, and `kind`: `blocked` for a
    `Blocked:`), followed for a question by the entry of the ask
    raised anew. The reply that ended it: when it ended (`over`)
    and on what (`cause`: `unmarked`, `other ask`, `blocked` or
    `nothing left`), so the asks a reply ended that your line
    had not answered can be read. And each run that ended with
    no reply while the mark stood (`away-ask-no-reply`: the
    mark, when the run ended and `cause`: `stopped`, `no words`
    or `start`), so how long an ask read as answered with
    nothing said back can be counted; a compaction's stop has
    its `compaction-asked` entry beside it. Where the session
    said the mark and the want its machine then heard bore none,
    the log says that once (`away-ask-written-unsaid`): no such
    case is known, and the entry is there to show one.
  - Words of yours written while nothing stood, and taken after
    the ask was asked again, answer nothing: an ask asked again
    is answered only by what you write after that.

  The model is taught, in a line of its own, that an ask stands
  through replies to a peer or to background work that end
  unmarked, that a reply to a line of yours which left it
  unanswered ends on the ask again, to write the line only once
  that ask no longer needs you, and never while it still does.
  Nothing but that line keeps a model from writing it of an ask
  that still waits, as it may after a compaction dropped the ask
  from what it reads; a peer's mark relayed unquoted as a reply's
  last line reads as the reply's own.
- **Not a question the reply merely ends on.** Until 15 December a
  reply's last line, or the line its closing list of choices stood
  under, asked you when it ended in a question mark, and each rang
  whether or not anything was stuck until you answered. You, on
  8 December, to a session holding a merge for your word: "fuck,
  stop blocking on me". A closing question is now read where it is
  said, in the reply, when you come to the session: it lists no
  session as needing you, rings nothing, and reaches your desktop
  through no notice. The model is taught so in the line that teaches
  the mark: only that line lists it, and a closing question without
  it is listed nowhere and rings nothing. An ask made in plain statements never was read
  either: on 4 December five of six replies that put a deploy's go
  to you ended "say so, and I'll start it" or "Say go and I'll
  start.", and you found out by asking where things were. The mark
  and the last bullet here are what reach those.
- **A run that ends `Blocked:`,** which was listed only while you
  were away, though the machine's word of an absence stood wrong for
  23 hours that week. It stands until the reply to a line you write
  to the session rests on it no more, or a
  later run ends `Done:` or `Waiting:`, past the end of the absence
  it was said in: back at the machine, you have still not given it
  what it needs. A later run that ends unmarked or on
  `Needs you: nothing`, as a reply to a peer's line does, leaves it
  standing. While you are away, a `Done:` or `Waiting:` at the end
  of a reply to a peer takes it down only where it says so
  ([below](#a-block-stands-through-a-reply-to-a-peer)).
- **A reply to a line you wrote, in a conversation no window shows**
  (`answered.ts`). Nothing in it is read: you wrote, the next run to
  end answered, and you were not looking, so it is listed as
  "Answered you: ..." with the reply whole. Its want says it is an
  answer (`answer: true`), so a launcher can tell it from an ask and
  sound it otherwise, and a question that takes its place is a want
  begun anew, so it sounds as a question does. A session reloaded
  onto this code says no such mark until it is restarted, so its
  answers sound as asks until then. A reply that asks in plain
  statements, with no line that marks its ask, is listed this way
  too, and so sounds as an answer. A later reply nobody sees
  is listed in its place, though never in place of a question the
  session itself asked, and a run that ends with no words changes
  nothing. A key or a click in its window takes it
  back, since reading it is all it asked, and so does a reply a window
  shows or one that ends `Done:` or `Waiting:`. A reply that closes
  on `Needs you: nothing` is listed by the line above the mark where
  it answers a line of yours, and otherwise leaves the answer listed
  as it was. A plain pi and a
  conversation a window views are left alone. Read in the launcher
  alone, it stays listed until you write to it or open it.

With you not away, a run that ends again on the line it last said,
a `Needs you:` or a `Blocked:` alike, with no word of yours since,
says nothing anew: the row stands as it first stood, with the reply
that first said it. On 9 December a seat ended eleven runs in
seventeen minutes on one `Needs you:` line, each started by a peer's
message, and you were told of the one ask eleven times. An ask whose
line changed by a word is another ask and is said, so a reply that
only rewords its ask still tells you again. Where the line is the
same and a part under it changed, came or went, the row is said
again under its first start, so it shows what the newest reply says
and nothing rings. Said as before: a reply
that answers a line of yours, a `Blocked:` that names nothing, and
a line nothing is saying though its file holds it.

The line is the ask's name. A reply that asks something else and
ends on the very line that stands is taken for the ask you have, and
its row keeps the first reply until you write. While you are away it
is the same for a `Blocked:` a run rests on: the line it last said is
not said anew, and its notice comes once. A reply to words you sent
from the launcher is said all the same, since those end no absence.

One ask is one row. A run that lays a look you can answer, by a
choice or your own words, and ends on a `Needs you:` line lists the
look alone, whether the look reaches you as a row of the session's
or on the look list your launcher reads: on 14 December such a look
and its line rang twice, 29 seconds apart, for one thing, and on 16
December a choice stood on your laptop as two rows, counted as two.
The question is kept in the session's file with the
look named, unlisted while that look stands: through a reload, a
park, a stopped run and every reply that ends unmarked. A line of
yours, your answer to that look, or the session's own word that
nothing is left ends it, as each ends any question. Where the look
goes unanswered, the question is listed: at once while the session
rests, and else as the run under way ends, unless that run took it
back or asked anew. Listed as before: a line while a question already
stands by itself, a reply that answers a line of yours, and a line
beside a look laid in an earlier run, raised again as the session
started, or said again in place. A session carried to another
machine lists the question there beside the look. Nothing tells
whether a line and a look ask one thing, so a run that lays a look
and ends on a line asking something else lists that line only once
the look is gone unanswered (`here.ts`).

The look's row has the choices, and the question's row would have
said which the session would take, so each fold is written to the
session's log (`away-ask-folded`, `folded.ts`): the line, the look,
and `choiceNamedOnlyInQuestion` where the reply said `I'd choose:`
and the look's own words name none of its choices, which is a guess
to be read by eye. A question listed beside looks that ask and
folded with none is written there too, once for a line and its
looks, with how many of them are the session's own (`own`) and how
many another session of its hypha laid (`others`), so the pairs left
as two rows can be counted.

A gate's go is one ask too. A call a guard gates lists an approval
and rings; where that call runs in the background and a reply of its
session closes on a `Needs you:` line while the approval stands, the
line is not listed and nothing rings again: on 17 December one go
rang twice, 96 seconds apart. The line is held: once the approval
leaves your list, a session that rests, has no command under way and
has ended no reply since lists it as a question of its own, since
then, which rings. A reply ended since lets it go, and so does a run
or a command under way, whose reply says what the session needs by
then. It is held in the session's file too, listed nowhere, so a
session that starts after its host ended lists it then. Each
line left so is written to the session's log (`away-ask-folded`, with
`go` saying since when the approval stood; `go-asked.ts`). Listed as
before: a line while a question already stands by itself, a reply
that answers a line of yours, a line beside a look or a call held for
your return, and a line whose approval rose only after its reply
ended. Nothing tells whether the line asks for that go, so a line
asking something else is listed only once the approval leaves, and
where a command is under way then, only if the reply of the run its
end begins closes on it.

On a machine whose launcher reads the look list, what the session
keeps of its looks follows that list at each reading of it: a look
gone from it, ended, laid again by another road or asking nothing
now is let go, and a question kept under it is listed. A change
taken back while a question is kept under a look leaves that
question unlisted until its session next asks or starts.

Your words from the launcher mark a `Blocked:` and a question as
a typed line does, unless they were written before the want first
stood.
The question and the `Blocked:` are written to a file of the
session's own as they are said and as they end (`kept-wants.ts`,
`wants/<session>.json` beside the machine's word), and a session
starting says again what stands there, dated from when it first did:
a background conversation parks five minutes idle, and the process
that woke it knew of none. A file, not the session's log, since a
host shows its extensions the log plain pi would. It is scrubbed as
a presence is, only its owner may read it, and one nothing wrote to
in thirty days is removed. A session that rolls onto a fresh log
hands what stands to the roll's record, and the session that starts
on that log takes it up under its own name. A session carried to
another machine takes them along in its done file, and arriving
writes them as its file there before its log is placed, over
whatever an earlier stay left (`lib/internal/carry/arrived-wants.ts`).

A question kept before 15 December may be one only a closing
question raised. A session's next start drops it, and nothing says
it again, where its file tells it from one a `Needs you:` line
asked: the reply kept with it is marked nowhere and ends on a
question. One it can't tell, as where the reply's middle was cut and
a mark may have gone with it, stands, and ends as any question does.
Once every machine has run this for thirty days no such file is
left, and the drop can go with what reads a closing question
(`asking.ts`).

## When You Just Stop Answering

You don't have to say you are leaving for work to carry on. When a
run that was working stops short with the focused plan in build and
items still open, and nobody types for 10 minutes, the session takes
the next item. If the run ended on a `Needs you:` line, the question
stands, your desktop shows it once, and the session carries on with
what does not need the answer; a reply that merely ended on a
question is carried on as any other, and reaches nobody. It keeps
doing this for as long as you stay quiet, up to fifty times.

It never carries on a reply that only talked (such as "holding" after
you said wait), a run that ended `Done:`, `Blocked:` or `Waiting:`, or
one you stopped with Escape; if you asked it to stop, it is told to rest.
Anything you type resets it. Saying
you are away hands over to away mode. `PI_CARRY_ON=off` turns it off.

## Before an Ask Reaches You

A session is to ask you only what is yours: a release to production,
spending, anything in your name, a step nothing undoes, and taste
that no rule, skill or earlier word of yours settles. The rules it
reads say so as it starts, and the ask is written hours later. From
9 to 16 December 2026 the sessions of one machine put 172 asks to
their person, and took 18 of them back themselves before he said a
word.

So a reply's `Needs you:` line, where no question of the session's
stands yet, is not put to you: the run is sent back once with the
line, what is yours alone, and where it looks before it asks (its
records, the skills, the repository's guide, the network). The run
that answers is never sent back. Where it settled the thing, you
read what it did and what undoes it; where it ends on a `Needs
you:` line again, that line reaches you as written, one run later
than before. Every first ask is sent back, whatever it asks for,
since reading the line for what kind of decision it is would guess.

Where an approval of the session's already stands on your list, an
act a guard holds for your word or a panel standing in its window,
the send-back says so first, with what it asks and since when
(`approval-stands.ts`). A line that asks only that you let that
call through is no second ask: the session is told to end its
reply unmarked and say that it waits on the approval, so one act is
one row and one bell. A line that asks something else is weighed
as any first ask is and, said again, is listed and rings. The
session says which it is, and is told to ask where it is unsure:
nothing silences a second ask by rule.

A reply that says again an ask already standing is left alone, in
whatever words; one you have written to stands only on its own
line, or in other words after a run that changed nothing, so the
reply to you that asks otherwise is a first ask. Left
alone too are a `Blocked:` line, a run you stopped, a
session nobody is at, one a move waits for, and every run while you
are away. Anything you type withdraws a send-back not yet said. Each
send-back leaves an `away-settle-first` entry in the session's log,
which the ask sensor counts apart from the asks that reached you
(`scripts/ask-sensor.ts`). `PI_SETTLE_FIRST=off` turns it off.

A run can end more than once before its session settles: a message
that waited while a reply was written starts the next at once. Until
17 December 2026 only the last reply of such a settling was judged,
and on 16 December a reply that ended on `Needs you:` had a reply to
a peer after it 3.6 seconds on: nothing listed its ask for 3 h 20
min, while its session took the ask to stand. So an ask an earlier
reply ended on is judged before the last reply is, as it would have
been had the session settled between the two: sent back once where
it is a first ask, saying an earlier reply asked it, and else
listed from when its reply ended. It gives way to a later reply of
the settling that ends on another ask, on `Done:`, `Waiting:`,
`Blocked:` or `Needs you: nothing`, and to a line you wrote after
it, which the reply to that line settles as it does an ask that
stood. Where you stopped the run after it, it is listed without
being sent back; while you are away it is kept as any ask written
then is, until the session rests. Each such ask leaves an
`away-ask-carried` entry in the session's log as it is judged, with
its line, when its reply ended and what was done with it: `raised`,
`stood` (it was listed on that line already), `sent-back`, `away`
(a send-back of your absence named it) or `told` (a session nobody
reads was told it reached nobody). An ask your absence kept leaves
one for the run that made it and one as it is listed. One your
absence ended on says so, for the count of sessions that ask you as
you return: `weighed-at-return` where it was sent back,
`asked-at-return` where the run that answered ended on an ask, with
that ask's line, and `at-return` where it was listed as you
returned.
None is left in a session nobody is at, for a run stopped while you
are away, or while a run that only named a job is sent back, whose
answer is judged with it.

A reply that ended `Blocked:` while you are not away, with another
reply after it before the session settled, is listed the same way,
from when its reply ended and never sent back. A later reply of the
settling that ends `Done:` or `Waiting:` ends it, one that ends
`Blocked:` stands in its place, and a line you wrote after it leaves
it to the reply to that line; an ask or `Needs you: nothing` after it leaves it
listed. Its `away-ask-carried` entry holds the whole line with its
`Blocked:` mark, and says `raised` or `stood`. While you are away
the run is sent back for not ending on a line, as before.

A session its node says was started with no person has nobody for a
`Needs you:` line to reach, and what it wants is said to no one. Its
run is sent back once all the same, and never with the words above,
which promise the line a reader: it is told its line, that no person
is here, and to decide from what it has, end, or send what it can't
decide to the cell that asked for the work or to the network. The
run that answers is never sent back, whatever it ends on, and no
`away-settle-first` entry is left, since no ask was kept from
anyone. `PI_SETTLE_FIRST=off` leaves it on. It is not said while the
person's own machine says they are away, when a run is sent back as
any other is.

A session its node says was started as a rehearsal runs the road an
ask takes to you and reaches nobody. It is none of your sessions:
whoever proves how asks reach you starts one, and its node says so
at the start, as it says a start has no person; no tool, flag or
variable makes a session one, and where the word can't be learnt
the session asks as any other does. Such a session asks as any
does, so everything above holds for it: its `Needs you:` line is
sent back once, then said. Three things differ.

- A question, an answer kept to be read and a run ended `Blocked:`
  are each said with `rehearsal: true` on the want, which your own
  machine reads to keep the want off every list, bell and count of
  yours.
- What releases something is refused as it is laid and never said:
  an approval gate, a secret's ask, and an act or a hypha's close
  held for your word, each in a sentence that says to take no other
  way round. No yes is taken for one while it is a rehearsal; a
  line typed in its window ends that, as below.
- Nothing else of it reaches you. A look and a to-do are refused. A
  question nobody answers comes down after the time it would have
  been parked, and is never parked on your look list, whatever your
  screen says of you. No notice is raised on your desktop and the
  done chime stays silent. What it lands is told to its repository's
  network and kept on no list of yours.
- Its log says so in a `session-rehearsal` entry, written once a
  session as its node answers, which is before its first ask unless
  the node was silent as it started, and the session is told once,
  in a message of the same name. The ask sensor counts apart every
  ask a log makes from that entry on; what it asked before reached
  you and is counted so. Its `away-settle-first`,
  `away-ask-carried` and `away-blocked-unwoken` entries each say
  `rehearsal: true` too, for a reader of one entry alone.

A line you type in its window ends the rehearsal for that session,
at once and for good: you are in it, so it is yours. Before
anything else is done with the line its log says so in a
`session-rehearsal-lifted` entry, written once a log, and each ask
that stands is said again with no mark, under the name it had, so
your machine lists it and rings for it as any ask, once. From then
nothing above is refused it, its wants and its log's entries bear
no mark, the ask sensor counts what it asks as yours, and the
session is told, in a message of the same name. Every later start
of that log, by a reload, a resume, a carry to another machine or a
fork, reads the entry and is no rehearsal, whatever its node says.
A typed line is one pi's editor sent that its command line did not
start it with, which is how a rehearsal is given its work. Nothing
proves whose hand typed it and nothing asks, so keys a program
writes to the window end the rehearsal too, which only shows you a
row.

A start its node says has no person is no rehearsal, whatever the
node says of one: it is refused as the paragraph before this says
and nothing here changes it.

## When an Approval Panel Goes Unanswered

An approval panel waits for you, and the session behind it does
nothing else while it stands. A panel nobody answers in 10 minutes is
taken back: its call is not made, and the agent is told nobody
answered, to carry on with other work, and to make the call again
only once you show you are here, as a line you type does. Saying you
are away while a panel stands takes it back at once, and its call is
held for your return like any other. A gate with no guard behind it
(none in the package today) has nowhere to hold a call: asked while
you are away it is refused without a panel, keeps nothing for your
return, and says so.

The 10 minutes are counted for you, not for the panel:

- They start when the panel has the screen. One that waits its turn
  behind another approval panel hasn't been seen, and its wait there
  counts for nothing.
- Anything that shows you are there starts them again: a key
  pressed in the panel, and on a terminal a key, a click or a scroll
  anywhere in pi's window, the window gaining focus, a line you say
  to the session, or your return from an absence. So a panel you are
  reading, or one docked above the editor you are typing in, is
  never taken from under you. The pointer passing over the window,
  the window losing focus and the terminal's own answers to pi show
  nobody, and count for nothing.
- Once one panel has gone unanswered, the session takes it that
  nobody is there: a later call that would ask is refused at once,
  without a panel, until one of those shows you are. A session
  nobody sits at waits 10 minutes once, not once for every call.
- While it refuses, the session is marked on your list as wanting
  you. The mark comes down as a run of the session ends that leaves
  nothing asked of you: no reply closing on a `Needs you:` line, no
  question or `Blocked:` standing, no secret ask waiting at home, no
  call held for your return and no act held on a row for your word
  (`mark-rests.ts`). On 18 December one stood for an hour after its
  session said it needed nothing of you. The refusing goes on: the
  next call that would ask is refused at once, and marks the session
  again, as the mark it was, so nothing rings for it.
- The session's file keeps what the panel began until you are seen,
  so a session started again, as on a new install, refuses and is
  marked as it was.

`PI_TAKE_BACK=off` turns the 10 minutes off, and with them the
refusals that follow an unanswered panel: a panel then stands until
it is answered, and a session started with it off takes up nothing
its file kept. Going away still takes it back.

What it doesn't do: a note half written in a panel is lost when the
panel is taken back; the 10 minutes can be turned off but not
changed; a panel taken back leaves nothing on your look list, only
the guard's report in the conversation; a slash command is not a
line you said, though the keys that typed it count on a terminal;
and a panel waiting behind something that is not an approval, a
question of `ask`'s for one, waits as long as that stands. What
shows you are there is told by two extensions, panel-lifecycle for
the window and this one for a line or a return: with either off, a
session falls back to the keys pressed in the panel itself.

Nothing is ever approved this way: a panel taken back is a call not
made. It covers the panels a guard or a gate opens to ask before
something leaves in your name or changes something: a commit, a
history rewrite, a pull request or issue, a review remark or merge,
a Slack message, an email or calendar event, a production cloud
change, the end of another session's hold. It doesn't cover a
sign-in, `secret_run`, or `ask`, which parks its own questions
(ask-workflow's README). `lib/guardian/unanswered.ts` holds it.

## When a Run Ends on a Job

A turn that ends while background work runs is what you read until
that work reports, which can be an hour. "Waiting on the eval tests
(j27)." tells you nothing you can act on: not what j27 is, how far it
has got, when it reports or what happens after. So, while one of its
jobs is running, a reply of 30 words or fewer that says it waits on
work ("waiting on", "reports on its own", "once it lands"), gives no
figure or time beside that wait, and names no job but one still
running, is sent back once. A reply that only uses a job's words, such
as "the dev server is running", is not a wait, nor is a wait on you. The
send-back names each running job and asks for where things stand,
what each is doing, when it reports and what follows, keeping any
`Done:`, `Blocked:` or `Waiting:` line. From 18 to 19 November one session's bare
endings ran 6 to 23 words, and the ones that said where things stood
33 and more.

The reply that answers is never sent back, so a model that answers
bare again rests. Away mode and carrying on then judge that answer,
with the bare run's tool calls counted in it, as one run. A reply
that asks you something, a run you stopped, a session nobody is at and
one a move waits for are left alone, and so, while you are away, is a
`Done:`, `Blocked:` or `Waiting:` ending, which keep-going already
rests on the job that will wake it. Anything you type withdraws a send-back not yet
said and starts afresh; one already said is still answered by the run
that reads it. `PI_JOB_WAIT=off` turns it off. With you here, a
reply so sent back that takes its question back, by `Needs you:
nothing` or a `Done:` or `Waiting:` that does
([below](#a-question-stands-through-a-reply-to-a-peer)), takes it
back before it is sent back, not when the answer comes; while you
are away it is taken back as that answer is judged.

## When a Run Is Stopped After Its Last Reply

pi settles a run as stopped whenever something stopped it, and a stop
can land after the run's last reply was whole. A compaction asked as
a run's last turn ends is one: pi stops the run under way before it
compacts, and that run had already said its last word. A stopped
settle was taken for your Escape, and nothing of a stopped run's last
reply was judged. On 17 December 2026 a reply ended
`Needs you: nothing` a millisecond before such a compaction, and the
question it took back stood on its person's list for 15 min 38 s,
until they typed to ask what it wanted; a reply that closed on an ask
or a `Blocked:` at that instant raised no row.

So a stopped settle whose run ended on a finished reply (the last
the session said ended by itself, with words in it) is
judged by that reply, as any settled run is: its ask is listed, its
`Blocked:` is listed, its `Needs you: nothing` takes the question
back, and a question you wrote a line to is settled by it. That holds
whatever stopped the run, your Escape in the instant after the reply
was whole included, since the reply is what the session said to you.
Nothing is sent back: no ask is sent back to be settled first, no
bare wait is sent back, and no quiet stretch is waited out, since a
run sent back may be one you stopped. While you are away the same
holds for a run stopped from outside its window: what its reply
closed on is listed as the session rests on it, and the run is left
where it ended, where one that settled unstopped would be sent back
to work; nothing counted or remembered for a send-back is spent on
it. Your own Escape while away is your return first, and that reply
is then judged as with you here. A line of yours taken up after the
reply, the run stopped before any word answered it, leaves the reply
whole: read as stopped, what it asked would reach nobody. A run
stopped before its last reply was whole is judged as stopped.

Each such judging leaves an `away-stopped-whole` entry in the
session's log, saying by kind what it did: `raised`, `said blocked`,
`took back` or `nothing`, with `away` where you were away and
`unsent` where your absence would have sent the run back to work. A
reply kept for you to read counts as no ask in it.

## Coming Back

Type anything. Your message goes through at once, since it might be
"stop", and a note goes to the agent with it listing what was held
and what was decided for you. Nothing held is approved by coming
back: the agent deals with what you said, then makes again any held
call still wanted, and you are asked in its own panel. Stopping a run
with Escape also ends away mode. A stop the harness makes itself does
not, since it comes from outside the window: a stop, pause, park, carry
or close sent to the session's steer inbox, a carry ordered over the
mesh, a move's cut, a pineapple park, a compaction stopping the run
under way, or a rollover stopping a turn on the log it left. The run
stays stopped and the absence goes on.

Typing or Escape brings back only the session you did it in, since
a line typed from bed is not a return: every other one stays away
until you say you are back, and its agent is told so. That same
absence never sends it away again, across a restart too; your next
leave does, said where you are typing: a session you came back to,
or the void. A session still away saying it again keeps the absence
it has. The void, the session you talk to from the launcher, never
goes away itself: leaving there sends every other session away, and
lines typed there end nothing.

A press at the desk says you are back as well. Back at the keys and
working outside pi you say it in no session, so the desk's shell can
show that the mark says away, and since when by the mark's own time,
and run `scripts/pi-here.ts back` when you press that line
(`lib/internal/away/desk-word.ts`). It writes the word as a session
does, so every session comes back, and says one line either way. A
press comes from the desk: a run the desktop's own mark places
nowhere near the keys (a command, a job) marks nothing, as every
other way back asks a sign of the person. It exits 0 once the mark
reads here, 20 where it doesn't, each ending with a line of its own,
2 when asked wrongly, and 21 on a cloud machine, which keeps no mark,
so a shell never offers the press there. A shell may say which leave
its line showed, `back --marked` and the mark's time as it read it
in milliseconds since 1970: a press shown a mark dated a second or
more before the one that stands marks nothing and exits 22, and
where the mark says no leave and the word does, when the word was
said is weighed. A count of seconds is a wrong asking. It exits 23
where nobody is at the keys by the desktop's mark; a key ends that
only where the mark's keeper runs, so a shell asks again at your
next press, never by itself. Node ends 1 on a throw and
on a file it can't parse or find, so 1 is never the door's: that run
failed, and pressing again is safe. The word's trace says what ran
the press and what the desk's mark said. Keys alone still end
nothing.

Lines that prove more than one answer bring you back everywhere
without your saying so (`lib/internal/away/evidence.ts`): a sitting
of at least ten minutes at the desk. A sitting is lines typed, in
whichever sessions, each within the hour of the one before, so two
answers hours apart prove nothing, and a line typed within ten
minutes of your saying you are leaving is a parting word and no part
of one. The desk is known by the mark the desktop touches as a key or
touch comes (`someone-at-the-machine` in the login's runtime folder,
read only by a pi told of that folder in `XDG_RUNTIME_DIR`, which the
fence empties for what a session runs): only a line
that finds it touched within ten minutes is part of a sitting, so a
line typed over ssh with nobody at the desk proves nothing and
starts none, nor does one beside a mark whose keeper stopped. The
notice that ends away in that session says that nothing marks you at
the desk, or that the line couldn't be written down, so an absence
that stands through a day of typing says why in each session as it
comes back. A machine with a place for the mark that nothing keeps
ends an absence only on your word, a Linux one with no login folder
among them. So does a pi told of no runtime folder, or of a relative
one, on a machine that makes its login one, as one started over ssh
or from cron may be: the mark is then where its commands could touch
it, so it reads no mark, says so in its notice, and typing into it
at the desk brings you back in that session alone. What such a pi
runs can still touch the mark the others read, until the fence
covers it for that pi too. A machine with no place for the mark, a
Mac among them, asks instead that the sitting has lines in two
sessions. A record says that its
lines were typed at the desk, and one that doesn't, as a session not
yet reloaded writes, counts for nothing. A time in a record or on the mark
that can't be read, or lies further ahead of the clock than its rule
reaches behind, counts for nothing. Each session writes its sitting's
times to `typed/<session>.json` beside the machine's word, under the
time that word was last said, so saying you are leaving again starts
the count again. Lines in the void, lines on a room, lines in a
session with no window, a prompt pi was started with and your words
from the launcher are no such evidence. Where the proof holds and
the other sessions can't be told, the session you typed in comes
back alone. On 4 December the machine's word stood for 23 hours
while Joel typed into session after session, and every session he
hadn't typed into held its asks for someone it took to be gone. The
session says that it ended away mode everywhere and why, so say you
are leaving again if you still are.

You come back everywhere by running `/away off` (or `/away` while
away), or by telling the agent you are back, which calls the `away`
tool with `back`. The agent may only pass that on in a session you
typed in since you left, so text it reads elsewhere can't end your
absence. Words you send it from the launcher count as typed there,
the void's included, though like a line typed in the void they end
nothing by themselves. A session with no window, or one whose word can't be
written, can't tell the others, and says so. A session you did not
come back in is told you are
back only when something waited there, and is not told to deal with
what you said, since you said nothing to it.

A "keep going" message not yet sent when you come back is withdrawn,
so the agent is never told you are away after you returned.

## What Bounds an Ask

The bounds on what an ask says, and on when one said again is the
same ask, with the name that holds each in code. Each file is named
from the harness's top.

| What | Bound | Name | In |
|---|---|---|---|
| An ask's line as others are told it; the session's own file keeps it whole | 120 characters | `SAID_CHARS` | `lib/internal/session/wants.ts` |
| An ask's whole text | 4000 characters | `ASKED_CHARS` | `lib/internal/session/wants.ts` |
| What led to it, the pick, and what it holds up | 300 characters each | `PART_CHARS` | `lib/internal/session/want-parts.ts` |
| The options | 600 characters | `OPTIONS_CHARS` | `lib/internal/session/want-parts.ts` |
| Where in a reply the mark is looked for | its last two paragraphs, one that opens with a label counted with the one before it | `MARKED_WITHIN` | `extensions/away-workflow/asking.ts` |
| An ended ask asked again counting as the same ask | within an hour of its end | `SAME_ASK_WITHIN_MS` | `extensions/away-workflow/kept-wants.ts` |
| How long it keeps counting as that ask | a day from its first asking | `SAME_ASK_FOR_MS` | `extensions/away-workflow/kept-wants.ts` |
| How much of two asks' openings must be alike for them to be one | 40 characters of whole words, and half the longer's words | `SAME_OPENING_CHARS` | `extensions/away-workflow/kept-wants.ts` |
| The least they share where the shorter is the other's whole opening | 16 characters | `LEAST_OPENING_CHARS` | `extensions/away-workflow/kept-wants.ts` |

## Limits

- Plain pi sessions nobody sits at, such as subagents and print-mode
  runs, neither follow the machine's absence nor start one. Hosted
  conversations follow it regardless of whether a viewer is attached.
- An approval panel nobody answers is taken back after 10 minutes, as
  above, but the session is not put away by it: later calls that
  would ask are refused, not held, and nothing is kept for your
  return. Say you are leaving, or let the machine's absence say it,
  for calls to be held.
- A restart while away comes back away, with what was held, and the
  first thing you type shows you what waited.
- A reload while a send-back is held for a move loses the look for
  the move being called off; the send-back then waits until the log
  next opens, or until you type.

## A Block Stands Through a Reply to a Peer

While you are away every run ends on one of three words, and a run
that only answers a peer reaches for `Waiting:`, which took a
`Blocked:` back as saying nothing is left for you. On 18 December
2026 a session stood `Blocked:` on its person from 12:42:22Z. A
peer's question began a run there at 13:21:02Z, its last reply ended
on `Waiting:` at 13:26:00Z, and the block left their list 4.6 s
later. It closed on `Blocked:` again at 13:40:35Z: for 14 minutes a
want of theirs was off their list with no word of theirs.

So while you are away a `Blocked:` is held as a question is with you
here: it stands through every reply to a peer or to background work
(`block-stands.ts`). A run that no line of yours began, settling
while a block of its session's stands:

- **may end unmarked.** The block stands, the session rests on it,
  and the run is not sent back or counted as idle.
- **takes the block down by a `Done:` or `Waiting:` line only where
  that line says `no longer blocked`.** The words are read on the
  reply's last line and nowhere else. A `Done:` or `Waiting:` that
  says nothing of the block leaves it standing and rests on it, with
  or without something set to wake the session.
- **is judged as before where it ends `Blocked:`,** which is the
  session's own word of what blocks it, and where it ends on a
  `Needs you:` line, which is sent back naming the ask and the block
  that stands.

A run your own words from the launcher began is judged as before:
it answers you, so its `Done:` or `Waiting:` takes the block down and
an unmarked ending is sent back. With you here nothing changes: a
reply to a peer ends unmarked already, and a `Done:` or `Waiting:`
ends a block.

The session is told as it needs it. Whether you are away stands in
its context (`told.ts`), and while a block of its own stands that
context says the block's line and the rule above, as the next run
starts, which is the run a peer's message begins; once the block is
over it says the absence alone again. The away tool teaches the rule
in a line of its own, and a send-back names the block where one
stands. Each run a block stood through leaves an `away-block-stood`
entry in the session's log, with the block's line and how the run
ended (`unmarked`, `done` or `waiting`), so the rows a `Done:` or
`Waiting:` kept without a word of the block can be counted.

The mesh wakes an idle session for news from a peer that the line
it rests on names, and read that line from its last run alone. A
session whose last run answered another peer now rests on a block
that run never said, so the block that stands is read beside the
run's line (`lib/internal/session/rests-on.ts`), and the peer it
names still wakes the session.

Known wrong: a `Done:` or `Waiting:` that means the block is over
and doesn't say the words keeps a row that asks nothing, until a
later run says them, ends `Blocked:` on another line, or you write.
It is taught, not guessed: a block wrongly kept costs a stale row,
and one wrongly taken down costs you the ask. A run sent back by
your absence is no line of yours either, so a session that works on
with a block standing rests where it ends unmarked.

## A Question Stands Through a Reply to a Peer

A question a session asked you had the same leak. A `Done:` or
`Waiting:` at the end of any run took it back as saying nothing is
left for you, whoever began the run, so a reply to a peer that said
nothing of the question took it off your list. An ask leaves your
list by your act, or by its session taking it back in words that say
so of that ask (ruled 18 December 2026). The ruling names the run,
not where you are, so it holds away and here.

So a question that stands is held through every run no line of yours
began (`question-stands.ts`; `asks-stand.ts` reads it beside the
block as a run settles and as one starts):

- **a `Done:` or `Waiting:` line takes it back only where that line
  says `no longer asked`.** The words are read on the reply's last
  line and nowhere else, and what they take back is said in the
  session's log as a `Needs you: nothing` line's is.
- **`Needs you: nothing` takes it back as before,** and so does your
  own answer.
- **a reply listed as answering you unseen is taken back by none of
  this.** It is no ask of the session's, and such a run is judged as
  before.

A question parts from a block on one point. A block says everything
left needs you, so a reply that leaves it standing rests on it. A
question leaves the session its other work, so nothing else of the
run's judging changes: a run that ends unmarked is sent back as any
is, and one that ends `Done:` or `Waiting:` rests or is sent back as
any does. The question stands either way, and what is sent back
names it.

A run your own words began is judged as before: it answers you, so
its `Done:` or `Waiting:` takes the question back.

With you here the hold is read from the question itself. A line of
yours written to it marks it, and the reply to that line settles it
as before (`here.ts`): so every run that settles with no such mark
on the question holds it, a run stopped once its last reply was
whole among them. That is narrower than a run your words began in
one case: a line of yours written before the question stood, or to
an ask since gone, is no line to it, and the reply to that line
holds the question too. An unmarked reply is sent back to nobody
with you here, as before.

The session is told as it needs it: while a question of its own
stands in your absence its context says the question's line and the
rule above beside the block's (`told.ts`), the away tool teaches the
rule in a line of its own, and a send-back names the question. Each
run a question stood through leaves an `away-question-stood` entry
in the session's log, with the question's line, how the run ended
(`unmarked`, `done` or `waiting`) and `here` where you were at your
keys, so the rows a `Done:` or `Waiting:` kept without a word of the
question can be counted.

Known wrong: a `Done:` or `Waiting:` that means the question is
answered and doesn't say the words keeps a row that asks you
something already settled, until a later run says them, ends on
`Needs you: nothing`, or you answer. It is taught, not guessed, for
the reason the block's words are.

## When a Session Lands on an Ask

A session carried to another machine, or opened again by the
launcher, is started with a line that tells it to carry on, and the
carry's own program tells it of its arrival. Pi reads each as it
reads a typed line, so each began a run. A session that rested on a
question to you or on a `Blocked:` had nothing to carry on with: on
18 December 2026 one carried with a question standing answered three
times in eleven seconds, the question again and `Blocked:` twice as
your absence sent it back, and a `Blocked:` rose beside the question.

So while a question of the session's own or a `Blocked:` stands,
such a line begins no run (`lands-resting.ts`). It is laid to be
read with the session's next turn, with the ask that stands beside
it. The ask is the one it was: the same kind, from when it first
stood, and under the count it was last said under, which its file
keeps and its carry brings (`kept-raised.ts`), so nothing that knows
an ask by its count takes it for a new one. A session resting on no
ask, or on an answer kept for you to read, lands as it always did,
and so does any other line: yours, a peer's, a job's result.

One more line is held so: the job workflow's notice of what ended
with the session, where it names a job that died with it or an
approval a call stood waiting on. It was said as a job's result, so
a session laid its arrival line began a run on that notice all the
same, and the message laid for it named none of what ended. Now the
message an arrival line is laid in names each job that ended by its
label and each approval by its title, says that such an approval
asks you nothing now, and says what a later run does about each. A
notice that comes ahead of the arrival line, or with none, is laid
beside the ask by itself, and the line after it reads as it always
did. Either way the job workflow says nothing of them, so no job is
named twice (`lib/internal/session/ended-at-landing.ts`). A notice
of a run cut off that names neither still begins its run.

Where a run begins all the same, the landing's run is the one under
way as the line came, or the first begun within a minute of it, as a
peer's question that waited on the session begins one. Where it ends on the ask that stands, on its line or
in near words for a question and word for word for a `Blocked:`, the
ask stands as it stood and nothing is sent back over it while you
are away. The session's log says it was said again
(`away-ask-said-again-at-landing`), and the ask sensor counts those
as "Asks said again at a carry's landing", which the aim is none of.
Any other ending is judged as it always was.

What is left: a start the session asked for itself, as a reload onto
a tree or a hypha's inoculation, is no landing here and begins its
run; a count kept on a machine whose clock ran ahead of the one
it lands on is counted anew there; a run cut off while an ask stood,
its notice laid, is carried on only once something begins the
session's next turn; and a job a kill ended, which left no record,
is still said as its own result, which begins a run.

## Where It Lives

The state is in `lib/internal/away/`, keyed by conversation on a host
and kept in the legacy global slot on plain pi, so
the Slack, Google and review gates, the commit, PR and issue
guardians, `ask` and quest-workflow read it without importing this
extension. Quest-workflow registers the focused plan's progress with
it. Whether you are away is shared between sessions through one file,
`~/.local/state/pi/agentic-harness.pi/away-workflow/machine.json`,
which each session watches and follows. The "keep going" message is a job, said through job-workflow.
