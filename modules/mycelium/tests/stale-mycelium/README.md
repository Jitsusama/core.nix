# Stand-ins for a Stale Mycelium

Mycelium sources as a machine overriding core's input might have them, each
holding the two files `carry-guards.nix` reads, where it has them, and a
note. `checks.nix` shows that `easesCarry` is dropped against each of the
six that lack a guard mycelium's #381 brought, with a warning naming which
files lack one and how. Four of them lack it in one file alone, so a
pattern made too loose lets its own case through:

- `without/`: from before #381, with both files but neither guard's line.
- `older/`: from before easing, with neither file.
- `half/`: with `driven` in `ease.rs` but no `leads` in `easing.rs`.
- `other-half/`: with `leads` but no `driven`.
- `commented/`: naming `driven` only in line comments, with a real `leads`.
- `commented-leads/`: naming `leads` only in line comments, with a real
  `driven`.

And one it keeps, so a pattern made too strict refuses its case:

- `reshaped/`: after #381, with both lines in forms the patterns still
  accept, a `pub(crate)` field and a `fn leads` with a lifetime, so a node
  built from it carries.

And one for a flag core hands a node only where the source names it,
with neither of the two files:

- `flagless/`: a `main.rs` that names `vias_taints` only in a comment and
  by a longer name, so `checks.nix` shows a node built from it isn't told
  `--vias-taints` and the switch warns. It names `eases_onto_file` and
  `eases_carries_a_day` the same two ways, for the two limits a node is
  told all the same while the switch warns, and `guards` so too, for the
  networks a node built from it isn't told it guards.

And one for a source a machine that names networks is refused with:

- `holds-no-network/`: a `main.rs` that names `guards` only in a comment
  and by a longer name, and a `guarded.rs` whose one network it once
  always guarded stands only in a comment, so `checks.nix` shows a
  machine naming a network its node would not guard is refused.
- `holds-one-network/`: the same `main.rs`, and a `guarded.rs` that
  names the network `moor` as a line of code, so `checks.nix` shows a
  machine naming that one alone is warned and one naming another is
  refused.

And one that names a flag whatever core's lock does, so a check of a
node told by it holds on either side of the lock taking the flag:

- `reads-entries/`: a `main.rs` that names `entries_with` as mycelium's
  own does and `recalls_with` only in a comment, so `checks.nix` shows
  a node built from it is told `--entries-with` and not
  `--recalls-with`. It names `guards` as mycelium's own is to, so a node
  built from it is told each network a machine names.

And one for the shapes a machine says only where its nodes read them,
with neither of the two files:

- `reads-no-name/`: a `sense/sources/mod.rs` that holds the arm for a
  level said as `name` only in a comment, beside an arm for a longer
  word that opens the same, so `checks.nix` shows a machine whose
  nodes are built from it says no branch by its name and is warned.

And one for the word a machine declares only where its builds serve a
link key's `bulk` ask, with neither of the two files:

- `asks-no-bulk/`: an `ssh.rs` that holds the arm for a `bulk` ask only
  in a comment, beside an arm for a longer ask that opens the same, so
  `checks.nix` shows a machine whose node or whose link keys' end is
  built from it doesn't say its node takes a bulk stream.

And one for the words a Reopen in the shell reads of a node's refusals
and of a hold, with neither of the two files:

- `reworded-reopen/`: a `node/mod.rs` that leads and words each refusal
  of a start another way, keeping the phrases only in a comment, and a
  `hold/mod.rs` whose count of joined windows is renamed, so `checks.nix`
  shows `a-reopen-reads-its-lock-s-words` lacks every line it holds.
