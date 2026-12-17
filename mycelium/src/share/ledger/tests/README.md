# The Ledger's Tests, by Area

Tests of `../../ledger.rs` past those in its own `tests`, one file to
an area, each a module of that `tests` that shares its helpers:

- `cut_by.rs`: which file a worker holds cut to nothing, as a
  ledger keeps it from what the worker says it holds. Kept where
  the worker says the file empty after holding this machine's copy,
  with that copy's hash, and not where it never held it or this
  machine's changed since; gone once the worker says another hash or
  is let go; and a word that changes that alone answers that the
  ledger changed.
- `kept_apart.rs`: a ledger that names the file beside it its journey
  and forgotten deletions stand in. It is read with what that file
  holds, and that alone, its object after white space or none; read
  again as it stood, it seeks that file no more; a keep writes the
  ledger whole, on one line, naming no file and taking none away; a
  stop and an end take both files away with the ledger, and an end
  of a quest with no ledger takes them too; a file named that is
  gone, can't be read, is cut short, is no object or holds a key but
  the two fails the ledger's read, as a ledger naming a file but the
  two, or naming nothing by its key, does, each as a ledger that
  can't be read and never as one that isn't there; a ledger written
  or gone while it and its file were read is read again, four times
  at most, and nothing is kept of a read that failed so, as is one
  written whole while its lines were read, which is read as the
  whole that stands with no line of the one before it; and a
  stop's mark that names a file is taken without its parts, and
  said. A file no ledger names is opened by none, and one a ledger
  names stays where that ledger can't be taken away.
- `kept_since.rs`: what a keep leaves on the disk for a process
  that never read the ledger. A second keep's change is read by
  one; a change of the shared folders of the scratch stands in
  the whole, where a program that reads the whole alone finds it,
  as does a machine first named as changing a file of the scratch
  or as holding some of the quest; and every part of a ledger
  comes back as it was kept, each map changed under a key, with a
  key more and a key gone, and each part that is no map by itself.
  And what moved of a ledger is kept as a
  line beside its whole: a change of one file adds a line that
  names the whole it follows and leaves the whole as it stood; a
  process that read the ledger reads a line added since and
  parses no whole; lines after a whole that names no number are
  passed over, said once a whole in the log's own words, one
  line as one, and taken away by the next keep; a last line cut
  short is passed over, the next keep writes the whole and the
  keep after it begins the lines anew; a change larger than half
  the whole is
  written into it; an end and a stop take the lines away, the
  stop's mark holding what they held; a change kept soon is
  written as a line; one held back is made again over a line
  another process added; a keep over lines that grew since its
  hold read them writes the whole and takes them away; each
  whole names itself by a number no
  whole before it had; and lines after another numbered whole
  are passed over and said by none. `kept_since/` holds the cases
  of a line that doesn't read and of the node's journal, which
  share its helpers.
