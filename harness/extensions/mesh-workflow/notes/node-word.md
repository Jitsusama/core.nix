# The Node's Own Word

A machine's mycelium node says a few things to a session under its
own name, `mycelium@<machine>`, and a session does two things for
that name alone. A question the node asks starts its cell's turn and
is owed no answer, since the node reads none: it is never asked
again, and never listed as waiting on the cell. And a line saying a
session on another machine answers to an address this session signs
with makes it sign as itself, so what it says is taken (see
[Who Is Still There](who-is-still-there.md)).

A name is only what its sender wrote. Any process of the account
can lay a file in the folder of messages under a node's name, and a
session elsewhere can sign so over a link. So neither is done on
the strength of the name: each rests on what this machine's own
node says at a socket, which no file can stand in for.

## A Question the Node Asked

A question is the node's own where all of these hold:

- Its sender names this machine's node. A node takes a line under
  another machine's node's name as it takes any peer's, so no node
  here vouches for one. The machine's name is read as the harness
  reads it everywhere: the record its node writes, else the
  hostname.
- It is no finding. A node takes a finding under its own name that
  answers nothing though it never said it, so its telling one says
  nothing of who wrote it.
- The node said it to this session's process at a socket, as
  written and to those it is put to: told on a watch, the daemon
  socket's where the session hears through the node and the worker
  socket's on a worker, or served by `get`. The node tells and
  serves under its own name only what it said itself in this run.
  Its own question re-aimed in its file is one it never asked of
  whoever the file now names.

What a socket said is held in memory, by id, and never written, and
each message the session reads is marked the node's own where it is
held so, as written. A question that could be the node's and is not
held yet has the node asked for it before it is routed, at once and
again after each wait, as a receptor's signal is: a file can be
found a moment before the node says it. Where no node answers and
no watch may still tell it, nothing is waited for.

On a worker the node's say is its watch's alone. A session reaches
its node there by the worker socket, which serves no `get`, and the
path a node's own socket has at home is the lanes' account's to
bind, so nothing is asked there. A session opens its watch only
once its link holds its presence, after it has read what was
written before it started, so a start on a worker waits each of the
waits for the watch to tell the question its node woke it with.

A question only signed with a node's name is a peer's: shown, owed
its answer, asked again, and counted as waiting. The session's log
says once, as `mesh-unvouched`, that it was read so and why.

A question read as a peer's that the node comes to vouch for later
is the node's from then on: it is asked again no more, and where
the session counts what waits on it, or lists the questions
unanswered, the node is asked for it once and it counts no longer.

A question the node asked before this process started is the
node's again only where its `get` still serves it. On a worker
one asked before a reload is read as a peer's from then on, unless
the watch tells it again.

A question the node vouched for is handed over under words that say
it is the node's and owes no answer. One only signed so is handed
over as a peer's, asking its answer. An answer to either that names
nobody is refused, since a machine's name is one no cell goes by,
whoever wrote it: the refusal says the node said the question only
where the node vouched for it
(`extensions/mesh-workflow/tools/no-answer.ts`).

The count of a day's questions put to named cells
(`lib/mesh/waits-on-one.ts`) still leaves out one signed as a
machine or its node by that name alone. It reads records long after
a node could vouch for one, and a name written falsely there only
leaves a question out of a count: nothing is said or done on it.
The reading of what flows to a session at rest
(`lib/mesh/own-flow.ts`) goes by the name alone for the same reason:
it reads the session's log, and a word signed so only fails to count
as work brought, in a reading that orders nothing.

This holds against whoever can only lay a message in the folder or
sign one over a link. The record of the machine's name is the
account's to write, as the path its node's socket is found at is,
so it holds no further than that; a socket that said its node's
name would let the name rest on the node too.

## A Session Elsewhere Holding an Address

The line that says so is another machine's node's, which no node
here vouches for. So it is only the nudge to ask this machine's own
node which sessions it holds: where that lists another session, on
another machine, signing with the address, the session signs as
itself and says so in its log (`mesh-held-elsewhere`). Where it
lists none, or no node answers, nothing moves, and the log says so
once an address (`mesh-unvouched`). A session listed as ended bears
nothing out, since a quest that moved machines leaves one behind.
This machine is the one the node lists this session on. Lines
heard together cost the node one listing an address.

A worker's node takes no such ask and holds no session of another
machine, and the line is said only to sessions on workers. Left
unheeded there, a lane whose quest's cell runs on another machine
would sign with an address whose words reach nobody. So on a
worker the line is still taken at its name, whatever answers at
the path a node's own socket would have, and the log entry says it
rests on the name alone. That stands until a worker's node can
be asked who answers to an address; the one place it is asked is
`answersElsewhere` in `peer/node/vouched.ts`.

## Clocks and Bounds

| Name               | Value                 | What It Bounds                                                                                                                 |
| ------------------ | --------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `NODE_WORDS_KEPT`  | 1024 lines            | The lines a session holds as said by its node at a socket; the oldest goes first past it.                                      |
| `VOUCH_AGAIN_MS`   | 250, 1000 and 3000 ms | The waits before the node is asked again for a line it hasn't vouched for; a start waits the first alone, save on a worker.    |
| `NODE_PATIENCE_MS` | 1000 ms               | How long each ask of the node waits for its answer.                                                                            |

The last two are the clocks a receptor's signal waits on
(`lib/mesh/receptor.ts`, `lib/mesh/node.ts`); this adds none.
