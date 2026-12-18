# Hypha Library Test Helpers

What the hypha library's tests share: a hypha tree of one hypha and one
plan, settled on disk, for the discovery tests that count what a walk
reads and what its seed leaves for the next process; a stand-in
server listening at a path by its socket's name
(`lib/internal/socket-name.ts`), for the lock tests whose folder may
lie deeper than a Unix address holds; and a machine that keeps
hyphae's temporary folders apart, with one pass of the sweep over
them (`swept-temps.ts`), for the tests of what that pass takes and of
what its node's word keeps.
