# 0013: The Module Lists Are Files `flake.nix` Reads

## Status

Accepted, 2026-12-17. Amends [0001][1]: `flake.nix` stays the index, and the
three lists it held are files it reads by path.

## Context

[0001][1] made `flake.nix` the one file that names every module and role, in
`homeModules`, `darwinModules` and `nixosModules`, so that every connection
is found by opening it. Since then a merge gate has come to judge what a
change reaches from a record of the files each check read as it was
evaluated ([Testing][2], [The Net][3]). Every evaluation of a flake reads its
`flake.nix`, so a change to that file reaches every check, 1,708 of them
for Linux on this day: each gate begun after such a merge evaluates them
all, until a main past it has been kept evaluated.

Adding a module is one line in one of those lists. In the 48 hours before
this record, 16 merges on main moved `flake.nix`, most of them by such a
line, and each sent the gates behind it to evaluating everything. A list's
line is read only by the checks that build something from that output.
With each list in turn made to fail when read, at the head that moved them,
705 of the 1,708 no longer evaluated without the home-manager list, 1,089
without the NixOS list and 121 without the nix-darwin list; naming every
check read none of the three.

## Decision

Each module system's list is a file beside `flake.nix`: `home-modules.nix`,
`darwin-modules.nix` and `nixos-modules.nix`. `flake.nix` reads each by its
path and hands it `self`, `moduleFrom`, the mycelium it holds and the inputs
the list's lines take, so a list's lines are what they were, and the outputs
and their names don't change. A module, role or piece of hardware is named
in the list of its module system, and that line is where it is given what it
takes.

`flake.nix` is still the index. It names the three lists, and everything
else it named it names still: the inputs, the packages, `lib`, the checks
and the shells.

## Alternatives

- **Leave the lists in `flake.nix` and teach the gate to read its lines.**
  The gate would have to tell a list's line from any other line of a file
  every evaluation reads, and say which checks read one list and not
  another, from a record that names files, not lines. A file a list is what
  the record already tells apart.
- **A file for each module's registration, read as a folder.** Nothing would
  be shared between two changes that each add a module, but the lists would
  be found by scanning the tree, which [0001][1] turned down.
- **A folder for the three lists.** Each path in a list would then climb out
  of the folder, `../modules/bat/home.nix`, and no longer be the path a
  reader searches for from the root.

## Consequences

- Adding a module reaches the checks whose record holds that module system's
  list: about two in five for a home-manager module, two in three for a
  NixOS one and one in fourteen for a nix-darwin one. No gate behind it
  evaluates every check because of it.
- To see how a file fits, a reader searches `flake.nix` and the three lists
  for its path, four files where there was one. Each is still named by path
  from the one before it, and nothing is found by scanning.
- A module that takes a flake input no line of its list took before still
  moves `flake.nix`, to hand that input to the list, and so still reaches
  every check.
- What read the lists from the text of `flake.nix` reads the three files
  too: the net's reading of which VM tests own a module's folder
  (`tools/merge-net/src/owners/listed.rs`) and the lists it reads line by
  line so two changes each adding a module merge apart
  (`tools/merge-net/src/apart.rs`). A test that imports a module no list
  gave a folder is named for any change, so a list spelled as that reading
  reads none, or one it can't read, runs its tests too often rather than
  never, and `needs` says which modules no list placed.
- A `merge-net` built before this record reads the lists as holding no
  module, so its `needs` names no VM test for a module's folder until the
  machine runs one built past it; `nix run .#merge-net -- needs` asks the
  head's own. `ready` holds the merge either way.
- A gate's run is replayed onto a main a builder keeps evaluated whichever
  way main moved a list. Going back, the change is checked on a main from
  before the module was listed, as a change cut from that main is, and no
  longer on its own base because of the listing; only a change one of
  whose added lines names that module, as `homeModules.zsh` or in an
  `inherit (self.homeModules)` on one line, still runs on its own base
  (`modules/nix-offload/offload/src/replay.rs`).
- A `nix-offload` installed before this record has no such guard, and no
  longer goes to the change's own base over a listing, since the listing
  moves no `flake.nix`. Until the machine switches, a change that names a
  module listed minutes before can fail on a replayed base for a missing
  module: run it again once a newer main is kept, or after switching.
- The gate still weighs a list as carefully as it weighed `flake.nix` where
  it has no record of what read it: a pass isn't left standing over a list
  main moved, a yes is weighed again where main moved one under the
  weighing, and a Mac's checks are taken to read each list.

[1]: 0001-plain-flake.md
[2]: ../testing.md
[3]: ../net.md
