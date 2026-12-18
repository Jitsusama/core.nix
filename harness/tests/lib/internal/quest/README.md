# Hypha Library Tests

The tests of `lib/internal/quest`, each in the folder of the module it
tests, as the library groups them:

- `documents/`: a hypha file's format: front matter, the document
  reads, parsed files and body edits.
- `discovery/`: the walk across the tree, its memo and what it holds
  back, and which hypha a folder belongs to.
- `fields/`: writing a hypha's fields, the fields the workflow owns,
  budgets, and reorders and reparents with their journal.
- `workspace/`: a hypha's trees, its scratch, what it holds on disk,
  and the git checks the write gate makes.
- `sessions/`: which pi sessions are open, on which hypha, alive or
  not, and what each is doing and is told first.
- `reopening/`: putting sessions and their windows back after a
  restart, a boot's end or another machine's.
- `re-id/`: an ended hypha given its new long id: which records a
  pass moves, which it leaves and why, and one record's move on disk.
- `support/`: helpers the discovery tests share, and those of the
  sweep's pass over temporary folders.

`discovery-seed.test.ts`, `group-read.test.ts` and `share-asked.test.ts`
stay at the top, as
the modules they test stay at the top of the library. The tests of
`creation/`, of `io.ts` and of some of `fields/` (ranking,
orchestration) are in `tests/lib/quest/`, so `creation/` has no folder
here.
