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
- `protocol/`: the protocol, a page for each subject, in the order
  PROTOCOL.md's list gives; a change to what it says is a change to
  the page of its subject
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
  still hold either word only fall: `tests/sources/old.rs` counts
  them by file against `tests/old-words.txt`, as its opening note
  says, and refuses a file past its line and a sum that rises. A word
  that stays is a line of `tests/old-words-kept.txt`, a file, the
  word and why. Prose is each file's owner's to mend.
- The mesh's own folders are read and written as the mesh writes them,
  so pi sessions never notice the node.
- A lint is silenced only with `#[expect]` and its reason.
- A test waits on the change it needs, never on a fixed sleep.
- A head merges when its checks pass and is read where it landed; a
  finding is a row for its writer's next head and holds nothing.
  Asked of the lead before a push: a new name on the wire that the
  node reads or says, a refusal taken away, a new line of
  `tests/old-words-kept.txt`, and a new sentence a model or the
  person reads. A line that says a push, a merge, a run's end or a
  green names the lead never, and by address only a cell whose work
  it changes.
- No row is put off to a day the person did not pass in. A known
  wrong in a landing line says «mended now in HEAD», «waits on X»,
  a need's id or «dropped».
- A page of `protocol/` says what is so now: no date, no person, no
  incident. An older node is «a node from before this», and a head
  that changes what a page describes changes the page with it.
- A page's prose wraps at 72; a link or a code line may run past.
- A refusal is under 240 characters, names its machine first and
  ends on a way that works.
- A row in a table many heads add to goes where its subject stands,
  never at the end. A `RETRIES.md` row is a file under `retries/`,
  named as its section 1 says.
- `RETRIES.md` holds what waits on, or asks again of, a machine, a
  node or a person. A bound that only ages a figure is said with the
  figure, one bounded ask is a sentence of its page, and a test that
  runs itself again gets no row.
- A page or list that main and a head both moved keeps the head's
  gate where git joins them clean and the head's lines are unchanged.
- A new command names its heading in `HEADINGS`
  (`src/main/helped.rs`).
- The crate is built on a machine lent for builds, never in a
  session's scratch beside sessions. A run builds with
  `CARGO_INCREMENTAL=0`; a session's own builds keep the cache.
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
  Among the checks a merge does wait for, `mycelium-passes-clippy` also
  runs the command's own tests, those in `src/main.rs` and under
  `src/main/`, and those of
  `tests/sources/`, which read the source alone, and no other test,
  so a red there is clippy's
  or those tests', and its last lines say which. Another,
  `mycelium-says-its-pages`, runs `tests/written.rs`,
  `tests/mission_written.rs` and `tests/idle_written.rs`, which read
  the protocol's pages against
  what the crate makes public, from the one source that holds the
  pages, so a head of pages alone builds it and no other check that
  runs a test. Another,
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
  gate reads passes only for `--after`, which is asked on the machine
  that built the checks left for main. Where `MERGE_GATE_PASSED`
  names a folder the gate reads that in place of either and says so
  first, on a line of stderr's own, so a folder left named from an
  earlier carry shows; unset it where no pass was carried. A keeper's
  file laid in such a folder is brought unchanged, its time kept
  (`cp -p`), never into a keeper's folder by hand, and whoever rests
  a yes on it says the run's name, its machine and how it ended: the
  gate can't tell a carried file from one made by hand, as it can't
  in an account's own folder on a machine with no keeper, so those
  terms are the carrier's to keep.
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
  the tests the writers' gate ran, where the head is its commit and
  moves paths under this folder alone, none of them a `Cargo.toml`,
  a `Cargo.lock`, a `build.rs`, a toolchain file, a Nix file, a file
  of `nix/` or one under a `.cargo` folder, and adds or removes no
  line of the crate's Rust that holds `cfg(`, `cfg!(` or
  `cfg_attr(`, a line that is `#[cfg(test)]` alone aside. Only a run
  of Intel Linux's checks, which the writers' gate builds for,
  leaves them. It says which it left in a line opening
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
  `merge-net needs`, asked of a merge-net built from main, since an
  older one answers from an older list, and each VM test it names,
  run whole. Fourth, `WRITERS_GATE_OUT=FOLDER merge-net ready HEAD`,
  FOLDER the one the writers' gate left its log in, HEAD the head's
  full sha: ready refuses a head under `mycelium/` unless that folder
  holds the log of that very head, `gate-HEAD8.log`, run with no tip
  and closed by `rc=0`. Where the list at the head's merge base names
  a check, ready holds that log as well to naming the copy of the
  gate that ran and to a line opening `lib-build-rc=0`, which the
  gate writes as the library's build ends well, and refuses a pass
  without either as saying too little. The `rc.txt` beside it is the
  folder's last run's, whatever its head, and judges nothing: ready
  says it only where the head has no log. The `lib-build.out` there
  is its last run's too, and isn't read. Ready then builds its
  whole-tree checks at what the head lands as and writes the status
  `merge-net/ready` on the head. Fifth, the host's own merge of the
  pull, once that status is on the head. The landing line still says
  the machine the gate ran on, the minutes it began and ended, and
  from that log the line that opens `head` and its last `rc=N`, both
  raw.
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
  lent machine and runs on it the library's tests whole and every test
  program the head adds or changes, and the landing line says that
  tree's id, the main it was made with and the counts, raw. A head
  that touches no code of the crate has nothing to run there. It says
  as a known wrong that red-first and the rest of the gate did not
  run on that tree: the checks left for main judge it there, and a
  red is the lander's to mend or take back ahead of its other work.
  A file's id that moves is made once more with no lines around its
  change, by the same call with `--unified=0` added to `git diff`:
  git reads three lines around each change, so a line main lays
  beside a line of the head's moves the first id though none of the
  head's own lines differ. This holds for this folder's Rust, for
  the old-words list and for its prose, a page, a folder's note and
  other Markdown outside `scripts/`, `nix/`, `src/` and `tests/`.
  Where git merges the two with no conflict and that second id is
  the same at the head and over the merge, the head keeps its gate
  and its second step, and no owner's read is asked. What main laid
  beside a change in Rust or the list is judged by the terms that
  stand below for a file main moved: a line of main's ten lines or
  fewer from one of the head's asks the library's tests whole on
  the newer merge's tree, and `cargo check --all-targets` runs on
  that tree. No run reads prose for its sense: a page asks its
  programs and a note its two runs, which hold its form, and
  `ready` says plainly that no run reads what main laid beside the
  change, so the landing line names the file, for mycelium's lead
  to read. The landing line says both ids both ways. Any other file is one a build, a
  check or a test runs and no run the road asks reads once the two
  are joined, `Cargo.toml`, `checks.nix`, a script, a file under
  `nix/`, the scripts' own note, `tests/calls.md`: its moved id
  remakes the head, since two edits a line apart can break a build
  that nothing then runs. A second id that moves, a conflict, or a
  red on that tree, and the head is remade on main and gated again.
  Where main moves once more before the merge, the
  ids are remade once more, and the run is asked again only where
  main moved a file the head touches, or the old-words list and a
  file its lines count are moved one by each, below.
  Where main moves a file the head touches after that run is green,
  the run still stands, and no new one is asked, where the landing
  line says all of these raw: the run was the library's tests
  whole, green, its build's log holding `Compiling mycelium v`, on
  a merge of the head as it stands; git merges the head with the
  newer main with no conflict and each file's id over that merge is
  its id at the head, the id made with `--unified=0` where the
  first moved and the file is read so, above; in each file both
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
  here defines it still; and
  `cargo check --all-targets` from this folder ends 0 on the newer
  merge's tree.
  `MERGED_RUN_MAIN=SHA merge-net ready HEAD`, SHA the whole id of the
  main the run was made with, a commit of main's own line, reads the
  three between the first and the last and says each passed or
  failed, as its (1) to (3), and runs the last on the merge's tree in
  that tree's own shell, as its (4): one that fails withholds its yes,
  and one it can't run is said so and stays the writer's. The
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
  tree: such a note moves no test's result, and `nix/counts.sh`,
  which reads a note for its many-entries sentence, is run over that
  merge by `merge-net ready` itself. Where main moved such a note and
  another file of the head, the other file says the runs as above and
  those two go with them. Where such a note's id moves, `ready` reads
  it once more with no lines around its change (`--unified=0`), as
  it does this folder's Rust and its other prose: the same both ways
  then, the head keeps its road, and otherwise it is remade. Where
  git couldn't make the search for such Rust, `ready` reads no road
  and says what failed, and the road is the writer's to read. The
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
  Where the id of a file read so, above, moves over the merge with
  no conflict and its id made with `--unified=0` is the same both
  ways, lines around the change moved and none of the change's own.
  The gate and step two then stand: no owner reads the merge's hunk
  and none says yes again, and the run on that tree is as above for
  a file of its kind that main moved, a file of Rust, a page, a
  folder's note, the old-words list or other prose. Whether Rust's
  own lines read a line that moved beside them, or are read by it,
  is judged by that run and by the terms above, and by no read: a
  red there is a remake. Of prose no run can say it, and the
  landing line names the file. `merge-net ready` makes both ids
  both ways for each such file and says them, and the landing line
  says both ids both ways.
  Each commit of a head bears the one address main's commits do,
  author's and committer's alike. The writers' gate holds a head to
  that before its first step, and the landing line says what
  `git log --format='%ae %ce' BASE..HEAD | sort -u` answered, BASE the
  head's merge base with main. Where this binding still speaks of a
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
  `tests/sources/`,
  `tests/written.rs`, `tests/mission_written.rs` and
  `tests/idle_written.rs` alone, which
  clippy's check and the pages' check run, and on 7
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
  `tests/sources/`, and one that reads the protocol's pages against
  the crate in `tests/written.rs`, or, the first being full, in
  `tests/mission_written.rs` where it is of a mission and in
  `tests/idle_written.rs` where it is of the page of ending an idle
  cell: every merge's checks run all four.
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
  the head to main's one address, asks `scripts/red-first.sh --pins`,
  where the head's copy has the word, what its whole run would refuse
  ahead of a build, ending there on a no, asks the head's
  `scripts/rust-is-formatted.sh`, where the head moves Rust here,
  whether rustfmt would lay any of the crate's Rust out otherwise,
  ending there on a no as well, then runs `scripts/red-first.sh`,
  the library's tests, the rest of the tests and the doc tests at
  the head on a lent machine, and says each step's end in one log. It
  tests the head alone, not what main gained since it was cut, and
  takes no tip. A step of tests whose words stop for ten minutes is
  ended, its process group with it, and is red: a line that opens
  `SILENT IS RED` names each test cargo said ran long that never
  ended, and what each thread of the step waited in is kept beside
  the step's words. A process a test started in a group of its own
  is not ended and stays on the machine. Run a test it names alone, at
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
