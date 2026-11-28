# A Planted Waiting Folder

The entries `waiting-lists-hold-one-entry-a-file`, in `../checks.nix`, reads
as a rule's waiting folder, a few at a time: `long.rs.nix` and `short.rs.nix`
name a planted tree's long and short files, `src+a.rs.nix` waits on a count
for a path in a folder, and `elsewhere.nix` holds an entry under a name that
isn't its own, which reading it has to refuse.
