# Socket Helpers

What a test needs where its folder may lie deeper than a Unix address
holds, so its sockets are bound and reached by a short name
(`lib/internal/socket-name.ts`):

- `listening.ts`: a stand-in server listening at a path by its
  socket's name.
- `names-env.ts`: the entry that tells a process started with an
  environment of its own where the run keeps its sockets' short names.
- `from-its-folder.ts`: the words by which a program a test starts in
  a fence reaches a socket from inside its folder, where a short name
  made outside would be a link the fence hides.
