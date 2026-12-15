# The Realm Read Through the Worker Socket: Tests Kept Apart

`apart.rs` holds where a read through the worker socket is answered,
a module of `../reads.rs` that shares its helpers. The sessions and
the machines are made, and written as JSON, apart from the thread
every link's hearing and sending shares, as the node's own socket
answers them, and the builders on that thread.

It holds how those made apart take turns too: each holds one of the
node's four turns as it is made, a reader that hung up has none made,
one that only ended its sending still hears its answer, and nothing
made as its hold's session said strict is sent, the latest messages
no more than the sessions. And how a reader waits
for its turn: what it sends then is kept, it keeps the place it waited
in, a turn given to one found gone goes back, and a line that is no
text costs the ask in hand no turn.

`stood.rs` holds what the worker socket takes of a build's take, a
module of `../reads.rs` too. It moves no build and lays no mark,
whatever a hold reads: a take, a stay mark and an update are no ask
of it. A hold that reads the realm asks how its own machine's take
went and a machine beside's over the link, one session at a time,
and a hold that reads its own machine alone is told nothing of
either.

`given_up.rs` holds the pin of a place given up, a module of
`../reads.rs` that shares `stood.rs`'s helpers: a session that hangs
up while its ask of a machine waits leaves its place to the next.

`shares.rs` holds how a worker machine's places are shared among the
holds that ask how its take went, a module of `../reads.rs` that
shares `stood.rs`'s helpers too. A hold has two of a machine's four,
its third is refused and takes no place, and another hold's is taken
behind them; a machine with four in hand refuses a third hold, and
the log alone says whose they are; and each hold's lines are said out
of a memory of its own, 64 inside a minute and that more were left
unsaid once, so a hold that asks of many machines has no other
hold's said again. That last test is run again, by holds of its own,
where a run took most of the minute a line is remembered for. Every
test that asks through `../reads.rs`'s own `worker_machine`, and
no other file's helper of that name, asks as the one hold it
makes, `5e551011`, and two in `refused.rs` as the fenced lane's,
`b0b0d1ce`, so the tests of one hold have its 64 lines a minute
together: a test that holds a line is said makes sure no other test
says that line from that hold.

`refused.rs` holds what a session that asks how a take went is
refused, a module of `../reads.rs` that shares `stood.rs`'s helpers:
why a machine answered nothing reaches it plain and cut at its bound,
which counts characters, and one that begins as this socket's own
words once plain is said under the machine's name. A machine no link
reaches is refused as plainly, and the node's log says an ask of a
take by the line that names its machine, and one of a machine no
link reaches by its hold alone.

`words.rs` holds the words a worker machine's node holds, read
through the worker socket, a module of `../reads.rs` that shares its
helpers: a hold that reads the realm reads the latest messages, what
waits on the mesh and its machine's forages, each as the node's own
socket answers; a strict hold, and one whose fence the node never
said, reads none of them, and a strict one is told what that is for.
A limit far past what the node keeps answers what it keeps.

`needs.rs` holds what a need reads of a worker machine's node,
through the worker socket, a module of `../reads.rs` that shares its
helpers: a hold that reads the realm lists the node's cells, ties and
hubs, as a session's harness lists them to find who works on a thing,
and is handed no tie of what was found, listed or got.

`here_mark.rs` holds the read of whether the person is at the machine
that made a worker machine, a module of `../reads.rs` that shares
its helpers: a hold that reads the realm is answered as the node's
own socket answers it, and a strict hold is told nothing of it.

`guarded.rs` holds the networks a worker machine's node guards, read
through the worker socket, a module of `../reads.rs` that shares its
helpers: a hold that reads the realm reads them as the node's own
socket answers, as a connection's first line and after another
read, and a strict hold is refused them as it is the realm.
