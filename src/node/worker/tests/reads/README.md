# The Realm Read Through the Worker Socket: Tests Kept Apart

`apart.rs` holds where a read through the worker socket is answered,
a module of `../reads.rs` that shares its helpers. The sessions and
the machines are made, and written as JSON, apart from the thread
every link's hearing and sending shares, as the node's own socket
answers them, and the builders on that thread.

It holds how those made apart take turns too: each holds one of the
node's four turns as it is made, a reader that hung up has none made,
one that only ended its sending still hears its answer, and nothing
made as its hold's session said strict is sent. And how a reader waits
for its turn: what it sends then is kept, it keeps the place it waited
in, a turn given to one found gone goes back, and a line that is no
text costs the ask in hand no turn.

`stood.rs` holds what the worker socket takes of a build's take, a
module of `../reads.rs` too. It moves no build and lays no mark,
whatever a hold reads: a take, a stay mark and an update are no ask
of it. A hold that reads the realm asks how its own room's take went
and a room beside's over the link, one seat at a time, and a hold
that reads its own machine alone is told nothing of either.

`refused.rs` holds what a seat that asks how a take went is refused,
a module of `../reads.rs` that shares `stood.rs`'s helpers: why a
room answered nothing reaches it plain and cut at its bound, which
counts characters, and one that begins as this socket's own words
once plain is said under the room's name. A machine no link reaches
is refused as plainly, and
the node's log says an ask of a take by the line that names its
room, one refused for the four in hand by its hold and room, and one
of a machine no link reaches by its hold alone.
