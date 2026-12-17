# The Folders Store: Its Tests Kept Apart

Each file is a module of `../../folders.rs`'s tests:

- `moved.rs`: a reading of the presences is made anew by looking at
  the files that moved. A write of the store's own, and a file
  another process writes, renames into place or takes away, is read
  by its name with the folder not listed; a staged name names
  nothing; a file a look couldn't read is tried by the next. The
  folder is listed whole once its watch failed, overflowed, told of
  the folder itself or named nothing, and a minute after its last
  listing, which finds a file nothing named: the log says the first
  such file and the tenth, each with how many. What an older scan
  read of a file never stands over what a newer one kept of it, and
  a look that begins beside one under way looks at the files that
  one took, so it reads the store's own write.
