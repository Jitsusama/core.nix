# Host Tender Tests

Mirrors host/tender/. The tender runs as its hold runs it, a node of
its own, against a socket that answers as a host does: what it asks,
what ends it, what it asks of the host once its hold is stopped, and
how much memory it holds. The whole road, a real pi handing a session
to a real host and leaving its tender, is `../end-to-end/`'s
no-screen-start.process.test.ts.
