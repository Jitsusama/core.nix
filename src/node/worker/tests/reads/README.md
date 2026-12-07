# The Realm Read Through the Worker Socket: Tests Kept Apart

`apart.rs` holds where a read through the worker socket is answered,
a module of `../reads.rs` that shares its helpers. The sessions and
the machines are made, and written as JSON, apart from the thread
every link's hearing and sending shares, as the node's own socket
answers them, and the builders on that thread.

It holds how those made apart take turns too: each holds one of the
node's four turns as it is made, a reader that hung up has none made,
one that only ended its sending still hears its answer, and nothing
made as its hold's session said strict is sent.
