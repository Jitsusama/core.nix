# Whether the mycelium a machine's nodes are built from reads a level
# of a unit said as `name`, a part a cell spells for itself, as a
# branch's name is (refs.nix) and the name a run was laid under
# (runs.nix). A node takes a table whole or not at all, and one built
# before it read `name` would shut every unit over a table that says
# one, so a reader says such a shape only where this holds.
{
  lib,
  # The mycelium the machine's nodes are built from.
  mycelium,
}:
let
  # The line of a mycelium's source that reads a level said as `name`,
  # as a pattern the whole line matches, read as text as
  # carry-guards.nix reads its guards.
  aName = "[[:space:]]*Value::String\\(kind\\) if kind == \"name\" => Some\\(Level::Name\\),.*";
in
rec {
  # The file of a mycelium's source that reads a table's levels.
  levels = "src/sense/sources/mod.rs";
  # Whether the nodes read such a level. A source with no file to read
  # reads none.
  reads =
    mycelium ? outPath
    && builtins.pathExists "${mycelium}/${levels}"
    && lib.any (line: builtins.match aName line != null) (
      lib.splitString "\n" (builtins.readFile "${mycelium}/${levels}")
    );
}
