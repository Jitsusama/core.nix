# Working on Mycelium

Mycelium is a nimble core for agent networks: one small node per
machine, linked with the nodes of the other machines in its realm. The
[README](README.md) says what it is for, and [PROTOCOL.md](PROTOCOL.md)
says what crosses between machines and how clients speak to a node.

Mycelium is core.nix's `mycelium` folder: cut a tree of core.nix
(`github:Jitsusama/core.nix`) to change it, and merge it there through
core.nix's gate (core's `docs/net.md`). The repository it was once,
github.com/Jitsusama/mycelium, takes no more of its changes, and a
checkout of it left on a machine is stale. An issue or pull number
such as `mycelium #245` in a comment is that old repository's.

## Map

- `src/`: the crate, one module per concern; `src/lib.rs` lists them
- `src/store/`: where a node keeps messages and presence
- `src/link/`: two machines' stores kept as one, with its seams for
  dialling, discovery and membership
- `protocol/`: the protocol, a page for each subject, in the order
  PROTOCOL.md's list gives
- `benches/`: how fast the node is, each bench a program printing what
  it measured
- `tests/`: the `mycelium` command tested as its own process
- `nix/`: the package, the checks and the tree's own rules
- `scripts/`: the merge gate, the writers' gate, the red-first check
  and their cases

## Rules

- Each seam later growth plugs into is a trait with one implementation;
  a new kind of machine, connection or store is a new implementation,
  never a branch inside an old one. A seam with outside effects (the
  store) has a fake that keeps the same rules; the others are tested
  through their own implementation over an in-memory pipe.
- Words are core.nix's glossary's: machine, not host; session, peer,
  group and address as the mesh means them; node, link and realm as
  PROTOCOL.md says.
- «Room» and «seat» are no words of ours for a machine or a session:
  a machine is a machine, a worker machine or a made machine, and a
  session is a session. «Room» stays only where it is how much more
  a machine can take, where it takes no plural, no article that names
  a machine, and «capacity» could stand in its place. The names that
  hold either word only fall: `tests/sources/old.rs` counts them by
  file against `tests/old-words.txt`, and refuses a file past its
  line and a sum that rises. A word that stays is a line of
  `tests/old-words-kept.txt`, a file, the word and why. Prose is each
  file's owner's to mend.
- A sentence a person or a session reads says hypha, never quest; a
  key, a flag, a field and a subject named quest stay.
  `tests/sources/quest_said.rs` counts the sentences that say
  quest by file against `tests/quest-said.txt`, which only falls: a
  line is raised or added only with the lead's yes.
- The mesh's own folders are read and written as the mesh writes them,
  so pi sessions never notice the node.
- A lint is silenced only with `#[expect]` and its reason.
- A test waits on the change it needs, never on a fixed sleep.
- A head merges when its checks pass and is read where it landed; a
  finding is a row for its writer's next head and holds nothing.
  Asked of the lead before a push: a refusal taken away and a new
  line of `tests/old-words-kept.txt`. A writer shapes its own
  sentences by the lines below and by the standing sentence most
  like its own, and asks nobody. Asked of the words desk before a
  push, once a head and in one question: a new name on the wire
  that the node reads or says, and a sentence with no standing
  sentence like it. A term that changes a sentence gives its words.
  A line that says a push, a merge, a run's end or a green names
  the lead and the words desk never, and by address only a cell
  whose work it changes.
- No row is put off to a day the person did not pass in. A known
  wrong in a landing line says «mended now in HEAD», «waits on X»,
  a need's id or «dropped».
- A page of `protocol/` says what is so now: no date, no person, no
  incident, and no word of before or after («still», «yet»,
  «already», «then», «no longer»). An older node is «a node from
  before this», and a head that changes what a page describes
  changes the page with it.
- A page's prose wraps at 72; a link or a code line may run past.
  The gate refuses a head that adds a time word or a prose line
  past 72 to a page (`nix/counts.sh`).
- A refusal is under 240 characters, names its machine first and
  ends on a way that works.
- A row in a table many heads add to goes where its subject stands,
  never at the end. A `RETRIES.md` row is a file under `retries/`,
  named as its section 1 says.
- `RETRIES.md` holds what waits on, or asks again of, a machine, a
  node or a person. A bound that only ages a figure is said with the
  figure, one bounded ask is a sentence of its page, and a test that
  runs itself again gets no row.
- A new command names its heading in `HEADINGS`
  (`src/main/helped.rs`).
- The crate is built on a machine lent for builds, never in a
  session's scratch beside sessions. A run builds with
  `CARGO_INCREMENTAL=0`; a session's own builds keep the cache, less
  the stale sessions the crate's shell sheds after each
  (`nix/cargo-for-agents.sh`).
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
`nix build .#checks.x86_64-linux.NAME` on a machine lent for builds, and
the crate's shell is `nix develop .#mycelium`, which the writers'
gate runs cargo in.

```sh
nix flake check                    # the gate: every check there is
nix-offload there . checks.aarch64-darwin.mycelium  # the gate on a Mac
nix develop -c cargo test          # the tests, as you go
nix develop -c cargo clippy --all-targets -- -D warnings
nix develop -c bash scripts/rust-is-formatted.sh --lay  # lay out the Rust
nix fmt -- flake.nix nix/*.nix     # lay out the Nix
```

## Bindings

How this repository keeps Joel's repository standard:

- **Gate:** `nix flake check`, run locally, and the Mac's build and
  tests, `checks.aarch64-darwin.mycelium`, built on a Mac through
  core.nix's `nix-offload there`; there is no hosted CI.
  Where `nix-offload` can't reach a Mac, the same check is built with
  plain `nix build` on one whose Nix sets `sandbox = relaxed`, which
  lets this check alone out of the sandbox it asks to leave; a Mac with
  the sandbox fully on refuses it. Where no Mac answers, the
  merge says so in its Validation, and the Mac build runs before a
  Mac takes it: core.nix's lock may take a main no Mac built, saying
  so in its change, and that holds only the Macs. A Mac takes a main
  once the aarch64-darwin build is made on that Mac and its tests pass
  there.
  `scripts/merge-gate.sh` stands before no merge here. The script
  names the checks of this folder a merge
  waits for (`--asks`), every Linux check but the four left for main,
  which are the release builds and their tests (`mycelium`,
  `mycelium-as-shipped`, `mycelium-needs-no-libraries`) and the tests
  in a debug build, `mycelium-tests-pass-in-dev`, and it judges those
  four at a main (`--after`). The repository's gate builds each check
  a head moved, those four among them where it moves the crate, but
  for the three it leaves to the writers' gate (the second step,
  below).
  Asked `--lists SHA`, the script says whether a commit that holds
  main keeps the counts that only fall, by main's copy of
  `nix/counts.sh`: no list of what waits gains a line, and no code
  file past 800 lines grows or arrives. `merge-net ready` asks that
  of every head that moves a path under this folder, on the commit
  the head lands as, and refuses, in the script's words, one that
  doesn't keep them where main itself does (`docs/net.md`). Its yes
  reads nothing of a move of `nix/counts.sh` or of the script itself,
  and says so: a head that touches either lands only with the yes, by
  sha, of whoever builds the checks left for main. Every head's
  landing line says, of each code file past 800 lines it touches, the
  lines before and after.
  Of the checks a merge waits for, `mycelium-passes-clippy` also
  runs the command's own tests, those in `src/main.rs` and under
  `src/main/`, and those of `tests/sources/`, and no other test,
  so a red there is clippy's
  or those tests', and its last lines say which. Another,
  `mycelium-says-its-pages`, runs `tests/written.rs`,
  `tests/mission_written.rs` and `tests/idle_written.rs` from the
  one source that holds the pages, so a head of pages alone builds
  it and no other check that runs a test. Another,
  `mycelium-type-checks-for-a-mac`, type-checks the crate for a Mac
  on Linux, its tests and benches with it, linking nothing and
  running no test; what a Mac's linker and its tests say is
  said only by a Mac that builds `checks.aarch64-darwin.mycelium`.
  The other tests a
  change can break are its writer's to run before it merges, and its
  pull's Validation says which it ran.
  A pass counts where nix-offload's keeper wrote it: in the keeper's
  folder on a machine that runs one, else in the account's own. The
  gate reads passes only for `--after`, which is asked on the machine
  that built the checks left for main. Where `MERGE_GATE_PASSED`
  names a folder the gate reads that in place of either and says so
  first, on a line of stderr's own; unset it where no pass was
  carried. A keeper's
  file laid in such a folder is brought unchanged, its time kept
  (`cp -p`), never into a keeper's folder by hand, and whoever rests
  a yes on it says the run's name, its machine and how it ended: the
  gate can't tell a carried file from one made by hand, so those
  terms are the carrier's to keep.
  Those four are built on main right after it lands, and no lock in
  core.nix and no node takes a main until `scripts/merge-gate.sh --after
  SHA` says they passed there. Its yes is for SHA, on main's own line,
  and all it held. A debug build shows the tests that race under
  load. So a check red on
  one test alone, at a head or at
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
  Nobody's go is asked for a merge: only a change to a word on the
  wire, or to who may do what,
  waits before it merges, for a reading of those words alone. A
  change to what the gate judges by is such a move where it could let
  more through: a looser `nix/counts.sh` or counts check, a check
  dropped, or a list of what waits raised. Whoever builds the checks
  left for main reads it at its head, within the hour of being asked;
  where that is its writer, whoever reads a wire word does. A change
  that only tightens the rule, or touches the scripts' flow and words,
  merges as any other. To
  merge, a head that changes a path under `mycelium/` goes five steps
  in this order, and its writer takes each itself. First, the
  writers' gate, on a machine lent for builds and never on one a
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

  A head that moves nothing compiled under this folder is let off
  the library's tests, the command's and the doc tests there: no
  Rust, manifest, lock, toolchain file or Nix file, nothing its Rust
  takes in by an include macro and nothing the dep-info of a build
  kept there lists. The gate's line `left to the landed run` says
  what it left, and its landing line says that first. The second
  step runs the test programs that read such a file by its path.
  The run on the main that holds the merge speaks for what was
  left, and a red there is one revert by the head's writer.

  The other four are the repository's own, as its `AGENTS.md` tells
  them of every head. Second, where the head is checked out with
  nothing uncommitted, the repository's gate,
  `nix-offload there --changed --here` on a lent machine: it names each
  check the head moved from its merge base with main, this folder's
  among them, builds them, VM tests aside, and keeps the run where
  the fourth step reads it. `changed-checks --here` by itself builds
  the same and keeps no run that step reads. It leaves unbuilt the
  checks `tools/merge-net/left-to-the-gate.txt` names at the head's
  merge base (`mycelium`, `mycelium-tests-pass-in-dev` and
  `mycelium-needs-no-libraries`), which build the crate again to run
  the tests the writers' gate ran, where the head is its commit,
  unless the change moves a file outside this folder that those
  checks' evaluation read, or a manifest, lock, `mycelium/nix/` or
  cfg line: a `Cargo.toml`, a `Cargo.lock`, a `build.rs`, a
  toolchain file, a Nix file, a file of `nix/` or one under a
  `.cargo` folder, or a line of the crate's Rust, added or removed,
  that holds `cfg(`, `cfg!(` or `cfg_attr(`, a line that is
  `#[cfg(test)]` alone aside. Where they are built, the debug tests
  alone are, and the optimised and static ones run on the main that
  holds the merge, by the list `tools/merge-net/left-to-the-merge.txt`
  at the head's merge base, unless the change moves one of those.
  Only a run of Intel Linux's checks, which the writers' gate builds
  for, leaves them. It says which it left in a line opening
  `changed-checks: left to the writers' gate:`, and where it builds
  them all the same it says why. A head whose merge base holds no
  such list, as one cut before the list was main, has them built.
  Three things no gate builds and a head so left could break: what
  only an optimised build shows, a line that only a static build
  compiles under a `cfg` the head doesn't move, and the command
  linked statically, which `mycelium-needs-no-libraries` reads as
  asking for no library. The three
  checks are built with the fourth left for main, by the set laid at
  main's tip once the head is in it, which may cover more than one
  pull. The set's log names a check and its failed tests and never
  a pull: its keeper reads which pull a red is and tells each lander
  the set covers. Read as one pull's, it is that lander's to take
  back inside ten minutes; read as more than one's, each of those
  landers builds that check on its own merge; read as none's, the
  set is laid once more, and a second red then is a row for whoever
  keeps the failed test's file. Third,
  `merge-net needs`, asked of a merge-net built from main, and each
  VM test it names, run whole. Fourth,
  `WRITERS_GATE_OUT=FOLDER merge-net ready HEAD`,
  FOLDER the one the writers' gate left its log in, HEAD the head's
  full sha: ready refuses a head under `mycelium/` unless that folder
  holds the log of that very head, `gate-HEAD8.log`, run with no tip
  and closed by `rc=0`. Where the list at the head's merge base names
  a check, ready holds that log as well to naming the copy of the
  gate that ran and to a line opening `lib-build-rc=0`, which the
  gate writes as the library's build ends well, and refuses a pass
  without either. The `rc.txt` beside it is the
  folder's last run's, whatever its head, and judges nothing: ready
  says it only where the head has no log. The `lib-build.out` there
  is its last run's too, and isn't read. Ready then builds its
  whole-tree checks at what the head lands as and writes the status
  `merge-net/ready` on the head. Fifth, the host's own merge of the
  pull, once that status is on the head. The landing line says
  the machine the gate ran on, the minutes it began and ended, and
  from that log the line that opens `head` and its last `rc=N`, both
  raw.
  No tip is made of a head, and none where main moves under it.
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
  lent machine and runs on it the library's tests whole and every test
  program the head adds or changes, and the landing line says that
  tree's id, the main it was made with and the counts, raw. A head
  that touches no code of the crate has nothing to run there. It says
  as a known wrong that red-first and the rest of the gate did not
  run on that tree: the checks left for main judge it there, and a
  red is the lander's to mend or take back ahead of its other work.
  A file's id that moves, but as below by lines beside its change
  alone, a conflict, or a red on that tree, and
  the head is remade on main and gated again. Where main moves once
  more before the merge, the ids are remade once more, and the run
  is asked again only where main moved a file the head touches, or
  the old-words list and a file its lines count are moved one by
  each, below.
  Where main moves a file the head touches after that run is green,
  the run stands where the landing
  line says all of these raw: the run was the library's tests
  whole, green, its build's log holding `Compiling mycelium v`, on
  a merge of the head as it stands; git merges the head with the
  newer main with no conflict and each file's id over that merge is
  its id at the head, or its second id as below; in each file both
  moved since the run that is
  no page, no line main changed lies ten lines or fewer from one the
  head changed; a page under this folder is set aside from that
  reading, and where both moved one a case reads (`PROTOCOL.md`,
  `RETRIES.md`, one under `protocol/` or `retries/`, `tests/calls.md`)
  its writer runs the pages' programs ready names again on the merge's
  tree, and nothing else for it; no name the head takes out of this
  folder's Rust, and no quoted string it takes out or rewords under
  this folder, is in a line main added under it since, a name being
  looked for in no page and counted as taken out only where no Rust
  here defines it; and
  `lints-as-mycelium-passes-clippy --locked`, clippy as main's
  check asks it, ends 0 in this folder's shell on the newer merge's
  tree.
  `MERGED_RUN_MAIN=SHA merge-net ready HEAD`, SHA the whole id of the
  main the run was made with, a commit of main's own line, reads the
  three between the first and the last and says each passed or
  failed, as its (1) to (3), and runs the last on the merge's tree in
  that tree's own shell, as its (4), where the ask holds
  `MERGED_TREE_LINTS_HERE` too, which says this machine lints a
  merged tree: a ready the run road lays holds it, and an ask made
  on a machine lent for builds sets it (`MERGED_TREE_LINTS_HERE=1`).
  One that fails withholds its yes, and one it can't run, or isn't
  asked to, is said so and stays the writer's. The
  library's tests are then laid whole on the landed merge at once,
  their counts said with the landing, and a red there is the writer's
  revert inside ten minutes. Any one unmet, the run is asked again as
  above.
  Where the only files of the head main moved are `PROTOCOL.md`,
  `RETRIES.md`, a page under `protocol/` or `retries/`, that run is
  the three programs that read the pages,
  `cargo test --test written --test mission_written --test idle_written`,
  the pages' own cases,
  `bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .`
  from this folder in the crate's shell, and rumdl, on the newest
  merge's tree; the landing line then says both
  trees' ids, both mains and that the library's tests ran on the
  older.
  Where the only files of the head main moved are folders' notes, a
  `README.md` under the folder's `src` or `tests` whose name no Rust
  under `mycelium/` holds beside an `include` macro, the writer runs
  nothing again but rumdl and `nix/tree.sh` on the newest merge's
  tree: `nix/counts.sh`, which reads a note for its many-entries
  sentence, is run over that merge by `merge-net ready` itself. Where
  main moved such a note and another file of the head, the other
  file says the runs as above and those two go with them. Where
  such a note's id moves, `ready` reads it once more by its own
  lines, as below. The
  landing line says the trees' ids, the mains and what `ready` said
  of the note.
  Where main moved `tests/old-words.txt` and the head moves it too,
  the head's writer runs `cargo test --test sources` on the newest
  merge's tree before what its other files ask, and nothing more
  where the list is the only file of the head's that main moved and
  a test reads, whether the list's id moved or held. That program
  judges the list by files the head may never move, so its run
  stands only on a tree made with the main `ready` read, and on no
  older merge's by the terms above. The landing line says that
  tree's id, its main and the program's counts. Where the list's id
  moves, `ready` reads it once more with no lines around its change,
  lines main took out among them: lowering a line takes it out and
  lays it again. The same both ways, the head keeps its road, and
  otherwise it is remade.
  Where one alone of the head and main moved that list and the other
  moved a file that a line so moved counts, git finds no file that both
  moved and each side's checks passed alone, yet the merge may hold more
  old words in the file than its line lets it. The head's writer then
  runs `cargo test --test sources` on the merge's tree, unless it ran on
  one made since main last moved the list or one of those files, and
  nothing more where main moved no file of the head's. The landing line
  says that tree's id, its main and the program's counts.
  Where a file's id moves over the merge with no conflict, `ready`
  makes it once more with `--unified=0`, of the change's own lines
  alone, for Rust under `src/` or `tests/`, the old-words list and
  prose: a page, a folder's note no Rust takes in, this file and
  other Markdown outside `scripts/`, `nix/`, `src/` and `tests/`.
  The same both ways, lines beside the change moved and none of
  its own: the gate and step two stand, no owner's read is asked,
  and the run on that tree is as above for a file main moved, with
  the pages' script where this file is one. No run reads prose for
  its sense, so `ready` names each such file and the landing line
  names it for mycelium's lead. Any other file's moved id, or a
  second id that moves, is a remake. The landing line says both
  ids both ways, and `docs/net.md` says why.
  Each commit of a head bears the one address main's commits do,
  author's and committer's alike. The landing line says what
  `git log --format='%ae %ce' BASE..HEAD | sort -u` answered, BASE the
  head's merge base with main. Where this binding speaks of a
  lock that takes a main, it tells the road this crate had in a
  repository of its own, and holds no head here.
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
  brace: as many runs as the words allow, up to three, each taking
  in words that changed. At main
  the source's own line holds the old words, so a pattern that
  finds nothing is a wrong pattern, not a pass. It mends what it
  finds in the same pull, and says in the landing line each pattern
  it grepped, the sha of the main it
  grepped at and "no test held the changed words", which means the
  source's own lines alone were found, or which test it moved. It
  greps again only where the main it landed on is not the main it
  grepped at: once, after the landing, with that main's sha in the
  place of `"${main}"`.
  There the source holds the new words, so nothing found is the
  pass, and the landing line says that sha and what it found. A find
  there is a test that holds the old words: it mends it
  forward at once, ahead of its next change, and names the test to
  whoever builds the checks left for main.
- **Linters:** clippy with pedantic and rustc's own lints, as
  `Cargo.toml` sets them; rustfmt; nixfmt, deadnix and statix; taplo;
  rumdl, as `.rumdl.toml` sets it; shellcheck with every optional check.
  `nix/tree.sh` fails on any file no linter reads, and lists the files
  that need none.
- **Tests:** unit tests beside the code they prove, with the fakes in
  `src/store/memory.rs`. A test that reads the source alone lives in
  `tests/sources/`, and one that reads the protocol's pages against
  the crate in `tests/written.rs`, or, that being full, in
  `tests/mission_written.rs` where it is of the socket's pages and
  in `tests/idle_written.rs` where it is of the page of ending an
  idle cell.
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
  names that suite run's rc and the minute it ended at the head.
  A head that only takes main back, each of its commits git's own
  `git revert -m 1` of one merge on main's own line that brought no
  taking back itself, and nothing else in it, adds no test and is
  judged of none: the script ends 0 on a line that opens `HEAD only
  takes back`, which its landing line quotes.
  `scripts/writers-gate.sh HEAD`, main's copy, holds each commit of
  the head to main's one address, asks `scripts/red-first.sh --pins`,
  where the head's copy has the word, what its whole run would refuse
  ahead of a build, ending there on a no, asks the head's
  `scripts/rust-is-formatted.sh`, where the head moves Rust here,
  whether rustfmt would lay any of the crate's Rust out otherwise,
  ending there on a no as well, then runs `scripts/red-first.sh`,
  the library's tests, the rest of the tests and the doc tests at
  the head on a lent machine, and says each step's end in one log. It
  tests the head alone, not what main gained since it was cut. A
  step of tests whose words stop for ten minutes is
  ended, its process group with it, and is red: a line that opens
  `SILENT IS RED` names each test cargo said ran long that never
  ended, and what each thread of the step waited in is kept beside
  the step's words. A process a test started in a group of its own
  is not ended and stays on the machine. Run a test it names alone, at
  the head and at main: one that hangs at main too is main's fault,
  said with that file to whoever keeps main's merge rules. Each test
  program of a step runs with the home `/homeless-shelter`, which
  nothing can open, and on Linux barred from gaining privileges, as
  a build of the tests under nix has one stand, so a case that reads
  its home or starts a program that would gain some is red here and
  not first on main: a line that opens `BUILT IS RED` says where a
  step's programs didn't stand so. It runs
  no lint and no build in nix: those are checks of the repository's
  flake (`mycelium-rust-is-formatted`, `mycelium-passes-clippy`,
  `mycelium-type-checks-for-a-mac`, `mycelium-counts-only-fall`,
  `mycelium-tree-keeps-its-rules`, `mycelium-markdown-is-clean`),
  which the repository's gate builds where the head moved them. So
  a lint's fault is said at the second step, after the suite has
  run: run the format check and
  `cargo clippy --all-targets -- -D warnings` in the crate's shell
  before the head is pushed.
