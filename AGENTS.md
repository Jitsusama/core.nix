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
  A merge goes only through `scripts/merge-gate.sh`, main's own copy,
  which refuses a head that doesn't hold main as it is now, or that
  lacks any check a merge waits for, kept as passed at that very
  commit and built from the flake at its root, never one in a folder
  it brings: every Linux check but the release builds and their tests
  (`mycelium`, `mycelium-as-shipped`, `mycelium-needs-no-libraries`)
  and the tests in a debug build, `mycelium-tests-pass-in-dev`. Among
  the checks a merge does wait for, `mycelium-passes-clippy` also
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
  built once as `nix-offload there github:Jitsusama/mycelium/HEAD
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
  be mended at once is reverted. The branch `green` on origin is the
  newest main `--after` said yes at, moved by whoever builds the
  checks left for main.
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
  merge, run main's own copy, main fetched first into the name the
  copy is read from (`git fetch -q --no-tags origin
  +refs/heads/main:refs/remotes/origin/main`), as `git show
  refs/remotes/origin/main:scripts/merge-train.sh | bash -s -- make
  SHA`, with the head's full sha: it lays the head onto main as a
  tip, and the checks a merge waits for are built at that tip, not at
  the head. `land TIP` then moves main to it through main's gate, the
  change reading merged. Each merge is made under the one address its
  head's own commits bear, author's and committer's alike: where the
  checkout would write another, `make` and `land` make none and say
  the four names to export in their command. Where main moved under
  a tip whose checks
  passed, `land TIP` lays its heads again onto main as it is and lands
  that on the pass kept at the tip, with no second run but cargo's
  clippy over the tip made again, every warning refused, which
  type-checks it too, on the landing machine and in the
  tip's own dev shell, which takes minutes where that machine keeps no
  build yet: each head must still merge cleanly, and the tip be made,
  and its pass kept, no more than thirty minutes before. A head that
  clashes with what main
  gained, or an older tip or pass, leaves the tip made again to build
  the checks at. Where main moves once more as it lands, or under a
  tip that held it when asked, `land` lays the heads again: three
  times more at most after a push main refused, and otherwise for
  as long as the pass carries. Laying them again, it lays after them
  the heads of each other landing that has said on origin it has
  begun (the branch `landing/TIP`, which that landing pushes once its
  own gate has read its own pass, and takes down as it ends), so one
  push lands them all, each its own merge. A landing whose tip still
  holds main says no such word and is carried by none. To stop a
  landing and keep its head out of main, run `merge-train.sh stop
  TIP` as main's copy, from any checkout, and read it end 0 before
  ending the landing's command: it takes the word down and reads it
  back gone, and a landing reads its own word just before its push
  and pushes nothing where it is gone, moved or unread. Where a word
  it carries is gone it lays its tip once more, carrying none, and
  lands that. Where
  `stop` ends 2 no word stands yet and nothing is stopped: end the
  command. Read main five minutes on where the head was to stay
  out, since a push already sent is not undone. A branch under
  `landing/` not named by its commit carries nothing; a landing takes
  down, and
  says, one at a train's tip dated over an hour back by its clock
  or thirty minutes ahead, and only says any other. Never paste and run a line a
  landing prints of a branch you didn't push. Those ride on that word
  and on no pass kept on the landing machine, as its last line says
  by count and by head: whoever's `land` pushed the tip builds the
  checks a merge waits for once, at that tip, and says how they end
  to each rider's writer, and a writer whose head another's landing
  carried is told the merge that laid it and says its own landing
  line of that merge. Of the mains one landing lays, only the tip it
  pushed has those checks built, so only that one is named for a
  machine. `MERGE_TRAIN_RIDES_ALONE=1` has a landing
  neither say that word nor carry on another's. A landing's push is
  held to the main the tip was made on, so a main set back since
  refuses it and nothing lands, and where such a main has moved on
  since, no head is laid onto it again, nor is a word carried whose
  tip was made on a main taken out: a landing from the checkout that
  made the tip puts
  back nothing taken out of the main the tip was made on, though a
  train made anew of a head that holds it would. Nothing built a main
  landed so, so every check is built there, and `--after` refuses it
  until each passed. Heads ready in the same minute may ride one tip,
  each named by its full sha.
  A change that alters words the program says (a refusal, a log line,
  a sentence fed to a session, a command's answer) greps the newest
  main for the old words before it merges, main fetched first into
  the name it is read by, as a merge fetches it, and its sha read
  once, so the main grepped is the one said:

  ```sh
  git fetch -q --no-tags origin \
    +refs/heads/main:refs/remotes/origin/main &&
    main=$(git rev-parse refs/remotes/origin/main) &&
    git grep -F -e "WORDS" -e "MORE WORDS" "${main}" -- \
      :/src :/tests :/scripts :/nix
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
    :/src :/tests :/scripts :/nix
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
  Of what a writer runs before it merges, the lints come first: the
  format check and `cargo clippy --all-targets -- -D warnings`, before
  `scripts/red-first.sh` and the tests, or beside them in a build
  folder of their own where a build slot is free, its cores asked as
  `scripts/README.md` says of red-first, so a lint's fault is never
  said after the suite. On 8 December 2026 one said only after 7374
  tests had passed cost a change two rounds of ten minutes each; on a
  shared room that day clippy took 215 seconds in a cold build folder
  and 48 after one file changed, where the tests' build alone took 489.
  `scripts/writers-gate.sh HEAD [TIP]`, main's copy, runs all of it in
  that order on a lent room, with the tests and the checks a merge
  waits for at the tip, and says each step's end in one log. A run
  with no tip tests the head alone, not what main gained since it was
  cut, and lands nothing.
