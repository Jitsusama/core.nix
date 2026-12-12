# Working on Mycelium

Mycelium is a nimble core for agent networks: one small node per machine,
linked with the nodes of the other machines in its realm. The
[README](README.md) says what it is for, and [PROTOCOL.md](PROTOCOL.md)
says what crosses between machines and how clients speak to a node.

## Map

- `src/`: the crate, one module per concern; `src/lib.rs` lists them
- `src/store/`: where a node keeps messages and presence
- `src/link/`: two machines' stores kept as one, with its seams for
  dialling, discovery and membership
- `benches/`: how fast the node is, each bench a program printing what
  it measured
- `tests/`: the `mycelium` command tested as its own process
- `nix/`: the package, the checks and the tree's own rules
- `scripts/`: the merge gate, the merge train and their cases
- `protocol/`: the protocol, a page for each subject, in the order
  PROTOCOL.md's list gives; a change to what it says is a change to
  the page of its subject

## Rules

- Each seam later growth plugs into is a trait with one implementation;
  a new kind of machine, connection or store is a new implementation,
  never a branch inside an old one. A seam with outside effects (the
  store) has a fake that keeps the same rules; the others are tested
  through their own implementation over an in-memory pipe.
- Words are core.nix's glossary's: machine, not host; session, peer,
  group and address as the mesh means them; node, link and realm as
  PROTOCOL.md says.
- The mesh's own folders are read and written as the mesh writes them,
  so pi sessions never notice the node.
- A lint is silenced only with `#[expect]` and its reason.
- A test waits on the change it needs, never on a fixed sleep.
- The repository is public, so nothing names a real machine, employer,
  account or place: machines are kestrel, osprey, skiff and tern, and
  addresses come from the documentation ranges. The `names-stay-out`
  check fails on the real ones.

## Commands

These are the crate's calls as they ran at the root of a repository
of its own. From this repository's top two of them are not this
folder's: `nix flake check` evaluates every check the repository has,
which no merge needs, and a bare `nix develop` enters the
repository's shell. One check of this folder is
`nix build .#checks.x86_64-linux.NAME` on a room lent for builds, and
the crate's shell is `nix develop .#mycelium`, which the writers'
gate runs cargo in.

```sh
nix flake check                    # the gate: every check there is
nix-offload there . checks.aarch64-darwin.mycelium  # the gate on a Mac
nix develop -c cargo test          # the tests, as you go
nix develop -c cargo clippy --all-targets -- -D warnings
nix develop -c cargo fmt           # lay out the Rust
nix fmt -- flake.nix nix/*.nix     # lay out the Nix
```

## Bindings

How this repository keeps Joel's repository standard:

- **Gate:** `nix flake check`, run locally, and the Mac's build and
  tests, `checks.aarch64-darwin.mycelium`, built on a Mac through
  core.nix's `nix-offload there`, since what compiles on Linux can fail
  on macOS (its `mode_t` is 16 bits, not 32); there is no hosted CI.
  Where `nix-offload` can't reach a Mac, the same check is built with
  plain `nix build` on one whose Nix sets `sandbox = relaxed`, which
  lets this check alone out of the sandbox it asks to leave; a Mac with
  the sandbox fully on refuses it. Where no Mac answers at all, the
  merge says so in its Validation, and the Mac build runs before a
  Mac takes it: core.nix's lock may take a main no Mac built, saying
  so in its change, and that holds only the Macs. A Mac takes a main
  once the aarch64-darwin build is made on that Mac and its tests pass
  there.
  `scripts/merge-gate.sh` stands before no merge here: the road a head
  lands by is told below, where this binding says each writer merges
  its own change. The script names the checks of this folder a merge
  waits for (`--asks`), every Linux check but the four left for main,
  which are the release builds and their tests (`mycelium`,
  `mycelium-as-shipped`, `mycelium-needs-no-libraries`) and the tests
  in a debug build, `mycelium-tests-pass-in-dev`, and it judges those
  four at a main (`--after`). The repository's gate builds each check
  a head moved, those four among them where it moves the crate.
  Among the checks a merge does wait for, `mycelium-passes-clippy` also
  runs the command's own tests, those in `src/main.rs` and under
  `src/main/`, those of
  `tests/sources/`, which read the source alone, and those of
  `tests/written.rs`, which read `PROTOCOL.md` against what the
  crate makes public, and no other test, so a red there is clippy's
  or those tests', and its last lines say which. Another,
  `mycelium-type-checks-for-a-mac`, type-checks the crate for a Mac
  on Linux, its tests and benches with it, linking nothing and
  running no test, so a line only a Mac compiles is read before it
  lands; what a Mac's linker and its tests say is still said only
  by a Mac that builds `checks.aarch64-darwin.mycelium`.
  The other tests a
  change can break are its writer's to run before it merges, and its
  pull's Validation says which it ran.
  A pass counts where nix-offload's keeper wrote it: in the keeper's
  folder on a machine that runs one, else in the account's own. The
  checks a merge waits for may be built on another room and the pass
  carried home, on five terms. The keeper's file for that very
  commit is brought unchanged, the carry's sum compared. It is laid
  in a folder of the writer's own that `MERGE_GATE_PASSED` names to
  the merge, or, on a machine with no keeper, in the account's own
  passed folder, never in a keeper's folder by hand. Its time is
  kept at each copy (`cp -p`), since the gate dates the pass of a
  tip made again by its file. The run's name, which holds the
  commit's full sha, its room and how it ended are kept beside the
  file and said as the change lands; the file's sum is not, since a
  pass holds each check's name and the folder its flake was built
  from, nothing of the commit, so its sum says nothing of which
  commit it is of. And where the merge refuses the carried file, the
  checks are built once on the writer's own room instead and the
  merge asked again with `MERGE_GATE_PASSED` unset, and whoever
  keeps the rooms is told what was refused. The folder named is read
  in place of the keeper's or the account's own for all the gate
  asks, so a pass of a head's own tests, or of a tip made again,
  counts only where it is laid there too; with the variable unset,
  or set to nothing, nothing laid there is read, so a head that
  owes tests then owes them on that room. The gate's yes names the
  folder it read, as does what `--owes` answers, and where the
  variable names one the gate says so first, on a line of stderr's
  own, so a folder left named from an earlier carry shows; unset it
  where no pass was carried.
  The checks left for main are not carried: `--after` is asked on the
  room that built them, though the gate reads a folder named to it
  there as it does at a merge. The gate can't tell a carried file
  from one made by hand, as it can't in an account's own folder on a
  machine with no keeper, so the terms are the writer's to keep.
  A change under `src/share` is held by the gate to running those
  other tests: they must be kept as passed at the pull's own head
  before it merges,
  built once as `nix-offload there github:Jitsusama/core.nix/HEAD
  checks.x86_64-linux.mycelium-tests-pass-in-dev` with the head's full
  sha, about 16 minutes on a shared room. Start it at the head as it
  is pushed, and make the tip once the tests have passed: a pass of
  the checks at a tip carries for thirty minutes from the tip's
  date, most of which the tests would take, and `merge-train.sh
  make` asks the gate first and makes
  no train whose head owes them, saying that command, so no check
  is built at a tip that would wait on them. The gate says what a
  tip owes of them before the checks it lacks as it lands, too. A
  head never changes, so that pass stands however main moves; a
  folder joins `src/share` there once a red at main is traced to it.
  A file joins as a folder does: `src/node/hub.rs` and
  `tests/hubs.rs` did on 9 December 2026, when a change to the
  first held the hub records past the second's bar at main, and
  `tests/realm` after them, where that bar's fixture and assert
  are kept. A change to any of the three is held as one under
  `src/share` is, and what is said of that folder here is said of
  them.
  A head that is only `git revert -m 1` of one merge on main's own
  line owes no tests where it leaves `src/share` as main held it
  before that merge and as main came to hold it since the branch
  `green`: as `green` itself holds it, or as a head brought it
  whole, its merge holding the folder as the head did and the
  tests kept as passed at that head where the gate is asked, and
  main hasn't gone back from it since. The way back from a break then
  doesn't wait on the tests: the gate proves it by git's trees and
  says so. Keep git's own message, which names the merge by its
  full sha where git is set no other way, and put nothing else in
  the head: a name git cut short pays the tests. It owes the tests
  as any change does
  where the folder it leaves is one a merge joined, its head cut
  before another change there landed, or one whose tests aren't
  kept on the room that asks, or one main went back from, as when
  it lays down again a change that was taken back: start them at
  once. On any taking back under `src/share`, plain or not, keep
  the line git writes, `This reverts commit` and the sha after it:
  by that line the gate knows later that main went back, and a
  taking back made by hand or worded otherwise isn't seen. Name
  the merge as main's own line holds it, `git log --first-parent
  origin/main`, and take back one commit in each commit, nothing
  else beside it. A commit that says so counts as main going back
  from the folder where it names a commit main held when the
  folder last stood so and either of the two changed the folder.
  One that changes the folder and names none main held then
  counts as well, whatever it names, unless its change there
  exactly undoes one commit its head holds that was made since
  the main the folder came to stand so at: the two alike by the
  id git gives a patch, that commit taken out as git takes one
  back, leaving the folder as the taking back does, and no older
  one there having taken the same lines out. So a slip a head took back at
  once is spared however its commits were laid again since. One
  taken back after the lines beside it changed counts, as does
  one in a head cut before that main, whatever its merge left of
  the folder; and where a head took lines out by hand and laid
  them again, the taking back of that laying counts. Where a
  taking back counts, the way back from it pays the tests. A
  head that changes `src/share` and is cut on the newest main
  has its tests run on the very folder it lands, and a later way
  back may rest on them. Tests kept at a
  tip answer only for the merges under it that hold the folder as
  that tip does.
  Those four are built on main right after it lands, and no lock in
  core.nix and no node takes a main until `scripts/merge-gate.sh --after
  SHA` says they passed there. Its yes is for SHA, on main's own line,
  and all it held. A debug build shows the tests that race under load
  more than a release one does, and at main it builds beside the
  release builds. So a check red on one test alone, at a head or at
  main, where that test then passes run alone many times there, is
  built once more before the red is laid to any change, and whoever
  says the red names the test in the words that say it. A second red
  on that test at the same commit is laid as any other red is. Any
  other red at a head is the head's. Any other red at main names each
  merge on main's own line since the main that last passed, in order:
  where two changes each passed alone and broke together, whoever
  landed second mends it in its next change, and a change that can't
  be mended at once is reverted. The name `refs/mycelium/green` on
  origin, which is no branch, is the newest main `--after` said yes
  at, moved by whoever builds the checks left for main, who builds
  them at each main whose merge changed a path under `mycelium/`.
  Each writer merges its own change the moment its checks pass. No
  train waits to fill, nobody's go is asked, and no review round runs
  before a merge: one runs after, and what it finds is the next
  change. Only a change to a word on the wire, or to who may do what,
  waits before it merges, for a reading of those words alone. A
  change to what the gate judges by is such a move where it could let
  more through: a looser `nix/counts.sh` or counts check, a check
  dropped, or a list of what waits raised. Whoever builds the checks
  left for main reads it at its head, within the hour of being asked;
  where that is its writer, whoever reads a wire word does. A change
  that only tightens the rule, or touches the scripts' flow and words,
  merges as any other. What is guarded is the take, not the merge. To
  merge, a head that changes a path under `mycelium/` goes five steps
  in this order, and its writer takes each itself. First, the
  writers' gate, on a room lent for builds and never on a machine a
  person works at: main's own copy of `scripts/writers-gate.sh`, run
  at the top of a checkout of the repository kept for runs, with the
  head's full sha and no tip:

  ```sh
  git fetch -q --no-tags origin \
    +refs/heads/main:refs/remotes/origin/main &&
    run=`git show \
      refs/remotes/origin/main:mycelium/scripts/writers-gate.sh` &&
    bash -c "${run}" writers-gate.sh HEAD
  ```

  The other four are the repository's own, as its `AGENTS.md` tells
  them of every head. Second, where the head is checked out with
  nothing uncommitted, the repository's gate,
  `nix-offload there --changed --here` on a room: it names each
  check the head moved from its merge base with main, this folder's
  among them, builds them, VM tests aside, and keeps the run where
  the fourth step reads it. `changed-checks --here` by itself builds
  the same and keeps no run that step reads. Third,
  `merge-net needs`, asked of a merge-net built from main, since an
  older one answers from an older list, and each VM test it names,
  run whole. Fourth, `WRITERS_GATE_OUT=FOLDER merge-net ready HEAD`,
  FOLDER the one the writers' gate left its `rc.txt` and its log in,
  HEAD the head's full sha: ready refuses a head under `mycelium/`
  unless that folder holds `rc=0` and a log of that very head run
  with no tip, builds its whole-tree checks at what the head lands
  as and writes the status `merge-net/ready` on the head. Fifth, the
  host's own merge of the pull, once that status is on the head. The
  landing line still says the room the gate ran on, the minutes it
  began and ended, what its `rc.txt` holds and the line of its log
  that opens `head`, both raw.
  No tip is made of a head, and none is made again where main moves
  under it: `merge-net ready` judges the head at what it lands as, and
  the four checks left for main are built at the main it lands as.
  Where main moves a file the head touches once its gate has run,
  the head keeps its gate and its second step if git merges the two
  with no conflict and each file's change is the same over that
  merge as it was at the head:

  ```sh
  git diff --relative=mycelium BASE HEAD -- mycelium/FILE |
    git patch-id --stable
  ```

  says one id, and the same call of main and the merge says the
  same, the merge made in a checkout kept for runs and pushed
  nowhere. The yes each file's owner gave stands by those ids.
  Before `merge-net ready` the writer builds that merge's tree on a
  lent room and runs on it the library's tests whole and every test
  program the head adds or changes, and the landing line says that
  tree's id, the main it was made with and the counts, raw. A head
  that touches no code of the crate has nothing to run there. It says
  as a known wrong that red-first and the rest of the gate did not
  run on that tree: the checks left for main judge it there, and a
  red is the lander's to mend or take back ahead of its other work.
  A file's id that moves, a conflict, or a red on that tree, and
  the head is remade on main and gated again. Where main moves once
  more before the merge, the ids are remade once more, and the run
  is asked again only where main moved a file the head touches.
  Each commit of a head bears the one address main's commits do,
  author's and committer's alike. The writers' gate holds a head to
  that before its first step, and the landing line says what
  `git log --format='%ae %ce' BASE..HEAD | sort -u` answered, BASE the
  head's merge base with main. `scripts/merge-train.sh` is not this
  road and nobody runs it. Where this binding still speaks of a tip,
  of a pass carried for one, of what the merge gate judges before a
  merge, of a lock that takes a main or of that script, it tells the
  road this crate had in a repository of its own, and holds no head
  here.
  A change that alters words the program says (a refusal, a log line,
  a sentence fed to a session, a command's answer) greps the newest
  main for the old words before it merges, main fetched first into
  the name it is read by, and its sha read once, so the main grepped
  is the one said:

  ```sh
  git fetch -q --no-tags origin \
    +refs/heads/main:refs/remotes/origin/main &&
    main=$(git rev-parse refs/remotes/origin/main) &&
    git grep -F -e "WORDS" -e "MORE WORDS" "${main}" -- \
      :/mycelium/src :/mycelium/tests :/mycelium/scripts \
      :/mycelium/nix
  ```

  Each `-e` holds one short run of the old words, as the source's
  line holds it, that no line break or filled-in value cuts there
  and that holds no double quote, dollar, backtick, backslash or
  brace, each of which cuts a run as a line break does: as many runs
  as the words allow, up to three, each taking in words that
  changed, since a test may wrap the sentence where the source does
  not. The paths are read from the top wherever it is run. At main
  the source's own line still holds the old words, so a pattern that
  finds nothing is a wrong pattern, not a pass. It mends what it
  finds in the same pull, and says in the landing line, the note it
  sends as it lands, each pattern it grepped, the sha of the main it
  grepped at and "no test held the changed words", which means the
  source's own lines alone were found, or which test it moved, so a
  reader can run the same again. No grep is run again before the
  landing, which would hold a head on a main that keeps moving; but
  where the main it landed on is not the main it grepped at, however
  that came about, it greps once after, with SHA the main it landed
  as:

  ```sh
  git grep -F -e "WORDS" -e "MORE WORDS" SHA -- \
    :/mycelium/src :/mycelium/tests :/mycelium/scripts \
    :/mycelium/nix
  ```

  There the source holds the new words, so nothing found is the
  pass, and the landing line says that sha and what it found. A find
  there is a test that still holds the old words: it mends it
  forward at once, ahead of its next change, and names the test to
  whoever builds the checks left for main, so a red there is known
  when it comes.
  Of the tests, in `src/` or of the command as its own process, a
  merge waits for those in `src/main.rs` and under `src/main/`,
  `tests/sources/` and
  `tests/written.rs` alone, which clippy's check runs, but one that
  changes `src/share` is held to them all by the gate, and on 7
  December 2026 eight
  mains stood red on two that held a refusal's old words. Main is
  grepped since a test it gained after the head was cut is the join
  no head's own run shows; short runs since a test may fill in its
  `{id}`.
- **Linters:** clippy with pedantic and rustc's own lints, as
  `Cargo.toml` sets them; rustfmt; nixfmt, deadnix and statix; taplo;
  rumdl, as `.rumdl.toml` sets it; shellcheck with every optional check.
  `nix/tree.sh` fails on any file no linter reads, and lists the files
  that need none.
- **Tests:** unit tests beside the code they prove, with the fakes in
  `src/store/memory.rs`; tests of the command as its own process go in
  `tests/`. A test that reads the source alone lives in
  `tests/sources/`, and one that reads `PROTOCOL.md` against the
  crate in `tests/written.rs`: every merge's checks run both.
  A change lands its tests in `test` commits before its fix,
  and `scripts/red-first.sh origin/main HEAD`, run in the dev shell on a
  lent builder, shows each added test fails on main's code alone, or
  says why it can't judge (exit 2). A test that pins what already
  held is wanted, and goes in a `test` commit of its own whose subject
  says it pins (`test(scope): pin that ...`) and which touches tests
  alone: the script runs those on main's code too, where each must
  pass, and counts them apart, and the landing line says both counts. A
  pin that fails there, or that a later commit rewrote, is no pin, and
  none is where a `test` commit of the change touches more than
  tests: code, or a file a build reads, as `Cargo.toml` is, or a
  file whose name holds a quote, a backslash or a control
  character; nor where a commit the script reverts
  moved a file a `test` commit changed. A file
  its parent declares under `#[cfg(test)]` is a test's whole.
  Nobody drops a pin to make the script end 0, and nobody words a pin
  as red first.
  A change of pins alone is not run by the script: where no commit
  is other than a `test` commit, every test added is a pin and the
  change touches tests alone, it builds nothing and ends 0 on a last
  line that opens `Nothing judged`, and it ends so for a pin that
  fails. Its writer owes the suite at the head, rc 0, before it
  merges, and its landing line quotes the `Nothing judged` line and
  names that suite run's rc and the minute it ended at the head, so
  the one check such a pin has before the merge is seen by whoever
  reads the line.
  A head that only takes main back, each of its commits git's own
  `git revert -m 1` of one merge on main's own line that brought no
  taking back itself, and nothing else in it, adds no test and is
  judged of none: the script ends 0 on a line that opens `HEAD only
  takes back`, which its landing line quotes.
  `scripts/writers-gate.sh HEAD`, main's copy, holds each commit of
  the head to main's one address, then runs `scripts/red-first.sh`,
  the library's tests, the rest of the tests and the doc tests at
  the head on a lent room, and says each step's end in one log. It
  tests the head alone, not what main gained since it was cut, and
  takes no tip. A step of tests whose words stop for ten minutes is
  ended, its process group with it, and is red: a line that opens
  `SILENT IS RED` names each test cargo said ran long that never
  ended, and what each thread of the step waited in is kept beside
  the step's words. A process a test started in a group of its own
  is not ended and stays on the room. Run a test it names alone, at
  the head and at main: one that hangs at main too is main's fault,
  said with that file to whoever keeps main's merge rules. It runs
  no lint and no build in nix: the format check, clippy, the
  type-check for a Mac, the counts, the tree's rules and the
  markdown are checks of the repository's flake
  (`mycelium-rust-is-formatted`, `mycelium-passes-clippy`,
  `mycelium-type-checks-for-a-mac`, `mycelium-counts-only-fall`,
  `mycelium-tree-keeps-its-rules`, `mycelium-markdown-is-clean`),
  which the repository's gate builds where the head moved them. So
  a lint's fault is said at the second step, after the suite has
  run: run the format check and
  `cargo clippy --all-targets -- -D warnings` in the crate's shell
  before the head is pushed, since a lint said only after the suite
  costs a change a round of each step.
