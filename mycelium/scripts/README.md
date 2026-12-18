# Scripts

Programs run beside the repository rather than built into the command:

- `merge-gate.sh`: what the crate's checks are, whether a main may be
  taken, and whether a commit keeps the counts that only fall. It
  stands before no merge: `AGENTS.md` tells the road a head lands by.
  `merge-gate.sh --asks` names each check a merge waits for, every
  Linux check but the tests in a debug build and the release builds
  with theirs, and `--asks --after` each of those, left for main, so
  a builder asks the gate rather than keep a list; `--asks --around`
  names, of those a merge waits for, the ones a larger repository
  holds of its own that read the crate's folder, and nothing while
  the crate is the whole repository. The command's own tests, those
  in `src/main.rs`, and those of `tests/sources/`, which read the
  source alone, are not left for main: the check
  `mycelium-passes-clippy`, which a merge waits for, runs them once
  clippy has ended. `merge-gate.sh --after SHA` says whether main
  there may be taken, by a lock in core.nix or by a node: every Linux
  check passed at it, by the lists the gate at SHA itself names where
  it can say them, so a check main has named since refuses no main
  from before it. The keeper's record is read where the gate runs.
  Checks built on another machine count once the keeper's file for that
  commit is carried home unchanged, its time kept, into a folder of
  the writer's own that `MERGE_GATE_PASSED` names, which the gate
  then reads in place of the keeper's or the account's own, saying
  first on stderr that one was named, and names in its yes, on the
  terms AGENTS.md sets: the gate can't tell such a file from one made
  by hand, so they are the writer's to keep. A check counts as passed
  only as built from the flake at the commit's root.
  `merge-gate.sh --lists SHA` asks of a commit that holds main as it
  is now whether it keeps the counts that only fall. A head is judged
  by asking main's own copy, so a branch can't loosen the gate it's
  judged by, of the commit its merge onto main would make, so what is
  judged is main as it would be. It runs main's `nix/counts.sh` over
  that commit, and refuses one whose lists of what waits hold a line
  or a count main's don't, each said by main's
  `nix/counts.sh --name-raised`. That call counts as well, in the
  head's tree and in main's, the comment lines of the Rust under
  `src`, `tests` and `benches` that name a day, with no list between
  them: the gate refuses a head that holds more than main, saying
  both sums and each such line main's tree doesn't hold, by its file
  and line, so a line moved or reworded is none added and a head
  says a new one in the present, or puts the day in its commit. A
  day that is a value the code reads, as a case's clock, is written
  between backticks, which the rule reads as code. The same call
  counts, of a head that adds no such comment, the time words and the
  lines of prose past 72 characters on the pages a person reads, by
  main's own `nix/pages.sh`, which says what each is: the gate
  refuses a head whose pages hold more of either than main's, saying
  both sums and each one main's pages don't hold, by its file and
  line. Each refusal ends on the way out that call says under it, so
  the gate holds none of their words and a head that raises a list
  is told of the list first. It refuses as well one
  that lengthens a code file past 800 lines, or brings one, whether
  or not the file says why it is long or waits in a list: it writes
  main's tree out beside the head's, asks main's
  `nix/counts.sh --name-grown` which files those are, and says each
  with its lines on main before and at the head after, so a head
  moves out of such a file, in a `refactor` commit, at least what it
  adds to it. A file moved to another path reads as one brought,
  what moved out isn't compared with what came in, and a file short
  of the line may grow to it. The one rise it lets through
  is by a sharper reader the head brings: in a regular Rust file the
  head leaves as main has it, by the lines that reader names in its
  check `counts-name-their-lines` and main's doesn't count, each counted
  once. Whether that reader's names agree with its own count isn't read
  here: the head's `counts-only-fall` holds its count to its list
  where the repository's gate builds that check, which this yes never
  saw. So it only checks that the lines the reader names beyond
  main's cover the rise.
  What that reader counts is bounded by the reading a change that
  loosens the rule waits for before it merges: of its `nix/counts.sh`,
  of `counts-name-their-lines` and `counts-only-fall` in its
  `nix/checks.nix`, and of whatever its
  `flake.nix` and `flake.lock` make of them. To judge a rise, the gate
  builds that check from the head's flake with the nix on the machine it
  runs on, sandboxed as that machine's settings sandbox a build, within
  `MERGE_GATE_BUILD_SECONDS`, 1800 seconds unless set, and needs
  coreutils' `timeout` to bound it. So `--lists` is asked where heads
  are built: of a head that raises a count it evaluates and builds
  that head's flake, for up to the bound, on the machine that asks.
  Its yes is no yes to a merge: it reads no pass, and builds no check
  but that one. However it is asked, the gate's end is its answer: 0
  with its yes, 1 with its refusal, of the commit or of the words it
  was asked in, and 4 where it judged nothing, the last line it says
  on stderr saying what was missing and whose that is to mend. It
  judges nothing of a commit that doesn't hold main as it fetched it,
  and closes on the call that asks again; nor where main has no
  `nix/counts.sh`, or main's ends above 125, as for a program the
  machine lacks; nor by a git before 2.42, or one that can't say
  whether one commit holds another, or can write out neither the
  commit's tree nor main's, a tree being the head's to mend only
  where git wrote main's beside it; nor in a checkout that holds only
  part of the history, or no crate. Of a rise it judges nothing where
  the machine's path lacks `timeout` or `nix`, where
  `MERGE_GATE_BUILD_SECONDS` is no count above 0, and where the build
  of the head's reader ran to the bound, was killed or couldn't
  start; a build nix itself fails is a refusal. A command that failed
  under the gate, or a copy of it cut short, ends 4 where it would
  have ended 0 or 1, and says it judged nothing. Any other end is of
  what stopped it, git or a signal, in that one's words. An empty
  copy still ends well, so the yes is the line the gate says of the
  commit.
- `red-first.sh`: whether each test a change adds fails on main's code
  alone, run as `red-first.sh BASE HEAD` in the dev shell. It reverts
  every commit in the range but the `test` ones in a clone of its own,
  runs the added tests there, and fails naming any that pass. It fails
  too, saying why, where it can't judge: a merge in the range, a commit
  that won't revert cleanly, a tree that won't compile, or a test the
  run never names. It reads only tests added whole, not tests changed;
  a test whose function's line alone is new, under a test attribute
  that stands, is one added whole, as git lays a new test over one
  cut beside it, unless the file's patch cuts a test of its name,
  a function under a test attribute that stands or is cut with it.
  A comment between an attribute and its function parts neither,
  whatever its lines hold, and what a comment holds is neither an
  attribute nor a function.
  A test that main holds inside a comment or a string, and the head
  outside it by a change above the test, is one added whole, though no
  line of it is new.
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
  A change whose Rust holds a NUL byte, in any commit of it, is not
  judged: a shell drops that byte from a patch it reads, and a test
  under it could be read as none.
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
  or a comment's bracket ending none, read by Rust's tokens, since
  rustfmt lays lines again where the margin moves: a comma before what
  closes a bracket is out, and every blank but one that parts two
  letters, a letter from a `'` or a string, an `r` and its hashes from
  what they would open, a number's dot from a letter or a raw string,
  a number no lone dot stands before from a dot that neither a dot nor
  a letter other than a digit follows, or two marks that joined are
  one of Rust's or a comment's, or part of one, a letter being here a
  digit and `_` too, and every character outside ASCII but Rust's five
  blanks there; a `//` comment on a line of its own is out, `///` and
  `//!` among them; a string a `\` carries over a line feed is told by
  its value there, no other escape valued, and one carried over a
  carriage return and a line feed is kept as written; a raw string, a
  character and any other string are kept as written, so one written
  over lines with no `\` and set in anew is another string, and a
  quote in a raw string, a character or a `/* */` comment opens no
  string; a test keeps a string's empty lines and its lines that open
  `//`; and a `//` comment after code keeps its line's end, since a
  line joined onto it is lost, and is read as code is, a quote in it
  opening no string. So two kinds of pair read as one case moved,
  each, where both are Rust's, one value to Rust: a carried string and
  the same string wrapped at another word, carried once more or laid
  on one line, a line of it holding `//` or not; and code or a comment
  laid again between two quotes that open no string to Rust: after a
  raw string or a character that holds a quote, or in a comment.
  Things Rust tells apart that read as one here: `(a,)` and `(a)`, the
  comma before a closing bracket being out; `x.0 .1` and `x.0.1`, as
  `a.1 .` and `a.1.`, a blank between a number a lone dot stands
  before and the next dot being out; a test with a `///` or `//!` line
  of its own and the same test without it; and a comment that
  documents, as `/** */` or a `///` after code, and the same with its
  words laid again. An attribute whose hash, bracket and first word
  stand apart, a blank of Rust's, a comment or a line's end between
  them, as `# [ignore]` or `#[ ignore]`, wherever on a line it opens,
  is one to Rust and would be read as none here; and a line that opens
  with one of the five blanks outside ASCII that Rust reads as blanks
  is read from its margin by no rule here. A head that holds either
  outside the comments and strings of a file it changes is not judged,
  the run ending 2 and naming the file. A file's first line that opens
  `#!` is held to the same wherever Rust may read an attribute there:
  its `[` a blank or a comment away is an attribute apart, and so is a
  line with nothing after the `#!` but those, whose `[` may stand
  further down. What a macro is told beyond a value is not read:
  whether two other marks stood joined, and how a carried string was
  written, which `stringify!` keeps. A test whose words end inside a
  string or a `/* */` comment as read here, as one that a line read as
  its closing line cut short, moves as none and is judged as a test
  added, each test of a name a file holds twice read by itself. A case
  that only changed file is said on a line of its own, asked of no run
  and counted last on those lines, `Cases that only changed file: N.`,
  where there is one. A name that arrives in other words, or more
  often than it left, or that the head adds oftener than it arrives in
  its own words, is a test added and is judged as one; a pin whose
  name left another file in other words is refused, since nothing
  shows what it asked before. A test that left its file and arrives in
  none under its name, as one cut whole or one that lost its attribute
  as it moved, is said and counted there too, `Tests that left: N.`,
  and nothing is refused for it. Not read: what stands over a case
  where it arrives, as a module the build leaves out or a file no
  `mod` names, which `writers-gate.sh` looks for where the tests ran;
  a line that is no test's, as a helper beside the cases; and a file
  whose tests are read less surely, which moves none, as one that
  holds a byte a test's words are told with here, octal 034, 035, 036
  or 037. A run that ends 1 or 2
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
  ends is ended at the bound below with every test of the run, which
  then ends 2 too. Not said: a test changed only through a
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
  is asked as one. Read otherwise, the first would run on to the
  next closing line as far in, through each test between, none of
  which would then be said or run, and the second would never be
  named. A test stands under its attribute whatever Rust
  lets stand between the two: more attributes, a `/* */` comment
  on a line or over many, and the words a function opens with
  (`pub`, `pub(crate)`, `async`, `const`, `unsafe`, `extern`) on
  lines of their own. Any other line there ends the reading, and
  the function under it is no test. Were a comment's line or such
  a word's to end it too, a `test` commit that asked less of a
  test under one would be said to change none, and the test would
  never run on main's code. A change of tests alone is built no
  second time: where no commit of the range is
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
  other holds, so a session that runs one gate at a time under one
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
  Asked as `red-first.sh --pins BASE HEAD` it builds nothing: it reads
  as the whole run does as far as its first build and ends as that run
  would wherever it ends before one. Where a commit that says it pins
  has a test judged as any test is, it ends 1, since such a test has
  to fail on main's code and a pin passes there, so the run that
  builds refuses it unless it fails there in truth, and then its
  commit is not to say it pins; else it ends 0. `writers-gate.sh` asks
  it before any step.
- `red-first-reads-rust.sh`: its reader of Rust's lines, in awk, which
  says what a line leaves open for the next: a string, a raw string or
  a block comment; `words_of`, which reads a test's words by it;
  `tests_of`, which reads by it where a file's own tests module opens
  and closes; `weighed`, which reads a patch by it for the tests the
  patch adds; `apart_said`, which says what the two readings of a
  patch differ by; and `nul_in`, which says the file of a change that
  holds a NUL byte. `red-first.sh` sources it from beside itself and
  opens each of its readers of Rust with it, so it has to lie beside
  `red-first.sh` wherever that is laid; laid without it, or with one
  that is not whole, that says so, judges nothing and ends 2.
- `red-first-bound.sh`: its run of cargo, `run`, and the bound that
  run keeps on a test, since a test that never ends on main's code
  held the run, and a lent machine's cores, until a hand ended it:
  one stood 2,491 seconds so in a writers' gate that said nothing of
  it. Cargo runs in a process group of its own and a watch reads its
  words as they come. A test cargo says has been running for over 60
  seconds, and that says no result in the ten minutes after, is hung;
  so is the test of a test program that says nothing at all for ten
  minutes, named by the line libtest on one thread leaves open as it
  begins a test, or by nothing where no line says which. Each look
  of the watch is one reading, of the clock once and of cargo's words
  as far as the size it counted them at, so a test cargo said ran
  long is hung by that word and never by the silence before it; and
  a look before those words have a file is none. Only a test
  program is bounded, from the line it says it runs its tests on to
  the line of their result, or to cargo's next word where it died
  and said none: a build says nothing for minutes. The
  group is asked to end and killed where it stands yet two seconds
  on, each test is said as `hung:`, the last line opens `Hung on
  main's code` with their names, which is the line the writers' gate
  keeps in its log, and the run ends 2 with nothing judged: a test
  that never ends on main's code has not failed on it, so its writer
  bounds what it waits for and what it stops as it ends. A test named
  so that the head doesn't touch hangs on main too, and is said to
  whoever keeps main's merge rules. A signal that ends the check
  while cargo runs ends cargo's group with it. `RED_FIRST_BOUND`
  names a shorter bound, in seconds, for the cases. Not covered: a
  process a test started in a group of its own, which stays on the
  machine; a test that keeps a test program saying lines of its own
  and that cargo never says ran long, as on one thread; and a build
  that never ends. `red-first.sh` sources it from beside itself as
  it does its reader, and judges nothing where it isn't there whole.
- `rust-is-formatted.sh`: whether the crate's Rust is laid out as
  rustfmt lays it out, the library and the command by the modules
  they name and each file under tests and benches by itself. Every
  file is asked before it ends, 1 where rustfmt would lay any out
  otherwise. Given `--lay` it lays each out where it lies, in place
  of asking. rustfmt follows a link, so a crate with one under src,
  tests or benches is asked nothing and ends 1, each link named as
  `cat -v` shows it. The check `rust-is-formatted` runs it, and so
  does the writers' gate, ahead of a build
- `head-keeps-counts.sh`: what a checkout adds to the counts that only
  fall, asked by a head's writer before a push. It holds the checkout,
  uncommitted work with it, to the commit it shares with main as last
  fetched, by the checkout's own `nix/counts.sh`: `--name-grown` for
  the long files, and `--against` for the lists, the comments that
  name a day and the pages' time words and long lines, which the
  base's own `nix/pages.sh` reads. It ends 0 where the checkout adds nothing, 1 where it
  adds a counted line, 2 given a word and 4 where it found no commit
  the two share. It is no gate, and nothing reads how it ends: its
  yes says so
- `writers-gate.sh`: a writer's own run of a head before it merges,
  on a machine lent for builds, as `writers-gate.sh HEAD`, a whole sha.
  Before any step it judges the address the head's commits bear, as
  THE ADDRESS says below. Then, where the
  head's `red-first.sh` has the word, `red-first.sh --pins`: a no ends
  the run, nothing built, in a line that opens `AHEAD IS RED`, with
  red-first's words above it. Then, where the head moves Rust in the
  crate and its tree holds `rust-is-formatted.sh`, that script: a no
  ends the run, nothing built, in a line that opens `FORMAT IS RED`
  and says the call that lays the Rust out, with each place rustfmt
  names above it; a head that moves no Rust in the crate isn't asked,
  and a line that opens `format: not asked` says so. Then, beside one
  another and each at the head:
  `red-first.sh`, the library's tests, and the rest of the tests with
  the doc tests after them. Its log holds
  a line of the head, its merge base with main and `tip none`, and
  under it `program` and the id git gives the text that ran, a
  file's or what a shell was handed, so whatever takes the run as a
  pass can hold it to main's copy. The log says each step's rc,
  seconds and end, and its last step counts the test programs that
  said a result against those cargo lists. It says too
  when the head's last commit was made and, as `head-age` beside the
  run's seconds, how long before the run began; and that what main
  gained since the head was cut is not run against it. A head that
  can't be had or laid ends the run `no-commit`. It unsets
  `RED_FIRST_MAIN`, saying so in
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
  said as handed. Shape by shape, as git, curl and ssh each read one:

  - `NAME::rest` is handed to git's helper NAME, which reads the
    rest as it likes: said as handed where no `@` stands in the
    rest, and not said where one does.
  - `http`, `https`, `ftp` and `ftps`: the host is read where curl
    reads it, after the last `@` before the first slash, question
    mark or hash. Where an `@` stands past that and before the
    first slash, git and curl read two hosts, and a key that holds
    a question mark or a hash can't be told from none: not said.
  - `ssh://`, `git+ssh://` and `ssh+git://`: git hands ssh what
    stands before the first slash, and ssh reads its host after the
    last `@` there, but for two things. Git reads a percent sign
    and the two letters after it as one letter before it looks for
    anything, so where one stands anywhere the host may be
    another: not said. And git looks for the first `@` with a
    bracket after it, or a bracket that opens the address, over
    the whole of it, and asks the host in those brackets, whatever
    follows their close: not said where a bracket stands before
    an `@` in the host, where one opens there and closes past the
    first slash, or where an `@` and then a bracket stand past it.
  - any other `scheme://` names nobody before its host, or is a
    helper's: not said where an `@` or a percent sign stands
    before its first slash.
  - `who@host:path`, ssh's short form, which git reads where a
    colon stands and no slash before it: the host after the last
    `@` before the first colon. Where no `@` stands before that
    colon and one stands past it, git asks the host before the
    colon, and what follows may be a key: not said. Brackets are
    read as in ssh's schemes, but that the host runs on to the
    close of a bracket that opens it, a colon in it or none, so
    that an address of numbers in brackets is said from its host.
  - anything else, a folder or a name, is said as handed.

  A key in a path or after a question mark is still said as handed.
  Git's own words of a fetch reach the log once the
  fetch has ended, with what was left out of the address left out
  of them too, and an address not said whole. Each line git, bash,
  grep, cargo, date, nproc or uptime says on its error stream is
  said once under its name, as `git said: `, an empty one left out
  and one with a byte that is no plain one as bash writes it. The log
  says that `WRITERS_GATE_FROM` named the address where it did, what
  `RED_FIRST_CARGO` names
  where it names a program, what each name cargo takes a compiler
  by, or what it runs one through, holds where it names a program
  (`RUSTC`, `RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER` and the
  three under `CARGO_BUILD_`), each left set, since a machine may
  build truly through one, each of these values, `RED_FIRST_MAIN`'s
  and the address as named and as git reads it on one line, written
  as bash writes a value where it holds a newline or any other byte
  than a plain letter, digit, mark or space, read byte by byte
  whatever locale the asking shell holds, so none lays a line that
  reads as the run's own, red-first's word of why a head
  wasn't read as one that only takes main back, and each line of
  red-first's that says a name the plain reading alone has or a
  file its reader lost its place in. Each case red-first says only
  changed file is looked for where the tests ran: a line of cargo's
  that says a test of that name passed. One with no
  such line is a red, `MOVED IS RED`, the first forty named, so a
  case moved under a module the build leaves out, or into a file
  no `mod` names, doesn't merge as moved. One cargo ignored there
  is a red too, named apart: red-first's readings can miss an
  `#[ignore]` laid over a case as it moves, so a case that ran
  nowhere is taken as one that stopped running. A test of the
  same name in another module stands in for it. A case built for
  another system alone, and one ignored as it stands, can't be
  moved by a head this run passes. Known wrong: a case that didn't run
  on BASE, under a module the build left out there or inside a
  comment, and arrives running reads as moved and passes here;
  until every test of the head's tree is counted, a writer says
  the count of tests listed at main and at the head.
  A step of tests whose words stop for ten minutes is ended, its
  process group with it, and is a red, `SILENT IS RED`: the line
  names each test cargo said ran long that never ended, and what
  each thread of the step waited in is kept beside the step's words,
  as `lib.threads`. A process a test started in a group of its own
  is not ended and stays on the machine. It is a fail-safe, and the
  cure is the test's own.
  A step of tests runs with the folder for temporary files a link
  to a folder, both made under the one the run was handed and gone
  at the step's end, so a case that awaits a temporary folder's
  path as it is named, where the code says it as it leads, is red
  here and not first on a machine that hands its sessions a linked
  one. A folder handed that leads further than 43 bytes, as a link
  a session is handed does to a folder deep in its account's,
  leaves a socket under it nowhere to bind, and cases no head
  moved red for the machine alone: the step's folder and link are
  then made under `/tmp`, and under the one handed only where
  `/tmp` takes none. The log says each step's link and where it
  leads, why it lies under `/tmp` where it does, or that
  none could be made, so a step that ran under none is seen. A
  build, red-first and the format check keep the folder handed.
  Each test program of a step of tests stands as a build of the
  tests under nix has one stand: with the home `/homeless-shelter`,
  which nothing can open, and on Linux barred from gaining
  privileges, under `setpriv --no-new-privs`, so a case that reads
  its home or starts a program that would gain some is red here
  and not first on main. Cargo runs each through a runner the watch
  names it; cargo and the dev shell keep the machine's own home,
  where their caches lie. The log says in a line how many of a
  step's test programs ran so, and the step is a red, `BUILT IS
  RED`, where that home stands on the machine, nothing run, where
  no setpriv is on the path, where the kernel says a program ran
  unbarred, where one read no word of its bar in five reads, and
  where fewer ran so than said a result. Known wrong:
  red-first's own runs of a case keep the machine's home, and a
  test program that says no line `test result:` is counted by
  nothing, nor is one that says it ran no test, as rustdoc says
  of doc tests that hold none and runs no program.
  A half whose build ended well and said no line of the crate
  compiled built nothing of this tree, so its tests are an earlier
  build's, of this tree or of another that built in the same target
  folder: a red, `STALE IS RED`, the half's tests run all the same.
  The line is the crate's where it names the folder the run builds
  in, as cargo does of each crate it compiles from a folder.
  Cargo is told to say its lines unhushed and plain, whatever the
  shell that asked, so the line is there to read. Known wrong: cargo
  says that line once a package and not once a test program, so a
  build that made some of a half's programs and held others fresh
  passes; and a head that moves no file of the crate over the last
  one built in that tree and target, a second run of one head among
  them, builds nothing and is said red by that line, then asked
  again from nothing where its target folder was kept, as below;
  and a program named to cargo as its compiler that builds nothing
  has cargo say the line all the same, which the log's line of that
  name alone shows, a compiler named in a cargo config file not
  even so.
  A half that is red over a target folder kept from an earlier
  run, one that held anything as the half began, is asked once more
  from nothing: the folder is emptied, a line that opens `ANEW`
  says so and where what each step had said by then is kept, and
  the half is red only where the second asking is, so a red a kept
  folder made is never the run's. A green over a kept folder
  stands as it is. A log that ends `rc=0` may so hold the first
  asking's red lines above the `ANEW` line, an `IS RED` among them,
  which judge nothing: who reads a log reads the lines after it.
  Each line of a build's end closes `kept` or `from-nothing`, after
  its seconds and its time, as the folder was when the half began:
  the seconds of the two are not one measure.
  Red-first builds in a folder of its own, never a half's. Known
  wrong: red-first's own red over the folder it keeps is not asked
  again; a kept folder that can't be emptied leaves the red
  standing, in a line that opens `NOT ANEW`, says it is one over a
  kept folder and ends on what to do; a half red by its own head
  takes its time twice over a kept folder; and nothing reads
  whether a green over a kept folder is the folder's, which the
  checks before a merge stand against.
  It lays the head
  in the checkout it stands in, so it refuses one standing on a
  branch at another commit. Run main's copy; its opening comment
  says the rest.

  THE ADDRESS. Before any step, the head's commits bear one address,
  author's and committer's alike, and that one is the address most
  of main's last 200 commits that are not merges bear: a head that
  doesn't, one with a commit that bears none, or a main the run
  can't tell an address by, ends the run in a line that opens
  `ADDRESS IS RED`, says no address and names the call that does.
  The rule is `writers-gate-address.sh`, read from origin's main as
  the run itself is, so no head is judged by its own copy of it,
  and the log names it under the program's line, as `rule` and the
  id git gives main's file. A main that holds none, one where a
  link, a folder or another repository's commit stands in its place,
  or one whose copy is no whole script or ends before its last line,
  judges no head, and the run ends in that line too. Known wrong: a
  rule on main that is a whole script and ends in its last line is
  run as it stands, so one that judges nothing passes every head,
  and only the read of a head that moves that file stands against
  it. `merge-net ready`, which takes a run as a pass before a head
  merges, holds the `rule` line to the copies of that file main has
  held from the head's merge base on; a log that names no rule still
  passes there, told as holding none.

  THE WATCH. How a step of tests is run and a silent one caught
  (`threads`, `watch` and `tests`) is a file of its own,
  `writers-gate-watched.sh`: functions alone, which read the gate's
  `out`, `quiet`, `L` and `here` and set none of them. The gate
  reads it as it reads the rule, after it and by one reader for
  both: listed once under origin's main, read by the id listed, held
  whole as bash reads it and by its last line, then run within the
  gate, so no head's steps are watched by its own copy. The word a
  part's last line calls is that part's own, `address_judged` for
  the rule and `watch_held` for the watch, so neither file is read
  whole as the other. The log names it under the rule, before any
  step runs, as `watched` and the id, so no line a test says opens
  so ahead of it. A main that holds none, one where no plain file
  stands in its place, or one whose copy isn't whole runs nothing,
  and the run ends in a line that opens `WATCHED IS RED` and names
  whoever keeps main's merge rules. Known wrong, as of the rule: a
  copy on main that is a whole script and ends in its last line is
  run as it stands, so one whose `tests` watches nothing lets a
  silent step stay, and only the read of a head that moves that
  file stands against it. `merge-net ready` holds the `watched`
  line to the copies of that file main has held from the head's
  merge base on: where main at that base holds the file, a log with
  no such line is no pass; where the base is older than the file,
  it is told and holds nothing, so a run from before the file
  stands for a head cut before it, and no date ends that. The file
  is there because the gate may not pass 800 lines, the most
  `nix/counts.sh` lets a script grow to: a line the gate comes to
  need is made room for there, or in a part read the same way.

  THE HELD COUNT. Ahead of the pins and of any build, the head's
  counts are held to the figures `tests/rules/held-counts.nix`
  names, by a file of its own, `writers-gate-held.sh`, read from
  origin's main and run within the gate as the rule and the watch
  are. Two trees are counted, each from git's own archive, whole
  from the repository's top, so tracked files alone are read and
  nothing is checked out: the head alone, and the head merged with
  origin's main, each against the figures its own copy of that
  file names. The merged tree over ends the run, nothing built, in
  a line that opens `HELD IS RED`: the head folds lines, or names
  them in that file with why. Only the head alone over ends it so
  too: the head takes main in. The program's own words, forty
  lines at most, stand above that line, and whole in `held.out`
  beside the log. Whatever keeps it from counting is one line that
  opens `held: not` and the run goes on, the flake's check judging
  as it did: main holds no `modules/code-health` or no
  `flake.lock`, no program stands, the head moves the count's own
  code, the two don't merge clean, or a tree couldn't be unpacked
  or named no figure. The program is code-health as main's check
  builds it, a link under `writers-gate/` in the account's state
  folder (`XDG_STATE_HOME`, or `.local/state` at home) whose name
  bears the ids git gives main's `modules/code-health` and
  `flake.lock`, twelve letters of each, so one built of another
  main is never asked. The gate builds and evaluates nothing for
  it: the line that says none stands names the one command that
  makes it, run once in a checkout of that main. Each tree's
  figures are read by one `nix eval` of that file alone. A pass
  here says only that the count would not turn the head away: the
  check still judges it.

  THE LEAVE. A head that moves nothing compiled under the crate's
  folder is let off the library's tests, the command's and the doc
  tests, by a file of its own, `writers-gate-left.sh`, read from
  origin's main and run within the gate as the rule and the watch
  are: twenty-eight such heads in seven hours of 17 December 2026
  each had the crate built three times over, some 696 seconds on 32
  cores, for tests none of their files can alter. The whole gate
  runs where the head moves a Rust file, a `Cargo.toml`, a
  `Cargo.lock`, a toolchain file, a file under a `.cargo` folder, a
  `clippy.toml` or a `rustfmt.toml`, a dot before it or none, a
  Nix file or a file of `nix/`; a file its Rust takes in by
  `include_str!`, `include_bytes!` or `include!`, or one whose name
  stands in a Rust file beside such a macro no one line names a
  path for; a file the dep-info of a build kept under the target
  folders lists; or nothing at all under the crate's folder, or
  where git can't say what it moves. Either way one line of the log
  that opens `left:` says which and why. A head let off has
  red-first asked and nothing else. The test programs that read a
  file by its path run in a check `changed-checks` builds before
  the merge where a file of its source moves: `sources` in
  `mycelium-passes-clippy`, `written`, `mission_written` and
  `idle_written` in `mycelium-says-its-pages`; the pages' cases,
  `protocol-pages-test.sh`, fail where one reads a page and no
  check runs it. The line `left to the landed run:` above the
  run's end, said too where the run was asked, names what was
  neither built nor run: `merge-net ready` takes it in the place of
  the library's build, the run on the main that holds the merge
  speaks for those tests, and a red there is one revert by the
  head's writer. What it can't see: a file a test of the library
  or the command reads by a path it builds as it runs moves with
  no test of it run before the merge.

  WHAT IT LEAVES. The lints, clippy, the type-check for a Mac and every
  build in nix's sandbox are checks of the flake at the checkout's top.
  Whatever builds that flake's checks for a head builds them, and
  nothing here does: a pass of this run says nothing of them.

  WHAT IT CAN'T SEE. Nix runs the tests with git, openssh and
  util-linux alone on its path, no node's socket and no network,
  where this run has the dev shell's programs, the machine's
  sockets and its network; so a test leaning on one of those passes
  here and may fail in the flake's check. The home and the bar are
  the two things a step's test programs do share with that build.
  The tests run at the head, so they hold no
  test main gained since it was cut. And the tests under tests/ run
  while the library's test program still builds beside them, so a
  test holding a bar of time may fail here and nowhere else.
- `writers-gate-address.sh`: the writers' gate's rule of the address
  a head's commits bear, which the gate reads from origin's main and
  runs within itself: it is no program of its own
- `writers-gate-watched.sh`: the writers' gate's watch of a step of
  tests, which runs one in a group of its own, each test program
  standing as a build of the tests under nix has one stand, and
  ends it where it falls silent, read from origin's main and run
  within the gate as the rule is: it is no program of its own
- `writers-gate-held.sh`: the writers' gate's held count, asked
  ahead of all that is built, read from origin's main and run
  within the gate as the rule is: it is no program of its own
- `writers-gate-left.sh`: the writers' gate's leave of a head that
  moves nothing compiled, which says whether the tests are built
  and run whole and runs red-first alone where they aren't,
  read from origin's main and run within the gate as the rule is:
  it is no program of its own
- `writers-gate-test.sh`: its cases, with stand-ins for nix,
  nix-offload and cargo that keep what they were asked, which
  `merge-gate-holds` runs
- `writers-gate-stand-ins.sh`: those stand-ins, sourced by each suite
  of the writers' gate's cases once the kit has named its folder,
  with what empties a case's orders, a repository whose main holds
  the rule of an address, the watch of a step of tests and the
  twenty commits the run tells main's address by, one with a head
  cut on that main that changes the library, and what judges a
  run's end by its rc, its rc file and its steps, and its log by a
  line it holds or lacks
- `writers-gate-address-test.sh`: its cases of the address a head's
  commits bear and of how the rule and the watch are read from
  origin's main, each refusal read whole, in repositories and with
  a stand-in git of their own, run beside them
- `writers-gate-silent-test.sh`: its cases of a step of tests that
  says nothing, of the folder for temporary files a step runs
  under and of a watch on main that runs no step, with a
  stand-in cargo that stays, or says a line a second and then nothing
  for less than the bound, run beside them
- `writers-gate-stands-test.sh`: its cases of how a step's test
  programs stand, their home and what bars them, with stand-ins of
  its own for setpriv and for a cargo that names its runner
  otherwise, run beside them
- `writers-gate-stale-test.sh`: its cases of a build that built
  nothing of the tree, of a program named to cargo as its compiler
  and of a value, an address or a word of git's or cargo's said in
  the log that holds a line of its own or a byte that is no plain
  one, and of a half that is red or green over a kept target
  folder, the stand-in cargo saying at a build what a case orders in
  place of the crate compiled, keeping each such name it held and
  taking an order laid in the target folder ahead of the case's,
  run beside them
- `writers-gate-pins-test.sh`: its cases of what a head's red-first
  reads ahead of a build, the head's own red-first a stand-in that
  says and ends as a case orders, run beside them
- `writers-gate-held-test.sh`: its cases of the held count, with a
  stand-in for the program that counts and a nix that says a
  tree's figures as its file holds them, run beside them
- `writers-gate-left-test.sh`: its cases of the leave, each head
  moving one kind of file and cargo's stand-in keeping what it was
  asked, run beside them
- `writers-gate-format-test.sh`: its cases of what it asks of Rust's
  layout ahead of a build, the head's own `rust-is-formatted.sh` a
  stand-in that says and ends as a case orders, run beside them
- `rust-is-formatted-test.sh`: the layout script's cases, with a
  stand-in rustfmt, which `merge-gate-holds` runs
- `head-keeps-counts-test.sh`: the cases of `head-keeps-counts.sh`,
  each in a repository of its own making, the crate its whole and
  then under a folder of it, which `merge-gate-holds` runs
- `red-first-test.sh`: its cases, with a stand-in cargo and flock, which
  `merge-gate-holds` runs, and runs again under the one true awk
- `red-first-laid-cases.sh`: those of them that ask what it says laid
  without its reader of Rust, or the file it runs cargo by, whole
  beside it, sourced by that suite once its repository stands
- `red-first-hung-cases.sh`: those of them that ask of a run of the
  tests that ends with no result of a test, with a stand-in cargo of
  their own that stays and says its lines whole: a test hung by each
  way it is told, and by cargo's word of it where the second turns or
  that word lands within a look of the watch, the watch asked of
  words that have no file, a build and a slow test that are none, a
  signal that ends the check, and a test that dies by a signal,
  sourced by that suite once it can keep a run's end
- `red-first-names-test.sh`: its cases of a test whose function's line
  alone is new, in a repository and with a stand-in cargo of their
  own, run beside them under both awks
- `red-first-words-cases.sh`: those of them that ask how a test's
  words are read, a test laid again as it moves to another file,
  what is made of a NUL byte in a change's Rust, and a test whose
  attribute alone is written anew, sourced by that suite once its
  repository stands
- `merge-gate-test.sh`: the gate's cases, each in a repository made for
  it, which `nix/checks.nix` runs as `merge-gate-holds`
- `merge-gate-rise-test.sh`: the gate's cases for a rise in what waits,
  with a dull stand-in for main's reader and for nix, run beside them
- `merge-gate-ends-test.sh`: the gate's cases for how it ends, since
  whatever asked reads the end as its answer, run beside them
- `merge-gate-lists-test.sh`: the gate's cases for the lists a landing
  is judged by, its own gate's where that gate can say them, run
  beside them
- `merge-gate-grows-test.sh`: the gate's cases for the files it lets
  no head lengthen, a code file past 800 lines, for the comments
  naming a day it lets no head add, and for the time words and long
  lines it lets no head add to a page, run beside them
- `gate-test-kit.sh`: what the suites share, sourced by each: their
  folder, git's settings, the checks kept as passed and `expect`; it
  sets aside what a shell holds of a repository, as `red-first-test.sh`
  does, so neither commits in a repository a hook named
- `crate-under-kit.sh`: what each suite here needs to ask its cases
  of a crate that lies under a folder of a larger repository, where
  `GATE_TEST_UNDER` names the folder: a copy of the script it tries
  with that folder as its word and every other word of a repository's
  own as the cases take it, with any file that script sources from
  beside itself laid beside the copy, and the way into a repository
  it makes
- `protocol-pages.sh`: the protocol by subject. As `cut PAGE FOLDER`
  it cuts the protocol as one page into a `PROTOCOL.md` that lists its
  pages and a page for each subject under `protocol/`, The Socket's
  parts and Coming Next's each a page under a folder of its own, each
  link written to reach what it reached; as `join FOLDER` it says the
  one page those make again, byte for byte; as `links FOLDER` it says
  each link of theirs that reaches nothing, and each page laid but not
  listed or listed but not laid. A writer cuts again, after joining,
  only to move a part between pages; its opening comment says the rest
- `protocol-pages-test.sh`: its cases, over the crate's own pages and a
  page made for them, and the case that holds the run `AGENTS.md`
  tells of pages alone to each reader of a page the tree shows, which
  `nix/checks.nix` runs as `protocol-reads-as-one` under both awks and
  a head under which main moved pages alone runs again

The gate, the red-first check and the writers' gate each hold, as a
word of their own near their top, the folder the crate lies in,
said from the repository's top: `crate=`, nothing while the crate
is the whole repository. Each works from that folder, so a
path it says or is given is the crate's own, and a file outside the
folder is none of the crate's: the gate counts and writes out the
folder alone, and the red-first check reads a file outside it as
code where cargo reads it from above, it is Rust, or the crate's
Rust names it for the compiler by a way up; a `test` commit that
touches any other is passed over for it, and a pin's own commit
is not. A word is set in the file, never by a shell: a head is
judged by main's copy, so the word it is judged by is main's, and
the kit refuses to try a script that sets one any other way.

Beside it the gate holds `ahead=`, the word a larger repository's
flake lays ahead of each of the crate's checks, `flake=`, the flake
a writer is told to build from, and `around=()`, that repository's
own checks that read the crate's folder, which a merge waits for
with the crate's. The writers' gate holds `shell=`, the name of
the crate's dev shell in that flake. `nix/checks.nix`
runs every suite twice, at the top and under a folder, whatever
the words here say.

The suites are built as `merge-gate-holds` from this folder,
`nix/counts.sh` and `nix/pages.sh` alone, the paths `gateReads` names
there, so a head that changes none of them asks for the build the head before it
did and nix keeps its pass: the suites are the longest thing a
merge waits for. A suite that comes to read a file outside those
fails in that build until its path is named there. What the gate's
scripts are asked of the whole tree is `merge-gate-fits-the-tree`,
which any change builds again: that each file of this folder is in
the cut, and `red-first.sh --reads` over the tree's Rust.

A merge waits for the checks that prove the join, and no longer for
the release builds and their tests: on 5 December 2026 those took 29
of a train's 32 minutes, rustc building the crate and every test in
release twice, while the tests themselves ran in two; the same tests
in a debug build took under six. The release tests have since been
built in a profile of their own (nix/checks.nix), and the three checks
together still took 15 to 17 minutes that day on a machine building a
tip beside them, against 8 to 10 for the twelve a merge then waited for.
Nor does a merge wait any longer for the tests in a debug build: on 7
December 2026 the trains ended, each writer merging its own change,
and twelve checks of 12 to 13 minutes at a tip that must hold main as
it is let one change land in that time and sent every other tip back
to build them again. The eleven left took 2 minutes 40 to 49 seconds
that night on four machines, clippy the long one. Since 8 December 2026
clippy's check also runs the command's own tests, those in src/main.rs
(nix/checks.nix says what landed green without them, and why they have
no name of their own here), so a red `mycelium-passes-clippy` is
clippy's or those tests', its last lines saying which; alone and cold
on a shared machine that day the check took 209 seconds with them and
206 without. Since 9 December 2026 it runs tests/sources/ with them, the
tests that read the source alone, at no second more.
tests/written.rs, those that read PROTOCOL.md against what the crate
makes public, tests/mission_written.rs,
which reads the socket's page against what a node keeps of a mission,
and tests/idle_written.rs, which reads the page of ending an idle cell
against seven numbers the crate names,
run in a check of their own that a merge waits for,
`mycelium-says-its-pages`: its source alone holds the pages, so a head
of pages alone builds it and no other check that runs a test.
Since 10 December 2026 a twelfth,
`mycelium-type-checks-for-a-mac`, type-checks the crate for a Mac on
Linux (nix/checks.nix says what lay in main for 66 merges without it);
cold and beside other runs it took 178 to 189 seconds as a step of the
writers' own.

A landing line's "files past 800" is one count, said by this
command in a checkout of the head until a script says it: each
`.rs` file the tree holds whose `wc -l` is over 800.

```sh
git ls-tree -r --name-only HEAD | grep '\.rs$' |
  xargs wc -l | awk '$2 != "total" && $1 > 800' | wc -l
```

What a head adds to the counts that only fall is said before a push
by one script, in a checkout of the head:

```sh
bash scripts/head-keeps-counts.sh
```

It holds the checkout to the commit it shares with main, and not to
main as it is now. The gate judges the commit a head lands as, where
a file the head never touched is as main has it. Held to main's tip,
a head reads as adding each line main dropped since it was cut, in
files it never touched, and is replayed onto main for a refusal no
gate would make. The script says a line for each long file that
grew, its lines at that commit before and in the checkout after. It
refuses a row raised in a list that only shrinks, a comment that
names a day and a page's time word or line of prose past 72
characters, in the rule's words, and says a count's rise it leaves
to the gate, where the head brings a reader of its own. Its yes is
none of the gate's: a file main and the head both moved is judged
only where `merge-net ready` asks the gate of the commit the head
lands as.

Each question the merge gate answers is asked of main's own copy,
from the crate's folder, read whole before any of it runs, so that a
copy git can't show asks nothing where a pipe into bash would end
well having said nothing:

```sh
git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
  gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh) &&
  bash -c "${gate}" merge-gate.sh --after SHA
```

A builder is handed the names `--asks` says as lines, which a Mac's
zsh passes on as bash does where an unquoted word would stay whole
there:

```sh
git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
  gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh) &&
  asks=$(bash -c "${gate}" merge-gate.sh --asks) &&
  flake=$(sed -n 's/^flake=//p' <<< "${gate}") &&
  printf '%s\n' "${asks}" | xargs nix-offload there "${flake}/SHA"
```

One yes of `--after` covers every main it holds, so the checks left
for main needn't run at each landing. Whether an older main is held
is read, never remembered: the older is on the newer's own line, so
`git rev-list --first-parent NEWER` names it, and
`git merge-base --is-ancestor OLDER NEWER` ending 0 is needed and
isn't enough, being as true of a head a merge put under main. Where
a red at a main that holds several landings doesn't say whose it is,
the checks are built at each main between, oldest first.
