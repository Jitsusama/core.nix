# Quest Library Test Helpers

What the quest library's tests share: a quest tree of one quest and one
plan, settled on disk, for the discovery tests that count what a walk
reads and what its seed leaves for the next process; and a stand-in
server listening at a path by its socket's name
(`lib/internal/socket-name.ts`), for the lock tests whose folder may
lie deeper than a Unix address holds.
