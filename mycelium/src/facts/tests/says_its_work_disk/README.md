# The Work Disk's Tests, Past Its File

What `../says_its_work_disk.rs` keeps apart from itself, each a
module of it:

- `gives_up.rs`: what holds a read until its case frees it, for
  the cases of both files below and of a harness's link read in
  time (`../says_what_it_starts_under/in_time.rs`). A held read
  that half a minute frees of nothing gives up and fails its case
  by name, so a measure that waits for its read without end hangs
  no case. A case that frees its read may wait until the thread it
  was made on has ended, told by that thread as it ends and by no
  clock, so it finds the read ended by asking once and never by
  asking again and again.
- `as_sources_say.rs`: that a measure waits for its work disk as
  long as its sources say. A read held past the wait they name is
  said as not read within that wait, the read answering nothing
  until its case frees it, so the wait decides nothing there; a
  machine's own sources say a second, and those of one measured
  from nowhere, as a test's is, half a minute, so no case that
  measures one is judged by a busy builder's second.
- `in_time.rs`: how long a machine's measure waits for its work
  disk. A read that isn't done within a second says nothing for
  that measure and the log is told why; while it is out each
  measure says nothing and begins no read more, the log told once
  for the outage; once it ends the disk is read anew, by a read of
  its own, and the log is told once of that; a read that is out
  holds no other data home's disk; and a read that ends with no
  answer is none said and nothing out. A disk that doesn't answer
  is stood in for by a way to open the data home that waits, since
  no folder a test can lay holds a read.
- `paced.rs`: how often the log is told that a read of a disk wasn't
  done in time. A read of a folder that isn't done in time sooner
  than ten minutes after one told is untold, and so is its end; at
  ten minutes the next is told with how many went untold between,
  its end told too, and both are counted anew from that line; and
  each folder's lines are held apart from another's. The time each
  read is asked at is made by its case, so none waits.
- `side_by_side.rs`: what measures made at once of one folder cost
  one another, which is nothing. One that waits for its read holds
  no measure made beside it, which reads and is answered meanwhile;
  of two reads that aren't done in time at once both are out until
  each has ended, whichever ends first, the log told of one outage,
  of its end only once both have ended, and the second counted with
  those untold; and a read late only after one made beside it was
  found ended is out from then, counted and untold. They read by
  the rig of `paced.rs`.
- `under_a_second.rs`: how a line says the wait a read was held to.
  It is said whole, in the largest unit that says all of it, so a
  read held to a millisecond is said as not read within one and
  never as not read within nought seconds, in the line told as it
  is late and in the one told as it is found ended.
