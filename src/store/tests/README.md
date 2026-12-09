# The Store's Tests, by Area

The store's tests past those in `../tests.rs`, one file to an area, each a
module of its `tests` that shares its helpers:

- `beat.rs`: the beat a reader of the store's changes wakes for
  presence on. A change of presence is handed on at once where none was
  just before, and once more as the beat ends however many came within
  it, while a message goes as it is told, a change of presence held
  ahead of it, and a rescan stands for one held.
- `held.rs`: the record of what was held back from a machine where a
  part of it can't be read. One whose hour's messages can't be listed
  stands until a keep can list them, a file of what is older that
  can't be read takes none of the hour with it, and each is said.
- `laid.rs`: messages in a folder other accounts may write in. What
  the node's account wrote is read from its own copy, and a file with
  no copy speaks only by a message's mark and, another account's, only
  as a session held here, within what a worker's session may say. What
  is refused is remembered up to a bound and said once a cause.
- `reached.rs`: a machine back in reach over a new link. Its record
  reads as ready again, and says no word its node alone says until that
  node says the machine again.
- `copies_named.rs`: the name a node is told the machine that keeps
  copies says. It is kept, read back and taken away in the folders as
  in the fake by one body of asserts, is no machine's record and tells
  no change, and a spoiled file is an error, never no name.
- `removed.rs`: a machine's record taken away. The record alone goes,
  from the folders as from the fake by one body of asserts: the marks
  the node laid under its name stand, a put brings it back, and it is
  told only where a record went.
- `stopped.rs`: a machine its way in said is stopped. It stays among the
  machines, read as stopped since when and on whose word, rather than
  leaving or reading as lost, until a link to it comes up or its way in
  says anything else of it.
