# The Disk's Tests, by Area

Tests of `../../disk.rs` past those in its own `tests`, one file to an
area, each a module of that `tests`:

- `laid_for_group.rs`: a file laid in a folder that gives its group
  write and passes its group on, where the group is given what the
  file's mode gives its owner, by a write that says a mode and by one
  that keeps the file's own; and in any other folder, at the mode
  given. Where a system refuses the bit that passes a folder's group
  on, as a build's sandbox does, or keeps none, a case that needs it
  says that it judged nothing, and the rule itself is held with no
  folder, by a case over a table of folders' modes and files'.
- `locked.rs`: the lock a node holds on a quest while it writes a file
  of its record, which `../../lock.rs` keeps and the disk's writes
  take. What its record says, which lock met under its name is taken
  as left and which is waited on, and what its holder frees.
