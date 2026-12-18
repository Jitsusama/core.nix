# File Test Helpers

What the tests of how files are read and kept share, here, in the
tests of the mesh's presence and in those of the caches of compiled
code.

- **`aged.ts`**: a file last read and written so long ago, and the
  rule that takes any name unused for a day, for the tests of the pass
  that keeps a cache of compiled code bounded and of each cache's own
  rule.
- **`born.ts`**: when a file was made, as a test says it in place of
  its disk, for a file system that says none or says another.
- **`laid.ts`**: a new file laid whole in a file's place, by a
  rename, and a file's time moved alone.
