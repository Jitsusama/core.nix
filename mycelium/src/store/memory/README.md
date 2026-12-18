# A Memory Store's Parts

This folder holds what a test does to a store kept in memory that no
real store lets it do: hold a read, fail one, and hear and count the
reads under way; and, of what the store keeps, the sessions it let
go and how each machine's links fared. `../memory.rs` is that store
itself; each file here is a module of it, built for tests alone, as
it is:

- `gate.rs`: the gate a test shuts on the reads of one kind, so each
  waits as a slow disk's would until the test lets it go; and how a
  test has the reads of its own thread, its node's too, pass every
  gate, so only what the node reads away from that thread waits.
- `gone.rs`: the sessions elsewhere the store let go, the latest of
  each session a machine ran with when it was let go, as the folders
  keep it.
- `leaves.rs`: the answer the node's judge of what leaves a machine
  gave for a message, kept and told as the folders keep and tell it.
- `links.rs`: how each machine's links fared: when each ended, every
  one kept, and why the last was refused with when that was kept, by
  the clock as the refusal is kept or as a case dates it, until a
  link is admitted.
- `reads.rs`: how a test holds the reads of its messages, every one or
  one message's alone, fails one, hears each begin and counts how many
  were under way at once; and how it hears which thread a listing of
  the messages held, or a keeping of what is held back, is made on,
  fails either as one whose task is lost does, and holds the keeping
  until it lets it go.
