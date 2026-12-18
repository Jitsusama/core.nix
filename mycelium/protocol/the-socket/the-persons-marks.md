### The Person's Marks

A session's own files say a line was typed in it, and a steer's file
says who asked it, and any process of the person's account can write
either. So a node keeps marks of its own, in its memory and in a file
of its own account's: one of
each line a pi says the person typed at its own terminal, one of each
steer it delivered for an asker it saw was the person's own login,
and one of each start it began here for such an asker. Whoever would
treat words as the person's asks the node
whether it holds their mark. No words reach a node: a mark is named
by the SHA-256 of the words, written as 64 lowercase hex digits, and
no file a session reads or writes carries one.

A pi says a line was typed with
`{"Typed": {"session", "sha", "at"}}`, only for a line its own
terminal's input gave it: never one its command line handed it, a
host's prompt, a steer, or words under a header. `session` is the
session's id, in 1 to 256 bytes; `sha` is the SHA-256 of the line's
words whole, as UTF-8; `at` is when it was typed, a whole number of
milliseconds since 1970, none before it, within 60 seconds of the
node's clock. A key it knows none of is passed over. The node answers
`"Typed"`, and keeps `at`, the session, and two things only it knows:
`joined`, whether a terminal was joined to that session then, and
`fenced`, whether what the session runs is fenced away from it.

At the node's own socket a pi says it on a connection of its own,
which it may keep, and never on the one it says `Present` on, where a
node from before this page answers nothing. The node takes it from
one process alone: the kernel names the process at the connection's
other end, its number and its start read as the connection was taken
up, and at each `Typed` that process must be the one the node proves
owns `session`, as a carry's owner is proved: by the session's claim,
its start as the kernel tells it, its host's record where a pi host
holds it, and its log held open. It is proved at each line and not
once for the connection, since one pi owns one session after another.
A command a session runs is another process, so its `Typed` is
refused, whatever it names. `fenced` is `true` only where the node
reads that session's commands as running in the agent fence or a
stricter one at that look, on a machine whose kernel tells when a
process started and lets none trace another of its user; anywhere
else it is `false`, which says a program of the person's account
could have been the pi or typed at its terminal. `joined` is `true`
where the hold the session runs in counted a terminal joined, or, of
a conversation a pi host holds, where a join of it stood; `false`
where it counted none; and `null` where the node can't count: the
session runs in no hold it keeps, its holder counts none, or the look
failed.

At a worker socket a pi says it on the connection that holds its
session's presence, and of that session alone. That door proves which
connection holds a session and not that its process is the pi, since
a pi there and the commands it runs are one account in one fence. So
a mark said there bears `fenced: false`, always. `joined` is read of
the hold the connection's process runs in.

A reader asks `{"WasTyped": {"sha"}}`, and may name a `session`
beside it; one that names none writes `{"sha"}` alone, and a key
beside those two is refused. It is answered
`{"WasTyped": {"at", "session", "machine", "joined", "fenced"}}`,
`machine` being the node's own, or `{"WasTyped": null}` where the
node holds no such mark. `joined` is said always, `null` written, and
a reader takes one left out as `null`. With no `session` it is the
newest mark of that sum; with one, that session's alone, since two
sessions may be typed the same words. Any client of the node's own
socket may ask, and any asker of a worker socket, on a connection of
its own or on the one that holds its presence. A node answers of
the marks it keeps: those said to it, at a socket of its own, in this
run of it and in each run before whose marks its file held (below).
It asks no other machine.

A session asks of a steer it takes from its inbox with
`{"WasSteered": {"address", "name", "sha"}}`: the address the inbox
is named by, the file's name as it was delivered, in 1 to 128 bytes,
and the SHA-256 of the file's bytes whole. It is answered
`{"WasSteered": {"surface", "at", "typed"}}` or
`{"WasSteered": null}`. The node marks a steer as it writes it into
an inbox, before the file is named there, where it saw the person's
own login ask it: `surface` is the surface it proved asked, said
always, and `null` where it proved the login and no surface; `at` is
when, on the node's clock; `typed` is whether it laid on the line
that the person typed its words. On a machine no person works on it
marks so too a carry it took its own link's end's word that the
person asked. A mark is answered once and then dropped, so a file
copied back under its name is vouched no second time. At the node's
own socket it is answered only to the process the node proves owns a
session here that goes by `address`; at a worker socket, only on the
connection that holds a presence that goes by it. A refusal drops no
mark. The node spends a mark itself where it sends the marked steer
on to the machine its session was carried to parked (A Held
Session): it reads the mark by the file's name and the sum of the
bytes it sends, which drops none, and drops it as that machine
answers that the steer was told. The steer has crossed by then, so
the mark is dropped from the node's memory whether or not the file
the node keeps its marks in can be written; where it can't, the
file holds the mark until a write ends well, and a node that starts
before one holds it once more.

A session asks of the first words it was handed as it started with
`{"WasStarted": {"session", "sha"}}`: its own id, and the SHA-256 of
the value of `QUEST_WORKFLOW_FIRST_TEXT` as its start handed it,
whole. It is answered `{"WasStarted": {"surface", "at", "typed"}}`
or `{"WasStarted": null}`. A start's command says who sprouted it,
and any process of the person's account starts a pi handed words
that say the person did. So the node marks a start as it begins a
sprout asked at its own socket, before it asks the start, where it
saw the person's own login ask the sprout: `surface` is the surface
it proved asked, as a steer's is; `at` is when, on the node's clock;
`typed` is whether the sprout said its words were typed where it was
asked (`"Sprout"`'s `typed_here`), which is that surface's word of
its own prompt and another thing than a steer's `typed`, the node's
word that the steer's line says the person typed it. A session reads
`typed` as the person's own say, and a process of their account can
arrange what tells a process as the person's login: it writes a unit
that their service manager then starts as one declared. So a sprout
says `typed_here` in two ways and no other. From a session the
person signed in to at the machine's own screen and keys: its
asker's control group is the scope the machine made for that login,
outside the tree of their service manager, and the record the
machine keeps of that login, which no process of the account writes,
names the console of the machine it sits at, says it is a person's
and says it came from no other machine. Or as the program the node
proves asks for the surface the sprout names (`surface`, The
Socket): the one program this machine declares as proving its
surfaces, in the unit declared for it, where the node sees it run as
the person's login, a login that a machine no person works on never
has. A surface with a prompt of its own asks so, since none runs in
the scope of a login at the machine's own screen and keys, and the
program says it only of such a surface. This second way is the
proof a steer's `typed` stands on. Known wrong: this way holds
against habit and mistake alone, not against a process of their
account that no fence holds: such a one can set itself in that unit
and run that program, or ask that program as a surface does. A
sprout that says it from any other service, from a scope below that
manager, as a window the person opened runs in, from a login made
over a link or by the clock, naming as its surface the command's
own word (`command`) or one the node doesn't prove, on a machine
that reads no control groups, or where either can't be read is
refused as one whose login the node can't see, and starts nothing.
Known wrong: a process that runs commands
inside such a login's own scope, as a terminal multiplexer's server
started there does, says it from that scope. The mark is
taken back where the start began nothing on this machine: one
refused, one that failed, and one a link took to another machine,
whose node holds no mark of it. A start the node asks itself, as a
feeding's, bears none. A mark is answered to one session alone: the
first the node answers of its sum, to which it is bound for good.
That session is answered it again, as often as it asks, since its
pi begins again many times and asks anew each time. So a second
session handed the same words is vouched by no mark of the first;
two starts of the same words keep a mark each, the older bound
first. At the node's own socket it is answered only to the
process the node proves owns `session`, as a line said typed is
taken; at a worker socket, only on the connection that holds that
session's presence. A refusal binds no mark, and a node from before
`WasStarted` refuses it as a word it doesn't know.

A steer that crossed a link is written into its inbox by the link's
end, which may run apart from the node. That end asks its node to lay
the mark first, with
`{"SteerCrossed": {"from", "address", "name", "sha", "typed",
"surface"}}`, and is answered `"SteerCrossed"`: `from` is the machine
the steer crossed from, and `surface` which of the person's surfaces
asked it there, left out or `null` where none is said. The node takes
it only from the end of its own link with `from`, proved as an end
that hands it a secret is, and only where `from` is the machine that
made this one. The mark bears that surface, and `null` where none is
said. The proof of it is not this node's: the node of `from` proved
it and the link carried the word (A Link, `Steer`), so it says which
surface a steer came by and guards nothing against a node that lies.
It is a word of the node's own socket alone: a worker socket answers
it as it does any word it doesn't know.
The end asks before it writes any of the steer, by the name the
file is to have and the sum of its bytes, so a link that ends while
its node is asked leaves nothing in the inbox, and the steer's asker
hears that no answer came, as of any ask its link let go. An end
answered nothing in 2 s, or refused, delivers the steer unmarked,
and says so once in its log while its link stands, with why. One
answered nothing asks its node of no steer for the 60 s after, and
delivers each that crosses in them unmarked at once, since its
link carries nothing else while it waits. A steer a page asked in
the person's name is never delivered unmarked: the end refuses it,
writing nothing, wherever no mark bearing that surface was laid
(A Link, `Steer`). A mark laid of a steer its inbox then refuses
stands for no file until the bounds below drop it. One function
makes the sum both writers say (`steer::sum`), so they can't come
to differ.

A pick passed on lays no mark here, and is vouched as one is. The
person picks, on one machine, an answer for a session that machine
knows only by a stub this node told it, living on a third machine.
The end of this node's link with the machine the pick was made on
writes none of it, and hands it to this node with
`{"SteerPassed": {"from", "address", "steer", "on", "checked",
"dialled", "surface"}}`: `from` is the machine the pick was made
on, `steer` the pick as `Steer` says a steer's words, `on` the
machine its session lives on, `checked` whether the node of `from`
said it saw the person's own login make it, `dialled` whether this
node dialled `from` itself by a line of its SSH file that names it,
and `surface` which of the person's surfaces that node proved made
it, left out or `null` where none is said. `checked` and `dialled`
read as `false` wherever they aren't said `true`, left out or said
as any other word, so the node refuses such a pick as it does one
that says them `false`. `from` and `on` are each a machine's name
of at most 255 bytes, `address` at most 255 letters and digits, and
`steer` an object written in at most 16384 bytes that nests no
deeper than 64; one past its bound is refused whole. The node sends
the pick on to `on` as a steer the person asked here for that
machine alone, and answers as that steer is answered, `{"Steered":
{"machine"}}` with `machine` alone said, only where all of this
holds:

- who asks is the end of this node's own link with `from`: a
  process no session's claim marks, unfenced and under no agent's
  unit, that holds this node's claim on `from`. No word of the ask
  proves it;
- `dialled` is `true`. A machine that dialled here, one reached by
  a bare word of the node's start, and one a line reaches that its
  file names nothing for are each held to no key told beside their
  name, and a pick made there is not taken;
- `checked` is `true` and the pick says it is the person's;
- `surface` is said: the node of `from` proved which of the
  person's surfaces made the pick. That node tells the person's
  own login by less than it proves a surface by, so a pick that
  bears none, as a bare command's does, is turned back to the
  desk's row;
- the pick says an `act` of `answer`, a `want` or a `look`, a
  `value`, and beside them only `raised`, `from`, `at` and `id`.
  What the person types stays on the machine they typed it on;
- a session going by `address` is held here as living on `on`;
- that session's presence shows, now, what the pick answers: its
  `wants` by that `id`, with an ask whose `raised` is the pick's
  and one of whose choices gives the pick's `value`; or a look by
  that `id` whose `raised` is the pick's, the `value` being `seen`;
- the want is no `approval` and no call held for the person. A yes
  is given on the machine that asks it.

Any other pick is refused in one of the lines below, sent nowhere,
and the end says the line back to the machine the pick was made on.
A pick for a session whose machine is out of this node's reach is
no refusal of the person's answer, since nothing of it was written
anywhere: its answer opens `passed nowhere:`, then a space and why,
as a steer handed nowhere is said why (The Daemon Interface,
`unreached`), and no other refusal opens so. The steer sent on
bears no surface, since the surface that made the pick is another
machine's and a mark has no word for whose: the mark its session's
node lays of it (`SteerCrossed`) says `surface: null`. This node's
log says each pick it vouched, in one line that opens `relayed pick
vouched:` and names the machine it was made on, the surface that
made it, the address and the machine it went to, and each it turned
back or passed nowhere, with why; none says what was picked. That
the person made the pick is proved by the node of `from`, as a
surface is: this node proves which machine and which link said so,
and that the pick gives only what its session offered.

A clearing is passed on as a pick is, and no wider. It is an answer
that says `"cleared": true` in place of a choice (The Socket,
`Steer`), which ends its ask with no yes and no no and grants
nothing, and it is handed to this node in the same `SteerPassed`,
`steer` the clearing as it was said. The node holds it to each term
above of who asks, `dialled`, `checked` and `surface`, and in place
of the rest to these:

- the clearing says an `act` of `answer`, a `want`, `cleared` as
  `true`, and beside them only `raised`, `from`, `at` and `id`.
  One that names a `look`, or gives a `value` or words, is none;
- a session going by `address` is held here as living on `on`;
- that session's presence shows the want the clearing names,
  with an ask whose `raised` is the clearing's and which says
  `"clears": true`: its open panel takes a clearing. An ask that
  says none takes none from another machine, as a gate kept to
  its session's window, a row held for the person's word, and
  every ask of a harness from before the word;
- the want may be an `approval`. A clearing refuses the call a
  guard stopped and grants nothing, so it is the one answer to an
  approval that another machine's word passes on; a pick of the
  same ask is refused as above.

The steer sent on bears a surface, where a pick's bears none: the
`surface` the node of `from` proved made the clearing, unchanged,
so the mark its session's node lays of it (`SteerCrossed`) says
that word. A session takes a clearing only on a mark that bears a
surface, and this one is another node's proof, carried by the link
this node dialled by a line that names `from`: this node makes
none and mends none, and a clearing handed to it with no `surface`
is turned back, as a pick is. The answer is a pick's, and names
that `surface` beside the `machine` once the session's machine
laid its mark. A clearing refused is refused in a clearing's own
words, below; one for a machine out of reach opens `passed
nowhere:` as a pick's does. The log says one line of each, never
with what was cleared, opening `relayed clearing vouched:`,
`relayed clearing turned back:` or `relayed clearing passed
nowhere:`, so what was passed and what was refused are counted
apart from picks. The raising alone tells the showing the person
cleared: an ask said again in the same words under a new raising
is refused as changed, and clearing the raising that stands is
left to the machine the clearing was made on.

The node keeps 4096 marks at most, of every kind together, and 256
at most of one share: the typed lines of one session at its own
socket, those of one hold at a worker socket, the steers of one
address, and the starts the node began. A session's line said again
under the same sum takes the place of its mark. Past a share's bound
that share's oldest mark goes first, so no session, hold or address
spends another's; past the
whole bound the oldest of all goes first, whichever kind. Nothing
else ends a typed line's mark, and no clock does. A start's mark
bound to a session counts in the starts' share as one bound to
none does, and the oldest there goes first, bound or not.

The node keeps its marks through its own start. It writes them to
one file of its state folder, `marks-<realm>.json` beside
`carries.jsonl`: each mark it holds, oldest first, by sums,
sessions, addresses and files' names, never words. The file is for
the node's account alone, written whole beside itself and renamed
over what it held, and is not synced. A line's mark, and a steer's
that crossed a link, is written before its asker is answered. A
steer the node delivers at its own socket is written once its file
is named in the inbox, behind the answer its asker waits for. A
start's is written once its start began here, so a node that stops
before that keeps none of a start it can't say began. A mark spent
is written so before the answer that rests on it: a steer's as it
is answered, a start's as it is bound.
Where that write fails the answer is `null`, the mark stands as it
stood, and the node's log says once, for as long as writes fail,
that the marks aren't kept. So no start of the node vouches a
second time for a steer's file copied back, or for a second session
handed a start's first words.

A node reads the file once, as it starts, and believes it only
where the folder it lies in is its own account's and lets no group
and no other account write there. The file must be a plain file of
that account's, never a link, that no group and no other account
may read or write. It is of 8 MiB at most, reads whole as the node
writes it and holds 4096 marks at most. A file it doesn't believe
gives it no mark, never some of what it holds: the log says so
once, and the node writes its marks anew in its place. Where the
folder is not so believed the node keeps its marks in memory alone,
as a node from before the file does, and its log says so once. The
marks it reads are laid in their order under the bounds above, and
its starts are numbered on from them. The times beside the marks,
below, are in no file.

Beside the marks the node keeps when it last saw the person write
to a session, for an act its row holds to their line
(`typed_within_s`, The Socket), and nothing asks it of the node.
It is laid in three ways and no other. For a steer the node took at
its own socket, saw the person's own login say, laid `typed` on
and proved the launcher or the portal asked, once that steer was
written into an inbox here or answered as told by its link, and
never at the check alone. The portal's is one only as the node
proved it the program declared as `proves_keys` (`"Sprout"`'s
`surface`, The Socket). No other surface's steer lays one, a page's
among them, which
writes words in the person's name and proves no key they pressed:
for each session the steer was routed to, by the address the
node lists that session under and the machine it stands on, never by
a word the steer says. And for a `Typed` at its own socket that it
marked `fenced`, by the address it lists that session under. And
for a `Keyed`, below, that it took from the program it proved, by
the address and the machine it lists that cell under. A
steer told on a link's end's word, a mark another node keeps and a
`Typed` at a worker socket lay none. One time is kept an address,
the newest, as the node's own clocks stood at the laying and never
an `at` anything bears: the one that never runs back, which stands
still while the machine sleeps, and the time of day beside it, and
the line is as old as the longer of the two says, so a sleep only
refuses sooner and a time of day set back changes nothing; in
memory alone, carried by no link and gone at the node's restart;
and of 4096 addresses at most, the oldest going first.

A key the person types in a window joined to a cell passes one
program alone, the portal that hands it on to the cell's terminal,
on this machine or through a link. That program says so to the
node of the machine it runs on, as `{"Keyed": {"address",
"machine"}}`: the cell's address and the machine it stands on, each
as that node's record of the cell says it. The word bears no key
and no word of the person's, only that keys went. The node answers
`{"Keyed": {"again_s": 5}}`, the seconds its asker leaves before
its next word of that cell. The portal says it only while keys go
to that cell and never on a clock, so a window left alone asks the
node nothing; a word sooner than `again_s` is taken all the same
and grows nothing, since one time is kept an address. The node
takes it only from the one program its machine declares as
`proves_keys` (The Socket), and proves its asker at each word: a
process it judges the person's own, with no session, no agents'
unit and no command's service above it; whose program, as the
kernel names it, is the one the declared path leads to as the word
is asked; and still the process that connected, by when it began.
On a Mac, whose kernel keeps no folder of processes, the asker is
told the person's own as the node tells one there (The Socket); its
program is the one the kernel tells of the process, taken also by
the name a store keeps of the declared file in the `.links` folder
of a folder that file lies under, where that name is the same file,
and by no other second name; and it is held to the process that
connected by the number the kernel gave that process alone.
The portal runs in no unit of its own, in the scope of whatever
terminal the person opened it in, so no unit is asked of it, and on
a Mac no label of launchd's. By the same proof the node keeps the
surface `portal` of an ask the portal says it asks (`"Sprout"`'s
`surface`, The Socket). A
machine that declares none takes the word from nobody, and neither
does one no person works on, whatever it declares, nor one whose
kernel names no program of a process, as a Mac's that tells
nothing of the node's own process. The time is kept by the
address and the machine the node lists the cell under, an address
read in any case, and a cell it lists none of is refused with
nothing kept. It is a word of the node's own socket alone: a
worker socket answers it as it does any word it doesn't know.

Each refusal is one line that ends on what its asker does next, and
none opens as an unknown word's does, so a reader tells a node from
before this page by the words every such node says: `not a request`
at its own socket, and `not an ask of the worker socket` at a
worker's. A word of the wrong shape is refused in these words too,
never in a parser's, and a word one byte past its bound is refused
whole. A session or an address is said back cut at 64 characters,
its control characters escaped. In the rows of `SteerPassed`, HERE
is this node's machine, MACHINE the one the pick was made on and
THERE the one its session lives on, each cut the same way. A row
that says a clearing is said of a clearing alone; every other row
of `SteerPassed` is said of a pick, and of what is neither. In the
rows of `Keyed`, HERE is this node's machine, cut the same way,
and the cell the word names is said back cut at 32 characters of
its ADDRESS and 40 of its MACHINE.

| Asked | Where | Refused as |
| --- | --- | --- |
| `Typed` | either | `` `Typed` names a session, a sha and a time, as {"session", "sha", "at"}, and this doesn't: say all three `` |
| `Typed`, `WasTyped`, `WasStarted` | either | `` `session` is a session's id in 1 to 256 bytes, and this isn't one: say the id its presence says `` |
| any | either | `` `sha` is a SHA-256 in 64 lowercase hex digits, and this isn't one: say the SHA-256 of the words' bytes in lowercase hex `` |
| `Typed` | either | `` `at` is when the line was typed, in whole milliseconds since 1970 and within 60 seconds of this node's clock, and this isn't: say `Typed` as the line is typed `` |
| `Typed` | own | `the node can't tell which process is at the other end, so it marks no line typed: say it from the session's own pi on this machine` |
| `Typed` | own | `` process PID isn't the pi this node proves owns SESSION, so it marks no line typed for it: only that session's own pi says `Typed`, never a command it runs `` |
| `Typed`, `WasSteered`, `WasStarted`, `Keyed` | own | `the process that asked can't be told from one that took its number since: say it again on a new connection` |
| `Typed`, `WasSteered`, `WasStarted`, `Keyed` | own | `this node's look at its processes gave no answer in time, so who asks isn't proved: ask again` |
| `Typed` | worker | `` a line is said typed on the connection that holds its session's presence, and this one holds none: say `Typed` after that session's `Presence` `` |
| `Typed` | worker | `` SESSION isn't the session this connection holds, so no line is marked typed for it: say `Typed` on the connection that holds its presence `` |
| `WasTyped` | either | `` `WasTyped` names a sha, as {"sha"}, and a session beside it or none, and this doesn't: say the sum asked of `` |
| `WasTyped` | either | `` `WasTyped` names a sha and a session and nothing else, and this names more: say those two alone `` |
| `WasSteered`, `SteerCrossed`, `Keyed` | either | `` `address` is an address a steer reaches, of letters and digits alone, and this isn't one: say the one the inbox is named by `` |
| `WasSteered`, `SteerCrossed` | either | `` `name` is a steer's file's name as it was delivered, in 1 to 128 bytes with no `/`, and this isn't one: say the file's own name `` |
| `WasSteered` | either | `` `WasSteered` names an address, a name and a sha, as {"address", "name", "sha"}, and this doesn't: say all three `` |
| `WasSteered` | own | `the node can't tell which process is at the other end, so it is told nothing of a steer: ask from the session's own pi on this machine` |
| `WasSteered` | own | `process PID isn't the pi this node proves goes by ADDRESS, so it is told nothing of a steer sent there: ask from that session's own pi` |
| `WasSteered` | worker | `this connection holds no presence that goes by ADDRESS, so it is told nothing of a steer sent there: ask on the connection that holds that session's presence` |
| `WasStarted` | either | `` `WasStarted` names a session and a sha, as {"session", "sha"}, and this doesn't: say both `` |
| `WasStarted` | own | `the node can't tell which process is at the other end, so it is told nothing of a start: ask from the session's own pi on this machine` |
| `WasStarted` | own | `process PID isn't the pi this node proves owns SESSION, so it is told nothing of its start: ask from that session's own pi` |
| `WasStarted` | worker | `SESSION isn't the session this connection holds, so it is told nothing of its start: ask on the connection that holds its presence` |
| `SteerCrossed` | own | `` `SteerCrossed` names where a steer crossed from, its address, its name, its sha and whether it was typed, and this doesn't: say all five `` |
| `SteerCrossed` | own | `` `from` is the machine a steer crossed from, by its name, and this is no machine's name: say the machine at the link's other end `` |
| `SteerCrossed` | own | `` HERE takes no such `surface`: it is which of the person's surfaces asked a steer, in 1 to 32 lowercase letters. Say the word its node proved, or leave it out `` |
| `SteerCrossed` | own | `HERE marks a steer that crossed only for the end of its link with the machine that made it, and this asker isn't proved that end: deliver it unmarked` |
| `SteerPassed` | own | `` `SteerPassed` names where a pick was made, the address and the machine it is for, and the pick, and this doesn't: say all four `` |
| `SteerPassed` | own | `` `steer` is the pick as it was said, an object written in at most 16384 bytes, and this isn't one: say the pick the link's other end said `` |
| `SteerPassed` | own | `` `on` is the machine a passed pick is for, by its name, and this is no machine's name: say the machine the session's stub names `` |
| `SteerPassed` | own | `HERE passes a pick on only for the end of its own link with the machine it was made on, and this asker isn't proved that end: answer on THERE` |
| `SteerPassed` | own | `HERE takes no pick from MACHINE, which it didn't dial itself by a line of its SSH file: answer on THERE` |
| `SteerPassed` | own | `HERE takes no clearing from MACHINE, which it didn't dial itself by a line of its SSH file: answer on THERE` |
| `SteerPassed` | own | `MACHINE's node didn't say it saw the person's own login make this pick, so HERE passes it on to nobody: answer on THERE` |
| `SteerPassed` | own | `MACHINE's node didn't say it saw the person's own login make this clearing, so HERE passes it on to nobody: answer on THERE` |
| `SteerPassed` | own | `MACHINE's node didn't say which surface of the person's made this pick, so HERE passes it on to nobody: pick it on the desk's row, or answer on THERE` |
| `SteerPassed` | own | `MACHINE's node didn't say which surface of the person's made this clearing, so HERE passes it on to nobody: clear it on the desk's row or answer on THERE` |
| `SteerPassed` | own | `only the shown choices can be picked from here, and this is no pick of one: say it on THERE` |
| `SteerPassed` | own | `this changed since you saw it, and HERE holds no session going by ADDRESS on THERE: look at what your desk shows now` |
| `SteerPassed` | own | `this changed since you saw it, and ADDRESS no longer asks what this pick answers: pick again from what it shows now` |
| `SteerPassed` | own | `this changed since you saw it, and ADDRESS no longer asks what this clearing clears: look at what it shows now` |
| `SteerPassed` | own | `only the shown choices can be picked from here, and ADDRESS shows no such choice: pick one it shows, or answer on THERE` |
| `SteerPassed` | own | `ADDRESS asks an approval, and HERE passes a yes on from no other machine: approve on THERE` |
| `SteerPassed` | own | `ADDRESS's ask takes no clearing from another machine, so HERE passes none on: answer it on its row, or on THERE` |
| `Keyed` | own | `` `Keyed` names a cell's address and the machine it stands on, as {"address", "machine"}, and this doesn't: say both `` |
| `Keyed` | own | `` `machine` is the machine a cell stands on, by its name, and this is no machine's name: say the machine the node's record of the cell names `` |
| `Keyed` | own | `` HERE is a machine no person works on, so no key of the person's is handed on here and it takes no `Keyed`: say it to the node of the machine the person sits at `` |
| `Keyed` | own | `` HERE's read of what it declares gave no answer as `Keyed` was asked, so who asks isn't proved: ask again `` |
| `Keyed` | own | `` HERE declares nothing as proving the person's keys, so it takes no `Keyed`: have its declaration name the portal's program as `proves_keys` `` |
| `Keyed` | own | `` HERE can't tell which process is at the other end, so it takes no `Keyed`: say it from the portal's own process on this machine `` |
| `Keyed` | own | `` HERE takes `Keyed` only from a process of the person's own login, and this asker isn't read as one: say it from the portal in a terminal the person opened `` |
| `Keyed` | own | `` HERE's kernel names no program of a process, so its node can't prove the portal and takes no `Keyed`: say it on a machine whose kernel does, as Linux does `` |
| `Keyed` | own | `` HERE declares a program as `proves_keys` that leads nowhere, so it takes no `Keyed`: say it again once the program stands where the declaration names it `` |
| `Keyed` | own | `` HERE takes `Keyed` only from the program it declares as `proves_keys`, and process PID isn't read as running it: say it from the installed portal's own process `` |
| `Keyed` | own | `HERE lists no session at ADDRESS on MACHINE, so nothing is kept: say both as its record of the cell names them` |

What a mark does not say. A node that started again holds the marks
its file held and no other. One that was not written before the node
stopped is held by no node after: the file is not synced, so a
machine that stops can lose the last written, a steer delivered at
the node's own socket is written behind its answer, and a write can
fail. A line typed, a steer delivered and a start begun before such
a stop are answered `null`: not marked, which says nothing of whose
the words are. A line's mark whose write failed is answered from
memory until the node stops. Known wrong: on a machine whose
sessions run as the node's own account, a process of that account
that no fence holds can write the file, and a node that starts
after believes what it wrote. This is wider in whom a mark can
name: such a file names any session, by its id, as typed to,
steered or started, where a mark in memory is laid only at the
node's sockets, for a session its asker is proved to own. So a kept
mark proves there against every fenced process and no more. Where
sessions run as another account, as on a worker machine, none of
them writes the file. A node
of a build from before the file reads none of it and writes none,
and one of this build started after it believes the file as it was
left, so a steer's mark answered by the older build between them is
answered once more. A reader holds a line to its mark's `session`
and `at`, never to its sum alone, since a typed «yes» stays
answerable. `at` is the pi's word, held only to the node's clock.
`joined` counts terminals and not whose they are. Where `fenced` is
`false` the mark says a pi of the person's account said so and no
more, and nothing that can't be undone rests on it. `true` says this
session's own commands were fenced, and nothing of another session's
on the same machine. A reader that trims a line, or joins it again,
before it sums it asks of another sum and reads `null`. A steer's
`surface: null` says a process of the person's login outside every
hold asked, no more than `fenced: false` says, and nothing that can't
be undone rests on it either. Of a steer that crossed a link it says
the node of the machine it crossed from proved no surface, or that an
end of that link is from before the word. A worker's mark is always
`fenced: false`. A Mac's node says `fenced: false` of every line: its
kernel counts no start the node reads. A steer between two of the
person's machines neither of which made the other is not marked. A
start's mark is named by the sum of its first words alone: which
session a start made the node can't tell before that session stands,
so the first session whose pi it proves and that asks of that sum
is told, whichever start made it, and it is bound to that one. One
whose session never asks stays
until the bounds drop it, and would vouch the next pi handed the same
first words, so a reader holds its `at` to when its own session
began. One bound stays as long: the node drops none as its session
ends, so a session of the same id is answered it for as long as it
is kept. At a worker socket a command the session runs can hold a
presence of its own, under another session's id, and be told the
mark first; its pi reads `null` after. A command that holds the
session's own presence there is told as its pi is. A session
carried to another machine asks that machine's node, which holds no
mark of its start, and reads `null`. A start's `typed: false` says
its surface didn't say the
words were typed there, not that they weren't. A start a link took
to another machine is not marked. A
sum of few words can be guessed, so whoever may ask `WasTyped` can
learn that words it already holds were typed, in which session and
when; no words leave the node.

Known wrong: a `Keyed` says a key reached the portal while it
handed keys on to a cell, not whose hand pressed it; the proof of
the portal holds against habit and mistake alone. A process of the
person's account that no fence holds can start the declared program
on a terminal of its own making and write keys to it, which that
program can't tell from the person's. A portal started before a
switch moved the declared program runs the program from before, so
each word it says is refused, with nothing kept, until it is started
again. A `Keyed` says nothing of what was typed, and a key that is
no line counts as one. The time it lays is up to `again_s` seconds
older than the person's last key to that cell, which only refuses
an act sooner. It vouches for every act held to the
person's line that the cell asks within the seconds, not for one
thing asked. A machine whose kernel names no program of a process
takes none, so a cell is vouched there by a steer from a surface
alone. On a Mac the proof rests on less: the node tells the
person's own there by fewer marks than on Linux (The Socket), and
whatever it tells so that runs the declared program is taken as the
portal. And the node keeps nothing of it past its own
restart, so a cell is refused from then until the person's next key
to it.

A node does not ask another machine's node for a mark: that is a
word still to come.
