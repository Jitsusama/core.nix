# The Disk's Tests, by Area

Tests of `../../disk.rs` past those in its own `tests`, one file to an
area, each a module of that `tests`:

- `locked.rs`: the lock a node holds on a quest while it writes a file
  of its record, which `../../lock.rs` keeps and the disk's writes
  take. What its record says, which lock met under its name is taken
  as left and which is waited on, and what its holder frees.
