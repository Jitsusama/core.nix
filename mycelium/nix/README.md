# Nix

How the repository is built and checked, read by `flake.nix`:

- `package.nix`: the `mycelium` command; its tests run in the gate's
  `mycelium` check, and the static build's in `static-tested`, a
  package of its own that `mycelium-needs-no-libraries` asks for, never
  as either command builds; a machine's package is built from the code
  alone, so a change of pages, notes or tests leaves it as main built it
- `checks.nix`: every check `nix flake check` runs
- `lints-then-runs.sh`: what `mycelium-passes-clippy` and
  `mycelium-says-its-pages` do as they build, clippy and then the
  tests, which `checks.nix` runs; it asks clippy by the check's own
  program, which the crate's shell has on its path too, so a merge's
  tree is linted as the check lints
- `tree.sh`: the tree's own rules, which `checks.nix` runs
- `counts.sh`: long files, crowded folders and lints turned off, counted
  as core.nix's code-health counts them, which only fall; those there
  before it wait in `long-files-waiting.txt` and
  `suppressions-waiting.txt`, lists that only shrink; with
  `--name-lines` it names each line it counts as turning a lint off, for
  the merge gate, and with `--name-grown FOLDER` each code file past 800
  lines that is longer than FOLDER, a copy of the tree as it was, has
  it, and with `--name-raised FOLDER` each line of the two lists
  FOLDER's lack or count lower, and, of `tests/old-words.txt`, the words
  the crate is letting go by the file, which a case of `tests/sources`
  counts, the sum where it is above FOLDER's, with each line that rose
  or arrived, and, of `tests/leaves-unjudged.txt`, the kinds of frame
  that bear a session's words past no judge of what leaves a machine,
  each kind FOLDER's list lacks,
  and, with no list, the comment lines of the Rust under `src`,
  `tests` and `benches` that name a day, counted in both trees: the
  sum where it is above FOLDER's, with each such line FOLDER's tree
  doesn't hold, by its file and line, asked of a tree that raises no
  list, and, of a tree that adds no such comment, the time words and
  the lines of prose past 72 characters on the pages a person reads,
  each a sum held the same way, by FOLDER's own `pages.sh`, and under
  what it refuses the way out, which the gate says of the head;
  with `--against FOLDER`, main's tree, it runs as with nothing and
  refuses as well, in the merge gate's words, what `--name-raised`
  names, so a writer meets a raised row before a push
- `pages.sh`: what `counts.sh` counts on the pages a person reads
  (`README.md`, `RETRIES.md`, `PROTOCOL.md` and each `.md` under
  `protocol` and `retries`): each time word a page leaves out, and each
  line of prose past 72 characters, by its file and line. The copy
  that judges a head is main's, read from the tree `counts.sh` is held
  to, so a head that changes it is judged by the one before it and
  waits for the reading a looser `counts.sh` waits for; `pages-test.sh`
  is its cases, and `counts-pages-cases.sh` those of the two sums,
  which `counts-test.sh` runs
- `cargo-for-agents.nix` and `cargo-for-agents.sh`: the dev shell's
  cargo, which sends an agent's whole suite to a lent builder through
  `nix-offload` and, once an agent's cargo ends, sheds the stale
  incremental sessions of the build folder it wrote in, passing a
  stop it is sent on to that cargo, and `cargo-for-agents-test.sh`,
  its cases
- `older.nix`: the command built from the one commit it pins, the
  oldest build whose holder a node is held to, as
  `protocol/the-socket.md` says; `older-holder-test.sh`, the cases of
  a holder of that build under this tree's node, which the
  repository's `vm-an-older-holder-runs-under-this-node` runs on a
  machine of two accounts, and `older-holder-pi.sh`, what stands in
  for pi in them

Nothing else goes here: the node's code is in `src/`.
