# The Work Disk's Tests, Past Its File

What `../says_its_work_disk.rs` keeps apart from itself, each a
module of it:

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
