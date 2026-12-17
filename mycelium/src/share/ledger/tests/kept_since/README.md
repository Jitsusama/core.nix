# Cases Beside Those of the Ledger's Lines

Cases that share the helpers of `../kept_since.rs`:

- `journalled.rs`: a node's journal of what moved of its
  ledgers, read by a build that writes none. The lines that name
  a ledger's quest and its whole's number are laid in the order
  of their counts, by a process that never read the ledger and by
  one that reads it on with no whole parsed, and a line half
  written once it is whole; those of another quest or another
  whole are passed over, and each of them where a file of lines
  stands beside the ledger or is laid there after they were
  read; the first line of a count stands; a count missing,
  or a line whose `moved` doesn't read, passes each line after it
  over, of which a read says nothing, until the next keep writes
  the whole and tells the log once; a keep of a ledger with a
  line in the journal writes the whole, holding what the line
  held, and adds nothing to the journal, and the keep after it
  adds a line beside the whole; a keep over a line the journal
  gained since its hold writes the whole; a line cut short joins
  no line added after it; a journal put in the place of the one
  read, or cut shorter than was read, is read from its start; a
  file the journal says is held here no longer is found gone by
  no scan; and a link under the name of a ledger's lines is no
  lines, and is taken away by the keep that would begin lines
  there, which writes the whole.
- `passed_kept.rs`: a line kept of a ledger's changes that doesn't
  read. It and each line after it are passed over, by a process
  that never read the ledger and by one that reads it on, and the
  ledger is still read and held; the next keep writes the whole,
  keeps the file of lines as it stood under the quest's one name
  for it, and tells the log once, one line as one; lines whose
  first doesn't read are kept so whole; a file passed over later
  takes the place of the one kept; lines put in the place of those
  passed over are taken away, kept by none and said by none; and
  an end takes the file kept away with the ledger.
- `read_unopened.rs`: a ledger read where its whole stands as
  this process last read or kept it. A look, a read and a hold
  are each answered the copy kept and open no whole; a line
  added since is read from the lines alone; a whole another
  process wrote is opened once and read; one never read here is
  opened by its first look and by none after; one taken away is
  found gone by its path; and a path that can't be asked of
  fails the look.
- `shared_parts.rs`: the parts a copy of a ledger shares with
  the ledger it was made of. One held to change holds every
  part of the one kept as read; a word of what one machine
  holds copies that machine's column alone, and a change of a
  file the files alone; the ledger a keep leaves as read, and
  one read on from a line, share what was left alone; bounding
  what machines hold copies no column it keeps whole;
  forgetting a file copies only the columns that held it;
  letting a machine go copies no column of one kept; and a
  walk of the disk that finds each file as held copies none,
  nor does one that walks one shared folder of two, one that
  reads a file again whose time is too new to stand and finds
  it as held, or a look at a file never held that isn't there.
