### A Worker's Gate

A worker may ask one start of the machine that made it: a merge
gate, which checks a commit the worker made against its forge's main
before it is pushed. A node given `--answers-with PROGRAM`, by an
absolute path, and `--answers-for FILE` answers one; with neither, a
worker's start is refused as every other is. The one other start a
worker's end is answered is the arrival of a carry this machine
asked it to make back here for the person (`Carry`, A Link). `FILE`
names a worker
on each line and is read again at each ask, so emptying it or taking
it away stops them all.

The start's command is exactly `nix-offload answer QUEST COMMIT`, with
a quest given to that worker and a commit of forty lowercase hex
digits, no folder and no carry. Two run at once at most, one for each
worker. The node runs `PROGRAM answer QUEST COMMIT` with its own
environment, reading nothing and saying nothing back, and answers
`Started` at once, held as `gate-` and the commit's first twelve
digits; how the run ended goes to the node's log alone. The run leads
a process group of its own, which is killed with it as it ends, so
nothing it started outlives it. It runs for 125 minutes at most, the
two hours the gate's asker waits and the result's crossing: past that
its group is sent `TERM`, and ten seconds on `KILL`, and its place is
free again. Anything else is refused, saying why and a word for it,
such as `unlisted`, and then what works: how the same gate or lend is
asked so that it is answered, or, where no ask of a worker's is, that
this isn't the person's to do by hand and what a session that meets it
does, `a session that meets this tells its orchestrator, as a
finding`, and what was asked. That last is said of a session and not
to the reader, since a worker's start doesn't say to this machine that
a cell asked it.

The gate's files are in the quest's scratch, in
`handover/gates/COMMIT/`. Of a worker the node answers, it asks for
`request.json`, at most 16 KiB, and `gate.bundle`, at most 64 MiB,
once the worker says it holds them and only where none is here. Each
is written as a new file, 0600, by a hidden name then a link to its
own, through no link on the way; one already there is never written
over. Nothing else a worker sends is taken but its outbox. The worker
is served `result.json`, and no other file under `gates/`, even asked
by name, so a run's log stays on the machine that ran it.

A worker may also borrow a builder of its own through the machine
that made it, which holds the cloud's keys the worker doesn't: a
lend. A node given `--answers-with` and `--answers-for` lends to the
workers `--lends-for FILE` names, a list of its own read again at
each ask, so a worker may gate without borrowing or borrow without
gating; with no `--lends-for`, a lend is refused as `unlisted`. The
start's command is exactly `nix-offload lend QUEST ID`, with a quest
given to that worker and an id of forty lowercase hex digits, no
folder and no carry; a session on the worker asks it through its
worker socket's `"Lend"`. The node runs `PROGRAM lend QUEST ID WORKER`,
`WORKER` being the name the worker's link is pinned to, never one the
worker gives, so the program knows who borrows. The rest is as a
gate's: two lends at once at most, one for each worker, counted apart
from the gates; `Started` at once, held as `lend-` and the id's first
twelve digits; its group killed as it ends, at 125 minutes at most.
A builder the program lends outlives the run only where the program
hands it to something of its own. The lend's files are in
`handover/lends/ID/`: the node takes `request.json`, at most 16 KiB,
as it takes a gate's request, and nothing else there, and serves the
worker `result.json` and no other file under `lends/`.

A worker's outbox is `handover/outbox/` in a quest's scratch: what a
session there leaves for the machine that gave it the quest, such as
a page or its findings. Of a worker named, one a line, in the node's
`outbox-from`, in its state folder and read again at every ask, the
node asks for each file in it, as it asks for a gate's, and needs no
gate to. A file's name is at most 100 letters, digits, dots, dashes
and underscores, beginning with a letter or a digit, so no folder
and no hidden name; it holds at most 4 MiB. Each lands in
`outbox.from-<worker>/` in the quest's scratch here, a folder never
shared on, whose worker's name is as plain as a file's. It is
written 0600 by a hidden name, then renamed over the copy the worker
sent before, or over a link there, never through it, and asked for
again only once the worker's copy changes. One that changes as it
crosses is asked for again from its start. What comes is held to the
hash the worker said it held as it was asked: one unlike it is
refused, as `hash`, and that copy isn't asked for again till the
worker says it holds another. A quest's outbox takes 64 files at most
here, counting those still crossing: past it no new file is asked
for, though a new copy of one held is, and a hidden name left over an
hour by a killed node is taken away. With no `outbox-from`, or one
naming nobody, a node takes no outbox and says nothing of each, even
pushed; one that won't read takes none and says so once. A worker it
doesn't name is refused, as `unnamed`, and a file past the count as
`many`, each said once a file; a file pushed unasked, as `unasked`,
or of a quest not given, as `not-given`, is said once a link, since
its name is the worker's to choose. A file passed over while its
worker isn't named is asked for at the node's next look once it is.

The outbox here mirrors the worker's copies, so a new copy replaces
the one taken before: a session copies a file out of it to change it.
What a file says is its worker's words, never this node's or a
person's here. A file taken stays beside the quest's record, never in
it, for a session here to read and pass on, and goes with the quest's
scratch when the quest ends.
