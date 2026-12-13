# The Server's Stand-in Daemon

What [`../serve.rs`](../serve.rs) runs the server beside: `stand_in.rs`, a
daemon standing in for the node on a socket of its own. It answers a watch
with its records, or, as a case starts it, hangs up on it, refuses it, or
holds the connection and says nothing until the case lets it go. It is in
this folder rather than in `tests/`, where cargo would build it as a test
binary of its own.
