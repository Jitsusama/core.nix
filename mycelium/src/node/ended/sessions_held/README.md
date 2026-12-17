# Which Session Each Hold Is For: Its Parts

`at_presence.rs` holds how a session is taken as its hold's own as
the node keeps a presence of it said on the worker socket, with no
wait for the next look: by the rule a look takes one seen as it
begins, and nothing else a look does. It is beside
`../sessions_held.rs`, which keeps which session each hold is for,
so that file grows no longer than it is.
