# The Ended Sessions' Cases: Their Parts

`stubs.rs` holds the case of which session a telling of lost sessions
takes for a stub. It is a module of `../tests.rs` that shares its
helpers, beside it so that file stays under eight hundred lines.

`either_name.rs` holds the cases of the file a node keeps each hold's
session in, which has two names while one gives way to the other:
which of the two a node reads, which it writes, and what it makes of
one it can't read. It shares none of the helpers.
