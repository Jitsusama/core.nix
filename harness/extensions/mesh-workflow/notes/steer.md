# Steer

The person can speak to a session from outside its window, as
the launcher's Steer box does, through a folder per address
under `$XDG_STATE_HOME/pi/agentic-harness.pi/steer/`, or under
the folder `MYCELIUM_STEER_INBOXES` names where it is an absolute
path. A cloud room's node runs as an account of its own and
writes steers in a folder its lanes' account shares, since they
can't read the node's home. Where the variable names it no session
sweeps it. Where the default path links to it instead, a session
sweeps it as its own, keeping the inboxes of parked peers even
where their presence is missing. Any lane on the room can write
a steer too, as every lane
runs as the same account: a file
renamed into `steer/<ADDRESS>/` as `<unix-ms>-<random>.json`,
holding `{"text": "...", "at": "<ISO time>", "from": "joel"}`
(only `text` is needed), reaches the session going by that
address as the person's own message. That's a turn when idle.
A session at work reads Joel's talk from the launcher, `from`
`joel`, into the run under way once its current round of tools
ends, as typing in its window does (Joel, 26 November). A long
tool holds it that long, but a call that can move to the
background moves two seconds after it, as for a typed line.
The node's words on his word, `from` `person` (mycelium's
swarm `say`), and words naming nobody, wait for the run to end
unless they hold `"now": true` (swarm `say now`). A peer's or
the machine's words wait whatever they hold, so an agent that
names itself never breaks into another's task; the inbox can't
tell who wrote a file, so a writer naming nobody, or naming
Joel, is taken at its word. Only what runs as the person outside
every sandbox can write one: pi itself, the launcher and the
machine's node. No sandboxed command can, since the agent fence
keeps pi's state folder, the steer folder within it, read-only
(a Mac's fence hides it), and the strict sandbox reaches only the
command's own folder and its own cache and temporary folder, and
refuses a command's folder lying in or holding pi's state. So a
forged `from` is the work of something the person runs unfenced,
which could act as them anyway. Either way it reads as the
person asking from outside the window, to
be answered first in a line or two, since the launcher shows
that first answer; a machine's steer says it isn't the person's.
It isn't a mesh message, since peers read those as
another agent's context. The session takes each file by
renaming it, so it's delivered once, and sets one with no text
aside as `.bad`. It settles which folders it watches at every
look, since a hypha's address comes and goes with the hypha
([`lib/mesh/steer.ts`](../../../lib/mesh/steer.ts)).

One word of the machine's doesn't wait for a run's end: what
`pi-carry` tells a session of its own arrival, met in the run
its start began. The node's first words open that run to carry
on, so the word is handed over with no turn of its own and the
run's next round reads it, or the next run where that one ends
first: who carried a session begins no second run. Idle, or
once a run has ended since the session started, it goes as any
machine's word does.

Another is handed over by somebody else where they ask: a
node's word that it regrew the session (`"act": "regrown"`
beside its words, from the machine). It is offered on the bus
to whoever holds the session's own word of what was cut off,
which says the two as one, the node's first
([`lib/mesh/regrown-word.ts`](../../../lib/mesh/regrown-word.ts));
taken by nobody, it goes as any machine's word does. `regrown`
is no act of a steer's: it asks nothing, and a harness from
before it reads the words alone. Once the first look at a
start's inboxes has ended, that is said on the bus too, for
whoever waited on it.

Words can ask no turn at all:
[Words That Ask No Turn](#words-that-ask-no-turn).

A steer that also carries an `id` (letters, digits, `.`, `-`
and `_`, at most 64) opens a talk: what became of it goes, one
JSON line per change with its `at`, into
`steer/<ADDRESS>/replies/<id>.jsonl`, so the launcher can show
it as it goes and keep its history after the session ends. The
stages are `delivered` (with the person's words, `from` and
`sentAt`), `reading` (its step and how long, at most every 30
seconds), `replying` (the reply so far, at most every second),
then `replied` with the whole reply or `failed` with why: the
run was stopped or wrote nothing. A talk read into a run
already working is replied by the first text written after it,
since what follows is the run's own work; one that starts its
run is replied by its first text too, then again by the last
text that run writes when that differs, and a reader takes the
last. A reply so far
is said again only once it changes. A hypha or document that ends
afterwards, before the next talk opens, adds `came`, such as
`{"stage": "came", "what": "plan sporulated", "ref": "PLAN-..."}`.
A replied talk gets `over`, with `why`, once the session moves
on from it: a newer talk to its address is replied (`a newer
talk was answered`), even after a reload or a rollover, or it
ends for good (`the session ended`), when pi quits with no park
or restart in place to bring it back. Its own work carrying on
doesn't count, nor does a reload, a park or a rollover. The
desktop appends `{"stage": "read", "by": "..."}` once the person
has read the reply; no session writes it. A steer that answers
an earlier talk in place carries `re` with that talk's id, and
its `delivered` keeps it. Each line is one object tagged by
`stage`; fields are only added, never renamed or retyped, so a
reader passes over what it doesn't know.
An inbox keeps its talks for 90 days or its newest 500,
whichever keeps more, pruned as each opens
([`lib/mesh/talk.ts`](../../../lib/mesh/talk.ts)).

An answer in the person's own words to an ask its session put
by a reply's closing line
([What a Peer Waits On](what-a-peer-waits-on.md)) is handed to
the session as their talk is: under the same frame, into a run
under way or as a turn of its own, and said on the bus as their
talk, so what the session asked of them ends. The ask takes no
words itself, and only the person's own are handed on: a peer's,
the machine's or a program's under their name reach nothing, as
do a pick and blank words. The window then says the answer came
for a question no longer asked, and its talk, where it has one,
is said failed. A launcher names no raising for such an ask,
since a session that parked with it standing numbers its
raisings anew as it starts. A panel's own ask of no choices
takes its words as before.

The person's own words for a question or a block the session no
longer says, or for a raising it has since replaced, are handed
on the same way and never lost: the session asked again, or
asked something else, before their answer arrived. The
machine's daemon sends an answer with the raising it knows
standing where the launcher named none, so this is the stretch
in which its record trails the session. The peer keeps what
each asking of the session's said, its newest thirty-two, for
as long as the extension stays loaded
([`lib/internal/session/askings.ts`](../../../lib/internal/session/askings.ts)),
and reads what became of the asking they wrote to: `again`, the
same ask said again; `other`, another ask, or one that can't be
shown the same; or `none`, nothing of its kind. `again` is said
only where the line they were shown and the line that stands
are each whole and one ask: a line cut to a launcher's width,
an asking from before a reload or a start, and an ask that
takes more than their words are all `other`.

The frame over the words says which, in the one message the
words come in. For `again` it adds that they were written to an
earlier asking of the ask made now. For `other` and `none` it
asks no answer to what stands: it names the line they wrote to
and the line asked now, where the peer holds them, says their
line is their answer to the earlier ask alone and leave for
nothing asked now, or leave for nothing where no line of the
earlier ask is held, and has the session tell them so in one
sentence. The session is to act on that answer only where
nothing it has learned since they were shown the ask changes
what the ask rested on, and otherwise to act on nothing, say so
and ask anew: they said yes to what they were shown, not to
what it became. A bracket in a quoted line is said as a parenthesis,
so the frame closes once. The talk said on the bus carries the
same (`earlier`), by which away mode marks and ends nothing for
`other` and `none`. Only `again` lifts a pause of theirs: to a
session they hold paused, words for another ask or for none are
handed over with no turn, to read once resumed, and said as no
talk on the bus. Each is written to the session's log as a
`mesh-words-to-earlier-asking` entry with the want and the
raising named, so the three can be counted; a log that can't be
written costs the count and never the words. The talk is said
taken in all three.

An answer that names no raising, for a want that has said one
ask, is taken as an answer to that ask. For a want that has
said more than one under its id, nothing shows which of them
the person read, so none takes it
([`lib/internal/session/wants.ts`](../../../lib/internal/session/wants.ts)).
A pick, and words under the person's name that are blank or not
their own, are then given to nothing: the want stands as it
was, nothing rings, the window says the answer named none of
the asks, and its talk is said failed with why, that it named
none of them and the question still waits as it now reads, so
whoever gave it can show that and offer the ask again. Each is
written to the session's log as a `mesh-answer-named-no-asking`
entry with the want and whether it gave a `pick` or `words`. A
pick for a want that says no ask now is told as one that came
for a question no longer asked, and an answer a peer signed
reaches no want, as before. An answer the machine's daemon
sends with the raising it knows standing, where its asker
named none, names a raising here and is judged as one that
does: this rule sees only what reaches the session naming
none.

The person's own words are handed on all the same, as
`unshown`: the frame tells the session that the line names no
ask of its own, quotes what it asks now, and has it judge by
the words which ask they answer, act on an earlier ask's
answer only where nothing it has learned since changes what
that ask rested on, act on nothing where it can't tell, and
tell them first which ask it took the line for. A bare yes
plainly answers whatever is asked now, so one written to an
earlier ask can still be taken for it: the session's reading
decides, where a count would have. The clock closes the case
it can tell: where what the want says now was first said less
than a minute before their line came, or before their steer
says it was written, nothing shows they read it, so the frame
quotes the ask the want said last before it too and has the
session hold a line that would answer both alike to neither,
tell them which two asks it could mean and ask anew, once.
The words that come next for that want are held to that no
more, whether the session asked anew in place or under
another count, so a bare yes is turned back once and not
again; the words after those are held as the first were. Such
a line is counted with its `asking` as
`unshown-in-the-minute`, once it is handed on. An ask said
again, in place or from beneath another, keeps the time it
was first said. A page's words are told the same and neither
spend that once nor are spared by it. What the minute rests
on is kept with the askings above, so a reload loses it: an
ask the peer first hears after one has no ask before it to be
held against, and words in its minute go on unheld. The words
that come next are spared whatever they answer and however
much later they come, so where the session took the held line
as an answer and asked something else, a bare yes within that
ask's minute is not held. They mark
and end no ask, lift no pause, end no absence and answer no
held row, a look said beside them included; in the log they
are a line the person said from the launcher, as a talk is.
They are counted with the three above, as a
`mesh-words-to-earlier-asking` entry whose `asking` is
`unshown` or, within that minute, `unshown-in-the-minute`,
and never under the refusal's entry. Where a panel
that takes words is what the want says, the words wait behind
it, since the run is held on that panel, and their talk reads
taken meanwhile.

The asks counted are those a want has said on a bus under one
id, the same ask said again in place counting once and one
raised while bound to no bus not at all. They are kept by the
id, so a want that ends and is said again from its old start
has said them still, and in memory: a session that starts
counts from none. The wants a session holds outlive a reload,
so one reloaded onto this rule from before it takes an answer
naming none as it did until its process starts again, and one
reloaded back to before it loses such words of the person's,
said as come for a question no longer asked, until it does. A
block said again in place with another line keeps its raising,
so it counts once however often its line changes.

A steer may instead carry an act ([A Steer's Acts](steer-acts.md)),
and one act comes from elsewhere ([An Ordered Carry](ordered-carry.md)).

A parked session reads its inbox only as it wakes, and `close`,
`carry`, `ordered-carry`, `move` and `resume` wait on it running
(a paused session that parked is paused still, and only a running
one lifts that). So each session, as it looks
about itself every minute, asks the holder of any parked peer
whose inbox holds one to wake it, as a sender does for a message
that would give it a turn ([`lib/mesh/parked.ts`](../../../lib/mesh/parked.ts)).
A pause or stop waits for its next start, since a parked session
has no run to end.

A run a steer ends, by a Stop or by a Pause landing mid-run,
leaves away mode on: the session marks the stop as from outside its
window (`stoppingFromOutside` in `lib/internal/away/state.ts`), so
it is not taken for the person pressing Escape.

## When a Start First Looks

A session that starts first takes its inboxes as soon as a turn
asked from them can be asked, and waits on no clock for it
([`peer/first-look.ts`](../peer/first-look.ts)). Three things
come first. Every extension has started, which pi says by
asking for resources (`resources_discover`), so a turn asked goes
out with the tools each of them settled. The start has read
whether a Pause was left
([Pause](pause.md#left-for-a-session-that-isnt-running)), so the
look takes no Pause from under that read. And no first prompt of
pi's is on its way: pi refuses a second turn beside that one and
loses its words, so where the start was handed words the look is
made as their run starts, as its host hands them on, or as a
plain pi's wait for them lapses
([`lib/internal/session/first-prompt.ts`](../../../lib/internal/session/first-prompt.ts)),
and what waited goes into that run or after it. A start handed
no words, as a wake from a park or a reload is, looks as it
ends, and what waited through the restart is a turn of its own.

Until 18 December 2026 the look was made three seconds into
every start. Four wakes of a parked session by a steer, clocked
that day, each took the steer 2.8 to 3.0 s after its pi was up.

## Words Held as a Seat Ends

Words handed to an idle session while earlier words have yet to
begin their run wait in memory for that run
([`peer/steer-handed.ts`](../peer/steer-handed.ts)). A seat that
ends holding some, or whose pi takes no more, writes each back to
the inbox it came from and stops taking from its inboxes, so the
seat that follows takes it once. A talk goes back as its writer
put it.

The person's answer from away goes back as a talk of theirs, with
the answer's writer, time and talk and none of what it answered
([`peer/answer-back.ts`](../peer/answer-back.ts)): their words to
an ask of no choices under the frame for words written to an
earlier ask, naming the line they were shown, and their answer to a
look as the session was to read it. An answer written again would
answer nothing: their words ended the ask as they were taken and
the look's record says it answered, so nothing of either is undone,
no row returns and nothing rings. Until 18 December 2026 such words
went to a `mesh-words-unhanded` log entry alone and reached no
session. That entry is now left for a disk that refused the file
and for words no steer brought, and says whose they were (`whose`)
by the steer, never by their text.

Each giving back is a `mesh-steer-given-back` entry in the
session's log: the file taken, the file it went back as (`back`),
why, and for an answer which it was (`answer`: `ask` or `look`). The
file given back bears no mark of the node's, so where the next
seat's node knows the word it comes under the harness's header, as
a writer's nobody vouches for, and the session may rest nothing done
in the person's name on it. That take's `mesh-steer-unvouched` entry
names the same file, so an answer given back and taken unvouched is
counted by the two. One function writes a steer back, `givenBack`,
which is where a road through the node would mark the file as the
person's again.

## Words That Ask No Turn

A steer of words with no act that says `"no_turn": true` only tells
its session something, as the launcher telling it that the person
put its ask off. A talk for that is a wake, and its cost, on a cell
at rest, and nobody waits on an answer. So such words are handed over
with no turn of their own, idle or in a run, paused or not, and the
session's next model call reads them, as it reads a mesh fyi
([`peer/no-turn.ts`](../peer/no-turn.ts)).

- **Whose they are**: the machine's, whomever the file claims. A
  file signed by the person or by nobody is read as the machine's,
  and one a cell signed stays that cell's. They come under the
  harness's header, which says they ask no turn, so they are no line
  the person typed: the node is not asked to vouch them, nothing is
  said on the bus as the person's talk, no pause of theirs lifts, no
  move is called off, no absence of theirs ends and no close is held
  for them as a line unanswered. Saying it only takes away, so it is
  believed of any writer.
- **Only as true, only on words**: any other value says nothing and
  the words are a talk. Beside an act the field says nothing and the
  act is taken as it was. Beside `"now": true` the words still ask no
  turn.
- **Kept until read**: handed over, they are a message of the
  harness's in the session's log (`mesh-word`), so a session that
  starts again before any call has read them still holds them. pi
  writes that message only once the turn's results are in where a run
  is under way, and a process that ends inside that turn takes it
  along. So the log keeps the words as their steer comes too
  (`mesh-word-kept`), and a start that finds words kept that no
  message holds hands them over again, before it first reads its
  inboxes: its `mesh-word` says `again`. A reload hands none again,
  since its pi still holds them.
- **Before an ask to begin again**: whoever begins a session again
  and has something to tell it sends the words first, as a steer that
  asks no turn, and then the `again`, to the same address, the words'
  `at` the earlier. The words are kept before the seat is asked, so
  the start that follows hands them over, and on a worker machine the
  run its cut-off notice begins reads both: the notice waits for the
  first read of the inboxes, which comes after. Two files put in one
  millisecond that say no `at` are taken by name, either way round.
- **Heard, once**: the first call's answer that ends without an
  error or a stop has read every such word written before it. Each
  gets one `mesh-word-heard` entry in the log, with the steer's
  `file` and the `id` it gave, so what a session was told is counted
  from its own side, whichever start of it read the words. A steer
  that gave an `id` has its talk say `delivered` as it is taken and
  `heard` then; no reply is owed, so none is said, and `heard` is
  that talk's last word.
- **A parked session sleeps on**: no running session's look and no
  holder in this package wakes it for such words
  ([`lib/mesh/parked.ts`](../../../lib/mesh/parked.ts)). They wait in
  its inbox and are handed over at the start something else brings.

Known and kept:

- A harness from before the field reads the words alone, as a talk:
  they start a turn there, and wake a parked session.
- A node passes on only the fields it knows. One from before
  `no_turn` drops it without a word, so through such a node the words
  ask a turn as any steer's do, and its own holder wakes a parked
  session for them.
- What a parking session tells a holder outside this package of its
  steers says nothing of these words, so keeping such a session
  asleep for them is that holder's own reading of the file.
- A log that can't be written as the steer comes keeps nothing, so
  a process killed inside the turn the words were handed into loses
  them then.
- Off a worker machine the cut-off notice is said as the session
  starts, so words handed over again may be read a round after it.
- A session that takes nothing, as one being carried, is handed
  none: its log is leaving. A talk the steer opened says `failed`
  with why.

## A Room's Wake

A cloud machine's watcher, `room-wake`, lays a steer of words from
the machine, `by` `room-wake`, for each mesh question or answer sent
to a lane: "A mesh message waits for you: ID from FROM (INTENT)." It
was laid to wake a lane whose harness passed such a message by as its
own, which this harness no longer does, so it only points at a
message the mesh hands the session itself and keeps until it is read
([`peer/room-wake.ts`](../peer/room-wake.ts)). Taken as a talk, it
went into pi's queue while a run was under way, mostly after the
message was read, and held the session's own carry as "messages wait
for it". So:

- **A message read**, taken in this runtime or below the read marker
  a start catches up from: the wake is passed by, starting nothing,
  and the log notes it (`mesh-wake-passed`, with the steer's `file`
  and the message's `id`).
- **A message not read, in a run under way**: the words are handed
  over with no turn, as words that ask none are, so pi queues
  nothing.
- **A message not read, the session idle**: the words are a talk and
  start a turn, as before.

Only words of exactly that opening, from the machine, by `room-wake`
and with no act, are such a wake; any other is taken as it was.

## Whose a Steer Is

A steer's file says whom it claims, never who wrote it: anything
running as the person's account can lay one signed as him. Mycelium's
node proves which of his surfaces asked a steer, and lays that on the
line, but the line lies in the same file. So a talk, a resume with
words, an answer, a close and a carry that claim the person are his
only where this machine's node says so at a socket
([`lib/mesh/steer-vouch.ts`](../../../lib/mesh/steer-vouch.ts)).

As a session takes such a file, after it has claimed it, it asks its
node `WasSteered {address, name, sha}`: the inbox's address, the
file's name and the sha256 of its bytes, and none of its words. The
node answers what it laid (`surface`, `at`, `typed`), once for a
steer, or nothing. What the answer is read as:

- **A vouch**: the steer is his, and carries what the node laid as
  `asked`, which is never read from the file. An answer so read is
  said in the log once a file, as `mesh-answer-vouched`: which node
  vouched it (`link`, a worker's on the session's link, or `socket`,
  this machine's own), the `at` and `surface` that node proved, no
  surface where it proved his own login, the `talk` the answer
  names and the `approval` it was given to, where it was given to
  one; never what it answered. So a pick taken as his is read from
  an entry, not from the log's silence. It says the answer was read
  as his, not which ask took it.
- **Nothing**, from a node that knows the word: its words reach the
  session under the harness's header, as a writer's nobody vouches
  for, and its act is not taken; the session is told which act lay
  there. The log says so once a file, as `mesh-steer-unvouched`,
  naming the `approval` an answer was given to. An
  answer so read is turned back as well: it may be his own pick, on
  a steer whose mark was lost on its way, so its talk is marked
  failed, with a why that says it still waits and to answer it
  again, and his list never reads a pick as taken that no session
  took. A close or a line so read is dropped, and only logged. An
  answer that names no talk, as a to-do he marks done is steered,
  has none to be turned back under. On a worker, until every answer
  of his names one, it is read by the name its file claims, as
  before a worker's node was asked, and logged with a `read` of
  `by-name-no-id`: a file laid by hand there can so still answer in
  his name, as any could before, but his own done is never dropped
  unsaid. At home such an answer is not taken, as it never was.
- **The word refused as unknown**, by a node from before it, or a
  machine that names no node: the steer is read by the name its file
  claims, as before the word. The log says so once a session.
- **No node answering** within `NODE_PATIENCE_MS`: read by its name
  too, said once a file. A node that says nothing can't be told
  older from newer, and one restarts at each update, so a no there
  would turn his words away where no node holds the word yet.

Reading by name ends in a later change, once every node of his
holds the word: from then silence and a refusal of the word are a
no as well.

A stop, a park, a pause, a bare resume, a fill and a move ask
nothing and are taken from anything of his account: a line or a
window undoes a stop and a park, and a cell may hold and wake a
session anyway.

One move does ask: a move to plain pi of a session with no screen of
pi's. The window that shows such a session is not pi's, and the move
takes it out of that window and onto pi's screen in its hold
(`host/tender/`), so it is taken only on the node's vouch, and one
the node didn't lay is told to the session as an act not taken. A
rollback's release asks the node to steer its moves for that reason
(`host/cutover/node-told.ts`): run from the person's own login, the
node lays each and such a session takes it; run from an agent's
process, the node refuses the person's name, the release writes each
inbox itself as it did before, and says which it told so.

A session on a worker asks its node too, on the link that holds its
presence ([`lib/mesh/worker-link.ts`](../../../lib/mesh/worker-link.ts)):
a worker socket answers a steer's mark only on the connection that
holds a presence going by the steer's address, since a pi and the
commands it runs are one account there. The four answers read as they
do at home, and a refusal that the connection holds no such presence
is nothing. A link that holds no presence yet, as while it opens at a
start or after a drop, never said the ask, so the session says it
once more a second later; a link that still holds none reads as no
node answering.

That holds only until the link's node has answered for one steer, with
its vouch or with nothing. From then the node is known to hold the
word, so its silence is no longer an older node's: a steer it doesn't
answer for within a second is asked again, three times in all, and the
first answer to any of those asks is the one read, since a node
answers once for a steer and a late answer to the first ask holds its
vouch. One still unanswered is not taken: its words go under the
harness's header, which says the node didn't say, and the session is
told which act lay there. It is asked again first because his own pick
turned away on one slow answer is an answer of his not delivered. An
answer so left is turned back as one the node says nothing for is.

The mark a worker's node answers is laid by the end of its link with
the machine that made the worker, for a steer that machine's node
proved his, before that end writes the inbox. Known and kept: on a
worker whose node knows the word, a steer of his that reaches the
inbox with no mark reads as a writer's nobody vouches for. That is
one that crossed a link with another machine than the worker's maker,
one the far node didn't prove his, and one whose mark the worker's
node gave its link's end no answer for in two seconds.

## A Line a Page Said

A page is the one surface that proves no key of the person's: the
node is told only that the program that takes a page's words asked.
So a steer whose surface is `page` is still his words to the
session. It starts the turn, ends what the session asked of him and
comes under his frame, which says a page said it; so does a page's
answer to a look. It is no line of his for who is behind the session
([`lib/internal/session/person-behind.ts`](../../../lib/internal/session/person-behind.ts)):
nothing is posted, approved or merged in his name on it alone. A
line he types in the session's window, or at a terminal program of
his, counts as it did, beside a page's line or without one.

Where his writing holds something back for his word, a page's line
still counts, since it may be his: a hypha's seal is held as his,
a hypha made in the session names him as its asker, and a hypha a
start made is kept at a quit (`personWroteIn`).

A steer is a page's where its node vouches that surface. Where no
node vouches and the steer is read by its name, the `asked` its own
file bears is believed for this one word, since saying it only takes
away. Known and kept: a steer read by its name whose file names no
surface reads as his own line, a page's among them where the words
reached the inbox unmarked.

## An Answer Kept Before It Was Handed On

The person can answer an ask while its session can't be reached: its
node is off, or it is parked. The machine's daemon keeps the answer
and hands it on once the session can take it, and the steer's `at` is
that handing. So a kept answer read as a line typed the second it
arrived, and one kept for hours would be acted on as fresh. It is
their word of the second they gave it, for what the ask showed them
then ([`lib/mesh/steer-kept.ts`](../../../lib/mesh/steer-kept.ts)).

Only the daemon's kept handing lays the word,
`"kept": {"given", "since", "hash"}`, on a steer that claims the
person: `given` is the second the answer was given, as an ISO time;
`since` the `since` of the ask their row showed; `hash` the daemon's
sum of what that ask said, which the harness reads past. `since` and
`hash` are left out where the keep has none. A steer with no `kept`,
or whose `given` reads as no time, reads as it did before the word,
and so does one that reached its session no more than ten seconds
after it was given: that is a steer handed at once, give or take two
machines' clocks.

Past that, their frame says so after who asks: that they gave the
answer at that second, how long before it reached the session and at
which second it did, the ask it answered by when that ask began, and
that it is their word of that second and no line typed now, to weigh
as any yes of that age. Both seconds are in the line the session's
log keeps. The frame still opens as it did, so whatever reads whose a
line is reads it as theirs: a page's where a page said it, a
program's where it opens with the harness's header.

The daemon judges whether an ask changed, by its sum, and hands on no
answer to one that did. So where the `since` the steer names is not
the one in its `want`'s id, the ask was said again in the same words,
as a session that started again says it: the frame says that as a
fact, with both seconds, and that it is still their answer. The
harness makes no sum and refuses nothing for a moved `since`.

A pick reaches its ask alone, with no line of theirs to frame. Where
an ask took a kept answer so, a panel's or a gate's pick or an answer
to a look, the session is handed a message of the harness's with no
turn of its own, which says the same seconds and to stop where what
the answer acts on has moved since
([`peer/steer-kept-told.ts`](../peer/steer-kept-told.ts)). It follows
the ask's result and is not that result, so what a gate held has run
by the time it is read.

A row held for the person's word is the gate a kept yes passes after
a park, and its take tells the session of the pick in a line of its
own, which starts the session on the act. That line says the same
words after its own, so the session reads the yes's age before it
makes the call again, and the message that follows is not said for
that take. Whatever tells a session of an answer reads the words
from [`given-by.ts`](../../../lib/internal/session/given-by.ts), and
the row's teller is
[`lib/guardian/held-through.ts`](../../../lib/guardian/held-through.ts).

Known and kept:

- A node from before the word drops it from the steers it relays, and
  the daemon's kept handing has yet to lay it. Until both do, the
  frame, the row's line and the message all read as they did.
- A gate whose panel stands, drawn or said with no screen, runs its
  call at the pick, and nothing is refused for an answer's age. So
  nothing can be read before that call, and its age comes in the
  message that follows.
- A look's pick is told in a sentence the review tools read back
  whole (`lib/mesh/looks/picked.ts`), so its age stays in the message
  that follows. So does that of a question's pick, whose message is
  read beside the question's own result, before anything is done on
  it.
- A row's line told by a load from before this says no age, and the
  message that follows then says it.

Nothing else of a steer moves: its `at`, the order it is taken in,
what its talk and the bus say of it, and every row, count and bell
are as they were.
