# Room Library Tests

The tests of `lib/internal/room`: a cloud machine's layout as a
machine reads it, and where its sessions keep the work tool's trees.

- **`layout.test.ts`**: the layout is what the home folder's own
  config tells, the one held before where it tells none or can't be
  read, the one a suite holds in that one's place, and read once for
  a home folder.
- **`layout-told-before.test.ts`**: the layout held before a config
  could tell one, written out, and in the shape a config may tell. It
  goes with the file it pins.
- **`said.test.ts`**: the layout's line in a config's report, over
  real folders: what a told layout that takes the fences' hold off a
  machine's work folder is told, and a root that is a link.
- **`place.test.ts`**: where a lane's trees go on a room and off one,
  when they fall back to its home, and the folders a room's sessions
  share, on a room whose layout the cases tell themselves.
