# Scripts

Programs run beside the repository rather than built into the command:

- `merge-gate.sh`: whether a head may merge into main. It must hold main as
  it is now, and nix-offload's keeper must have kept every check a merge
  waits for as passed at that very commit: every Linux check but the
  tests in a debug build and the release builds with theirs. Those are
  left for main, a change's writer running the tests it can break
  before it merges. A tip that changes `src/share` is held to that:
  it merges only once the tests in a debug build are kept as passed
  at the head that brings the change, or at the tip. So is one that
  changes `src/node/hub.rs` or `tests/hubs.rs`, since 9 December
  2026, when a change to the first held the hub records past the bar
  the second holds them to, at main and unseen before it. So is one
  that changes `tests/realm`, where the fixture and the assert that
  failed are kept. What is said below of `src/share` is said of
  those two files and that folder with it, and the refusal names
  which a tip changes and why that one waits. The command's
  own tests, those in `src/main.rs`, and those of `tests/sources/`,
  which read the source alone, are not left for main: the
  check `mycelium-passes-clippy`, which a merge waits for, runs
  them once clippy has ended, at the tip that was built as every
  check a merge waits for is. The keeper's record is read where the
  gate runs. The checks a merge waits for, built on another room,
  count once the keeper's file for that commit is carried home
  unchanged, its time kept, into a folder of the writer's own that
  `MERGE_GATE_PASSED` names, which the gate then reads in place of
  the keeper's or the account's own, saying first on stderr that
  one was named, and names in its yes, on the
  terms AGENTS.md sets: the gate can't tell such a file from one
  made by hand, so they are the writer's to keep. And
  `merge-gate.sh --after SHA` says
  whether main there may be taken, by a lock in core.nix or by a node:
  every Linux check passed at it, by the lists the gate at SHA itself
  names where it can say them, so a check main has named since refuses
  no main from before it. `merge-gate.sh --asks` names each check
  a merge waits for, and `--asks --after` each one left for main, so a
  builder asks the gate rather than keep a list; `--asks --around`
  names, of those a merge waits for, the ones a larger repository
  holds of its own that read the crate's folder, and nothing while
  the crate is the whole repository. A merge tool runs main's
  own copy, so a branch can't loosen the gate it's judged by. It also
  runs main's `nix/counts.sh` over the head, and refuses a head whose
  lists of what
  waits hold a line or a count main's don't, each said by main's
  `nix/counts.sh --name-raised`. It refuses as well a head
  that lengthens a code file past 800 lines, or brings one, whether
  or not the file says why it is long or waits in a list: it writes
  main's tree out beside the head's, asks main's
  `nix/counts.sh --name-grown` which files those are, and says each
  with its lines on main before and at the head after, so a head
  moves out of such a file, in a `refactor` commit, at least what it
  adds to it. A file moved to another path reads as one brought,
  what moved out isn't compared with what came in, and a file short
  of the line may grow to it. The one rise it lets through
  is by a sharper reader the head brings: in a regular Rust file the head
  leaves as main has it, by the lines that reader names in its check
  `counts-name-their-lines` and main's doesn't count, each counted once.
  As the head's kept `counts-only-fall` holds its reader's count to its
  list, that holds for any reader whose names agree with its count, so
  it only checks that the lines it names beyond main's cover the rise.
  What that reader counts is bounded by the reading a change that loosens
  the rule waits for before it merges: of its `nix/counts.sh`, of
  `counts-name-their-lines` and `counts-only-fall` in its
  `nix/checks.nix`, and of whatever its
  `flake.nix` and `flake.lock` make of them. To judge a rise, the gate
  builds that check from the head's flake with the nix on the machine it
  runs on, sandboxed as that machine's settings sandbox a build, within
  `MERGE_GATE_BUILD_SECONDS`, 1800 seconds unless set, and needs
  coreutils' `timeout` to bound it. `merge-gate.sh --remade PASSED SHA`
  asks of a tip made again on a main that moved under a passed one: it
  merges on the pass kept at `PASSED`, with no second run, where both
  tips are lines of merges each holding the tree git itself makes,
  laying the same heads in the same order, `PASSED` onto a main of
  main's own line, and `PASSED` was made, and its pass kept, no more
  than thirty minutes ago, as the tip and the keeper's record are
  dated: fifteen until the change after 10 December 2026's third,
  which the
  landing's own type-check of the tip made again, up to five minutes
  where no build is kept, ran two heads past as main moved under it.
  Nothing built the join of those heads with what main gained,
  so it names every check to build at main, and `--after` refuses
  that main until each passed there. Asked so, the gate ends 3 where
  all it refuses is that the pass carries, which checks built at `SHA`
  answer, and 1 where no build would change its answer: the counts
  are read before the pass, so a count raised under main's own reader
  ends 1 however old the pass, and one raised under a reader the head
  brings ends 3, as only checks built at it say what that reader
  sees. A tip made again whose head owes the tests a change under
  `src/share` waits for ends 1 too, told to build them at the head and
  land the passed tip again, which lands where its pass still
  carries by then. The gate judges nothing in a checkout that holds
  only part of the history. A head that only takes back one merge of
  main's own line owes none where it leaves `src/share` as main held
  it before and as `green` holds it, or as main came to hold it on
  its own line since the remote's branch `green`, the tests kept as
  passed on exactly that folder, at a commit of main's that holds it
  so or at a head one laid that holds the same, and hasn't gone back
  from since. Tests kept at a tip answer
  for the merges under it that hold the folder as it does. A check
  counts as passed only as built from
  the flake at the commit's root. However it is asked, an end the gate
  didn't choose is no
  answer: a command that failed under it, or a copy of it cut short,
  ends 4 where it would have ended 0, 1 or 3, and says it judged
  nothing. So does a git that can't say whether one commit holds
  another, one that fails as a tip's line of merges is read, and one
  that can write out neither the head's tree nor
  main's: a tree is the head's to mend only where git wrote main's
  beside it. An empty copy still ends well, so the yes is the line
  the gate says of the commit, and `merge-train.sh land` moves main
  only on that line. `merge-gate.sh --owes SHA` asks of a tip nothing
  is built at yet only whether a head it lays owes the tests a change
  under `src/share` waits for: it ends 1 where one does, naming the
  head and the command that builds them there, and 0 where none
  does. With them it names each code file past 800 lines the tip
  lengthens or brings, in the words it says as the tip lands, and
  ends 5 where that alone refuses the tip, since 1 says tests are
  owed. It reads no other count and no check, so that 0 is no yes,
  and it reads the tip against the main it was made on where main
  has moved since, by the rule main has now.
- `merge-train.sh`: how a writer merges its own change, the head named
  by its full sha. `make` lays it onto main as a merge commit and pushes
  the tip as `train/<sha>`; `land` moves main to that tip once main's own
  gate lets it. Before it pushes, `make` asks main's gate whether a
  head owes the tests a change under `src/share` waits for, as
  `--owes` says, and makes no train where one does, saying the
  command that builds them at the head: until 9 December 2026 they
  were first said as the tip landed, once its checks had been built,
  and no build at a tip answers them. Nor is a train made of a tip
  that lengthens a code file past 800 lines or brings one, which
  `--owes` names too: until the change after 12 December 2026 that
  was first said as the tip landed. Where the gate can't be read,
  or ends without saying, no train is made either. Where main moved
  under the tip first, `land` lays its
  heads again onto main as it is and asks the gate whether the pass
  kept at the tip carries, as `--remade` says: it lands with no second
  run of the checks, or says which tip to build them at where a head
  no longer merges cleanly or the pass grew old. That pass was kept
  before main gained what the tip made again holds, so before main
  moves `land` type-checks that tip itself and lints it, laid as a
  folder in `merge-train-check` in the checkout's git folder with
  the build kept beside it: `nix develop path:TREE -c cargo-clippy
  clippy --color never --locked --all-targets -- -D warnings`,
  clippy asked by its program's own name, since an alias named
  `clippy` in a cargo config of the tip's or the checkout's would
  answer `cargo clippy` in its place, and one that ended well
  would land a tip that doesn't compile. The lander's `RUSTFLAGS`,
  `CARGO_ENCODED_RUSTFLAGS` and `CARGO_BUILD_RUSTFLAGS` are taken
  out of what cargo is given, since flags there can quiet every
  lint, and so is the lander's `CARGO`, which clippy asked by its
  own name would run in cargo's place. `RUSTC_WRAPPER` is given
  empty, which names no wrapper for the compiler whatever the
  lander or a cargo config says, the tip's own among them: one
  that ended well would land a tip that doesn't compile. A
  compiler, an alias for another command or compiler flags that
  a cargo config names are still trusted, as they were when
  cargo was asked to type-check, and a tip whose own tree holds
  such a config can quiet a lint so. With a build kept it
  took 62 to 253 seconds in
  the measures of 11 December 2026: 230 to 236 where the
  type-check it replaced took 206 to 221 over the same copy, 62
  to 67 in the askings after those of a tree that passed, and
  231 to 253 in those of a tree a lint refused; what
  parts the long ones from the short was not found. With no build kept it
  wasn't measured: the type-check took three and a half to five
  minutes so. A tip that doesn't
  type-check doesn't land, and `land` says cargo's first error and
  its place. A tip that a lint or a warning refuses doesn't land
  either: `land` names the lint and its place, as `the lint
  clippy::too-many-lines, at src/node/mod.rs:24035:5`, and says
  that nothing was pushed to main. Until the change after 11
  December 2026's that asked clippy there, cargo was asked to
  type-check alone: one landing lengthened a function another had
  brought to its line bar, each passed clippy at its own tip, and
  main was red at clippy for five merges and 43 minutes. The counts
  are not read a second time there: the gate asked `--remade`
  reads main's counts over the tip made again before cargo is
  asked, in `merge-gate.sh`. Known wrong: the dev shell's clippy
  runs in a shell and the check's in a build of nix's, and where
  the two part, a warning refused here that the check passes reds
  a landing the gate passed. A writer
  so refused lands nothing and says `land`'s line raw to the
  keeper of the gate's files and to whoever runs the checks at
  main, and doesn't quiet the lint to land. Where cargo can't
  be asked, as with no nix, nothing lands either and `land` names
  the tip made again to build the checks at. Until the change after
  10 December 2026's second such a tip landed with nothing built at
  it, and
  the checks at main were the first to say it didn't build. Cargo's
  words are asked in no colour, since its no is read off them, and
  `land` says that it asks before cargo, which says nothing until it
  ends. While cargo checks, `land` reads the remote's main every
  five seconds, by one reader, and where that main is a commit the
  tip doesn't hold it stops cargo at once, with all cargo started,
  and lays the heads once more. Main is read by its own name alone,
  so a branch whose name ends as main's does is not taken for it,
  and a main the tip already holds, as a lagging copy of the remote
  answers, is not taken for moved: until the change after 10
  December 2026's seventh each was, and stopped a check with main
  at rest. A landing asked to end ends cargo and its reader with
  it; one ended outright leaves cargo to run to its own end and its
  reader to look once more, and what that reader says no other
  landing acts on. Until the change after 10 December
  2026's sixth the check ran to its end and its push was lost, a
  minute to three a round: with a merge every three or four minutes
  one landing lost four rounds in ten minutes and ended with nothing
  landed. A read that fails, or never answers, stops nothing: cargo
  runs to its end and the push says whether main moved. The tip is
  laid afresh each time, and a file that is byte for byte what the
  tree laid last held keeps the date it had there, so cargo checks
  again what main gained and what it had not ended when stopped,
  and no more; before that change every file was dated as laid.
  One landing at a time lays and checks there: `held` in that
  folder links to the process holding it, named by its number and,
  after a `.`, by when it began, since a number is given again once
  its process is gone. A second landing waits for one that lives,
  saying so, and takes over from one that is gone; one that waited
  reads main again before it asks cargo, and lays its heads once
  more where main moved meanwhile. A wait of thirty minutes, as long
  as a pass carries, ends the landing with nothing landed, naming
  the process that holds the folder, and so do thirty minutes of a
  folder that can't be taken over from a holder that is gone;
  `MERGE_TRAIN_WAITS`, a number of seconds below that, shortens
  both and never lengthens them. The gate is asked before the wait,
  so a landing that waited can push on a pass older than one
  carries, by as long as it waited and cargo then took.
  A holder whose beginning can't be read from here, as from a fence
  with no `/proc`, is asked after by its number alone, so a number
  given again to a process of this user is waited for there.
  A landing lets go of its own hold alone.
  A checkout's first landing is spared the longest of that by a
  build kept there beforehand, as its gate runs: by hand, landing
  nothing, with `d` that `merge-train-check` folder, `mkdir -p
  "$d"`, `ln -s $$ "$d/held"`, which fails while a landing or
  another hand holds the folder, and only where it didn't, `rm -rf
  "$d/tree"`, `mkdir -p "$d/tree" "$d/target"`, `git archive
  origin/main | tar -xm -C "$d/tree"`, then in `$d/tree`,
  `CARGO_TARGET_DIR="$d/target" env -u RUSTFLAGS -u
  CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u CARGO
  RUSTC_WRAPPER= nix
  develop "path:$d/tree" -c cargo-clippy clippy --color never
  --locked --all-targets -- -D warnings < /dev/null`, as the land
  asks it, and last
  `rm "$d/held"`. A hand that leaves its `held` has every landing of
  the checkout wait for as long as its shell lives.
  Where
  the gate refuses
  the tip made again for more than its pass, as one raising a list
  that only shrinks, it says no build would change that. A gate that
  ends neither well nor as a refusal of its own, 1 or 3, judged
  nothing, since git failed under it or it was stopped: `land` says
  so, and to land the tip again. A tip made again also lays, after
  its own heads, those of each other landing that has said on origin
  it has begun: a landing main moved under says so as origin's branch
  `landing/TIP`, at its passed tip, once the gate has said yes to its
  own kept pass, and takes it down as it ends, as one stopped by INT
  or TERM does. One killed outright leaves it. `merge-train.sh stop
  TIP`, run as main's copy from any checkout, takes the word down
  and reads it back gone, and ends 0 only then: a landing reads its
  own word just before its push and pushes nothing where it is gone
  or can't be read, so the stop reaches one still running, on any
  machine, and no train made after carries its heads. It ends 2,
  with nothing stopped, where no word stands: a landing that has
  said none yet is stopped by ending its command alone. A landing
  whose tip still holds main says nothing and is carried by none.
  Each making reads those branches, oldest tip first, and leaves
  out, saying why, a tip dated ahead or more than twenty-five
  minutes back, one some of whose heads main holds, one made on a
  main that main's line no longer holds (main was set back since,
  and what was taken out would ride with it), one the gate's
  `--owes` doesn't answer for here, and one that clashes with a
  head before it. A tip whose every head main holds is passed over
  unsaid; a word dated over an hour back by the clock, or thirty
  minutes ahead, is taken down, and said with what it read; a branch
  under `landing/` not named by the commit it stands at carries
  nothing: at a train's tip that old it is taken down and said,
  and otherwise it is said, with how to take it down where its
  name holds no more than letters, digits and `.`, `_`, `/`, `-`.
  A line a landing prints of a branch you didn't push is never
  pasted and run. A train is dated after its main, so no merge of
  a train is dated as the main under it: a main dated in the
  maker's second, or under five ahead, is waited past, a tenth
  of a second a turn, or a whole one where `sleep` takes no
  fraction; one further ahead, or one the clock hasn't passed in
  a hundred turns, dates the train a second past it. The gate is
  asked with each such tip named
  (`--remade PASSED SHA RIDING...`), one type-check answers for the
  join, and the last line says by count and by head what rode on a
  pass said on origin and not kept here: whoever pushed the tip
  builds its checks once and tells each rider's writer how they
  end. Of the mains one landing lays, only the tip it pushed has
  its checks built, so only that one is named for a machine. Each
  word a tip carries on is read once more just before the push. A
  tip that carries and gets no yes, doesn't type-check, can't be
  type-checked, or finds a word gone at that last read is laid once
  more with none carried. A landing whose heads
  another carried ends well, naming the merge that laid each. Until
  the change after 11 December 2026's sixth each landing laid its
  own heads alone, every main that landed stopped every other
  landing's type-check, and two landings were made again six times
  in a quarter hour each. `MERGE_TRAIN_RIDES_ALONE=1` turns both the
  saying and the carrying off. Where main
  moves once more while that tip is judged, type-checked or pushed,
  or under a tip that held main as `land` read it, it lays the heads
  again, for as long as a pass carries: thirty minutes from the
  landing's start, which `MERGE_TRAIN_LASTS`, a number of seconds
  below that, shortens and never lengthens. Only a push main
  refused is counted against a landing, each having cost a whole
  check: the fourth ends it with nothing landed, told to land again.
  Until the change after 10 December 2026's sixth every round was
  counted, though it never reached a push. Landed again, it says
  main holds them. This does not land a checkout whose type-check
  outlasts every gap between two merges: no push of its is reached,
  and after thirty minutes `land` says nothing landed. Its writer
  says so to who keeps the merge rules, raw. A push
  that fails with main unreadable after it leaves the landing unknown,
  and `land` says so: land the tip again once the remote answers. The
  push is held to the main the tip was made on, which the checkout
  that made it keeps in `merge-trains-on` in its git folder: a main
  set back since to a commit the tip holds refuses it, and `land`
  says main was set back and that nothing landed, where until the
  change after 10 December 2026's seventh the tip put back what had
  been taken out of main. A main set back and then moved on is
  refused the same and no head is laid onto it again, where until
  the change after that day's eighth the riders of each main taken
  out were laid with the tip's own, and landed. The making reads
  main again before it lays a head, and asks the same of the main it
  read, where until the change after 11 December 2026's fourth a
  main set back and moved on between the landing's read and the
  making's had the tip's own heads laid onto it and a train of them
  pushed to be built, with no word that main had been set back.
  The main a tip was made on is read from the tip itself: every
  merge of a train carries the tip's one time and the making's own
  words, so the first commit down its first parents that is no such
  merge lies under them all.
  The record picks among the merges above it where it names one;
  where it names none of them, or says nothing, that commit is
  taken. Until the change after 11 December 2026's fifth the record
  alone said it: a tip with no record was held to main as the
  landing read it, so a main set back before that read was not
  seen, and a line another hand wrote, naming a commit main held
  longer ago, made a main set back read as sound. Where main's own
  tip is a train's merge of the tip's very second, a main set back
  no further than the commit under them all is still not seen
  unless the record names the main the tip was made on. A hand
  merge of main into a branch is no train's merge, and is read by
  the record alone. A
  record whose word for the tip is a tag's id, a name, or anything
  else that is not a commit's own id ends the landing before
  anything is laid or pushed: make the train again, which records
  its main. On a main that has not moved that is the same tip, and
  it lands on its pass; on one that has, it is another tip, and its
  checks are built there. Run
  main's copy, as the gate is run. No train waits to fill and nobody's
  go is asked; heads ready in the same minute may be named together
  and ride one tip, on one run of the checks.
- `red-first.sh`: whether each test a change adds fails on main's code
  alone, run as `red-first.sh BASE HEAD` in the dev shell. It reverts
  every commit in the range but the `test` ones in a clone of its own,
  runs the added tests there, and fails naming any that pass. It fails
  too, saying why, where it can't judge: a merge in the range, a commit
  that won't revert cleanly, a tree that won't compile, or a test the run
  never names. It reads only tests added whole, not tests changed;
  a test whose function's line alone is new, under a test attribute
  that stands, is one added whole, as git lays a new test over one
  cut beside it, unless the file's patch cuts a test of its name,
  a function under a test attribute that stands or is cut with it.
  A comment between an attribute and its function parts neither,
  whatever its lines hold, and what a comment holds is neither an
  attribute nor a function.
  The patch is read a second way as well, plainly, each line whole,
  as it was read before comments were: a name that reading alone
  has is said, `FILE: NAME is named by the plain reading alone`,
  and is not judged, being a test written inside a comment, or
  one the reader of comments lost, which its writer judges by
  hand. A file that reader can't have kept its place in, one whose
  lines end inside a comment or a string or whose first line opens
  `#!` into a comment, is said too, once a run, and the tests the
  plain reading names there are judged with the rest. A reading
  that fails names nothing, and the run ends there.
  So a test given a new name is a test added, and where it
  passes on main's code it goes in a commit that says it pins.
  A head that only takes main back owes it nothing and ends 0: each
  of its commits git's own `git revert -m 1` of one merge on main's
  line, named by its full sha, that merge no taking back itself, and
  nothing else in the head. A change laid down again is judged.
  Main's line is the first parents of `refs/remotes/origin/main`,
  which the writers' gate fetches, or of what `RED_FIRST_MAIN`
  names, and never BASE's own, which for a head cut inside
  another's branch are that branch's; the merge stands under BASE.
  Where the one asked names no commit, or the repository is cut
  short of its history, the head is judged as any is, and a head
  with a commit that says it reverts is told what it fell short by
  first. The line that passes a head names the main that was read,
  the name asked and the commit it gave, and so does that word
  where a main was read.
  Tests added by a `test` commit whose subject says it pins
  (`test(scope): pin that ...`) and which touches tests alone are
  pins: each is run on main's code with the rest and must pass there,
  named and counted apart, and one that fails there fails the check,
  a change of tests alone apart, as said below. A
  pin a later commit rewrote, or one whose name another commit adds
  too, is judged as any test is, and so is every pin where any `test`
  commit in the range touches a Rust file other than as a test's
  alone, or a file of another kind a build could read, since no
  `test` commit is reverted: the line that says so names the file and
  the way out. So is every pin where the code the pins run on, read
  whole against BASE, differs other than as a test's alone though no
  `test` commit is named so, as where a reverted commit moved a file
  one of them changed, and where a `test` commit touches a file whose
  name holds a quote, a backslash or a control character, which git
  quotes whatever it is told, wherever it lies. Patches are read as
  git's own, whatever a writer's settings, the shell or an attribute
  would do to them, a file paired with one it was renamed from and
  never with one it copies, and a git that can't list or show what
  the change or a commit touched, or say whether a commit holds a
  file, ends the run 2. Every name git lists as one repository's
  own that a shell holds is set aside: where the repository, its
  index, its folder or its objects lie, its grafts, shallow file
  and replaced objects, and settings handed on as to a hook's
  child. So the check reads the repository it is run in and works
  in a clone of its own, and a shell that named another is told
  which was read before anything is, as one that handed settings
  is told they were set aside. The clone takes no template and
  names no folder of hooks and no program to watch its files, so
  no hook of the shell's or of a writer's own settings runs in
  it, and no object is read in the stead of one the repository
  has replaced. A cargo config, a `Cargo.toml` or a toolchain file
  in a folder above the clone and not above the repository may be
  another's, so the run ends 2 naming it; a config in cargo's own
  home is the writer's, in the folder that home is named in and
  no other. They are looked for as the clone is made and again as
  cargo is about to run. Not covered: one laid between that look
  and cargo's
  read; a build cargo hands to another machine; a merge driver or
  a `merge`
  attribute, which decides what a revert leaves; a link under
  `src` to a file under `tests`; a shell
  whose one way to have git trust the folder was a setting it
  handed, which git then refuses in its own words; and what else
  a writer's own settings have git run in the clone, as a filter.
  A Rust file built for tests alone, as a stand-in
  declared straight under `#[cfg(test)]`, is a test's whole, and what
  a commit touches is read in the tree the pins run in. A file of
  another kind stands where it is cargo's own, where Rust there names
  it for the compiler to read, or where it lies under `src` or
  `benches` and is no folder's `README.md`. A commit that says it
  pins and adds no test the script can name is said, and nothing of
  it is counted. A pin that fails is told what the run said of it.
  The last line of a run that ends 0 says how many were red first and
  how many pins passed before, and then how many names the plain
  reading alone had, 0 on almost every head; a head that only takes
  main back reads no names and says no count. That line, and the
  one a run that builds nothing ends on, then says how many tests
  that stood the head changed, a test both BASE and HEAD hold under
  one name in one file whose lines differ. A case that only
  changed file is no test added: a name one file of the change
  loses and another gains in the same words, read from the first
  attribute that stands straight over its test attribute to its
  end, an attribute a `/* */` comment stands before on its line
  among them and each as far as its own brackets run, a string's
  or a comment's bracket ending none, with every blank out, and a
  comma before
  what closes a bracket out too, since rustfmt lays lines again
  where the margin moves; what stands between two double quotes
  on a line is kept as written, and a line that holds `//` keeps
  its end, since what follows a comment on its line is the
  comment's. It is said on a line of its own,
  asked of no run and counted last on those lines, `Cases that
  only changed file: N.`, where there is one. A name that arrives in
  other words, or more often than it left, or that the head adds
  oftener than it arrives in its own words, is a test added and is
  judged as one; a pin whose name left another file in other words
  is refused, since nothing shows what it asked before. A test
  that left its file and arrives in none under its name, as one
  cut whole or one that lost its attribute as it moved, is said
  and counted there too, `Tests that left: N.`, and nothing is
  refused for it. Not read: what stands over a case where it
  arrives, as a module the build leaves out or a file no `mod`
  names, which `writers-gate.sh` looks for where the tests ran;
  a line that is no test's, as a helper beside the cases; and a
  file whose tests are read less surely, which moves none, as one
  that holds a byte a test's words are told with here, octal 034,
  035 or 036. A run that ends 1 or 2
  says no count of them in its last line, nor does a head that only
  takes main back or an ask of what is read. Each is said on a line
  of its own above: one a `test` commit changed as failing, passing
  or having no one result on main's code, asked of the run made for
  the tests added, or as not run where nothing is built; one only a
  commit of another kind changed as not run in its new words. A
  head that adds no test is built for those a `test` commit changed
  and for them alone, where it holds a commit of another kind and
  no merge: whether one of them passes, fails or has no result
  there doesn't change how it ends, and its last line says they
  ran on main's code where a result of one was read, that none
  said one result where a name of them ran and its results
  disagreed, and that none ran where none did. It ends 2 wherever
  a head that adds a test would before any is judged, as for a
  commit that can't be laid back, main's code that doesn't compile
  with the test as changed, or a run in which no test program said
  a result; but for a run in which cargo ran its tests and named
  none of those asked, which ends 0 with each said as having no
  one result, where a head that adds a test ends 2. No
  result of one changes how a run ends, but they ride the one run:
  one that kills its test program takes the results of the tests
  added in it with it, and the run then ends 2, and one that never
  ends holds the run. Not said: a test changed only through a
  helper it calls; one cut whole; one an attribute laid over the
  module it stands in switches off; one whose name a test the head adds
  has; and one a `test` commit changed that a later commit laid
  back as BASE held it. One a `test` commit changed and
  a later commit of another kind changed again is said as the
  `test` commit left it. A test whose closing line is not a bare
  `}` as far in as its function ends where the next begins, at
  the next test attribute however far in or at its file's end,
  and every line under it in its file is kept with it, those of
  the tests below it too, so it is said as changed for a change
  anywhere below it; one under an attribute whose brackets are
  open still at the next test attribute, or at its file's end, is
  named by the first function's line met since they last closed
  and read to there.
  The file is then said on a line of its own, and there a test
  only one side holds is said as changed, as is one whose name a
  side holds more than once, and one a `test` commit changed
  though a later commit laid it back: none can be told there
  from one misread, so a test cut whole or given
  another name in such a file is asked of the run by the name it
  stood by, and cargo says nothing of it. A string in a test's
  body that holds a test attribute's line cuts that test short so,
  and with a function's line under it reads as a test, whose name
  is asked as one. Until the change after the one of 11 December
  2026 that ended a run in which cargo ran no test, the first ran
  on to the next closing line as far in, through each test
  between, none of which was then said or run, and the second was
  never named. A test stands under its attribute whatever Rust
  lets stand between the two: more attributes, a `/* */` comment
  on a line or over many, and the words a function opens with
  (`pub`, `pub(crate)`, `async`, `const`, `unsafe`, `extern`) on
  lines of their own. Any other line there ends the reading, and
  the function under it is no test. Until the change after the
  one of 11 December 2026 that cased a name one side holds twice,
  a comment's line or such a word's ended it too: a `test` commit
  that asked less of a test under one was said to change none,
  and the test never ran on main's code. A change of tests alone
  is built no second time: where no commit of the range is
  other than a `test` commit, every test added is a pin, and the
  range touches no file of any kind other than as a test's alone,
  main's code is HEAD's own tree, which the suite at HEAD builds
  and runs, so no cargo is run and the last line says nothing was
  judged and why. A change that touches any line a node runs is
  never one of these, and one that
  adds a Rust file, an `#[ignore` or a `#[cfg` other than
  `#[cfg(test)]`, or lays a pin, whole or over a cut test's line,
  straight under such an attribute that stood, is built as before,
  the check saying why. Not said
  of a change passed so: that a pin fails, which the suite at HEAD
  alone says, so its writer owes that run, rc 0, before the change
  merges and names its rc and the minute it ended in the landing
  line beside the `Nothing judged` line; that a pin never ran, in a
  file the build already left out or under an attribute that stood
  before over the module or the file it is laid in; and that tests
  of its name elsewhere disagree.
  A writer may run it beside the suite rather than after it where a
  third build slot is free, asking the cores through the door
  (`pick-room --cores N`): its own gate's order, and no rule.
  Where `CARGO_TARGET_DIR` is set it lays main's code and builds it in
  a place kept under that folder, `red-first-kept/1` to `4`, whatever
  tree asks: the compiler keeps its work by the path a tree is built
  at, so a path that stays is built on what the last run left. It
  builds main's code its own way, with no debug lines, the units of
  machine code unmerged, and the compiler checking the crate's own
  targets on as many threads as the build has jobs, sixteen at most
  (`RED_FIRST_THREADS` says another count, and 1 none): measured on
  8 December 2026, the library's tests built cold, one main on and
  five mains on took 511 s, 232 s and 383 s as the crate builds, and
  198 s, 82 s and 122 s so. A compiler that breaks on its threads is
  run once more on one, and the run says so.
  One run holds a place at a time, by `flock`; with
  all four held, or no `flock`, it builds in a folder of the asking
  tree's own, as every run did before. Either way a build folder
  trees share never holds main's code as a tree's build, and a run
  in which cargo doesn't say it compiled the tree laid there isn't
  judged. With no `CARGO_TARGET_DIR` the build goes with the run, so
  name one. It builds only the targets the `test` commits touch,
  whether a test is added there or an old one changed: the library's
  tests for Rust under `src`, `tests/NAME.rs` for that file, and
  every target for Rust anywhere else, for a file under `src` or
  `tests` that is no Rust (a folder's `README.md` no Rust names for
  the compiler aside, which asks for none where every such name
  could be read), for a name git quotes,
  for a program the commits remove, for `Cargo.toml`, or for a test
  those targets never name. So a `test`
  commit that changes the library's own code, breaking a program it
  doesn't touch, is no longer said not to compile; the suite at
  HEAD builds every target. Main's code is so judged by a
  compiler run as no shipped build is, on threads; what lands is
  built by the suite at HEAD, with the compiler as it comes. A kept
  place holds several gigabytes. A run takes the lowest place no
  other holds, so a seat that runs one gate at a time under one
  build folder fills place 1: keep that one. Place 2 and those
  after it fill only where a run began under that folder while
  another, or a program it left running, still held a lower place;
  once those have ended they are spent. So is every place under a
  build folder no gate of yours builds in any more, as the one a
  clone had to itself once its head has landed. Empty a spent
  place, leaving its `lock`, as
  `flock -n red-first-kept/2/lock rm -rf red-first-kept/2/built`
  under the build folder, which fails while a run holds it. A
  `red-first-SUM` folder there is the build of a run that found no
  place to hold; remove it when no run of that tree is going. A test
  added by a commit that is no `test`
  commit goes with that commit, so where every test did, nothing is
  built. Where it can't judge for a tree that doesn't compile or a
  run that names no test, its last line says what to do next.
  Asked as `red-first.sh --reads COMMIT` it runs no test: it says each
  line of that commit's Rust that names a file for the compiler with
  no string on that line or the two under it, and fails where there is
  one. Such a line on main sets every pin of every change aside, and a
  change that adds no pin never reaches the reader, so
  `merge-gate-fits-the-tree` asks it of the whole tree, under each
  awk.
- `writers-gate.sh`: a writer's own run of a head before it lands, on
  a room lent for builds, as `writers-gate.sh HEAD [TIP]`, each a
  whole sha. Before any step the head's commits must bear one
  address, author's and committer's alike, and that one the address
  most of main's last 200 commits that are not merges bear: a head
  that doesn't, or a main the run can't tell an address by, ends the
  run in a line that opens `ADDRESS IS RED`, says no address and
  names the call that does. The quick lints come first, one after
  another, and a red one ends the run. Then, beside one another: clippy, `red-first.sh`,
  a type-check for a Mac, the library's tests and the rest of the
  tests; the checks a merge waits for, as main's gate names them, at
  the tip, or with no tip those the head's own gate names, but
  clippy and the Mac's type-check, at the head; and the tests in a
  debug build at the head where the merge gate owes them. Its log
  says each step's rc, seconds and end, and its last step counts the
  test programs that said a result against those cargo lists. It
  says too when the head's last commit was made and, as `head-age`
  beside the run's seconds, how long before the run began. With a
  tip the tests and that count are run in the tip's tree, the head
  as it lands on main, laid in a checkout of its own kept under
  `CARGO_TARGET_DIR`, so a test main gained since the head was cut
  is run against it. That checkout is named for the run's own, and
  one run with a tip at a time holds the run's own checkout, by
  `writers-gate.held` in its git folder: a second with a tip in the
  same checkout, wherever it keeps its targets, lays nothing, runs
  no step and ends `no-tip`; a run with no tip takes no hold. Its tests
  are built in folders of that checkout's own, so no other tree's
  build is run as the tip's; `tip-*` and `tip-*.built` under `gate`
  may be removed while no run is going, and the next makes them
  anew. The tip must hold the head: one that doesn't, or that can't
  be had or laid, ends the run with no test run, and one that ended
  `no-tip` ran no test, so its writer lays it again. The log says
  how far the tip holds main and what main as fetched gained since.
  With
  no tip the tests are the head's own, the log says what that leaves
  unrun, and such a run lands nothing. Where
  the tip's checks hold the Mac's type-check the run's own isn't run;
  where the room can't fetch the Mac's library the step says `MAC
  NOT RUN` and is no red. It unsets `RED_FIRST_MAIN`, saying so in
  its log where it was set, so red-first reads main as the run
  fetched it, and ends `no-main` where main can't be fetched: a run
  that ended so judged no head, so its writer lays it again, and it
  is no second run of a program that was red at a bar of time. The
  log says the address main was fetched from as git reads it,
  without whoever stands before its host where it opens with a
  scheme or is in ssh's short form. It says in its place that an
  address isn't said, and why, where the host can be read two ways:
  an @ stands in what git hands a helper, an @ stands past the
  host's end of an address curl reads, a percent sign stands
  anywhere in one ssh reads under a scheme, a bracket stands
  before an @ in its host, opens there and closes past the first
  slash, or follows an @ past the host's end,
  an @ or a percent sign stands there under a scheme the gate
  doesn't know, or the short form has no @ before its first colon
  and one past it. The short form's host runs on to the close of
  a bracket that opens it. A helper's address with no @ is
  said as handed. Git's own words of a fetch reach the log once the
  fetch has ended, with what was left out of the address left out
  of them too, and an address not said whole. The log says that
  `WRITERS_GATE_FROM` named the address where it did, what
  `RED_FIRST_CARGO` names
  where it names a program, red-first's word of why a head
  wasn't read as one that only takes main back, and each line of
  red-first's that says a name the plain reading alone has or a
  file its reader lost its place in. Each case red-first says only
  changed file is looked for where the tests ran: a line of cargo's
  that says a test of that name passed. One with no
  such line is a red, `MOVED IS RED`, the first forty named, so a
  case moved under a module the build leaves out, or into a file
  no `mod` names, doesn't land as moved. One cargo ignored there
  is a red too, named apart: red-first's readings can miss an
  `#[ignore]` laid over a case as it moves, so a case that ran
  nowhere is taken as one that stopped running. A test of the
  same name in another module stands in for it. A case built for
  another system alone, and one ignored as it stands, can't be
  moved by a head this run passes: the tree held no ignored test
  on 11 December 2026. Known wrong: a case that didn't run on
  BASE, under a module the build left out there or inside a
  comment, and arrives running reads as moved and passes here;
  until every test of the tip's tree is counted, a writer says
  the count of tests listed at main and at the tip.
  It lays the head
  in the checkout it stands in, so it refuses one standing on a
  branch at another commit. Run main's copy, as the gate is run;
  its opening comment says the rest, and `writers-gate.md` where the
  tests run and what the Mac's type-check reads.
- `writers-gate-test.sh`: its cases, with stand-ins for nix,
  nix-offload, cargo, rumdl and rustc that keep what they were asked,
  which `merge-gate-holds` runs
- `writers-gate-stand-ins.sh`: those stand-ins, sourced by each suite
  of the writers' gate's cases once the kit has named its folder,
  with what empties a case's orders and a repository whose main holds
  the twenty commits the run tells main's address by
- `writers-gate-address-test.sh`: its cases of the address a head's
  commits bear, each refusal read whole, in repositories and with a
  stand-in git of their own, run beside them
- `writers-gate.md`: where the writers' gate runs its tests and what
  the Mac's type-check reads, moved out of the gate's opening comment
- `red-first-test.sh`: its cases, with a stand-in cargo and flock, which
  `merge-gate-holds` runs, and runs again under the one true awk
- `red-first-names-test.sh`: its cases of a test whose function's line
  alone is new, in a repository and with a stand-in cargo of their
  own, run beside them under both awks
- `merge-gate-test.sh`: the gate's cases, each in a repository made for
  it, which `nix/checks.nix` runs as `merge-gate-holds`
- `merge-train-test.sh`: the train's cases, in a repository of its own,
  with a stand-in for the dev shell's cargo, run beside them
- `merge-train-lints-test.sh`: the train's cases of a tip made again
  that a lint or a warning refuses, in a repository and with a
  stand-in cargo of their own, run beside them
- `merge-train-stop.sh`: what `merge-train.sh stop TIP` runs, as
  main's copy: it takes down origin's branch `landing/TIP`, the word
  a landing says once it has begun, and reads it back gone, so that
  landing pushes nothing and no train carries its heads. Its opening
  comment tells the word's whole life, and what a stop doesn't reach
- `merge-train-stop-test.sh`: the train's cases of a landing stopped
  by its word, in a repository and with a stand-in cargo of their
  own, run beside them
- `merge-train-address-test.sh`: the train's cases of the address a
  merge bears, its head's own commits' or none, in a repository and
  with a stand-in cargo of their own, run beside them
- `merge-train-held.md`: what a landing's push is held to, and how the
  main a tip was made on is read from the tip, as the train's opening
  comment told it until 12 December 2026
- `merge-gate-rise-test.sh`: the gate's cases for a rise in what waits,
  with a dull stand-in for main's reader and for nix, run beside them
- `merge-gate-ends-test.sh`: the gate's cases for how it ends, since
  whatever asked reads the end as its answer, run beside them
- `merge-gate-lists-test.sh`: the gate's cases for the lists a landing
  is judged by, its own gate's where that gate can say them, run
  beside them
- `merge-gate-grows-test.sh`: the gate's cases for the files it lets
  no head lengthen, a code file past 800 lines, and the train's for
  the tip it makes of no such head, run beside them
- `merge-gate-suites-test.sh`: the gate's cases for the tests a change
  under `src/share`, or to either file named with it, waits for
  before it merges, run beside them
- `merge-gate-back-test.sh`: the gate's cases for a head that takes
  back one merge of main's, run beside them
- `gate-test-kit.sh`: what the suites share, sourced by each: their folder,
  git's settings, the checks kept as passed, `expect` and `owed`; it sets
  aside what a shell holds of a repository, as `red-first-test.sh`
  does, so neither commits in a repository a hook named
- `crate-under-kit.sh`: what each suite here needs to ask its cases
  of a crate that lies under a folder of a larger repository, where
  `GATE_TEST_UNDER` names the folder: a copy of the script it tries
  with that folder as its word and every other word of a repository's
  own as the cases take it, and the way into a repository it makes

The gate, the train, the red-first check and the writers' gate each
hold, as a word of their own near their top, the folder the crate
lies in, said from the repository's top: `crate=`, nothing while the
crate is the whole repository. Each works from that folder, so a
path it says or is given is the crate's own, and a file outside the
folder is none of the crate's: the gate counts and writes out the
folder alone, and the red-first check reads a file outside it as
code where cargo reads it from above, it is Rust, or the crate's
Rust names it for the compiler by a way up; a `test` commit that
touches any other is passed over for it, and a pin's own commit
is not. A word is set in the file, never by a shell: a landing
runs main's copy, so the word a landing is judged by is main's,
and the kit refuses to try a script that sets one any other way.

Beside it the gate holds `ahead=`, the word a larger repository's
flake lays ahead of each of the crate's checks, `flake=`, the flake
a writer is told to build from, and `around=()`, that repository's
own checks that read the crate's folder, which a merge waits for
with the crate's. The writers' gate holds `flake=` too, for what
it builds at a head, and it and the train hold `shell=`, the name
of the crate's dev shell in that flake. `nix/checks.nix`
runs every suite twice, at the top and under a folder, whatever
the words here say.

The suites are built as `merge-gate-holds` from this folder and
`nix/counts.sh` alone, the paths `gateReads` names there, so a
head that changes neither asks for the build the head before it
did and nix keeps its pass: the suites are the longest thing a
merge waits for. A suite that comes to read a file outside those
fails in that build until its path is named there. What the gate's
scripts are asked of the whole tree is `merge-gate-fits-the-tree`,
which any change builds again: that each file of this folder is in
the cut, that the tree holds each folder or file the gate names in
`suites_for`, and `red-first.sh --reads` over the tree's Rust.

A merge waits for the checks that prove the join, and no longer for
the release builds and their tests: on 5 December 2026 those took 29
of a train's 32 minutes, rustc building the crate and every test in
release twice, while the tests themselves ran in two; the same tests
in a debug build took under six. The release tests have since been
built in a profile of their own (nix/checks.nix), and the three checks
together still took 15 to 17 minutes that day on a room building a tip
beside them, against 8 to 10 for the twelve a merge then waited for.
Nor does a merge wait any longer for the tests in a debug build: on 7
December 2026 the trains ended, each writer merging its own change,
and twelve checks of 12 to 13 minutes at a tip that must hold main as
it is let one change land in that time and sent every other tip back
to build them again. The eleven left took 2 minutes 40 to 49 seconds
that night on four rooms, clippy the long one. Since 8 December 2026
clippy's check also runs the command's own tests, those in src/main.rs
(nix/checks.nix says what landed green without them, and why they have
no name of their own here), so a red `mycelium-passes-clippy` is
clippy's or those tests', its last lines saying which; alone and cold
on a shared room that day the check took 209 seconds with them and 206
without. Since 9 December 2026 it runs tests/sources/ with them, the
tests that read the source alone, at no second more, and
tests/written.rs, those that read PROTOCOL.md against what the crate
makes public. Since 10 December 2026 a twelfth,
`mycelium-type-checks-for-a-mac`, type-checks the crate for a Mac on
Linux (nix/checks.nix says what lay in main for 66 merges without it);
cold and beside other runs it took 178 to 189 seconds as a step of the
writers' own.

A landing may be asked from any folder of the checkout: its tip
is laid whole, from the checkout's top, and judged as one asked
from the top is.

A landing line's "files past 800" is one count, said by this
command in a checkout of the head until a script says it: each
`.rs` file the tree holds whose `wc -l` is over 800.

```sh
git ls-tree -r --name-only HEAD | grep '\.rs$' |
  xargs wc -l | awk '$2 != "total" && $1 > 800' | wc -l
```

What the gate would say of a head's long files is said in a checkout
of the head by the rule itself, a line for each file that grew, its
lines on main before and at the head after, and nothing where none
did; `merge-train.sh make` says the same of the tip it lays, and
pushes none that lengthens one:

```sh
was=$(mktemp -d) && git archive origin/main | tar -x -C "${was}" &&
  bash nix/counts.sh --name-grown "${was}"
```
