# Presence

**Presence:** what a peer publishes about itself: its
addresses, its groups, what it works on and what it owns,
whether it is mid-run, what it waits on its person for, and
the process holding it. Its `state` says the same for the
desktop in one word: `listening` when idle, `busy` mid-run
(with `since`, when the run began, and `step`, the tool it
runs, told at most every 30 seconds so its node is not
woken on every call, see The Pace of Its Words below),
`waiting` when idle with a
want standing, or `paused` when its person paused it, or a
cell's steer did (then `pausedBy` names the cell the steer
claimed), over all the rest but `parked`: ended idle to hold no memory
(park-workflow). A paused session that parks says `parked` with
`paused: true` beside it, and `pausedBy` where a cell held it,
so the start that wakes it is still paused, and no message wakes
it: a steer that wakes any parked session does, a Resume or a talk
among them, and so does its window. What was sent meanwhile it reads
as it catches up, for as long as the mesh keeps a message and its
read marker, which is a week. Its `changed` is when it last went from
idle to a run or back, or when its peer was made, at a
process's start or a reload; nothing else stamps it, so a
node can tell a lane that moved between two looks from one
that only said a step. A host that rests a child parked
whose pi never ended its run stamps it for that end. Its
`strip` is the three lines above its session's input (what
landed, what it does now, what it waits on), each with when
it was said, as the standing widget says them over the bus
(`lib/mesh/presence-strip.ts`): a reader holds each to one
line of 200 characters, with the mark of a cut after a longer
one, and a time with its zone. A line's secrets are scrubbed
as it is said, and a strip said for another session is not
taken. Its `footer` is pi's one line along the bottom as its
parts (`lib/mesh/presence-footer.ts`), for a window that
frames the session to draw the one line itself: `drawn`,
whether its pi draws the line too, and `left` and `right`,
each a list of at most twelve parts in the line's order. A
part has its `text`, one line of at most 80 characters with
its secrets scrubbed and never empty, and its `rank`, a whole
number from 0 to 255: the part of the greatest rank gives way
first, and of two alike the later, a right side's after a
left's. A part that can't be said so is left out, never the
footer: half a character is taken out of a part, a part past
640 characters is left out, and of a side only its first 48
parts are read at all. A session that ended says none, and
neither does a parked one, whose pi has gone until it is
woken. It is said on the bus as a strip is, and kept for each
session that said one until its peer is made; its words are
told at a pace (The Pace of Its Words). Its `looks` are the
looks it or its hypha has standing on the person's list
(`lib/mesh/presence-looks.ts`), longest
standing first, said on every machine so a list of looks is
drawn from presences alone. Each has the look's own `id`,
kept when it is pointed at again, `at` when it was laid, its
`state` (`waiting` or `opened`), whether it `asks` anything
back, its `kind`, `target` and `title`, and where it has
them its `thread`, `raised` count, `happened`, `matters`,
`act`, `choices` (each a `value`, a `label` and where it has
one a `description`), `words` when he may answer in his
own, and for a file kept whole in a hypha's record its `copy`
(the hypha's id, a `path` within that hypha's folder and the
file's `sha256`; see [show-person.md](show-person.md)). A look
is no want: it rings nothing. One he cleared,
one resolved without him and one past its time are left
out; the newest 16 are said; an ended session says none, and
none is said of a hypha kept home, judged by that hypha's
README. A look is held to what a want's look is held to as
it is said and again as it is read: a target its kind opens
and nothing in its id or target a list wouldn't show; a
reader takes one look for one id from the first 64 entries.
They are said as a session starts, the moment `show_person`
lays one or takes one back, and within a minute of anything
else: what the person does to one, a parked question laid
or left, a change that merged. On a machine whose looks
cross as wants, a look is a want too, naming the same `kind`
and `target`, so a reader of both folds them by those, and
there the want rings. Known wrong: a parked session's looks
stay as it last said them until it wakes, since no clock of
its own runs. Its `toDos` are what it has waiting on the person
for the hypha it has loaded (`lib/mesh/presence-to-dos.ts`),
said on every machine so a launcher elsewhere lists them from
presences alone. Each has its `quest` and `id`, its `title`,
`minutes`, whether it is `ready`, `said` (the number of its
saying, which an answer names: its time, so it only grows
and a settle and a raise again give none twice; 0 from
before sayings were numbered), `done` and while it is not
ready `readyBy` (each one word: `person`, `check`, or
`signal:` and a signal's name; a check's command is never
said, nor a file's path, said as `signal:file`), and where
it has them `why`, `when`, `at`, `deadline`, `machine`,
`steps` and `raisedAt`. A time that names no zone is placed
as its machine reads it. When it was last checked is not
said: it would write the presence anew each minute.
A to-do is no want: it rings nothing. Those ready are said
first and 16 at most; a reader takes one for each hypha and
id from the first 64 entries; an item out of shape is left
out, and none is said of a hypha kept home. A session says
its loaded hypha's alone, and one that ended says none: its
list would stand as it last was, a settled item in it. They
are said as a session starts, the moment `mesh_wait` changes
one, and within a minute of anything else; a file that can't
be read leaves what was said. Known wrong: no machine gives
the reader its node yet, so one raised on a worker machine
still reaches the person only by its steward's line or a
look; what a session that ended or put its hypha down had
waiting is said by nobody until one takes its hypha up;
`mesh_wait` does not say when an item is left out for its
shape. Its `toDosHeld` is which to-dos it still holds: the
key, `<quest>:<id>`, of each of its own, of any quest, that
its waiting folder keeps unsettled, and no word of any; none
of a quest kept home, whose to-dos no presence says. It is
read from that folder as the peer is made, before its first
presence, each time the session says its to-dos, as it
parks and afresh as it ends, so its last presence, the one
stamped `ended`, says what it left standing and lacks what
was settled just before, by itself or by another hand, as
the person's yes to its end. A reader that kept a to-do of
its and missed the settling lets go one whose key the list
lacks, and keeps all where the list is missing. It is
missing where the folder or a file in it can't be read;
where it holds more than 64; where it was told no folder;
and from a harness before 17 December 2026. Empty, it holds
none. It is said whole or not at all, and read so: a list
past 64 or with a key out of shape reads as missing, since
a key dropped would read as a to-do settled. A parked
session's stands as the folder stood at the park. Known
wrong: nothing reads the list yet; a to-do the desktop's
daemon found done, whose file the session has not yet
settled, is still listed; a session whose quest's file
can't be read keeps the list it last said until its next
saying, park or end; where another session takes an item
up while the one that raised it still runs (a start on its
quest after a sweep judged the raiser gone, or a second
session saying the same id), the taker says the key at
once and the raiser's list drops it within a minute, and
nothing orders the two presences for a reader across a
link. Its `heldAsks` are the asks it holds for its person's
word and says no more (`lib/internal/session/held-asks.ts`):
a row that holds an act for their yes is an approval of its
session, lowered as the session parks since a parked process
answers nothing, and a reader that keeps an ask only while a
presence says it took that for the ask taken back, so a park
took the row off their list with no key of theirs. Each is a
`want`, the id the row's want went by in `wanting`
(`approval@` and its start), and `raised`, the count of its
raising: the two a reader knows an ask by, beside the
session's address. Several rows of one session share a
`want` and differ in `raised`. They are named first in a
record that still says the ask and on until the record after
the one that says it again, so from a park's word to the
wake every record that lacks the ask names it: a park says
them before it lowers the row, whichever of the park's word
and the names lands first, one its wake follows at once
too, and the session that wakes carries them from what the
park left until its start has raised its rows. A presence
that names one keeps its row on the person's list whatever
its `state`;
their answer is a steer that wakes a parked session, which
raises the row as the ask it was before the answer is given
to it. The asks of one kind share a want, begun by the
first of them raised, and a start raises a look laid on
disk before its rows where the look's extension starts
first: until 17 December the row then stood under the
look's start, its name went, and the answer that woke the
session was taken by nothing. So a row raised again through
a start brings the start its want was kept under, the want
takes it, and an ask that stood before keeps the start it
was said under, said under it again once it is the ask its
want says (`lib/internal/session/wants.ts`,
`WantMore.through`). Missing while it holds none, never an
empty list;
none is said once the session ends; a reader takes the first
50 and each pair once. Known wrong: a row beneath another
ask of its session was never said, so a reader that knows an
ask only once it is said keeps no row for it; an answer
taken off the inbox between a park's word and its process's
end finds the row lowered, as any steer taken then finds a
session about to go; a restart in place says no park, so
its rows are named by nothing and the first records of the
process that follows lack both until its start raises them;
where another approval of the session, as a look, is raised
before its rows at the wake, the records until the rows
stand say that one alone, under its own start, beside the
rows' names, and an answer that names only that start once
a row stands over it is taken by nothing, which their list
says, though the ask waits on beneath: one that names the
look's record is taken by it; a row of a session whose log
rolled, kept under another start than the first of its rows
raised, joins that one's want and its name goes; nothing
takes a name back for a parked
session no wake reaches, as one parked before its machine
booted, and its answer waits in its inbox until the session
is next started; the file a parked session's rows are kept
in goes thirty days after its session last started or its
rows last changed, its names standing; in
a host, a session woken in another process than the one it
parked in reads what the park left from a mirror, as it
reads `paused` and its senses, and names nothing where the
mirror has yet to list it. Its `code` is what its harness runs and whether
it follows its install, as the reload workflow's follower says
them over the bus (`lib/mesh/presence-code.ts`): `runs`, the
version: a commit, as its checkout, the file its build says
it in (`share/agentic-harness/commit`) or its version
folder's name says it, a rebuild's seconds cut away; else
the name of the folder it was loaded from, as a build says
whose file is absent or refused; `follow`, one of `following`, `waiting` and `cannot`,
missing from a session that follows nothing and from a room's
seat, whose room follows for it; `why` it waits
or cannot; `since` when it has stood so; and `loaded`, when
the code it runs was loaded. A rollover or a resume leaves
`loaded` and a reload moves it; a change of `follow` moves
`since` and leaves `loaded`, so reloads are timed by
`loaded`: on 7 December one session's `since` sat 68.8
seconds after its load, and a count of reloads close together
read a pair that never was. A presence has no `loaded` when
its session runs a version before it was said, or when an
older holder (a host's child from before it) wrote the
presence last, at a park or a wake; that mends as each such
child is started again. Who runs what is
counted from these, one small read a session, where it was
once read out of the end of each log. It is held as a strip's
line is, said as of the session's last publish, so a parked
session's is what it ran, and gone once the session ends.
Its `screen` is whether the window showing it has its
person's keyboard focus and since when ([`screen.ts`](../screen.ts),
`lib/mesh/presence-screen.ts`): `focused`, and `since`, the
time focus last changed, which telling it the same again
never moves. A machine's node reads it to tell a session its
person has on screen from one they left, and puts to sleep
or carries only the second. It is said from the terminal's
focus reports, which pi asks for in fullscreen; a key or a
click counts as focus only once the terminal has reported
any, since a terminal that reports none never says focus
left. It is focus, not sight: a window in plain view beside
the one typed in says it has none. It is left out while that
is unknown: before the first report, with no terminal, and as
a session starts again after a park, shown wherever it is
opened next. A reload keeps it, where the process is the same
one by its start as well as its pid, and a report that comes
while the session is off the mesh in a reload is said by the
presence it makes next.

Saying no focus of a window in front of its person is the
costly mistake, since a node acts on it, so it says nothing
wherever the last word heard may be of another window than
the one showing it. A hosted conversation's windows all send
down one stream, which doesn't say which spoke, and a window
joining reports nothing until its focus changes: so from what
its windows send it says it has focus or says nothing. That it
has none comes from its host, asked at each look of the clock
(once a minute): where the host says no window views it, it
says no focus, since the first look that found it so. A window
that closes sends nothing, so until 11 December a conversation
that ran on after its last window went said the focus that
window last reported, or nothing, and a node read it as in
front of its person. What a look said is unsaid three ways,
since a window joining may or may not have focus: by the next
look that finds a window on it, by the first thing a window
sends once the host no longer says none views it, and by a
park that begins with one on it. So a window that joins and
sends nothing reads as out of focus for up to a minute. A
look's no focus makes no terminal one known to report focus,
so a key after it says nothing. No look is taken once a park
has begun, since a host parking a conversation holds no screen
for it a while and answers as if no window viewed it; and a
host that can't say what its windows view, or whose answer
throws, changes nothing. A held session is shown by
whichever terminal joins it, a resize being the one sign of a
join, after which a window that had lost focus is unsaid.

As a session parks it says no focus, since the park, in two
cases only: the park closed every window showing it, each
found unfocused as it went (park-workflow says so on the bus,
after it says the park), or its host says no window views it.
Anywhere else the last focus heard stands, so a window left
open in front of its person is never said to be out of sight.
A park taken back puts back what stood before it, nothing
included. An ended session says none.
A parked peer is taken as there while its
marker stands, so what is sent to it waits on disk, and a
message that would give it a turn wakes it through its
holder. Its presence names that holder's `wake` file, so
a mycelium node steering it can wake it with no live
session on the machine. A session ending for good (put
down or switched away from, never reloaded or parked)
stamps `ended` with the time as its last word, so the
presence it leaves for a day reads apart from a crashed
one's. Every presence says `began`
([`lib/mesh/presence-run.ts`](../../../lib/mesh/presence-run.ts)):
the instant its run began, as an ISO time in UTC to the
millisecond, read once as the run's first peer is made. It
is the same at every write and through a reload in its own
process, hosted or plain, and another once the session
begins again: another process takes it up, or a park or an
end is behind it. A reader compares it as a word, to tell a
session met in this run from one begun again; where the
machine names no process, each start says another. A presence
says `realmChosenBy`
([`lib/mesh/presence-realm.ts`](../../../lib/mesh/presence-realm.ts))
where a starter chose its session's realm: the
starter's kind as one lowercase word (`inoculate`, `reopen`,
`sprout`, `carry`, `regrow`, `launcher`), which the starter
leaves in `PI_REALM_CHOSEN_BY` on the pi it starts. The
session takes the word out of its environment as it reads
it, so nothing it starts inherits it. A start that takes
no word says what the session's own presence on this
machine last said, so the word stands through a reload, a
park and a wake, a restart in place, a reopen and a newer
harness taken in a new process; a start that takes one
says its own. Presences are kept by session id, for each
realm on each machine, so another session's start finds
none to take a word from: a spawn, a sprout, a fork and a
launcher's window say only what their own start left, and
so does a carry's arrival, since a presence the node wrote
of the session on another machine hands on nothing. Once
its presence is gone, as an ended session's is after a day,
a start with no word says none. It is missing where
the session only took the realm its shell held, as every
login shell names the machine's first realm, and where the
word was out of shape, which its log notes once. A spawn
hands the choice on under its own word only where its own
session's realm was chosen. A presence says `stays`
([`lib/mesh/presence-stays.ts`](../../../lib/mesh/presence-stays.ts))
where its session's start said it stays on the machine it
started on: `why`, one sentence of at most 240 characters
that holds a letter; `by`, the address of the cell that
gave it, missing where no cell did; and `at`, when the
session took it. Whatever sends a machine's idle sessions
away reads it and asks no carry of such a session, and the
session refuses a carry a node or another cell ordered
([`peer/ordered-holds.ts`](../peer/ordered-holds.ts)), going
only by one it asks of itself or the person's own. That
refusal binds a node that asks the session before it
carries it, as the hold of a window does, and is no guard:
a program that moves a session's log without asking is
stopped by nothing here. The word
comes at a start alone, two ways: `hypha inoculate` leaves
it in `PI_SESSION_STAYS` on the pi it starts, in a window
or held by its node, and `mesh_sprout` has the node lay it
in the session's seed, which the quest workflow says on
pi's events as the start reads it
([`peer/stays-at-start.ts`](../peer/stays-at-start.ts)). A
pi host and the desktop's launcher hand a session no such
word, so a start that gives one goes by neither, and one
that names no machine starts on the machine it is asked
from, never on a cloud machine. A reload says on what the
same process's presence said. Every other way back into
the session reads the word from the session's own log,
which keeps what it took with the machine it took it on
([`lib/mesh/stays-kept.ts`](../../../lib/mesh/stays-kept.ts)),
so the word outlasts a presence that was forgotten; a
carry's arrival reads an entry another machine kept and
says none, since the word was for the machine the session
started on. A machine takes four live sessions that stay
so, in all its realms together, and a worker machine takes
none. Each run of a session counts them once, by its own
harness, asking the machine which are still there
([`lib/mesh/liveness.ts`](../../../lib/mesh/liveness.ts)),
so a presence says `stays` from the publish after that
answer. A session whose word wasn't taken says no `stays`,
and is told so, with whom to tell; one that comes back to
a machine that has its four by then is told the same and
keeps the word no more. A `why` with
no `by` may be a line the person typed, so whatever hands
a presence on says such a why's length and never its
words. The word is the session's own to say: a session
whose commands run in no fence can write one, and a
harness from before it reads past the seed's key and the
variable alike, so its session stays by nothing, and a
session reloaded into one says no word until a harness
that knows it is laid again. A pi host that refused its last
wake keeps why beside that file until it next starts, and
mesh_send, mesh_groups and the unanswered list say so
([`refusals.ts`](../refusals.ts)), reading it again only once
it changes. The process holding a presence also holds its
session's log open, read-only, while it owns it (a host for
each it hosts), so the node believes a claim to a session
only where its owner holds that log
([`held-log.ts`](../held-log.ts)). That says the process owns
it, never proves it: any of the person's processes could
open the log.

A hypha whose README says `stands-at-top: {name, keywords}`
puts `standsAtTop` in its session's presence, so the launcher's
Agents shows that session at its top under the name, never
folded, found by the keywords; an optional `what`, a sentence,
says in its drawer what it is for. Presence leaves the key out
otherwise.

A hypha whose README states a mission (`hypha mission`) puts
`mission` in its session's presence, in the five keys a node
reads: `purpose`, what its cell is for; `end`, either
`{"when": "..."}` or `{"standing": "keeper"}` (or `owner`, or
`lead`); `by`, `starter` or `cell`; `at`, when it was last
stated; `changes`, how many times anew since the first
(`lib/internal/quest/fields/mission.ts`). Presence leaves the
key out, never null, where the hypha states none or none
whole, on no hypha, and of a hypha kept home. Its two texts
are said as every peer may read them
(`lib/mesh/presence-mission.ts`): a direction mark, a
zero-width or a tag character as one blank, a credential as
its kind, and the key left out where a text then says nothing.
A presence read from disk is held the same way.

Its `trees` are the trees its session holds, as the work
broker's records say. Its `refusesCarry` is why a carry to any
room would be refused for one of them, on one line, in the
words the carry refuses with, and its `refusesRooms` says the
same line under the older key: a node reads the first and,
where it is absent or null, the second, and a node from before
the first reads the second alone, so both are said until
nothing a session can stand on reads the older alone, neither
a node nor a harness from before the newer key, which writes
a presence back at a park with the older alone. A presence
read from disk is read newer key first, and the older where
the newer is no line; a node keeps a session whose newer key
is in a shape that is no line and reads no older, and the
older's line is held here so the park's rewrite keeps it so
(`lib/mesh/presence-rooms.ts`, `lib/internal/carry/room-takes.ts`):
`it holds ~/src/app, which no room takes`, the first such tree
by its path and how many more. A carry passes a tree for a room
only in the work broker's trees, or at `~/world/trees` by its
name or as its `src`, which a room makes in the trees its
sessions share: a room puts one nowhere else, so a session
holding one anywhere else could arrive without it; the carry is
refused where it stands, and whoever chooses what to move to a
room reads here that it stays without ordering one. A room on a
harness from before its arrival made trees there still refuses
such a tree on arrival, as does one whose store doesn't hold the
tree's repository or a commit it needs yet, which a session can't
see from here. It is written again as the
trees change and stands through a park. Each key is absent,
never `null`, where no room would refuse it, where the records
folder is out of reach, which reads as holding nothing, and
from a harness that doesn't say, so absent says nothing either
way and the refusal at the ask is the answer. A process just
started says what its presence last said until its first read
of the records lands, a refusal among it. The same trees are
judged once in half a minute, so a tree that came or went on
disk is said as it was for that long. It is judged by this
machine's own folders: a room whose broker keeps its trees
elsewhere than under home may still refuse what reads clear
here. A tree gone from this machine is not named, since a
carry leaves it; one on no branch still is, though a carry
leaves that too, since only the carry asks git.

A carry takes its hypha's trees with it, all or none, so they
are judged too: the trees the hypha's README lists on this
machine, each by the folder its checkout stands in, and those
the records say a session the README lists holds. Where every
tree of its own is one a room takes and one of those is not,
it says
`its quest holds ~/src/app, which no room takes, and a carry takes its quest's trees too`,
its own tree first where both refuse, since that is the one
its person can release. The hypha is read as each refresh
last read its README, and judged again when the README lists
other trees or sessions or the half minute is up; a tree
another session of the hypha took up or let go, and what a room
keeps of the hypha's sessions beside the README, are seen that
late. Only where a tree lies is judged, never whether git can
carry it.

This line is the only word of a hypha's trees before a carry.
Nothing at the ask judges them: a person's Carry, or an ordered
one, is refused where it stands only for the session's own
trees, so a session this line names for its hypha's tree still
goes when asked, and what becomes of that tree is settled on
arrival, after the session has ended where it left. The line
may say more than a room would refuse: it judges a place with
no room's own folders in hand, so a tree under a room's shared
trees reads as one no room takes though a room that keeps that
folder takes it, and a tree on no branch is named though a
carry leaves it here. Two kinds of
session the carry counts as the hypha's are not counted here,
since finding them would read every session's record at each
judging: one whose record names the hypha and that the README
doesn't list, and one that moved on to another hypha. Their
trees are settled on arrival too. A hypha kept home says this
line as any other: the path of a tree, never its README's
words. A README is a file a share brings and any session of
the hypha edits, so a path it lists is named only whole, from
the root, and where something is seen to stand at it. The line
still tells its reader that such a path stands, and it is read
from afar and said for every session of the hypha on the
machine: whoever edits the README, from any machine, learns
whether a path of their choosing stands here, whether a
checkout lies in its `src`, and by the count how many of a list
do, and chooses up to the line's length of words said in those
sessions' presence. Listing a path no room takes keeps the
hypha's sessions here, which is what the carry itself would do
with such a tree. The sessions the README lists are taken as
its hypha's on its word too: listing the id of a session of
another hypha names a tree that session holds here outside the
places a room takes, and counts the rest, in this hypha's
sessions' presence. And the line
stands only while the hypha's README reads: one that can't be
read at a refresh drops what was said of the hypha's trees
until it reads again, and nothing is said of them before the
process has first read the records.

## The Pace of Its Words

A presence is told when something in it moves, and each telling
costs the session's node a round of every watch that reads it.
Four of its keys are words a person reads, on a strip or a line,
which no node judges a running session by, and a working session
moves them every few seconds: `footer`, `usage`, `step` and
`stepDetail`. On 16 December 2026
one node was told a presence anew 293 times in 60 seconds by 70
sessions; the keys that moved were `footer` 215 times, `usage`
175, `step` 114 and `stepDetail` 111, against 43 of `state`, and
the tellings took 18.8% of the node's processor (KP0L6A).

So a telling made for those words alone goes at most once in 30
seconds a session (`WORDS_EVERY_MS` in
`lib/mesh/presence-pace.ts`): at once where none went in that
long, and otherwise when that long is up, as they then stand, so
a run of changes is told as its first and its last. Anything else
that moves is told at once and carries the words with it: the
start and end of a run, a job it waits on, a want, a pause, a
park, an end. Such a telling is not counted as the words' own,
since a run's start nearly always carries some and its first
step would wait on them. Thirty seconds is the pace a step always
had, and the age usage already reached mid-run: a meter, a total
and a step that old read the same at a glance, and each is exact
once the run ends.

A node does read `usage`: it dates a session's idleness by its
last turn (`mycelium/src/node/idle.rs`), and another machine's
ledger counts cost from it. That holds because a run's end is
told at once and carries the usage, so it is exact whenever no
run goes on. Whoever holds another key to this pace, or judges a
running session by its usage, has that to keep.

A `load` is no word of this pace, though its count moves at
each model call and each note handed over: a presence carries
it as last told, which moves only at an edge a sender acts on
and at a run's end ([Damping](damping.md)). So wherever it
moves it is told at once, and a telling made for words carries
it unmoved.

Not all of a footer waits. Who draws the line (`drawn`), each
part's rank and tone, and which parts there are, are told at
once: the session reads its own cell back from its node within
seconds to learn who draws its line and whether a tone is taken
(`lib/mesh/footer-laid.ts`, `lib/mesh/footer-tone.ts`). So is a
part its person sets by hand, which whoever says the footer marks
(`byHand` on the bus, never in a presence): the status line marks
the model, how hard it thinks and the panel's height, since a
key that isn't echoed on the line reads as broken. The presence
adds no wait to such a part; the status line's own pace of five
seconds still holds it before the presence hears it.

A session that parks or ends tells what it holds with that word,
and holds nothing after, since no clock of its own runs on; one
put down, as a reload puts it down, first tells whatever is
untold, the usage of its last model call with it. So does a peer
whose session is started again with no shutdown between, as a
host starts one given a screen: the next peer is made only once
the one that stood has told its last and says no more. A presence
whose file a refresh finds gone, or written by another process,
is told whole at once. The one timer is the peer's own, cleared
as the peer goes, and keeps no process alive. A step taken while
words are held is kept with a hypha kept home as one told is.

Known wrong: where a window draws the line from the node, a word
that moves within 30 seconds of the last told for itself is up
to that late: a branch switched to, a status an extension says
and the count in it, the meter. A run that begins in that time
says it is busy at once and its first step when the time is up,
and one that ends sooner says no step. A process killed while it
holds words never tells them, and the usage a start then carries
on from is up to 30 seconds of model calls short. The pace is
each session's own, so a node hears as many tellings as it has
working sessions, twice a minute each, beside every move of what
it acts on.

## The Presence Folder

Under `$XDG_STATE_HOME/pi/agentic-harness.pi/mesh-workflow/`,
beside the folders [the map](../README.md) lists under Where the
Mesh Lives:

`presence/`: one file per peer, by session id, so its groups
survive a reload and a restore. It is written when something
in it changes (the hypha, the groups, a run starting or
ending), never on a clock, its words at their pace. Where a
worker socket is named and
another account keeps this folder, as the node does on a cloud
room, a session writes nothing in it: it says each presence to
the node, whose write is the only one, answers its own from
memory, alone and in every listing, reads one it forgets as gone
at once, and leaves removing and sweeping to the node, which
removes a session's file as its connection closes
(`lib/mesh/worker-presences.ts`). A reload closes it, so there
the session leaves the presence it last said in its log as its
runtime ends (`mesh-presence-kept`), and its next start takes
its groups, stops and the rest from that where the folder holds
no file of it; said to nobody, it is listed nowhere until the
session says itself again. It is kept as the end would have
left a file: as said through a reload or a park, saying it ended
where a plain pi ended, and not at all where a hosted
conversation closed. It counts on the machine that kept it, for
a day, or a week where it holds stops, and once: a start marks
what it found taken, so a process that dies without ending its
session comes back from nothing, never from a shutdown before
it. A log rolling over keeps nothing so. On a room
the node answers a
presence with the groups it counts the session out of and why
(`lib/mesh/worker-uncounted.ts`), and the session is shown
them without a turn when the words differ from what it was
last shown, which its log keeps through a reload
([`uncounted-told.ts`](../uncounted-told.ts)): a lane in a group beyond a worker's
reach, as its repository's is, heard nothing sent there and
was told nothing. A reply that names none after one that named
some is shown as that, not as every group counting, since an
older node answers the same bare word. Its `title` is the exact window
title pi sets, so the desktop finds a peer's window by it
rather than by parsing the title, which carries no address.
Its `questInfo` is the loaded hypha as the launcher draws it
(`id`, `title`, `short` and `status`), beside `quest`, which
stays the id alone; `cwd` is its folder and `repo` the
repository that folder is a checkout of. The launcher reads
these rather than the hypha's README or the session's log.
Its `doing` is what quest-workflow last said the session is
doing (`plan`, the next `item` and its text as `next`, the
newest Journey line as `chose`, and `at`), read from
quest-workflow's `doing/` folder at each publish and left
out with no focused plan, so a map shows what each part is
deciding without reading every plan.
While a run goes on, `step` stays the bare tool name, or
`thinking`, and `stepDetail` says it in full: `kind` is
`tool`, `thinking` or `waiting` (on its person, mid-run),
`name` the tool or the want's kind, `detail` what the call is
about (a command's first line, a path, a query) cut to 80
characters, and `since` when the step began. A command's
detail is shared wherever presence is, so it is cut short
rather than said whole. `usage` is what its model calls took,
under OpenTelemetry's `gen_ai` names: the models and provider,
the tokens of the `last` call and of `today`, the `context` in
use and its limit, the `turns` made today and the last one's
timing, and `pi.cost.usd` at pi's list prices. Today is the
local `day`; it carries across a reload, a restart and a
rollover, and a session with none for today counts its own
log from midnight. Under `pi.cost.usd`, beside `last` and
`today`, stand its `hour`, `week` and `month`: each the `cost`
of its own calls, `since` when that count began and `until`
when the span ends on its machine's clock (the next hour's
top, the next Monday's midnight, the next month's), so a
reader on another clock asks only whether `until` has passed:
before it the cost is a floor, after it the session made no
call in the span that followed. `since` is the span's start,
or later where the count can't reach back: past a log's roll,
or after a span another clock began. The day says its end the same
way, as `until` beside `day` and `since`. A compaction's and a
side call's cost and the runs a session started are in none
of them. A presence a version before them wrote says none,
and its session counts them from its log at its next start.
Usage is told with the next write, never
one of its own, and at the pace of the words: about half a
minute old while a run goes on, and current once it ends.
`load` is what the mesh took
of its UTC hour under way, of the day's hours before it and of
the day before, as [Damping](damping.md) counts a load; it is
said as last told: at once at each edge a reader acts on, and
as it stands at a run's end.
`waits` is the jobs it has
running, each its `job` id, `label`, `since` and, for a
command with a time limit, `until`, as job-workflow's running
note names them; it is said as soon as the note changes, and
left out while none runs, so a node judging whether a lane is
idle sees what it waits on, across a link too. At most 12 are
said, each label with its credentials scrubbed, on one line
and cut to 80 characters, since a command's label is the
command as typed; an ended session says none. `outgrown` is
the last time the session was told that its work has outgrown
one cell: `toldAt`, a UTC time, and the `signs` that held
then. The standing strip's extension says each telling on
pi's bus and the peer keeps the last through a reload and a
rollover, and says it once ended too, since a cell the
session started may read it after. It is the harness's word
about its own session, which grants nothing: the first hypha
a started session makes reads it from the presence of the
cell it split from, and says it as `split-told`.
