# An Ordered Carry

Besides the person's acts ([A Steer's Acts](steer-acts.md)), one
act comes from elsewhere: `ordered-carry`, which the
mycelium node writes with `by` and `from` stamped alike, `to` a
machine and `why` its reason
([`ordered-carry.ts`](../ordered-carry.ts)). For a
carry the session asked of itself the node stamps both with the
address the session goes by, its hypha's where it is on one and
its own otherwise, and the session says it as its own asking:
it is known by lying in the inbox of the
address it names (`takenFrom`,
[`lib/mesh/steer-who.ts`](../../../lib/mesh/steer-who.ts)).
A session carries only itself, so one stamped with another
session's address is turned down as it is taken, on screen
alone: nothing is held, no run is ended and nothing is written,
as the node refuses such an order before it steers one. The node
also writes one for a carry it chose itself to ease its stalled
machine, with `by` and `from` both `node@<machine>`, taken only
as this machine's own node's name, exactly as written; while
the node's record of that name is there but can't be read, the
carry is taken and refused at once, naming the record and its
error, as another machine's node's is. A parked session wakes
to take it and reads the record again: if it now reads, the
carry goes ahead as any other; if not, the refusal is said on
screen and written nowhere, and the node waits out its time.
Anything running as the person that reaches the inbox could write
any of them, so `by` says whom the steer claims, not who wrote it. It is read
apart from every act, so nothing that trusts the person's
`carry` takes it. The session carries as `carry` does only when
nothing of its own would be lost: a background job out, a lease
it or its hands hold, a rebase halted in a tree it holds, a
message queued, a prompt open or words typed each refuse at
once. So does a tree a room wouldn't take. A carry a node chose
is refused too while a window is open on a hosted conversation,
as its host says at that moment
(`peer/ordered-holds.ts`): nobody asked for it, so it takes no
conversation from under a window open as it looks. A window
joined after its last look is carried from under, and the hold
binds an honest node alone, since who chose a carry is the
steer's own word.
One the session asked of itself is held by no window. A steer may hold
`takes`, a string: the line the room it goes to declared of
its own pi-carry (`pi-carry takes`,
[`lib/internal/carry/arrival-takes.ts`](../../../lib/internal/carry/arrival-takes.ts)),
which its node copies, or `unsaid` for a room that declared
none. Where it holds one, a tree bound for the room's shared
trees refuses unless the word says the room's arrival makes
such a tree, saying which of three it is: the room declared
none, its pi-carry says it makes none, or the word that came
can't be read (anything that is no such line, `null` and a
line of a later shape included), which lies with the node's
copy or with the room's pi-carry. The carry the order then
starts judges its own two looks by the same word, so a tree
taken up after the order looked is refused too. A steer with
no `takes` is judged by the room's name alone. A run under
way is let end its turn first, up to eight
minutes, and its own leases then count too; the carry goes on
as that run settles. A session at rest is looked at once. A background
command that only waits and reads, such as a loop polling a
log, refuses nothing: the close stops it, and a note written
into the conversation before it is carried names each one, so
it reads on arrival what to start again. A command that is only
a timer is neither stopped for good nor named: its jobs' keeper
leaves it in the log as its command and first start, and the
session's start where it lands runs it again with the sleep it
had left
([shell-workflow](../../shell-workflow/#a-timer-goes-to-another-machine)),
as a wait for word of a sense is laid again, a watch for
word of a change or a Slack thread, and a watch of a change's
checks. Another names the git
repositories under the session's folders that the carry names
nowhere, and the peer that ordered the carry is sent the same
lines as news in the session's name, as the carry begins and
so also where it is refused after
([`lib/internal/carry/stays-unnamed.ts`](../../../lib/internal/carry/stays-unnamed.ts));
a carry a node chose or the session asked of itself tells no
peer. A refusal says why
on screen, takes up a run it ended, is kept by the session, and writes
`<session>.refused.json` beside where its done file would go,
in this machine's handover whoever chose the carry, holding only
`session`, `why` and `at`, for the node to fail fast on
([`lib/internal/carry/ordered.ts`](../../../lib/internal/carry/ordered.ts)).
A carry another machine's node names is refused on screen alone,
since no node here began it and this machine's node could read its
refusal as a live carry's. While this machine's record of its
name can't be read, no refusal is written, whoever chose the
carry, since that record names the handover; it is said on
screen, and the node waits out its time.
Its `at` is the end of the millisecond its carry's steer was put
in the inbox, after its node began that carry, so however late
it is written it is never read as a later carry's, and it never
replaces a refusal saying a later time, so carries come through
while it is written. A second carry while one is under way, or
while a refusal whose steer's time can't be told, or is named
later than now, is being written, is said on screen alone, since
a refusal written then would read as the carry before it's; such
a refusal's `at` is the moment it was asked for.

A refusal spends an order, unless the order names a time it
stands until (`"standsUntil"`, a date and time with its zone, as
`toISOString` writes, which its node writes and waits out; any
other word is read as none). Such an order is kept where it is
refused (`peer/order-stands.ts`), and the session is told it
stands: it asks again what holds it at each tick of its looks'
clock, writing and saying nothing, and the first look that finds
nothing takes the same order up again, so its done file is that
carry's. Taken up and refused again, it rests one tick, then
two, then four, then eight between takings up, since each may
end a run. Its node is told the reasons a taking up meets, and
none that says what the refusal written before it said. It is
let go, and said to be, at its time, which is never later than
an hour after its steer was put; by a later order that is
judged; by a carry that goes; and by
`{"act": "ordered-carry-withdrawn", "to", "by"}` from who ordered
it for the machine it named, put after the order, which wakes no
parked session and counts for an order still being taken up as
for one at rest, and is taken though this machine's record can't
be read.
Known wrongs: it is kept in the session's memory alone, so a
reload, a park or a start again lets it go, but for a seat that
puts it back to start again first; a withdrawal doesn't stop a
carry already under way; a look that begins before its time may
carry after it, by as long as a run is waited on; a refusal for
what a look can't read, as a harness too far behind its install,
is said on screen at each taking up; the refusal's file and the
session's presence keep the last reason written, though what
holds the session has changed; a refusal may lie beside the done
file of the taking up that went, where the done file is the
later word; and a harness from before this reads the order as
one a refusal spends and the withdrawal as no steer it knows.

While an order stands, a bash call that asks for the background
and would claim heavy work is answered with why, and until when
the order stands, and runs nothing (`peer/order-bars.ts`). A
command the person types is no tool call, so it is never barred.
On 17 December one session began four
background commands after it was first ordered, and refused
fifteen times. One that only waits is begun, since it claims
nothing and the carry stops and names it. And the order is looked
at as the session gives up heavy work and no call of its own
holds any more, without waiting for the next tick. Known wrongs:
a call begun in the foreground that outlasts its minute is still
handed to the background and still claims, since refusing every
call would leave a session not yet carried unable to work; an
order still being taken up for the first time bars nothing; and
a look as a command ends finds its result waiting to be read
where the session is in a run, and so leaves the order to the
next tick.

A session its node moves while it rests says so as it packs, so
the machine it lands on parks it and starts no pi, which had cost a
boot and a model turn that bought nothing
([`lib/internal/carry/rest-said.ts`](../../../lib/internal/carry/rest-said.ts),
[`peer/leaves-at-rest.ts`](../peer/leaves-at-rest.ts)). At rest is
all of: its node chose the carry, never the session or its person;
the order's `takes` says `landsParked`; it was idle when the order
was taken and no run was ended, waited out or started for it; no
background command of its own is out, one that only waits
included, the carry left no end for the landing to say and no
earlier refusal still owes a run its turn; no message is queued, no
word heard is still being handed over, no steer lies in its inboxes
and no turn it owes is held by a pause or put off for a reload that
waits; and it holds no sense, since nothing shows a sense's firing
reaching a parked session where it lands. What can't be read counts
as waiting: an inbox that is there and can't be listed, a hearing
never wired, a context gone stale. A session pi has written no log
for, having said nothing yet, says nothing either, since the
presence it kept would reach no landing. Then, before anything of
its carry is staged, it appends the presence a parking session
keeps, naming this machine and the one it left for, and takes its
warming from its pi
([`lib/internal/cache/taken-carry.ts`](../../../lib/internal/cache/taken-carry.ts));
that carry is staged first of what the carry stages, as a parked
session's park is, and placed in the handover with the done file
and never before it; and its done file says `landsParked: true` and, under `parked`, its addresses,
the instant it packed, the model flags its pi was started with and
the carry's name and bytes. The carry always says the budget the
session draws on, under a host too, since no host holds it where it
lands and only a neighbour on that budget may warm it. All of it is
read again as the done file's words are gathered, after its trees
are packed, the order's own view included: with a word come since,
or a run started and ended for the carry, the done file says
neither and no carry of its warming is placed. Anything else
says nothing and lands awake, as every carry did. A carry its order
saw at rest says once what came of it, on screen and in a host's
journal: that it lands parked, or why it lands awake, and that what
it laid was taken back. A pi that shuts down while it packs writes
its warming as any shutdown does, unless a done file already says
it rests. What it laid is taken
back (the warming given back to its pi, the carry taken out of the
handover, the kept presence marked taken) where the carry fails
before a done file says it rests, where the done file says nothing,
and once its node says the carry failed before anything started;
never on the carry's own failing after a done file says it rests,
since a start may have been asked. Known wrongs: a session that
says it rests with a turn it meant to go on with stalls where it
lands until a word comes; a word that comes between the last read
and its pi's close is its node's to bring on; a pi that dies
between the kept presence and its taking back leaves that presence
untaken in a log still here; a word that came while it packed
leaves the kept presence untaken in the log that travels, which a
start where the node keeps presences marks, and which, landed where
none does and carried back here within a day, a start here reads
over what the session said since; and a session on its machine's
default budget says no budget's name, since a default has none, so
the landing lays its carry only where its node says one machine
made both and a live session there draws on that machine's default
and looks; moved between any other pair and resting past the hour,
it wakes to a cold cache.

On arrival, `pi-carry arrive --by --why` tells the session by a
steer from the machine's pi-carry who carried it and why, never
as the person, and a node's carry as that node's: `--by` takes
only the node of the machine it left. One given the session's own address, or the address of
the hypha it arrives for, is told it asked the carry itself.
Presence says `fence` (`none`, `fence` or
`strict`, as `PI_SANDBOX` asks), which the node matches against
the machine it carries to.
