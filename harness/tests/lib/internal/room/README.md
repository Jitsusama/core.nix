# Room Library Tests

The tests of `lib/internal/room`: a cloud machine's layout as a
machine reads it, and where its sessions keep the work tool's trees.

- **`layout.test.ts`**: the layout is what the home folder's own
  config tells, the one held before where it tells none, can't be
  read or is a home folder a suite holds, and read once for a home
  folder.
- **`layout-told-before.test.ts`**: the layout held before a config
  could tell one, written out, and in the shape a config may tell. It
  goes with the file it pins.
- **`place.test.ts`**: where a lane's trees go on a room and off one,
  when they fall back to its home, and the folders a room's sessions
  share, on a room whose layout the cases tell themselves.
- **`lane.test.ts`**: which folder a spawn made for a session, told
  by the session's own id, and that one of another shape, another
  session's or one lying elsewhere is never read as it.
- **`lane-capture.test.ts`**: what a capture of a lane's folder
  holds, how it reads back, and what keeps it from being made.
- **`lane-kept.test.ts`**: a capture kept in a hypha's record, its
  text as it was and the rest as text that decodes to it, within what
  an attachment may be, so the record still seals.
- **`lane-goes.test.ts`**: a lane's folder goes at its session's
  end only once its capture is kept, and stays, said with why, where
  a session stands in it, a tree is held in it or the capture fails.
