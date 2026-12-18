### Borrowing a Lend

A machine borrowing model calls, as a worker does from its maker, has
its node started with `--lends-from MACHINE`. A `"Lend"` asked of it
goes over the link reaching that machine, which knows this one by the
link alone, and the node writes each `Lent` it answers as a line:
`{"Head": {"status", "headers"}}`, then `{"Body": base64}` as it comes,
then `"Done"`; or `{"Refused": {"status", "why"}}`, before the head or
after it, which ends it. A node named no lender refuses every lend 403,
so a lender's own node hands none on. One whose lender no link reaches
now asks each other machine a link here reaches for the lend at once,
in the order of their names and once a lend, and never while a link to
its lender stands, whatever that lender answers. Each machine asked
judges for itself: a worker machine lends one beside it of what it was
handed, as below, and any other refuses. One that refuses, says nothing
before its link ends, or can't be asked at all, as one too old to
lend, is passed over for the next. One that has said nothing of the
lend when a link reaches the lender again is let go there: no machine
after it is asked, and the lender is, as it is whenever a link to it
stands. The lender is looked for each quarter second from when the
machine was asked, never at once, since a link that has ended reads
as reaching it for a moment after. One let go so, or whose link
ended after it took the lend,
may have asked it upstream, so the next asked may ask it again, as
pi asking again would. A link's end asks a lend only of an end whose
name a pinned key or a dialled line proved, whatever that end says or
declares it is, and never of a worker of its own machine: it refuses
each 403 itself, naming the machine and the proof missing. That holds
for the lender too, so a borrower whose lender's link nothing proved
borrows nothing. So a lender's node restarting, which ends every link
to it for a few seconds, borrows beside it for that gap, bounded by
the part of its day a worker machine lends the worker machines beside
it. Where none lends, or its lender's link ends before the lender said
anything of it, the node asks its lender again every quarter second for
up to two minutes, not counting the time the machines beside it were
asked; it then refuses it 503, saying too what each machine asked beside
it said, or that no link reaches one. Its journal says once that lends
go to the worker machines beside it, and once that they go to its lender
again, each time that changes. A node whose lender's last word refused
it whatever it asks, as cut off, as lent nothing, or as past its day's
cap, asks no machine beside it while no link reaches that lender: it
refuses the lend at once with that status and those words, until the
lender lends to it again, so no hand beside it lends past a cut or a
cap. A refusal of one request's shape, or a failure, keeps nothing
and lets nothing go. It keeps this in memory alone, so not through
its own start; and a capped worker machine whose lender stays away past
the day's turn borrows nothing until that lender answers. One whose link
ends partway through its answer is refused 503 at once, since pi's
answer has begun, as is one the link took but the lender never
answered, which asking again might lend twice. A client that hangs
up lets the lend go, waiting or not.

A lender may hand a borrowing machine a budget of its own instead.
Its file's vm entry names one as `"hands": NAME`, a budget whose
`upstream` is a path on the borrowing machine, such as its own model
relay, and whose `key` command prints its key on the lender. Over
each link it lends by, to an end whose hello says `hands`, the
lender's end sends a `"Hands"` frame as the link comes up and every
ten minutes: `lend`, a lend file naming that machine alone, with the
vm entry's `requests_a_day` and `usd_a_day` and that budget less its
`key` and its `spend_watch`, since spend-watch is the lender's own,
and `key`, the key the command printed. The borrowing machine holds
a model's lend to `usd_a_day` and the day's count alone, asking no
spend-watch of its own. Each minute the lender's end reads its file
and its cuts again, without the key: where the file no longer hands
that machine a budget, `mycelium lend cut` cut it off there, or the
budget names a `spend_watch` that the lender's own spend-watch won't
let be spent, it sends a `"Hands"` whose `lend` names no vm and whose
`key` is empty, which takes back what was handed, and sends it again
every ten minutes while it hands nothing. A link that comes up with
nothing to hand sends one too. A cut is read before the file, so it
takes back what was handed whatever the file says. A file that can't
be read, or that names the machine whole twice or says its longest
`prefix` twice, says nothing of
whether it is handed, so it leaves what was handed standing until it
lapses, and a bad edit on the lender never stops every borrower at
once; a key that can't be had does the same. So an edit meant to
stop a hand that leaves the file unread, or the machine named
twice, stops it only at that lapse: 25 minutes past the later of
the last hand and of when no link was last seen to reach the
machine, and up to a day where none reaches it (below). The
lender's log says `MACHINE is handed nothing new, and what it holds
stands until it lapses: WHY` where that link's last word handed a
budget less than 25 minutes before, and `MACHINE is handed nothing,
and nothing it may hold is taken back: WHY` after a take-back,
before the link said anything, or once those 25 minutes are out,
since the machine may then hold none, or what
another link handed it. `mycelium lend cut` takes it back at the
next look whatever the file says, where a link reaches the machine.
A take-back says why in the
lender's log too, once for each reason, as `MACHINE is handed no
lend: WHY`: that the
machine is cut off, that no lend names it, or that its lend names no
budget to hand it. The lender's node keeps the reason it last said of
each machine, so one is said again only where it changed, the
machine was handed a budget between, or a look of any link to it
found the budget the machine's own again, never at each look or
each time its link comes up. Such a look asks no key, so it ends
every reason but a key not had. That one a key had ends, or another
reason said in its place: the node keeps one reason a machine, so
where another was said and ended while the key is still not had,
the key not had is said once more by the next link to ask the key
whose own last look didn't find it not had, said or not: one still
up within its pace, as that runs out, one still up past its pace or
holding no hand, at its next look, or one that comes up. A look that
finds another reason asks no key, so the link that said the key not
had is such a link itself once a look of its own found the other.
Until then,
which where no such link is left is until one comes up, the log's
last word of the machine is the reason since ended. Whoever reads
the log for why a machine holds no budget can have the reason that
stands said with `mycelium lend cut MACHINE` and, once the log says
`MACHINE is handed no lend: MACHINE is cut off from this machine's
lend`, `mycelium lend uncut MACHINE`: the link's
look at the cut takes the old find's place, and its next look says
what it finds anew. That line comes at the next look of a link the
lender lends by to an end whose hello says `hands`: a minute after
its last, or once a hand then being made is done. No other link
looks, so where none such reaches the machine the line never comes.
Nor does it come where the cut is already the reason the lender
last said of the machine, as where a cut was said, lifted and laid
again with no look between: the look takes the cut as its find
unsaid, so the cut may be lifted all the same, a minute on or once
a hand then being made is done.
A `mycelium-lend:` line that refuses the machine a lend as cut off
can come sooner and shows no look: where the cut is lifted before
the look, nothing is said anew. The cut refuses the machine's lends
until it is lifted and takes back what the machine holds, a
worker's fed tokens among it, which is handed again only once a
hand can be made: not while the key is still not had. The lender
keeps reasons
of 1,024 machines: past
those the one asked of longest ago is forgotten for each new one, a
machine being asked of as its link comes up and at each look while
its reason stands, so a machine that
never links again holds no place, and one forgotten has its reason
said once more when its link next comes up, never at each look. Each
look reads the cuts and the file once, and whether the machine is
handed a budget, why where it isn't and whether it is fed all come of
that one reading. The key is had after it, within its command's 30
seconds, and then each token due is minted, within 30 seconds each
and behind those another link mints, so a cut made between a look and
its hand being sent, key and tokens both, is seen by the next look,
for what is fed as for the hand. A lender that
reads no lend file hands no machine anything, and says nothing of
it.

Spend-watch is weighed as for the lender's own lends (see What a
Model's Lend May Spend): one past an allowance takes the budget back,
and so does a silent one, since the lender lends nothing of that
budget itself while it can't tell what is spent, and `usd_a_day` was
set beside spend-watch's hold, never in its place. The first look
that finds it within again hands the budget again. A lend being
answered on the borrowing machine when what was handed is taken back,
or its time passes (below), ends within a second, refused 503, as a
cut ends one; one handed again meanwhile goes on.

No `"Hands"` is answered. A link's frames come in the order they were
sent, and each is said again: the borrowing end hands its node the
last again each time the link comes up, and the lender says the last
again every ten minutes, so one its node didn't take, or a take-back
lost as the link fell, reaches it within that. Whatever is lost while
a link stands, what was handed ends 25 minutes past the last it was
handed.
The borrowing node takes one only over a link whose far key proved
it, never one whose hello alone names the machine, and only from the
machine `--lends-from` names, refusing any other, and only where its
budgets name no `key` command. It takes one only from that link's
own end, by the path its asks come, and refuses a client of its
socket that names the machine, saying so in its log once, so no
process of the account can put its own budget and upstream in place.
It keeps it in memory, and in one file kept in memory as said below,
never on disk or in a log, for 25
minutes past the last it was handed while a link reaches the lender,
so a lender that stops handing can't leave one standing; each it
takes replaces the last whole, and
one it refuses leaves nothing handed, never the one before it, which
it says in its log once, so it borrows each lend until a lend it can
take is handed. Its log says a lend handed only where a budget came
and it held none, and a take-back apart: that the lender took back
what it held, or, once until a budget is next handed, that the
lender hands it none and it borrows each. A lend that ends at its
25 minutes with a link reaching the lender, which sent no word of
it, is said once too, as lapsed, and a take-back after adds nothing.
That is said by the look that finds it ended, which is the next lend
asked or the next hand taken and may come long after the 25 minutes:
a lend asked says it lapsed with no word since, and a hand says it
is past its time as the lender's next word comes, and no more of the
time before: a lend a link came back to stood, and was lent of,
until that hand. A hand that is itself a lend takes its place in the
same turn, so only a hand that is none says there that the machine
holds none and borrows each. One
that ended a day on with no link (below) leaves the log's last word
that it holds none as well, so a take-back after it adds nothing
either; one whose link came back just before that day is said as
lapsed. Each word is of what one look at what it held found, and a
hand taken and a look that ends a lend each have their turn, so the
log's lines come in the order the changes did; the tokens fed with a
hand are written within its turn, so the tokens written last and
the lend held, or left as nothing, are of one hand. A hand refused
as no lend has the tokens it carries written all the same, and
takes none away, though it ends the lend: a token stands until its
own time. A take-back that carries tokens, as one to a machine a
lend names does, has them written as a budget's are and takes none
away, so a machine whose budget is refused or whose entry hands it
nothing keeps what it is fed. One that carries none, as one to a
machine cut off or named by no lend does, takes away every token
fed before it; so does one from a lender that holds no token
standing, which can't be told from a cut: none of its mints came
through since its node started, its feeds file names none now, or
each it held ran out. A lender says a take-back anew at its next
look where whether the machine is fed changed since it said one, so
a machine handed nothing and then cut off, or named by no lend, has
its tokens taken away within that look, and one whose cut is lifted
is fed again then. Over a link that feeds nothing, as one to an end
that is no worker, the machine is fed nothing either side of a cut,
so the cut says no take-back anew. That leaves a token standing
only where the machine didn't drop it at the take-back such a link
said before the cut, its node not taking that or failing to take a
token away: one link holds a machine's name at a time, so the link
carries it alone, and that take-back, carrying none, asked the
machine to drop each token a link before it had fed. It is said
again at the first look once its pace of ten minutes is out, or as
a link that hands to the machine comes up anew, and the cut brings
it no sooner, where the cut of a machine fed until then is said at
the next look. A link the lender doesn't lend by, or one to an end
whose hello says no `hands`, takes the machine's name all the same
and says no `Hands` at all, so under it such a token stands until
its own time runs out. The worker's log says of each token a
take-back took away that a take-back fed this machine nothing. A
node takes its hands and its
looks on one thread, and a hand's turn waits on nothing, so no
look comes between a lend
past its time ending and the lend that takes its place; the turn
alone wouldn't keep one made on another thread out. Its counts and
cuts are
kept in `lend/handed/` under the
account's state folder, and the cuts in `lend/cuts.json`, which
`mycelium lend cut` writes, cut it off too. Once it holds one, each
lend is lent by it first, as a lender lends its own, and borrowed
from the lender as above only where that lend is refused 403 for a
budget asked that isn't the one handed, or 503 for an upstream that
can't be reached or counts that can't be kept, as where its state
folder faults, before anything is said. Every other refusal
stands, a cut's and a day's count's among them. The key goes to an
upstream under the borrowing login's own runtime folder, which an
agent a worker runs can't write. A hand is taken only where each
budget's `upstream` lies within that folder, named in it by plain names
or whole below it, never through `.` or `..`; another is refused, and
leaves nothing handed.

Those 25 minutes hold while a link reaches the lender, which hands
again well within them. What ends so has ended for good, though the
link then falls: only being handed again brings it back. Where no
link reaches it, the lender can neither hand again nor take back, so
what it handed stands on, and a borrowing machine goes on working
while its lender is out of reach: held by its own `usd_a_day` and
day's count, counted as before by the UTC day, until a day past the
last its node took it, when the log says it ended. That day spans two
UTC days, so a machine out of reach may make up to twice
`requests_a_day` and spend up to twice `usd_a_day` before it ends. It
is a day by the clock or of the machine's running, whichever says
longer, so a machine asleep still counts it and a clock set back
doesn't stretch it while its node runs. Across a node's start the
clock alone says how old it is, so one set back between a hand and
that start stretches the day by as much, and never by more than the
hand's age then. Where the lender dialled the link it runs from
when that link last gave the node what it held, as it does each time
the node starts again, which may be later than the lender said it.

The node's log says that it lends so at the first lend made past the
25 minutes, with how long ago it was handed and that no link reaches
the lender, and at most once a quarter hour after, with how many were
made since: a line for the machine, never one a lend, and none for a
lend given back unasked. Once a link reaches the lender again its
word rules: what it hands or takes back as the link comes up replaces
what stood, and the log says how many lends were made past the 25
minutes and what they were charged by then. Where it says nothing,
what was handed ends 25 minutes after no link was last seen to reach
it, so an answer under way as the link comes back isn't cut before
the lender's word arrives. One cost stands: a take-back can't reach a
machine no link reaches, and a lender whose node or machine is
stopped is one no link reaches. So stopping it is no cut, and a
budget cut on it bites there only once a link is back or the day
ends, though `mycelium lend cut` run on the borrowing machine still
cuts it at once.

A node that starts again holds what the node before it was handed,
as old as it was, so one started while no link reaches its lender
goes on lending: only on a machine no person works on
(`--unattended`) whose sessions run as another account than its
node's. A worker machine's sessions run so, but its node isn't
started so yet, so a worker machine's node that starts again holds
nothing until it is handed again. A node that does hold them so
writes each hand it takes whole to
`handed.json` in the `mycelium` folder of its login's runtime folder,
beside its sockets: a file of mode 600 in a folder of mode 700, its
account's alone, read once as a node starts. The file holds the key
and is held again unasked, and only there can nothing but the node
have written it or read it. Anywhere else a process of the node's own
account could put its own budget and upstream in place by writing
one, which a client of its socket is refused, so there nothing is
written, one found is removed unread, the log saying why, and a node
that starts again holds nothing until it is handed again.
It is written only where the system itself says that folder is kept
in memory, on a tmpfs or a ramfs, as a worker machine's is, though a
tmpfs's pages may be written to swap where the machine has one; where
the system can't say, as off Linux, nothing
is written, the log says so once, and a node that starts again holds
nothing until it is handed again, which a link its lender dialled
does as the node takes its asks. The file is removed when what was
handed is taken back, is replaced by one the node refuses, or is
found ended as a lend is next asked. One whose node is asked no lend
after it ended stays until its machine restarts, or until a node
that starts finds it a day old and removes it. One that fails a check,
of its owner, its mode, its folder, its age, its shape or the lend it
names, or that is a link, is removed unread, and the log says which
check and never what the file held. The tokens fed with a hand are
never in it, and a machine that restarts keeps none of it.

A machine that falls back counts a lend on both machines, so in a day
it may make up to twice `requests_a_day` and spend up to twice
`usd_a_day`: its own count and cap hold what it lends itself, and the
lender's what it borrows. This is a known bound, not a fault.

Where the lender dialled this machine, as a maker dials its workers,
the link runs apart from the node, and the lend crosses the `"Carry"`
connection to it: the node hands it as `{"ask", "asked": {"Lend":
lend}}`, and the link answers `{"ask", "reply"}` once it is asked, then
`{"ask", "lent"}` a line a piece. The node never waits on a lend's
reader: it holds at most 1024 pieces, 16 MiB at most, for one that
has stopped taking them, and past that, or once the reader hangs up, it
writes `{"unlend": ask}`, the link lets the lend go, and what was handed
on ends short.

A `"Hands"` line on a `"Carry"` connection is taken only where the
node judges the client that opened it a link's end, as it judges a
relayed start's end: anywhere no person works, since only the node's
own account reaches its socket there, and where a person works only
from the node's own process or the person's login, never an agent's.
Any other is refused, said once in the node's log, so no process of
the account can carry in the lender's name and plant a budget.

`mycelium lend serve --listen PATH [--budget NAME]` serves pi's model
requests on `PATH` as a machine's model relay does, so a pi whose
`PI_PROXY_RELAY` names `PATH`'s folder sends there. It makes that
folder open to its account alone, refuses one open to others, and
binds the socket for its account alone. Each request, HTTP/1.1 with a
body of a length or in chunks, at most 64 KiB of head and 32 MiB of
body, goes to the node as a `"Lend"` with only its `content-type`,
`anthropic-version`, `anthropic-beta` and `accept` headers, so pi's
credentials never leave the machine, and the budget named. One whose
body is coded is answered 415 unasked, which pi's zstd coding takes as
leave to send it plain. The head is answered with the lender's headers
but those of one connection, and the body in chunks as each `Body`
comes. A refusal before the head, or a request that can't be read or
lent, is answered with its status and an error shaped as Anthropic's,
`{"type": "error", "error": {"type": "mycelium_lend", "message"}}`,
and the connection carries the next request. A refusal after it, or a
node that stops answering, ends the connection short of the last
chunk, so pi reads the answer as failed. A pi that hangs up hangs up on
the node. It holds no key and asks for none, and never answers 421,
which pi reads as a relay sending it straight to the proxy: an
upstream's 421 is answered 502.

The lending machine's node is started with `--lend FILE`, a file
sealed as `declared.json` is, read again at every lend:
`{"vms": [{"prefix" or "name", "budget", "requests_a_day",
"usd_a_day"}], "budgets": {NAME: {"upstream", "host", "paths",
"auth_header", "key", "prices", "spend_watch"}}}`. A link's end
answers each lend the other machine asks by it, and a node started
without one refuses every lend 403. A machine is known by its link's
name, which a worker reached by `--via` says itself in its first hello,
so a `prefix` trusts the machines its provider makes. An entry says
a `prefix` or a `name`, never both, and a file holding one that says
neither, or an empty `name`, or either as `null`, isn't taken: the
lender's log says which, as `it isn't a lend: of its vms, entry N
counting from 1` and what that entry says wrong. An entry that says
a `name` is the lend of the machine named so, whole, and of no other
its name starts, at the lender: a worker machine handed its budget lends
the worker machines beside it a part of its own day whatever the
lender's file says of them (see A Worker Machine Lends One Beside It). A
machine its lender refuses asks no worker machine beside it, but by its
own node's rule alone, so what stops a node that doesn't keep it is a
cut on the machine that lends. Where none names a machine, of the `vms`
whose `prefix` starts its name the one with the longest is that
machine's lend, and the rest say nothing of it; an empty `prefix` starts
every name, so it is the lend of each machine no other entry names. So
an entry for one machine stands beside the entry its provider's
machines share. Which entry is a machine's own turns on the name its
link is known by, and a `prefix` trusts no more narrowly than that
name was pinned: a machine a make dials is held to the name booked
for it, and one first reached another way is known by what it said.
An entry that says a `name` is the lend of no machine whose link
only said that name: where no make of the lender's booked it, a lend
is refused 403, as `this machine lends nothing to NAME by the lend
that names it whole, as its link only said that name: no make of
this machine's booked it for the way its link came by`, and nothing
is handed or fed, so a hand an older link gave is taken back at the
next look. A key a link came in by proves no name for such a lend,
since no link a lend file lends over is keyed; a worker machine lending
the worker machines beside it goes by a key or a line of its SSH file
still. A way that books a name is pinned to it before any hello, and one
whose pin holds another name books nothing. The first name said
over a way in is held to that way after
and is only said all the same, as any machine the way let in first
could have said it. No `prefix` that starts the name stands in for
that entry, which may hold less than the prefix's does; the machine
is lent again once its link comes by the way of a make that booked
its name, or the entry is written as a `prefix`, which then lends
to every name it starts. A worker machine a make booked that a line of
the links file or a `--via` reaches too is refused while that other way
carries it, as that way booked nothing. Which of the two carries
the machine is settled as they dial and can change. The other way is
dialled before it knows its machine as a node starts, and as its
line is written into the file or put back there, and its link may
then take the make's over until the make's way dials again; and it
is dialled when the make's way lets the machine go, as where a dial
of that way fails or goes unanswered. The entry written as a
`prefix` lends to it with no gap; taking the line out of the file
ends its link, and the machine leaves the realm until the make's way
links it again; a `--via` goes only as the node is started
without it.
The take-back only asks a machine to drop a key and each token it
was fed, and one that kept either holds it until the key itself is
changed or the token runs out. And a `name` caps only
the machine a make booked: a `prefix` beside it still lends to any
other name the far end of a way in chooses to say. A
file whose entries overlap, or that says a `name`, is written only
once every lender that reads it runs a build that knows this rule:
an older one refuses the machines two entries start, or the whole
file for the `name` it doesn't know, and a lender pointed back to
one does so again. Refusing the whole file, it answers every lend
503 at once and feeds nothing from its next look, while a budget
already handed stands until it lapses, 25 minutes past the later
of its last hand and of when no link was last seen to reach its
machine, and up to a day with none, and
its log says only `it isn't a lend at line 0, column 0`. So the
file without a `name` is put back before a lender is pointed back,
never after. A `prefix` or a `name` said as null is neither said
nor left out, so it refuses the whole file the same way, where a
build before this rule read it as left out: a file that says one is
mended before its lender takes a build that knows the rule. An
entry turned from a `prefix` into a `name` takes
the hand back, at the next look, from each machine with a longer
name that held it; each such machine was handed the budget's key,
so that key is changed where one of them isn't trusted with it.
A lend is refused 403 for a
machine cut off, one no entry names, one an entry names whole
whose link only said its name, or one that more than one
entry names whole or whose longest `prefix` more than one says,
the refusal saying which and how many, a
budget asked that isn't the machine's, a method but `POST` or `GET`,
or a path not one of `paths`, nor below one of them ending `/*`
(a path names only itself, since below one a model serves can lie
another that spends far more, as a batch does), or holding a `.` or `..`
segment or anything but letters, digits, `/`, `_`, `-` and `.`, with
a query of those but `/`, and `=` and `&` besides; 400 for a header
or body that
can't be read, 413 for a body past 32 MiB, and 429 once the machine
has made its `requests_a_day` that day, by UTC. A budget bounds how
many requests and to which paths, and a model's what each costs, as
What a Model's Lend May Spend says. The count is
kept in `counts-DAY.json` in `lend/` under the account's state folder,
whatever the node's `--state`, since `mycelium lend cut` asks no node,
and changed under a lock on `lend/counts.lock`, so two nodes lending
from one account lose no count; a lend waiting more than a moment for
another node's hold on it is refused 503. A lend is counted before it
is carried and given back, to the day it was counted in, where its key
can't be had, its upstream can't be reached or asked, or the machine
is cut off or its borrower lets go before it is asked whole, so a
lender's outage spends no machine's day; never once it was asked
whole, since an answer that fails may still have been made. A cut or
a borrower letting go ends a lend while it is sent as well as while
it is answered. An upstream that hasn't taken the whole request
within two minutes, or begun its answer within ten, or that goes five
minutes without a byte once it has, is answered 504. One that passes
goes to
`upstream`, a
socket's path, or
where relative one in the account's runtime folder, for `host`, with
only the headers the shim hands on and `key`'s command's output in
`auth_header`, where a key is named: the borrower's own credentials
never leave it, and the key never crosses to it. A lend file that
can't be read, which says why only in the lender's log, and there
only what kind of fault, with the line and column of the first
fault the text holds, or which entry of its `vms` it is and
what that entry says wrong, never the words found (a lend is read
with the last of a key one object says twice, so a file that is no
lend and says one twice says that key's place in the fault's stead,
as `it isn't a lend, and a key is said twice at line L, column C`,
the end of the key's second saying wherever its colon stands, and
the fault's own once the key is said once; a file that can't be
opened says no place), or an
upstream not answering is 503. The node reads the file once as it
starts too, so a lend not taken is in the log before any lend is
asked, as is where one that is taken says a key twice in one object
(`this machine's lend, FILE, says a key a second time at line L,
column C, and is read with only the last saying of it`), which no ask
says; and its `health` names a source `lend`, read afresh at each
ask: `refused` with that why while the file isn't taken or isn't a
plain file, its cuts can't be read, every machine is cut off, a
machine it lends to names a budget it doesn't keep, more than
one entry names one machine whole or says one `prefix`, or the
file is a lend and says a key twice in one object (`its file says
a key twice at line L, column C, and it is read with only the last
saying of it`), the first of those that holds, so what stops every
machine is said before what stops some, and that before what may
stop none, though a budget not kept or an entry said twice has the
key's place said after it, `WHY; its file says a key twice at ...`,
since the last saying is all either is judged by and the key may
be why; `refused` so said of a key alone is of a file that lends
what its last sayings hold; and `answering`
otherwise. The lend file, its cuts, the day's tally and spend-watch's
word are each read only as a plain file, opened without waiting, so
a pipe or a device at one's name never holds the lender, and of 16
MiB at most: a longer file is refused as what is no plain file is,
unread where it says it is longer. A feeds file is read so too. A key
that can't be had is 502. An interim head the upstream sends, 1xx but
101, is passed over for the one after it, and a 204 or 304 has no body.
An upstream that answers 421, its connection misdirected, is asked
once more on a fresh connection before anything of its answer goes to
the borrower, and the second answer is handed on, 421 or not; one
that can't be reached or asked again hands on the first. It is still
one lend, counted and charged once.
`mycelium lend cut MACHINE`, or `--all`, cuts a machine off at once,
kept in `lend/cuts.json`, changed under a lock on `lend/cuts.lock` so
cuts made at once all hold: each lend it asks is refused, and each being
answered ends short within a second, until `mycelium lend uncut` lets
it back. Each prints a line of JSON, `cuts`, the file it wrote, and
`cut`, the machines cut off now, and the node says in its log at start
which file it reads, so a cut made where the node doesn't look shows.
One machine isn't let back while every machine is cut off. Cuts that
can't be read cut every machine off, saying why in the lender's log,
until `--all` writes them anew. Each lend that reaches a lender,
refused or not, is written to the node's log as one line,
`mycelium-lend:`, a space and JSON of its `time`, `lender`, `vm`,
`hand_of`, `service`, `budget`, `model`, `upstream` host,
`request_bytes`, `response_bytes`, `status`, `asked`, the times it was
asked whole of its upstream, `duration_ms` and `outcome`, and never its
body, headers or key. `upstream` is null where the lend was refused
before it was sent there, so a line naming one is one that was. A
model's line says `charged_usd` and `spent_usd_today` besides, once
it is settled.

A lending node asked to stop, by its service manager's terminate or
Ctrl-C, lets the lends it is answering end first. From the stop it
takes no new lend: each is refused 503 at once, before anything of it
goes upstream, its `why` exactly
`this machine's node is stopping, so it takes no new lend; ask again soon`.
Every borrower compares those words exactly, so they never change: new
words would end an older borrower's wait at once.
A borrowing node that hears that as the first word of a lend asks it
again every 5 s, for as long as it waits on a lender no link reaches,
and then tells pi 503 in its own words, naming the lender as the
machine it borrows from and saying its own node runs on, since an agent
once read a lender's stop as its own machine going away; pi asks
again on the 503 itself where an older node hands it on. A stopping
lender's link goes with its node, well within that wait, so the last
ask most often finds no link. Where a lend's wait ends on such an ask,
the borrower that heard the stop at any ask of that lend says it all
the same: that the lender said its node was stopping and lent nothing
within the wait, then what the last ask found, then that its own node
runs on, rather than only that no link stood. A lend first asked once
the link has gone heard no stop and is told only that no link stood,
and one whose link goes with an ask unanswered is refused at once in
the link's words. Those in
flight run on, for at most `--lends-drain-within SECS`, 60 unless said,
which leaves the rest of the stop time within systemd's default stop
timeout of 90 s. A lend counts as in flight until its link has written
and flushed the last piece of its answer into its own connection, not
only until that piece is queued; that is not proof the other end read
it, which a connection ended at once after may still lose. A whole
answer still queued at the bound is cut as any other, its borrower
hearing its link end partway through. The
node runs on as ever meanwhile, and its links, holds and watches end
after, so its unit must send the terminate to the node alone, as
systemd's `KillMode=mixed` does: one sent to its links' own processes
too ends them at once. At the bound each lend still going is cut, its
borrower is told 503, `the lending machine's node stopped before the
lend ended`, where it still takes what it is sent, and its
line's `outcome` says `cut by the node's stop`, never
`let go: its borrower stopped reading`, its `response_bytes` what it
had sent; it is charged as any answer cut short is. A second stop
meanwhile cuts them at once. Either way the stop waits as long as 5 s
more for each cut lend to write its line. A node with no lend in
flight stops at once.

#### A Worker Machine Lends One Beside It

A machine handed its lend, as a worker machine is, lends of that hand to
a worker machine beside it too, so a worker machine the machine that
made them both never reached, and so handed nothing, can still ask its
models. It takes a `"Lend"` frame (frame 19) from an end it hears as a
machine beside it, neither its worker by its way in nor a machine it
made, whose name something proved: its link came in by a key pinned to
it, or this machine dialled it by a line of its SSH file, as for a quest
read between two worker machines. Any other such end is refused 403 as
before.

It lends that machine only what it was handed: no lend file's budget,
and nothing borrowed on from the machine it borrows from itself, so a
loan is never lent on. Every refusal its hand says stands, and the
machine asks the next.

An end that holds the hand, as one this machine's node dialled does
where the node lends by no file, answers by it. Any other, as one
the other machine dialled, which SSH runs apart from the node, asks its
node on the socket: `{"LendBeside": {"from", "lend"}}`, `from` the
machine its link proved and `lend` as a `"Lend"` request says it,
answered a `Lent` a line with no reply first. The node takes it only
from a link's end: a process the kernel names, which no session
claims, with no mark of a fence or an agent's unit, not barred from
gaining privileges, not started by its account's service manager
outside the node's own unit, and whose id wasn't taken again since
it connected. Any other asker is refused 403, `MACHINE lends a room
beside it only what the end of that room's link asks, and this asker
isn't a link's end, since CAUSE`, and the node's log says the same
with the machine it named. Where the node can't be asked, or answers
what is no lend's, as one built before this does, the end refuses
502, saying which.

Each such lend is counted in the lending machine's own day, against
the `requests_a_day` and `usd_a_day` it was handed, and again under
the borrowing machine's name, which has no limits of its own, so the
day's counts say who used the hand. A worker machine beside it is
refused 429 where one more request, or what this one may cost at its
most, would take the lending machine's day, its own lends and every
worker machine's, past one part in two of either, so the other part
stays whole for its own sessions: `MACHINE lends ROOM, a room beside it,
no more for now: N of its M requests a day are made, and one more would
pass the one part in 2 it lends the rooms beside it`, or the like of the
dollars spent or held. For now, since what a day holds falls as its
lends settle; the log says so the first time a day it refuses each
machine, and no more that day. Only model calls are lent so: a forge's
budget is refused 403. A worker machine holding nothing handed it now
refuses 403 in its own name. `mycelium lend cut ROOM` on the lending
machine cuts a worker machine beside it off, refused 403 as any machine
cut off is, and what it is being answered ends short within a second, as
any cut's. The lend's
`mycelium-lend:` line names the borrowing machine as its `vm` and the
lending machine as `hand_of`, which is null for every other lend.

#### Tokens Fed Beside a Lend

A lender may feed the workers it lends to tokens their own programs
read, such as a forge's for their git, minted where the lender holds
what mints them. Its node names them with `--feeds FILE`, sealed as
the lend file is, since it names commands the node runs, and read
afresh each time a token is asked for:
`{NAME: {"command": [PROGRAM, ARG...], "every_s"?}}`. A name is
lower-case letters, digits and hyphens, at most 32, starting with a
letter; a program is named whole, and prints the token alone on one
line within 30 s. A token that is a JSON web token whose claims say
`exp`, as whole seconds since the epoch, stands until then, whatever
`every_s` says; one whose `exp` isn't whole seconds is refused, as a
mint failed, so `every_s` never stands in for it. One that says none
stands for twice its feed's `every_s`, a whole number of seconds at
least 600, how often a hand carries it; with no
`every_s` it is never fed, so no time is made up for it. One run out
is never fed. A feed's `every_s` bounds every token of it, whether
or not it says an `exp`, since a token's maker may stop honouring it
sooner than it says: one is minted again once the `every_s` the file
says now has passed since its mint. A file not taken, as one opened to
others' writes a
while, mints nothing and feeds only the tokens held still standing,
saying why in the log once a change: so a worker keeps what it was
fed till it runs out, unless the lender holds none standing and a
take-back then carries none. Feeds ride a lend, so
a node given `--feeds` and no `--lend` feeds nothing and says so as
it starts, and nothing is fed while the lend file can't be read.

Each `"Hands"` the lender says to a worker its lend file names and
that isn't cut off, a budget or a take-back alike, carries `"feeds":
[{"name", "token", "until"}]`, `until` when the token stands to,
as above. One to a
machine cut off, or one the lend file doesn't name, carries none, so
a cut stops its tokens as it stops its calls. Nor does one to a
machine an entry names whole whose link only said that name: it is
fed as it is handed, nothing. A feed follows being
named, by one entry alone, whatever that entry lends: a machine
whose entry lends it no requests a day is fed all the same, and
only a cut, or a name only said, stops both. None is carried either
to an end that isn't a worker, and an end of an older build reads none.
Feeds ride a hand said, so while none can be made, its key not had or
its lend file unread, none is fed. A token is minted as a hand is made,
when none is held, the one held runs out within two hours, or half
its life where that is less, or its feed's `every_s` has passed
since its mint: with tokens that last a day and no `every_s` each is
minted about once in 22 hours and reaches every worker within ten
minutes, one lasting an hour is minted each half hour, and one of a
day whose feed says `every_s` 21600 is minted each six hours. A hand
waits for its mints, at most 30 s a feed. A mint that fails is tried
again no sooner than five minutes on, and leaves the token held fed
while it stands; its why says how it failed, never what it printed.
Tokens are held in memory alone and never logged, nor said in
`health`. The node's `health` names a source `feeds`, its file read
afresh, `{"name": "feeds", "file", "state", "why"?, "feeds": {NAME:
{"until", "left_s"}}}`, naming only the feeds the file names:
`refused` with why while the file isn't taken, a token held runs out
within the hour, or a quarter of its life where that is less, a
mint failed with none standing, or, where its feed says `every_s`,
its last mint failed, said `NAME stands N s more, and its mint
failed: WHY` from the first that fails till a mint stands, since its
maker may have dropped the token held; and `answering` otherwise.

A worker takes them only as it takes a hand, from the machine
`--lends-from` names and by the paths above, and writes each standing
one into its folder, as the file NAME holding the token alone:
`--feeds-dir NAME=DIR`, given once for each feed it names, gives the
feed NAME the folder DIR of its own, so a program let read one
feed's folder reads no other, and `--feeds-dir DIR` is the folder
for every feed not named so. A given holding `=` with no `/` before
it is `NAME=DIR`, refused where NAME isn't one a feed may take;
anything else is a DIR. One folder given twice, for two feeds or for
one and every other, is refused, since a program let read it would
read both. A feed no folder takes is said in the log as not
written. It writes `.NAME.new` beside it, made anew with mode
0640, and renames it into place, so a reader never meets half a
token, and leaves a file already holding the token in the folder's
group as it is. The node never makes the folder or changes a file's
group: the folder needs its set-group bit, as mode 2750 gives it, so
each file takes the folder's group, whose members alone read it. One
that would take another group is never put in place, and what was
beside it is removed, said in the log as not written. One feed not
written never stops the rest, and hands are written one at a time.
The log says each feed written anew, with its folder and when it
stands to, never its token. Each folder keeps a hidden record,
`.mycelium-feeds.json`, of each feed the node wrote there and when
it stands to, written with mode 0600 and renamed into place before
any token is, so a token is never put where it can't be recorded.
The record is read only as a plain file of 16 MiB at most, opened
without waiting: where it can't be read, nothing is written into
its folder or taken from it, and the log says why.
Only what a record names is ever taken away, with the `.NAME.new` a
write left beside it, so another's files in a folder, or one there
before the node, are left as they are; a folder or a link never is.
A feed recorded is taken away at once where a take-back carries no
token, as one to a machine cut off does, or where it goes into
another folder now, and otherwise only once its token runs out: a
hand that carries a token and lacks this one, or a budget's that
carries none, as one from a lender whose file or mint failed,
leaves it standing. So a feed dropped from a lender's file is taken
from no worker before its time, unless it was the last and a
take-back tells the worker. Each minute the node takes away what ran
out, so a worker its lender no longer reaches keeps no token past its
end. The log says each taken away, its folder and why. A folder no
longer given is out of the node's reach, so what it wrote there is
left to run out where it is. Without `--feeds-dir` nothing is
written, and the log says so once.

A worker passes on to a machine beside it what its own lender fed
it, so a machine just started holds its tokens as its nearest link
comes up and not only as its lender's does. Each `"Hands"` a lender
says to a worker it feeds carries
`"would_feed": {"prefix", "not_prefix"?, "cut"?}`, the machines it
would feed, read as the hand is made and kept nowhere: `prefix` each
prefix one entry of its lend file says, `not_prefix` each prefix more
than one says, and `cut` each machine nothing is passed on to: one
cut off; one an entry names whole, which only its lender feeds; and
`*` where every machine is cut off or the cuts can't be read. A look that
finds them changed, as by a cut of another machine, hands at once, so
a cut reaches every worker within a minute of it; until then a worker
passes on by what it was last told. A worker passes on only over a
link its node keeps, to an end that takes hands and that something
proved as a machine beside it as the link opened, as for a lend
asked beside; only where the longest of the prefixes it was told
that starts that machine's name is in `prefix`, the name is not in
`cut` and its own cuts don't cut it off; only the tokens its
lender's last hand carried that still stand, each with its name,
token and `until` unchanged; and only while that hand is no older
than twenty minutes, so a worker whose lender has stopped handing
to it stops.
It mints none and keeps them, with what its lender would feed, in
memory alone. A lender that says no `would_feed`, as a node from
before this, has nothing passed on, and so has one whose `would_feed`
can't be read whole, the log saying why once a change and never what
it held; the hand itself is taken all the same. What it passes on it
says as a `"Hands"` of no key whose `lend` is
`{"vms": [], "budgets": {}, "passed_on": true}`, as the link comes
up, within a minute of what it holds changing and every ten minutes;
a node from before this reads that as a take-back from a machine it
doesn't borrow from, and lets it pass. The end that takes one keeps
`passed_on` only where its own link proved the other end a machine
beside it, and takes it off any other hand, so the node reads its
link's judgement and never the far end's word. A node that borrows
from a machine writes what a machine beside passes on, into the same
folders and record, only until that machine's first hand since the
node started: from then its lender's hands alone write or end a
token, that first hand takes away each token a machine beside passed
on whose name it carries none of, and a take-back that carries none
takes them all away. Where that hand never comes, each ends as its
`until` says. What a machine beside passed on is never passed on
again: a loan is never lent on. The log of each end names the machine
and the feeds, never a token.

#### What a Model's Lend May Spend

A model's lend spends money, so the lender, which alone sees the
upstream's answer whole, caps it. A `vms` entry's `usd_a_day` is what
each of its machines may spend a day, by UTC; one naming none is
refused every model 403. A models budget's `prices` name each model
it may be asked, `{MODEL: {"input", "output", "cache_write",
"cache_read", "most_output"}}`, in dollars a million tokens, its
cache's written at a quarter more than `input` and read at `input`
where it names none; a model it doesn't name, or one priced below
nothing, is refused 403. Its `spend_watch` names the budget in
spend-watch whose money it spends; one naming none is refused 403.

A model's request must name its `model` and the most tokens it may be
answered with, at most the model's `most_output`, or it is refused
400. It names that most as `max_tokens`, as a messages request does,
as `max_completion_tokens`, as a chat completion's does, or as
`max_output_tokens`, as a responses request does: one alone is taken
whichever it is, two that agree are taken as one, and two that differ
are refused 400, since the lender can't tell which its upstream holds
the answer to. One naming a `service_tier` other than `auto`,
`default`, `flex` or `standard_only` is refused 400, as the prices
are no dearer tier's, and so is one asking as `n` any count of
answers but one, each of which may run to that most. So is one
naming a `previous_response_id`, a `conversation` or a `prompt` that
is no string: its upstream would ask with what it keeps, an earlier
answer's whole conversation or a prompt stored there, up to the
model's window and none of it in the body's bytes its reservation
counts.

Before it is sent, under the lock its count is kept by, it reserves
the most it can cost, its body's every byte as a token asked at the
dearest of the three input prices and its most tokens answered, and is
refused 429 where that with the day's spend would pass `usd_a_day`. So
requests asked at once can't all pass a cap none alone would. The
day's spend, kept in millionths of a dollar in `spent-DAY.json` beside
the counts, holds every reservation until it settles. A lend given
back gives back its reservation.

One asked whole is charged what its answer says it used, read only
from `usage` at the top of the upstream's JSON or of its `message` or
its `response`, in the body whole or in a stream's `data:` lines,
counting the most each count said, once the answer said it was done;
never clamped to its reservation, so a cap is passed only by what was
truly spent. A stream says it is done by a `message_stop`, a
`response.completed` or a `response.incomplete` event, or by a
`[DONE]` line; a `response.failed` event says no such thing. A
stream's line is read up to 8 MiB, as an answer that isn't streamed
is, since a responses stream says what it used on its last event,
which says its whole answer again: the lender may so hold 8 MiB in
memory for each stream it carries, and a line longer is passed over,
saying nothing. A usage
counts its tokens asked as `input_tokens` or `prompt_tokens` and
those answered as `output_tokens` or `completion_tokens`, its
reasoning's among them and never counted again. Its cache's tokens
are charged at the cache's prices and once: where it counts them
beside those asked, as `cache_creation_input_tokens` and
`cache_read_input_tokens`, they are added; where it counts them within
those asked, as `cache_write_tokens` and `cached_tokens` in its
`input_tokens_details` or `prompt_tokens_details`, they are taken
from those asked first, unless they come to more than it asked in
all, which none within could, and then they are added; and where it
tells none apart, every token asked is charged at `input`. So a chat
completion's stream is charged what it used only where its request
asks `stream_options.include_usage`, and without it is charged its
reservation, as any answer that never says what it used.

One whose answer says, as `service_tier` at its top or in its
`response`, a tier other than `auto`, `default` or `flex`, as an
account set to a dearer one has every answer say, is charged its
reservation however it ended, or what it says it used at the model's
prices where that is more: it cost more than those prices say, and
the lender holds no price to say by how much. One whose upstream
refused it, 400 or more with no usage, is charged nothing. One not
answered whole, as a stream cut partway, whose upstream stated its
tokens asked, as a stream's `message_start` does before any text, is
charged those at their own prices and its most tokens answered, never
under what it can have cost, since it may have been made whole
upstream but never answers past its most. One asking
`stream: true` whose upstream never answered, as one let go or cut
while the relay stalled, is charged its body's every byte as a token
read from the cache, and none answered: a stream heads its answer
before it makes any, and a session asks again mostly what its cache
holds. That is a fair charge, not a bound, so a cap isn't met by calls
none answered. Any other, cut before it stated them, whole but never
saying what it used, or not streamed and never answered, is charged
its reservation.

Before each, the lender reads spend-watch's word,
`spend-watch/budgets.json` in the account's runtime folder. Where it
is missing, unreadable, written more than 15 minutes ago or more than
a minute ahead, or says nothing of the budget, spend-watch is silent
and every model is refused 503. Where any entry of the budget's name
is marked `undeclared`, one it has seen spent but was never told of,
so with no allowance to keep it, every model is refused 503 too: a
marker of any value but `false` or `null` counts, so one that can't
be read refuses that budget alone. Where it says an allowance of any
entry of the budget's is refused, spent to its `allowance`, or as a
`share` used whole, the lend is refused 429.
