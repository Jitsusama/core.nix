# What a Far End Can Use: Where Sessions Live, and Its Tests

`known.rs` holds where the sessions of every machine known live,
which every link judges a message by: kept on the node's one thread
and moved from one reading of presence to the next by what changed
between the two, so a reading costs the presences that moved and
not every session held. It counts, too, how many sessions standing
go by each name, which the stubs a link tells are made by
(`../stubs.rs`): a link that tells of presence moves what is known
to its reading and builds nothing whole.

`one.rs` holds the one copy a node's links share of what they keep
alike: the ids of the messages they hold back, and what each such
message names. A node's links to its workers hold back nearly the
same messages, so a value kept through it is held once on the node's
one thread, by every link that keeps its like, and let go as the last
of them lets it go. Its cases stand in the file.

`tests.rs` holds the tests of `../usable.rs`, its `tests` module, kept
beside it so the file that says where a message goes stays under eight
hundred lines: which messages a link sends to its far end, a worker or
not, and how a group and a peer's own group are matched. `tests/`
holds the modules of it kept apart.
