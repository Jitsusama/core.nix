# `show_person`

`show_person`: point the person at something to look at (a pull
request, a page, a file, a diff) rather than open it, or ask them
something with choices at the session's own window.
Each look is a file of its own in
`~/.local/state/pi/agentic-harness.pi/looks/` (`lib/mesh/looks/looks.ts`),
naming its session, what it is, what happened, why it matters to
him, the act on his button, and what follows each choice, which
the launcher shows and marks opened or cleared. The record keeps
version 1's why and ask too, made from those, for readers that
read only them. A look is refused that names a message's or
hypha's id, a session's address, a path or code, or runs past its
limits, since he reads it hours later without the agents' context.
A look of any kind at a change the session or its hypha proposed
is refused too, since he reviews no change his sessions put up
(24 November). What was proposed is read from the session's log and
from a record kept per hypha beside the looks, written as
review_offer says each proposal on the bus, so a rollover, a /tree
or a codemode proposal is still caught; URLs are compared by case,
scheme, `www.` and `.diff` or `.patch` alike
(`lib/mesh/looks/own-changes.ts`). Since a hosted conversation
keeps only what came after its last compaction, the change's host
is asked too, over the bus (`lib/internal/session/authored.ts`),
answered by the review integration: a look at a web address is
refused when the account signed in to its host wrote the change,
which every session proposes under, so one opened with
`gh pr create` is caught as well. It is refused when the host can't
say who wrote it, and a pull request look is refused when nothing
answers within 20 seconds. Nothing here removes a look. A refusal
is answered with "Nothing was added." first and the refusal after
it; one for a part the look lacks or says another way than it is
laid out (its title, what happened, why it matters, its act, its
choices and what follows them), for running long, for naming what
he can't place or for what it opens ends on the call that takes
the look, naming the part to change, and one for a session's own
change ends on the calls that review it; where this pi keeps no
look list, or a taking back finds no look, the answer says who to
tell or what to send. The refusals of a look said in its first
form, which no session says through the tool, end on their rule.
Each refusal leaves a line in its hypha's `harness.log`,
`show_person refused:` and the refusal's first clause, which holds
the rule and no word of the look, so which are met most can be
counted (`tools/look-refused.ts`). The line is written when a run
ends, never before the answer, and a refusal met again before
then adds to its line's count; a hypha whose log can't be
written is tried once a run, so a held lock costs the run's end
one wait, and a session on no hypha leaves none. A look whose
every choice says only when or whether to begin (Tonight, Not
Yet, Go Ahead) asks his go, and work he asked for needs none
(Joel, 13 December 2026: "you don't need my go for shit on the
move"): it is refused, and the call it ends on names the two ways
on, a `stake` of one sentence saying what he would notice or what
can't be undone, read after why it matters and within its bound,
or choices that each name what they do. One kept for its stake
leaves `show_person passed: a look that asks his go, by its
stake` in the same log, so how often the rule is passed by is
counted beside how often it refuses. Known wrong: it reads the
choices' words alone, so a go asked in other words passes, and a
real choice said as Yes and No is sent back to name each. A
question the ask tool parks is kept in the first form, by its own
options, and is left alone. A look
says whether it `asks` for
something back: it does when it has choices, wants his own words,
or has an act other than Just See, and a look kept without the
field counts as asking. A look with no choices may say which of
the person's kinds of notice it is, as `noticeKind`: `important`,
`interest` or `none` (`lib/internal/session/notice-kind.ts`),
named apart from `kind`, which is what the look opens. Important
is only what they will meet today without looking for it and
would otherwise be surprised by; a thing they may try when they like is
interest. One that says none is read as interest. A look with
choices needs the person, which is read from what it is and never
said, so a kind said with choices is left off and the answer says
so. Each names its `cell`, its session's own
address, which no other session on its hypha shares, for the
launcher to read the cell it leads to rather than search every
session, which it doesn't yet; the cell stays once that session
ends, and the launcher's agents daemon is to lead an ended cell to
its hypha's own session. Pointing again at the same
thing, from the session or another on its hypha, replaces the look
in its place, naming the cell of the session that pointed last,
the older one's id and time kept: a pull request's tabs, a diff of
it and a fragment fold to the pull request, a page's fragment to
the page, and looks given the same `thread` fold whatever they
open; titles never fold, and any other look folded resolves as
"replaced". A look standing, waiting or opened, at a change
resolves itself, with `how` and `resolvedAt`, when a session
merges or closes that change through `review_offer`; its session,
or a later one on its hypha, takes it back with `withdraw` once it
no longer applies ("taken back"); and it goes when its hypha
concludes or retires ("its hypha ended"), as that session ends it
or, from any session, within a minute. A look that asks nothing
back resolves as "seen" within a minute of the person opening it,
and carries an `expiresAt` a day after it was pointed at: past it,
a session of its own or of its hypha marks it `expired` and tells
its agent which went ([`looks-clock.ts`](../looks-clock.ts)). A look that asks for a word back names its `choices`, at
most four short labels, kept as `choices: [{value, label}]`; the
launcher answers it with the steer act `answer` (see [A Steer's Acts](steer-acts.md)), and the
session resolves it ("answered: <label>", with `answer` and
`answeredAt`) and tells its agent what he picked. A look pointed
at again keeps its id and its place, so its record counts which
showing it is (`raised`), and an answer naming the showing it
read is taken by no later one. One look is laid by no session's
call: the row a review held for the person's say is shown on
([`held-review.ts`](../tools/held-review.ts)), which the
review integration asks for over the bus
(`lib/internal/session/held-review.ts`) and the mesh words itself.
Each of its two choices carries a `bid`, the change and `post` or
`decline`, in the look's file and on the want a machine with no
launcher raises; the person's surface asks their node to keep that
as their bidding before it tells the session of the pick
(`lib/mesh/biddings.ts`). `show_person` takes no bid, so a
session's own words never dress a choice that posts. A session carried to another
machine takes its own standing looks with it: its done file names
the newest sixteen, and arriving writes each into the looks folder
there before its log is placed, as a record of a look's own parts:
held to what a presence would say of it across machines, to words
drawn whole, to an id of a look's shape, and to the carried
session's own hypha and cell (`lib/internal/carry/looks-along.ts`).
A session whose log rolled over into a fresh one holds the looks
it pointed at before as its own: its start on the fresh log
writes each one still standing over to name its new id wherever
it named the earlier one, its own id and place kept
(`lib/mesh/looks/handed-on.ts`). That is its session and cell; its
address, where the session signed as itself; and what it opens,
where it is a look at the session's own window. So it says them,
takes them back, replaces them and carries them as any it pointed
at since, and a question it parked before the roll is taken back
as it carries on, as one parked since is, where the handing on has
landed by the turn that carries on; a turn that begins before it
leaves that question standing, as the taking back is tried once.
The start does not wait on this: the folder is listed off the
thread, each look's file is read again as it is written, so one
he answered or cleared meanwhile is left as he left it and one he
only opened is handed on opened, and only the session's first
word of its looks waits. A look that can't be read or written
over, as one whose file reads torn can't, stays the earlier
session's and is tried again each minute while the session runs
on this log, by its looks clock, and stays for good once the log
rolls over again; so is every look where the folder couldn't be
listed. The session is told how many stayed, or that none could
be read, once, and of each later try that made any its own, in
messages that begin no turn, where it still stands once the
handing on ends. A try lists the folder, its names twice, and
reads and writes each look still left, on the thread; none is
begun while one is out, and none once a try finds no look left.
One out as its clock is replaced still writes, and says nothing.
A fork takes none of its source's, though it copies a roll's
record from a source that rolled over: its log's header names
the log it was made of, not the one that rolled. A look pointed
at after the roll, by the earlier log opened again, stays that
session's, though one it points at again in a place from before
the roll keeps that place's time and is handed on again at the
fresh log's next start, or at its next try while any look
stays. Nothing is handed on where the roll's record says no time
or the log no header, nor to a hosted conversation holding only
the kept view of a log that rolled over, whose record there
names the log itself. The look on the machine it left
resolves, as "its session ended", once a turn of that machine's
looks clock, at most one every five minutes, hears the session's
presence on another machine say it; the carry's own leaving takes
none. A carry closes its session on the machine it leaves, which
that machine then hears as it hears any ending, so the clock asks
the carry's records before it takes a look of a session found gone
or unheard ([`closed-here.ts`](../../../lib/internal/carry/closed-here.ts)): where a carry closed the
session there and nothing has started it there since, the look
stays, whether the session runs elsewhere or its carry failed and
it waits to be opened again. Only another machine's word takes it
then: that the session ended there, or that look said as its own.
A session that left by a carry and arrived there again is heard,
until it says anything there, only by its closing as it left, so
an ending said before its newest arrival takes no look either.
And records that can't be read say nothing either way: the look
waits for a turn that can read them.
What that costs: a look of a session carried to a machine this
one never hears, or whose failed carry nobody opens again, stays
until he clears it, as every look that would go on an ending
does while the folder of every hypha's scratch is there and
can't be read, or any name in it, a hypha's or not, or the
handover in one can't be searched, whichever hypha the session
was on; a look whose session's own carry left a record that is
there and can't be read stays as long. The clock says which
folder or file it is and the kernel's code: for a look refused
for want of a right, the folder that can't be searched, and a
long path by its end alone; and this machine's record of its
name, which the asking reads first, by that name. It says each
once a day for the sessions a process opened in one folder, and
once more after a reload: on the screen of the session whose
clock met it first, and in a host's journal. Past eight such
places in a day it says only that more fail, and the places
take turns: each day's free ones go to those past the one it
last named, in the order of their names, so one left unnamed
is named when its turn comes, and after a reload the turn
starts from where the day puts it. The machine's
record it says
whatever that count, four ways it fails in a day and then only
that it fails in more. Each turn
lists that folder once for each session whose look is about to
go. A look just
written by an arrival is ended by nothing another machine said
before it was written, and counts as unheard only ten minutes
after. On a machine
whose node names a worker socket, as a cloud room's does, no
launcher reads its look list, so each look is also raised as an
approval want with its choices, or one saying it was seen, and so
crosses in presence to Needs You ([`look-want.ts`](../look-want.ts)). His pick comes
back as a steer answering the want, which is lowered, and the
session is told what he picked; taking the look back lowers it.
Where a launcher does read the list, no want is raised, and a look
that asks is kept beside the session's wants all the same
([`raised.ts`](../../../lib/mesh/looks/raised.ts)), so a line its run
ends on asking the same thing is not a second row; it leaves as a
raised look does, and what is kept is held to the list at a start
and at each tick after, so one whose record is gone, ended or
pointed at again by another road is let go.
A look with choices that asks a decision says in `matters` which
the session would choose and why: the question's own row, which
would have said it, is not listed beside the look.
A look laid again over the one it replaces, opening the same thing,
its file reading the same and offering the same choices, is said on
that raising in place: his launcher rings for a new raising, so it
rings for none, and a look that waited beneath another stays beneath
it. So is one laid again with a thread, without one or on another:
a thread only folds a session's looks, he is shown none of it, and
the look folds from then on the thread it was last laid with. A
raising's count holds his pick to what he read, so one that
opens or offers something else, or whose file reads otherwise, is a
new ask, raised as one. Two looks laid again in other words, each over
the other, rang him five times in twenty-two minutes (14 December).
One want stands per kind, so a look that asks something and a
gate's approval waiting beside it say the newer of the two; once
that is answered or lowered, the want says the other again, its
choices with it. A look that asks nothing back stands beneath
whatever asks, the gate's approval or a question, and is said once
that is answered, since a launcher takes a session whose want only
shows something as wanting nothing. It waits the same way beneath
a mark that a panel went unanswered and beneath calls held while he
is away, which he answers at the session itself; the tool's answer
then says the look is kept behind what the session already asks,
never that it is on his list.

A look that asks nothing back and would open only a session's
window is refused before anything is kept
([`look-only-window.ts`](../tools/look-only-window.ts)). Joel met
four such rows in an hour on 16 December 2026 ("my look list sent
me here, what is up?"), each leading to a session with nothing
addressed to him. Choices that give him nothing to choose, one
alone or several whose follows all say one thing, ask nothing
back either: such a look is laid without them, as the read it is,
or refused where a read would be, and its session is told how a
press that grants something is asked, with the no beside it. Two
lays made the rows. A look of kind `terminal`
with no choices is refused on every machine. And on a machine
whose looks cross as wants, a look with no choices is refused
where his launcher opens nothing of it where he reads it, by the
launcher's own test said again in
[`opens-there.ts`](../../../lib/mesh/looks/opens-there.ts): a
diff, by a path or an address; a page or a change named by
anything but `https` or a page of the reader's own sites, but for
a page named by the plain link of a place of his launcher, as
`mycelium:footprint`, which
[`target.ts`](../../../lib/mesh/looks/target.ts) lists; and a
file none of whose words go with it, unless it is a picture whose
whole file is kept in the session's own hypha. The file is read
to judge it and nothing is written, but for a picture's copy,
which is kept only where the look then stands. The refusal says
why and what to do instead: lay the thing the session reports (a
page, a change, a place of his launcher, a file whose words go
with it), or say it in its
reply and lay no look, so what it reports still reaches him by a
road that says something. A look with choices is never refused
here, whatever it opens: its row is where he answers, which is
how a session asks him something at its own window, and taking a
look back is as it was.
Of the 35 looks laid on one such machine in the day before, 15
were these: 12 terminals and 3 files that were not there. Known
wrong: the launcher's test is said twice, there and here, and
nothing holds the two alike but a reader; and where a launcher
reads the list itself, a look to read that opens nothing useful
there is still kept.

No look is laid to hold back a review the person asked for. A
session confident in one publishes it (`review_draft`), and the
posting rule alone holds what must wait, in a refusal that says
what to do; a look laid by a session's own caution or a peer's wish
would be a thing waiting on him for what he already asked.
Only his own line asking to see it before it is posted (as "show
me first" or "give me an overview before posting") makes a review
wait, said to the session or passed on to it word for word, with
its time, by the session he said it to, as the tool's description
says; a peer's own wish to see it first holds nothing.

A look of kind `file` names a path only its own machine holds, so
the want carries the file's text beside it, as `text` in its look
([`text.ts`](../../../lib/mesh/looks/text.ts)), and a launcher on
another machine opens those words. It carries at most 32,000
characters, the head of a longer file with `cut` said; control and
format characters are dropped but for line breaks and tabs, and a
secret in it is scrubbed as the want's words are, before the cut,
so none is cut in two. The file is read in pi's own process, so it
is read only where the session's own read tool would read it: a
file its fence hides sends no text. Neither does one that is
empty, holds a zero byte or is not UTF-8, and each such look
crosses as it did, with nothing to open. A presence says an
approval at most twice, so it grows by at most twice the text
while the look stands, under 200 KB at the worst, well inside
what a node takes of one presence. A room's session log keeps its
presence at each reload, park and end, the text with it.

A diff named by a path is a file as much, and carries its words
the same way. Beside the words the look says the file's size as
`bytes`, and `binary: true` where it is not text, so a launcher
can say what it can't open rather than open nothing.

Words that are cut are not the file, so the look also says where
the whole of it lies ([`look-copy.ts`](../look-copy.ts),
[`copy.ts`](../../../lib/mesh/looks/copy.ts)): as `copy`, a hypha's
id, a path within that hypha's folder and the file's SHA-256. A
hypha's record reaches the person's machine by the hypha's share,
from a machine that holds the hypha to write; one that holds it
only to read sends nothing back, and no session sees the share
happen, so the session is told the copy is written here and not
that the person has it. The reader joins the id and the path onto
its own hyphae folder and opens what it finds only where the hash
is the one said; the look never names a path on the reader's
machine. A file that already lies in a hypha's record (its README,
a document, a day of its Journey, an attachment within the limits)
is said where it lies, text or not. Any other is copied whole into
the session's own hypha, at `attachments/looks/` under the head of
its hash and one plain name, once however often it is pointed at.

The look's own record keeps the same `copy`, and its session's
presence says it with the look (`lib/mesh/presence-looks.ts`), so
a list of looks drawn from presences on another machine opens the
file as a launcher opens a want's. A presence carries no words, so
a file whose words go whole on its want is kept in the record
too, for the list alone: its want still says no `copy`. The place
is written to the look once its raise has kept the file, and the
presence is said again then; a look he opened or cleared in that
moment keeps none, nor one pointed at again, whose own raise
keeps its own. A presence says a `copy` only for a look that
names a file and only a path the secret scrub leaves as it is,
as a want does. The session is told where the whole of a short
file is kept, or why it is kept nowhere, since the list then has
nothing of it to open. A file that reads as holding nothing is
never copied.
The hash is the session's word: it ties the file to the look and
proves nothing of who wrote the file.

A file said where it lies can be written again, and the reader
holds the look to the hash it names, so a plan written again after
its look was laid opened nowhere (12 December 2026). The looks
clock ([`looks-clock.ts`](../looks-clock.ts)) therefore looks at
each such file of its session's standing looks once a minute and
reads it whole only once its size or its time has moved, whether
the last read gave a hash or a refusal, and only once the file has
stood a minute unwritten: each hash said moves the look on the
person's list, so a file still being written says nothing until it
stops. A file with another hash
is said with it on the look's record and in the session's
presence, and the look's want is told the hash its record says at
every tick, in place: the want keeps its start and its raising, so
the person's list holds the same look, as old as it was. Only the
hash moves, never the place, and a record whose `copy` is not of a
copy's shape is not read for. A copy kept under its own hash's
name is never read again.

On a cloud room the session then asks its node to share the hypha
that keeps the file ([`shared-look.ts`](../tools/shared-look.ts)),
by `mycelium share`, after the look is raised so a slow node holds
no look back, and stopped with the call. The tool's answer says
what the node said: that the machine that made the room takes the
hypha up, or the node's own words where they don't say so, with
what asks again and who to ask where that answers the same. A node
new enough says how the share stands in a word, and the answer
acts on one word alone: a hypha shared only as one above another
is its README alone, so the answer says the file will not open on
the person's machine, that asking again changes nothing, and to
send that as a finding to `need`, about the share. The word says
when a share was made, never with whom, so under any other word
the sentence still decides, and a word not known here gets no
verdict. An ask
that was refused, went unanswered or could not be run says the
share is not known, never that the hypha is unshared, since an
earlier ask may have shared it. Off a room nothing is asked.

A file said where it lies must be one its hypha's carrier can
read. The node that carries a record reads it as the hypha
folder's group, and a file written for its owner alone, as a
screenshot is, stayed behind unsaid. So where that folder lets
its group in and the group can't read the file, the file is
copied as one outside a hypha is, by every guard below, and is
itself left as it was: pi changes no file's mode. A folder that
lets no group in is carried as its owner, and its files are said
where they lie.

The copy is pi's own write, outside any fence, into a folder
fenced commands read and the record carries elsewhere. So it is
made only of a plain file, its path folded as the session's tools
fold one, then found with each link followed and opened following
none; only of text an attachment may be, at most
1 MiB, or a picture by its name, at most 5 MiB, byte for byte;
never of text where the scrub would change a character;
never of one a fence would hide, whatever sandbox the session
asked; only where the session's own write tool may write; through
no link at `attachments`, at `looks` or at the name; looked for
and written under the hypha's one lock; and never over a file of
other bytes. What is not kept is said to the
session with why.

The tool's answer tells the session what the person gets: the
words whole; their first 32,000 characters and where the whole
file lies, or why it is kept nowhere and what to point at
instead; or none of it, and that the row leads only to the
session's window, until the person's machine holds the copy. A
page, a change or a diff named by an address not `https` is said
to open nowhere else. A session reads those last two only of a
look with choices: one that asks nothing back is refused first.

Known gaps. A room that holds a hypha only to read sends
nothing home, so its copies are opened nowhere yet, and a room
whose node is from before a session could ask shares nothing; the
answer says so. Nothing
takes a copy away while its hypha stands, and since a short
file is copied too, there are more of them. A file written
again after it is pointed at has another hash until it has stood
a minute and the clock has come round, and for good where the
rewrite kept its size and its time or the
file is no longer one a record carries; the reader then falls back
to the carried words, which stay the start read when the look was
laid. The folders are looked at
and then written to, not held open, so a link laid in that moment
is written through.
