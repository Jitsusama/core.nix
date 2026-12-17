# 0014: The `lib` Outputs Are a File `flake.nix` Reads

## Status

Accepted, 2026-12-17. Amends [0013][1], which left `lib` among what
`flake.nix` itself names: `flake.nix` stays the index, and reads its `lib`
outputs from a file by path, as it reads the three lists.

## Context

[0013][1] moved each module system's list out of `flake.nix`, since every
evaluation of a flake reads that file and a change to it reaches every
check. What was left held 47 `lib` outputs, each `core.lib.<name>` to a
repository built on core, in about 420 of its 791 lines. An output added is
a comment and a few lines there. In the 24 hours before this record 15
merges on main moved `flake.nix` and 8 of them added one.

The file stood 9 lines under the 800 that `every-long-file-says-why` lets
a code file reach, so the next output would have had to split it or say
why it stays whole. That is what this record cures.

It does not cure what 0013 cured for the lists. A list is read only by a
check that builds from it. `lib` is read by every check, wherever it is
written: the checks' names are read through it, since
`mycelium/checks.nix` names the crate's checks from `self.lib.mycelium`,
and the gate's record keeps in every check a file `flake.nix` names by
path that each of them read. At the main this was cut from, that record
holds `mycelium/nix/outputs.nix`, which `flake.nix` reads the same way, in
all 1,729 checks it holds reads for. So a line changed in the outputs'
file reaches all 1,757 checks, as the same line did in `flake.nix`. Of
those, 1,039 build from an output other than `mycelium`: that many failed
to give a derivation with every other output made to fail.

## Decision

The `lib` outputs are a file beside `flake.nix`, `lib-outputs.nix`.
`flake.nix` reads it by its path and hands it `self`, `moduleFrom`, the
mycelium it holds, `nixpkgs` and the sticks the guide is built with. Each
output is an attribute there by its bare name, `clippy` for
`core.lib.clippy`, under the comment that says what a repository does with
it. The outputs, their names and what each gives don't change.

Nix refuses `lib` given both whole and by a `lib.<name>` line, so every
output is in the file and none is left in `flake.nix`.

## Alternatives

- **Leave them in `flake.nix` and say why it stays whole.** The file would
  pass its rule at twice the length a reader is asked to hold, and grow
  with each output.
- **Read each output only where a check builds from it**, so that one
  added or changed reaches only its own readers. This is the cut that
  would spare checks, and it is not done here. It needs the checks' names
  read by another road than `lib`, and each output, or each group read by
  the same checks, given to `flake.nix` by its own name and path, since
  groups joined with `//` are all read where one is. At most it spares the
  718 checks that build from no output but `mycelium`, and whatever each
  output's own readers leave of the other 1,039.
- **A file for each group of outputs**, the rules' checks in one and the
  programs in another. Two changes that each add an output of one group
  would still share a file, and `flake.nix` would join the groups with
  `//`, where a name given twice is taken from the last without a word.
- **A `lib/` folder read whole.** The outputs would be found by scanning the
  tree, which [0001][2] turned down.

## Consequences

- `flake.nix` is 388 lines, and an output added doesn't lengthen it.
- Adding or changing an output moves `lib-outputs.nix` and still reaches
  every check: a gate behind it evaluates them all until a main past it
  is kept evaluated, as before.
- An output that takes something no output took before, a flake input or a
  binding of `flake.nix`'s own, still moves `flake.nix`, to hand it to the
  file, and so still reaches every check.
- To see what `core.lib.<name>` is, a reader opens `lib-outputs.nix`, which
  `flake.nix` names by path: five files hold the index where 0013 left
  four.
- The gate holds the file as it holds the three lists, and as it held these
  lines in `flake.nix` (`BESIDE_THE_FLAKE` in
  `tools/merge-net/src/apart.rs`): two changes each adding an output are
  read line by line and merge apart, a pass isn't left standing over a move
  of it on main, a yes is weighed again where main moved it under the
  weighing, and a Mac's checks are taken to read it.
- A gate's run is not replayed onto another main across a move of the
  file, as it was not across a move of `flake.nix` (`EVERYWHERE` in
  `modules/nix-offload/offload/src/replay.rs`): every check reads it, and
  an output may be given by a name on its line, by an `inherit` or as a
  member of a set, which its lines read apart don't tell.
- `merge-net ready` asks the `merge-net` that main builds, so it holds the
  file from the merge on. A `nix-offload` installed before this record
  takes `lib-outputs.nix` for any file at the top until its machine
  switches: it replays a gate across main's move of it, so a change that
  names an output given minutes before can fail on a replayed base, and
  it leaves a Mac's checks uncompared for a change that moves only this
  file.
- A head that only adds an output no longer waits for a review round for
  touching `flake.nix`, which `ready` asks of every head that moves that
  file, since it pins outside code. `lib-outputs.nix` pins none: an input
  is still named in `flake.nix`.
- The kept pass of the merged tree's lint of the mycelium (`alike` in
  `tools/merge-net/src/ready/which/past/check.rs`) is told by the crate's
  folder, `flake.nix` and `flake.lock`, and not by this file, which hands
  the mycelium on as `flake.nix` made it. An output that changed what it
  hands on would have to be added there.
- No output reads `self.checks` or `self.legacyPackages`: changed-checks
  takes a use of those outside `flake.nix` and `checks.nix` as a read of
  every folder's checks.
- `lib-outputs.nix` is held to the same 800 lines, and stands at 438.
- No VM test owns `lib-outputs.nix`, as none owned these lines of
  `flake.nix`: the net's round after the merge is what runs a VM test that
  reads an output through it.
- `tools/rules-here` reads `lib` from the tree's `flake.nix` with every
  input refused, as before: an output a rule's check calls must not read
  an input or the mycelium to be called.

[1]: 0013-module-lists-beside-the-flake.md
[2]: 0001-plain-flake.md
