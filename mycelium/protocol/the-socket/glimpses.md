### Glimpses

A glimpse is a short reading of what another daemon on a machine
serves, asked by a session and handed back as that daemon said it. A
daemon may serve its records on a socket only its own account reads,
so no session on another machine, and none that runs as another
account, can read what the person is shown there; a glimpse is the
one way a session reads it, and it reads only. It is written from 15
December 2026 and no node says or answers it yet.

A session asks its own node on the worker socket
([The Worker Socket](the-worker-socket.md#the-worker-socket)), on a
connection it opens for the ask: one asked on the connection that
holds its presence is refused as a watch or a read there is, `a watch
or a read is asked on a connection of its own`, since that connection
answers its asks one at a time and a glimpse would hold each behind
it for as long as fifteen seconds:

`{"Glimpse": {"on": "<machine>", "of": "<daemon>", "kinds": ["<kind>"],
"place": "<place>"}}`

| Key | What it is |
| --- | --- |
| `on` | the machine whose daemon is read, by the name its node goes by, 1 to 64 letters, digits, `-`, `_` and `.`; this machine's own name asks this node itself |
| `of` | the daemon, by the name that machine's node was given it under: 1 to 32 lowercase letters, digits and `-` |
| `kinds` | the kinds of record asked of it, 1 to 4 kinds and none twice, each 1 to 32 lowercase letters, digits and `-` |
| `place` | only where the daemon keeps places, the one asked of: 1 to 64 letters, digits, `-`, `_`, `.` and `:`; left out, none is named to the daemon |

An ask past one of these bounds is refused before anything is asked of
any machine, saying which key and its bound. It is answered

`{"Ok": {"Glimpsed": {"on", "of", "lines": ["<line>"], "ended":
"<why>"}}}`

or `{"Err": "why"}`. `lines` are the lines the daemon wrote, in the
order it wrote them, each as text without its end of line, three at
the most and 262144 bytes of them together at the most. No node reads
into a line, folds one into another or leaves one out from among
them: a later line's record replaces an earlier one of the same key,
and that is the asker's to do. `ended` says why the reading stopped:
`time`, the five seconds ran out; `lines`, three were read; `closed`,
the daemon hung up; `size`, the next line would have taken them past
262144 bytes, and it is left out with any after it; `unread`, the
next line was no text. A glimpse of no lines is an answer and no
refusal: the daemon said nothing in its five seconds.

#### What the Node Reads

A node given `--glimpse NAME:KIND,KIND=PATH`, once for each daemon,
reads of the daemon NAME, on the socket at PATH, the kinds named
there, 1 to 16 of them, and no other: it guesses no path, reads no
socket an asker names and asks a daemon no kind its configuration
didn't name. A glimpse of a kind left out is refused with nothing
asked of the daemon, `MACHINE's node reads no KIND of its daemon
NAME; it reads of it: A, B`. For one glimpse it connects, writes
one line,

`{"id":1,"ask":"watch","kind":["<kind>"],"place":"<place>","every":2000}`

with `kind` and `place` as asked and `place` left out where none was,
reads lines for five seconds from that write, and hangs up, which ends
the watch. It writes nothing else, so nothing a glimpse says presses,
steers or changes anything a daemon holds, and it says no `hello`
first: a daemon that wants one answers the watch in its own way, and
that answer is the glimpse. A daemon told `every` says what moved at
most once in that many milliseconds, so five seconds read the records
whole and what moved after them twice at the most; a place its daemon
fills more slowly than that reads as not yet filled, which is true of
it then.

A node reads four glimpses at once, its own sessions' and those
asked over its links together, and refuses a fifth at once, holding
none to wait: `MACHINE reads 4 glimpses at once, the most: ask again
in a few seconds`. One it was given no daemon of that name for is
refused `MACHINE's node was given no daemon named NAME to glimpse; it
was given: A, B`, the names it was given in their order, or, where it
was given none, `MACHINE's node was given no daemon to glimpse: ask
of a machine whose node was`. A refusal of a daemon or of a kind
lists the first four names, fewer where four would take it past 240
letters, then `and N more` for those past them. A socket that can't be
connected to within a second is refused `MACHINE's daemon NAME didn't
answer at its socket: ask again once it runs there`. Neither node keeps
anything of a glimpse: not what was asked, not a line read. Its log says
a refusal once for each kind of reason, and for each daemon it was
given, and again an hour on, with the daemon's name and the reason, and
never a place asked of or a line read; a name no node was given makes no
line of its own.

#### Who Is Answered

Only a session is: the asker must be a process the node finds in a
hold, as an asker of `StartedOwn` is, and one in none is refused as
that ask refuses it. A command a session runs stands in its hold and
is answered as the session is, a repository's own build or test
among them, so a kind is named to a node only where whatever a
session runs may read it. The person's own login reads a daemon at
that daemon's own socket and is answered no glimpse. A session has one
glimpse out at a time: a second asked while the first is unanswered
is refused at once, `this session's last glimpse is still out: ask
again once it is answered, 15 seconds on at the most`. And it begins
one no sooner than two seconds after its last began, so a session
that asks in a loop costs a daemon one connection in two seconds:
one asked sooner is refused `this session began a glimpse under 2
seconds ago: ask again in 2 seconds`.

A glimpse of another machine goes over this node's link with it
([A Link](../a-link.md#a-link), frame 36), and the node of that
machine reads its own daemon as above. That node answers one asked
over a link only where a key proved the machine at the link's other
end, and refuses any other in one line, `MACHINE answers a glimpse
only over a link its key proved, which this one isn't: ask of a
machine linked so`. From 15 December 2026 it weighs nothing else of
the machine that asks, a worker or not: a session on any machine of
the realm may read the kinds a machine's configuration named to its
node, of the daemons it named, and no other, so what a daemon serves
in a kind is that configuration's to weigh before it names it. Where
the machine named is none this node links, the ask is refused `no
link stands with MACHINE: ask again once one does`; where that
machine's end says no `glimpses`, `MACHINE's mycelium is too old to
be asked a glimpse: ask again once it has taken a newer build, or of
another machine`.

The asking node waits fifteen seconds in all, from the ask to the
answer's last byte, and then refuses it, `no glimpse of NAME on
MACHINE came in 15 seconds: ask again`, letting go of the link's ask
so that the far node hangs up on its daemon. No node asks again: a
glimpse refused or late is the asker's to ask anew. A node from
before this refuses the ask as no ask of the worker socket, so an
asker tells it from a daemon that said nothing.
