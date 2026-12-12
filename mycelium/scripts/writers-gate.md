# Where the Writers' Gate Runs Its Tests

What follows stood in the opening comment of `writers-gate.sh` until
12 December 2026 and is kept as it was said there: where cargo's
tests run and what holds the tip's checkout, then what the Mac's
type-check reads.

## Where the Tests Run

With a tip, cargo's tests run in the tip's
tree, the head as it lands on main: the library's, the command's
with every file under tests/, the doc tests, and the last step's
count of programs. Main may hold a test the head was cut before,
and only the tip holds both that test and what the head changes.
Until the change of 10 December 2026 that moved them, the tests ran
in the head's tree whatever tip was named: a head whose own
tests/ways.rs held 31 tests passed them, landed as main's 1218th,
and broke a test main had gained at its 1202nd, which nothing ran
against it until the set at main did. The tip is laid, detached, in
a checkout of its own kept beside the target folders, under `gate`
in CARGO_TARGET_DIR, named `tip-` and a short sum of where the
run's own checkout lies, which it reads for what git holds: two
runs in two checkouts told to keep their targets in one folder each
have a tip's checkout of their own. The tests at a tip are built
in target folders of that checkout's own, beside it and of the
same name with `.built`, which nothing at the head and no other
checkout builds into. Cargo keys a crate by its place in its
workspace, not by where the checkout lies, and takes a build as
fresh where no source file is newer than it: built into folders
another tree builds into, a tip whose files are older than that
tree's build would have that tree's programs run as its own. Git
moves it from one run's tip to the next's, so a file the
two share keeps its date and cargo builds only what differs, and
what a run left there, changed or untracked, is removed first. One
run with a tip at a time holds the run's own checkout, by a lock
on `writers-gate.held` in that checkout's git folder, wherever
either keeps its targets: taken before the head is laid, kept
until the run ends and handed to no program a step starts, so one
a test left running holds nothing. A fetch is handed it closed as
well: git may leave a fetch's tidying running, which until the
change after 10 December 2026's sixth could so hold a checkout past
its run's end. What else is no step is handed it and ends with the
ask: each asking of git but a fetch, of main's gate, of `nix log`
and the Mac's own of nix. The file is opened without emptying it,
and a link or a pipe of that name is refused: a pipe's open would
wait without end, and did until the change after 10 December
2026's fifth. A
second run with a tip in the same checkout would lay its head and
its tip from under the first one's steps, so it ends `no-tip`
before it lays either or runs a step, and is laid again; a run
with no tip takes no hold and lays its head as it always did,
under a run with a tip too. Two checkouts that keep their targets
in one folder still share the head's folders there, clippy's, the
Mac's and a no-tip run's tests', where cargo may take one's build
as the other's as it could before this; a land is judged by
neither, its clippy being the tip's check in nix's sandbox. The
tip must hold the head, and the log says how far it holds main and
how many commits main as fetched has gained since: a tip made on
an older main tests the head on that one, and is not refused for
it. A tip that doesn't hold the head ends the run 1, and one
that can't be had or laid ends it `no-tip`, before a lint or a test
is run for the one and before a test for the other. With no tip the
tests run at the head, the log says that what main gained since the
head was cut is not run against it, and such a run lands nothing.
The lints, the counts, clippy and red-first read the head either
way, and so do the tests in nix's sandbox where they are owed.

## The Mac's Type-Check

The Mac's type-check is `cargo check` of the library, the command,
every test program and the benches for aarch64-apple-darwin, on
Linux. Nothing is linked, no test is run and no C is compiled, so
what passed it is type-checked for a Mac and never built for one.
With a tip, where main's gate names `mycelium-type-checks-for-a-mac`
among the checks a merge waits for, that check does it at the tip and
this step says so in one line and isn't run. Where main's gate
doesn't, the step reads the tip's tree, laid beside the checkout,
since that tree is what lands. With no tip it reads the head. The
Mac's standard library is read out of the Mac's own rustc of the
nixpkgs the tree locks, fetched from the cache and never run. Where
the cache lacks it, where the tip's tree can't be laid, or where the
dev shell's own rustc doesn't say where its library is, the step is
NOT RUN, says so in a line opening `MAC NOT RUN`, and the run goes on
without it: that is a fault of the room and no red of the head. One
build script asks a C compiler for the Mac's NEON code, and two
programs that only write an empty file stand where it asks for a
compiler and an archiver: a type-check reads the work of neither.
