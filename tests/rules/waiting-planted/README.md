# A Planted Waiting Folder

The entries `waiting-lists-hold-one-entry-a-file`, in `../waiting-checks.nix`,
reads as a rule's waiting folder, a few at a time and this note with them:

- `long.rs.nix` and `short.rs.nix` name a planted tree's long and short files.
- `src+a.rs.nix` and `src+b@c.rs.nix` wait on counts for paths in a folder,
  the second with a space in its name.
- `agents.nix` holds the points a daemon waits on.
- `dated.rs.nix` holds a row: a file's lines, the head that lowers them and
  the day they are gone by.
- `elsewhere.nix` holds an entry under a name that isn't its own, `none.rs.nix`
  a count of 0, `a+b.nix` a key whose "+" would read back as a "/", and
  `stray.txt` isn't an entry at all, so reading each has to refuse it, as
  reading as rows has to refuse `undated.rs.nix`, a row with no day,
  `misdated.rs.nix`, one whose day isn't in YYYY-MM-DD form, `linesless.rs.nix`,
  one of no lines, `tabbed.rs.nix`, one whose head holds a tab, and
  `wider.rs.nix`, one with a fourth field.
