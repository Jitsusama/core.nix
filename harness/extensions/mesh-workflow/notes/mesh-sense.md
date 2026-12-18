# `mesh_sense`

`mesh_sense`: set up a receptor that watches (monitors) a pull
request, Slack, a calendar or a call, asking for word of something
outside the machine rather than polling it (`lib/mesh/sense.ts`,
`lib/mesh/sensed.ts`),
as Joel asked on 4 December for "anything that we are tempted to
poll really that is some sort of media from outside of the
system". `want` says a sense, a unit and its terms in mycelium's
grammar, as one entry of kind `sense` in the presence's `wanting`
list, where the node's receptors read it; `drop` takes it out.
A term may hold a count or a time to a range (`FIELD=70..`,
`FIELD=..70`, `FIELD=50..70`), and `into=FIELD` asks for word once
as FIELD comes into what its term names, where `on` tells each move
while it holds: a count that moves at every reading, as how full a
disk is, would else be a line at every reading. The tool's words
show both, and `lib/mesh/sense.ts` refuses an `into` naming a field
with no term of its own, as the node does.
Which sources and fields there are is the node's to judge; the
tool's own words name the two it was told of, a change
(`changes/HOST/OWNER/NAME/NUMBER`) and Slack (a channel, a
thread or one person's mentions, with the fields `latest`,
`replies` and `where`, which the node holds to pointers: it
tells no message's text, author or channel's name). They name a
calendar too, as core's reader says it (its
`modules/google/senses.json`): the calendar whole
(`calendar/WORD/events`, with `events`, `underway`, `soon`,
`waiting`, `moved` and `change`, the last so a cell that works on
new meetings is told of no move that makes none) and one meeting
(`calendar/WORD/events/ID`, with `starts`,
`ends`, `state`, `guests` and `answer`), in times, counts and fixed
words, never a meeting's title, a person or its place. Beside it
they name `calendar/WORD-near`, with `near` and `since`: whether a
meeting is on or starts within ten minutes and nothing else, the one
unit of the calendar a machine's table lets leave it, so a cell on a
cloud machine can hold what would interrupt a meeting without being
told a count, an id or a time of one. `near` is `unknown` where
the calendar couldn't be read or Google has gone unheard, and the
words tell a cell to hold to that as it would to `yes`: the cell is
on another machine and can't see that the reader stopped, and the
laptop's own meeting gate counts a calendar that doesn't answer as a
meeting near. They name the mail, as core's reader says it (its
`modules/google/senses-mail.json`): the mail that wants the person
(`mail/WORD/inbox`, with `waiting`, `latest` and `thread`), one sort
of it alone (`mail/WORD/sorted/SORT`, the same fields over what a
writer sent, a list's, a program's or a meeting's notes, reaching
the unread mail Gmail didn't mark important, so a cell that works
on one sort is woken by no other; it is named beside the inbox and
not beneath it because the node tells a sense every unit beneath
its own, which would tell each sort to a cell that keeps the whole
inbox) and one
conversation (`mail/WORD/threads/ID`, with `messages`, `latest`,
`from` and `state`), never who wrote, a subject or a word of one.
Joel asked for his mail to be sensed on 16 December, and anyone at
all can write to him, so the words say beside the unit what the
cell told may do: read it and tell him, and nothing more from a
mail's own words, reading the body through a subagent that holds
only the mail's read. The limit is said there because those words
are all a session knows of the unit, and no cell stands by to say
it. And they name
the calls a machine writes down, as core's reader says them (its
`modules/call-transcripts/senses.json`): the calls whole
(`calls/WORD/calls`, with `underway`, `latest`, `ended`, `summed`
and `sort`) and one call (`calls/WORD/calls/STAMP`, with `starts`,
`ends`, `state` and `sort`), `sort` saying a Tuple call from one
held at a meeting of the calendar, which is not proof of a Google
Meet, never a word of a transcript, which the cell told reads on
the machine that holds it. Joel asked on 6 December for receptors to
be "the one avenue to get live updates on delta prs, github prs,
slack messages, calendar events, transcription transcripts, call
transcripts". A unit is
matched letter for letter against what the machine's node
senses, so the words say a change's host as the node knows it
(`github.com`, and `delta` for World). The node judges a
want at its next gathering, so `want` waits up to 45 seconds
for its record: one the node refused or ended is said at the
want, with why, where it once came only as a later wait's
result (a host misspelt on 6 December read as taken for a
minute), and lowered again unless the node says the refusal
can pass, below; one it says nothing of in time is said as
not yet judged, and a wait that failed is said with why. A
node that keeps the tray and can't wait on it is read in the
wait's place, a quarter minute apart. A wait already under way
asks past the record meanwhile, so a refusal is said once, at
its want. The words
a session reads before it loads the tool name Slack too: the tool's
line in the index of tools to load, and `mesh_send`'s line. A
sense waits on no person, so it is never the presence's `wants`,
and it is kept across a start. `read` shows each sense with the
node's record of it, read through `mycelium sensed`, which answers
only for the asking session and goes through the worker socket on a
room. The command is a child of pi itself, whose sessions share
one process on a host, so the tool sets its `PI_SESSION_ID` to
the session asking, and the node answers for that one; where no
session can be named the command is handed none. `wait` runs `mycelium sensed --wait` as a background job and
says the record that changed as the job's result, since a
receptor's word starts no turn unasked. What is shown is held to
the grammar's letters and framed as outside data. Where no node
answers for the tray the tool says so, and that the cell must look
itself. A wait whose node stops answering under it, as a node that
restarts does, reads the tray a minute apart until the node answers
and is then asked again from what the node holds, each restart
counted anew. Where the node answers none of sixteen reads running,
leaves sixteen waits running unanswered, or the wait's own time
passes first, the session is told once that the wait is gone and how
to lay it again
([`extensions/mesh-workflow/tools/sense-cut.ts`](../tools/sense-cut.ts)).
Where a node keeps the tray and can't yet wait on it (a wait
refused twice running, each at once beside a read that answers),
the wait reads again every quarter minute until there is word or its
time passes.
A `wait` that names no `seconds` has no end: it asks its node an
hour at a time under the one job, an hour passing starts no turn,
and a move carries it as `still`. One that names `seconds` ends
then and says so, for a session with something to do at that time.
It lasts 55 minutes at most: one asked for longer, up to the hour
its node allows, is cut to that and its answer says so, since a
wait that ended at the hour woke its session a moment after the
model's cache of it had gone, to write its whole context again
([`extensions/mesh-workflow/tools/sense-words.ts`](../tools/sense-words.ts)).
A move or a start again carries the seconds it was asked for, and
it ends when it was first due: its time passing then says those
seconds and how long ago the session started again, never only the
seconds left as it was taken up, which read as a wait cut short
(`noWord`, in the same file).
A wait keeps, for each want it has read, what each unit held in the
fields the want asks of, as a digest, and a move or a start again
carries that with it. A node that takes a want anew, as after its
session's pi began again or the node lost what it held, tells how
each unit stands and names nothing as changed: that ends the wait
only where a unit holds something else, so a start costs no turn
and no move made meanwhile is missed
([`extensions/mesh-workflow/tools/sense-carried.ts`](../tools/sense-carried.ts)).
The session's log keeps the same digests, written when they differ
from what it last kept, so a wait laid after a start that carried
none, as when the last ended on word just before, says nothing
either where nothing moved (`keepStood`, in the same file).
A watch another extension runs, as of a change's checks, asks
through the session's sense watcher ([`peer/sensing.ts`](../peer/sensing.ts),
`lib/mesh/sense-watch.ts`), which says a sense of its own, marked
as a watch's, and holds one wait on the tray for every such watch.
The watcher ends with its load: as the session shuts down or
reloads it lowers what it said and each watch looks on its own
clock again, and a watch's sense a killed process left standing is
lowered as the session next starts.
The tool works on the senses the conversation said alone. A
watch's sense is told by its watch's own job, so the tool neither
lists it nor drops it, a record of it ends no wait, and `read`
says only how many such senses stand beside the conversation's. A
line a watch holds becomes the conversation's own when it says it
with `want`, under the id it has, and then stands after the watch
ends; the answer says how its record stands, since a wait under
way has asked past it. A sense the conversation drops while a
watch still goes by it, one it took or one the watch joined, is
given back to that watch rather than lowered, so the watch hears
on. An answer holding only watches' records spends none of a
wait's asks, and a want refused at the cell's cap says how many
senses are watches', which the tool doesn't drop.
`sources` asks the machine's node what may be sensed there
(`mycelium senseable --session ADDRESS`, read by
`lib/mesh/senseable.ts`): every source in brief with the units of
the machine's table open to the cell that asks, or one source in
full, by its name or by words of what it says of itself, with the
shape a unit of it takes and each field. Joel asked on 18 December
that every source be "filterable, discoverable, and easily connected
to any cell that needs it"; the tool's own words name each source by
hand, so a source a machine's table came to say was one no cell
could find, and a cell learnt which units were open to it by being
refused one. The node answers from the table it runs by, so a new
source shows with nothing here changed. What it says is the
machine's own configuration, held all the same to names, units of
the source and one plain line a sentence before it is shown. Under
the sources it says what the machine's sessions want and are refused
(the node's `unmet`): each source wanted, one nothing there says
among them, by how many sessions want it, with the senses of a unit
shut to their session or of no shape and each field its source lacks.
Joel, the same day: "we need the receptor to grow to what is needed".
A source named is said with what is wanted of it alone, and one
looked for that nothing says is told who else wants it. A node
of a build from before it answered is said so, and the tool's words
are then all there is to go by
([`extensions/mesh-workflow/tools/sense-sources.ts`](../tools/sense-sources.ts)).
Loaded on demand.

The tool loads on demand, so a session is led to it by three
things alone: its line in the index of tools to load, the line
`mesh_send` says of it, and what a search of tools matches, its
description. Its own line and its description's opening carry
the words a person asks in (receptor, watch, monitor, pull
request, PR, Slack thread, meeting, calendar, mail, email, call), and
`mesh_send`'s
line says receptor,
monitors, pull request, PR and Slack, after Joel wrote on 11
December that he found it "very hard to tell cells to setup
receptors": a search for "monitor a PR" had loaded another tool.
The review skill names it too, so a session handed a change loads
it by reading the skill. Every want the node refuses, a change's or
Slack's, ends at `want` and at `read` on where a unit is opened: the
table of senses a machine's node starts with, a cloud machine's as
the person's own. The session is told to check the unit's spelling,
to say once to the network, as a need, that the realm's cells should
be told of it, so whoever keeps the table opens it, and to read the
unit itself until then. It once sent the session to the person's
steward to hold the watch in its place, which made one session the
road for every refused unit; Joel, 17 December, of a cloud session
refused his mail and sent there: "how many times do I need to say
that cloud machines need the same level of access?!". A wait's word
is kept short, so its word of a refusal ends on saying that `read`
says the way on.

A want the node refuses only as things stand is kept
([`extensions/mesh-workflow/tools/sense-refused.ts`](../tools/sense-refused.ts)).
The node says `shut` on the record of a sound sense whose unit no
row of its table opens to the cell, whose cell's fence it can't
tell, or that the machine that made it shuts, and judges every
sense a presence holds again at each gathering: as a presence
changes, as its table's file is rewritten, as its maker opens a
unit and as it starts. Until 18 December such a want was lowered
at its answer, so once the table was opened nothing asked again
and the cell read the unit itself for good; Joel, that day, wants
every source "easily connected to any cell that needs it". So the
want stays in the presence, one of the 64 a cell may hold, and
`read` shows it as refused for now with the node's reason. The
cell keeps which wants it was told stand so: the same refusal at a
new number, as a node that started again writes it, ends no wait,
and the first record that says the want taken ends one, or is said
at the next `read`, once, as taken now that its unit is open, with
what the unit holds where the node has read it. A wait on wants
refused for now alone stands, where one on wants that can't change
ends at once. The need for whoever keeps the table is told once a
unit, at its first refusal, and a later refusal, read or want of
that unit says to send none again. Both are carried with a wait
and kept in the session's log beside what the units held, so a
start again wakes no cell for a refusal it was told and tells no
need twice. A refusal with no `shut`, as of a line its source can
never answer or from a node that doesn't say it yet, is lowered at
the want as before.
