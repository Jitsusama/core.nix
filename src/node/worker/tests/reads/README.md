# The Realm Read Through the Worker Socket: Tests Kept Apart

`apart.rs` holds where a read through the worker socket is answered,
a module of `../reads.rs` that shares its helpers. The sessions and
the machines are made, and written as JSON, apart from the thread
every link's hearing and sending shares, as the node's own socket
answers them, and the builders on that thread.
