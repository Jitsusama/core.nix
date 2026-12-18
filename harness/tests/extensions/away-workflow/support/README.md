# Away Workflow Test Helpers

What the tests of a line of the person's and a session's asks share:
`asking.ts` is a session that asks, with its kept wants over a folder
of the test's, everything its wants said, each ask it was told a line
of theirs came for, and what it gave its log.

`absent-desk.ts` is a session at a desk whose person leaves: the away
workflow whole over a fake pi, with what its wants say, what it gave
its log and what it was sent back to work with. It also holds what
every such desk does before and after a case (`clearDesk`,
`leaveDesk`) and the away tool's call that has its person leave
(`callsAway`), for a test whose desk is its own.

`asked-then-a-peer.ts` is what a session says that asks its person a
question and then answers a peer: the ask, each way the reply to
the peer may end, and the cases of a reply that takes the question
back, which a test of their person away and one of them here both
run.
