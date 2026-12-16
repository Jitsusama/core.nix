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
- `held_since.rs`: that record as a keep moves it. What moved is added
  as a line beside the record, naming what came to be named and what
  is named no more, and nothing where nothing moved; the whole is
  written where the record turns from one way of keeping to the
  other, where the lines pass their bound, and where they follow
  another whole or hold a line that doesn't read, which is said.
- `laid.rs`: messages in a folder other accounts may write in. What
  the node's account wrote is read from its own copy, and a file with
  no copy speaks only by a message's mark and, another account's, only
  as a session held here, within what a worker's session may say. What
  is refused is remembered up to a bound and said once a cause.
- `reached.rs`: a machine back in reach over a new link. Its record
  reads as ready again, and says no word its node alone says until that
  node says the machine again.
- `copies_named.rs`: the name a node is told the machine that keeps
  copies says. The store over folders holds it from its opening, says
  it from each clone, and writes nothing of it beside the claims.
- `gone_when.rs`: when a store let each session go. A session another
  machine ran whose presence was let go is answered with the time of
  that let-go, from the folders as from the fake by one body of asserts:
  it stands through every other let-go, a second let-go of the session
  by its machine answers the later, and the plain reading of the gone
  is the same sessions in the same order. Of the folders alone, the
  time is the one their file keeps, and a file whose entry says none is
  read as none gone.
- `refused_at.rs`: when a store says the refusal it keeps of a
  machine's link was kept. None before one is kept, the time of the
  keeping while its why stands, each machine's its own, one kept again
  dated anew over the one before, and none once a link is admitted,
  from the folders as from the fake by one body of asserts. Of the
  folders alone, the time is the writing of the file that keeps the
  why, in whole seconds, the part of a second dropped downward before
  the epoch as after it and none said past what the count holds, which
  the count alone holds and no file dated there; a link in that file's
  place is dated as the file it leads to, which the why is read from,
  and not at all where it leads to none; and no file is dated that no
  why is read from, a folder, a file cut short or one of another kind.
- `removed.rs`: a machine's record taken away. The record alone goes,
  from the folders as from the fake by one body of asserts: the marks
  the node laid under its name stand, a put brings it back, and it is
  told only where a record went.
- `stopped.rs`: a machine its way in said is stopped. It stays among the
  machines, read as stopped since when and on whose word, rather than
  leaving or reading as lost, until a link to it comes up or its way in
  says anything else of it.
- `stuck.rs`: what a store keeps of a session said to be stuck. The
  word its machine's node said is read whole beside the session's
  presence, from the folders as from the fake by one body of asserts,
  and nowhere else: a put that says none clears it, a put refused
  leaves the one that stood, none outlasts its presence or is read
  beside a presence another says, one past the most kept is left out
  and said in the log once, and this node's own word is told only
  where it moved. The folders are read with their watch standing;
  of them alone, none is read beside a file laid by another hand
  that says another machine, or laid since its presence was let go.
