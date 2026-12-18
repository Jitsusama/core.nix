# Testing

Checks are for the loop of making a change: each one has to tell whoever is
changing core.nix something they need to know, quickly, and something no
cheaper check already tells them. A check sits in the `checks.nix` of the
folder it proves something about, a module's, a hardware model's or a
tool's, and those about the repository as a whole sit in `tests/repository/`
and `tests/rules/`. [`checks.nix`][1] at the root gathers them and names the
virtual machine tests not yet in an area. Nothing runs on a
schedule but the net under main, which runs each merge's VM tests after it
lands, as The Net Under Main below says.

## The Loop

The commands are in [AGENTS.md][6]'s Commands, kept there alone so the two
can't drift. While editing, a change is proven by the cheapest checks that show it,
which [AGENTS.md][6] lists by kind of change, and a VM test only by the
subtests it touches. `changed-checks`, in the dev shell, finds them all: it
evaluates every check at the change's merge base with origin's main and in
the working tree, and names each whose derivation was added, changed or
removed, or no longer evaluates. A check whose derivation is the same
proves what it proved before, so only the others need building, and it
builds them, all but the VM tests, which `run-subtests` takes a piece of
and `merge-net needs` names where one runs whole before a merge.
A run that builds evaluates the tree with every read of a built path
refused, since a check that asks a package's output anything while it is
evaluated, as `builtins.pathExists` of a file in it does, has Nix build
that package inside each evaluation, before anything is compared: with
two such checks one round of the net spent 1343.6 s evaluating on 7
December. A read the base holds among the same checks is said and left,
as it is no part of the change; any other fails the run, with Nix's trace
of the file and line that read it, and the check looks at the built file
in its own build instead. A run that only names what moved, as the net's
is, refuses nothing, so a read that reached main costs a round time and
never stops it.
`--build` adds every VM test the change moved, which no gate asks for, so
it says how many before it sends them: on 6 November one run for a change
to the shell alone held every VM builder for 66 minutes. A named check
proves nothing until it's built:
core's main broke on 30 October on a change whose run named checks and
built only some, and `--name-only` is for naming alone. With no
`--system` it compares the system with the most checks, since core holds
its checks about checks on Linux alone, and that change's run, on a Mac,
compared only the Mac's. No change needs `nix flake check`, a
`flake.lock` one included, which `changed-checks` and `merge-net needs`
read as any other: on a machine shared with other work, a whole run is what
makes the loop slow, and the load it adds is what makes VM tests time out.

`nix fmt` lints as it formats, at each linter's strictest, test code
included: ruff with every rule and mypy `--strict` for Python (`ruff.toml`,
`mypy.ini`), shellcheck for shell with the optional checks no script
breaks, following what each script sources (`.shellcheckrc`), luacheck for
Lua, each file read as the
Lua of the program that runs it (`.luacheckrc`), biome with every rule that
fits for the JavaScript QML imports (`biome.jsonc`, read through
`modules/treefmt/qt-javascript-lint.sh`) and, formatting it too, for
Node's `.mjs` tests and pi's TypeScript, and for JSON, taplo for TOML, rumdl for
Markdown (`.rumdl.toml`), zsh
itself for what it can't parse, since nothing lints zsh further, statix and
deadnix for Nix, and the `formatting` check holds the repository to it.

Two linters run in checks rather than `nix fmt`, since each needs what a
build brings. clippy reads every crate and single-file program with its
pedantic group on top of its defaults, less three lints about a published
library's API, as `lints` in `modules/clippy/clippy.nix` says; `clippy.toml` holds
its settings, and the `-passes-clippy` checks hold the code to both, which
a bare `cargo clippy` doesn't. qmllint reads the account's desktop and the
greeter (`quickshell-passes-qmllint`), and each offscreen check's own
folder, its cases and stand-ins included, before running it
(`tests/lib/shell-folder-lint.sh`). A finding that's right as it is says so
where it is, with its reason: `#[expect(..., reason = ...)]` in Rust, a
`biome-ignore` comment in JavaScript, `qmllint disable` in QML. clippy and
Biome refuse theirs without one, and `every-suppression-says-why` holds the
rest: a `# noqa`, `# type: ignore`, `# shellcheck disable=` or `qmllint
disable` says why after the codes it names or in a comment just above.
Those before the rule wait, counted by file, in
`tests/rules/every-suppression-says-why-waiting/`, where a count only
falls.
shellcheck's four optional checks that find faults but that many scripts
still break, for a hidden failure, a `set -e` turned off, an uppercase
variable nothing sets and a `case` with no default, run in
`every-script-meets-shellcheck-at-its-strictest`, whose findings wait by
script in the same way. Two more stay off, as `modules/treefmt/treefmt.nix`
says why: braces on every variable and `[[ ]]` for every test.

`nix flake check` runs every check, but Nix reuses any check whose inputs
didn't change, so a change pays only for the builds it can affect. It still
evaluates every check, and that is what a whole run costs: on 2026-10-25 the
305 checks took 1,006 s to evaluate uncached and 771 s from Nix's
evaluation cache, on a 16-core laptop busy with other builds, and one run
held 24.5 GB. `changed-checks` keeps the base's derivations by commit, so
once a base is kept a comparison pays for one evaluation, the working
tree's: 461 s on 2026-10-26, against 1,373 s and more for one that had to
evaluate a base that had just merged. `changed-checks --keep-base` keeps a
commit ahead of time, so a branch rebased onto it pays for its own tree
alone; it goes only to a builder already standing, never asking for one,
and keeps it on this machine only with `--here`. And
`changed-checks keep-main`, a service beside the net, does it for each
head of main once it has stood 30 s, copied to each other builder that
takes whole runs and each lender `NIX_OFFLOAD_KEEP_ALSO` names, and again
on each builder lent afresh, which starts with nothing kept: on
2026-11-05, before it ran, 42 of the lent builder's 105 runs evaluated
their base first, a median of 444 s, and a replay of that day's heads had it sparing 29 of
them. With `--here` it keeps each head on its own machine instead, for
one that builds for itself with no builder lent, in one of the four
turns nix-offload gives its gates there, and keeps nothing on a machine
that doesn't: on 2026-12-05 the first gate to meet a new main on such a
machine spent 965 of its 2,142 s evaluating it. Beside a gate on its
machine a keep evaluates one chunk of each kind at a time, since on
2026-12-07 one that went eight at once beside two gates took a room to
its memory limit; it keeps its full pace for a gate that waits for the
very head it evaluates, and what it began before a gate started goes
on. Machines that take gates and lend each other nothing share a keep's
record through a folder: told one by `CHANGED_CHECKS_SHARE_TO`, a keep
lays there a mark as it begins and each record as it stands, for whatever
reaches those machines to carry to each one's `~/.cache/changed-checks`,
and a gate on a builder whose base has that mark there waits for the
record beside its tree, up to 8 minutes from the keep's start, rather
than evaluating the base: in one hour of 2026-12-16, 37 of 48 gates on
nineteen such machines evaluated a base, 381 s of one gate's 851 s. A
keep that fails takes its mark away, and a gate that waits stops the
moment its mark is gone or its own tree fails; a keep that is killed
leaves the mark for those 8 minutes, and `CHANGED_CHECKS_COMING_WITHIN`
sets another time in seconds, 0 for no wait. A gate reads a base's
derivations alone, so a keep told `CHANGED_CHECKS_SHORT_KEEP=1` keeps
those and ends, tracing nothing of what each check read alone, which
only a later keep carries from: on 2026-12-16 a keep that carried took
646 s, 252 s of it the derivations, while main landed a head each 100 s,
so one keep that traces runs beside short ones for each head. A gate whose base no
builder keeps yet, `nix-offload there
--changed`, checks the change replayed onto the newest main one keeps,
where main moved nothing beside it between the two, and runs it again on
its own base when that fails. So a change meant to fail, a test's red run,
pays for two runs. It evaluates a chunk
of checks for every 2 cores and 6 GiB free, from 2 to 8 at once, and on a
builder up to 24 for the cores its load leaves idle, since one
kept under 2 of 16 cores busy: on 2026-10-26 a working tree took 324 s one
chunk at a time, peaking at 5.8 GB, and one a few commits later took
157.5 s two at once, peaking at 10.8 GB. On 2026-11-05 the lent builder,
32 cores with 125 GB nearly all free, took a median of 8 minutes a side
two at a time, four fifths of each run. On a builder made for the run a
base not kept yet is evaluated beside the tree's ordinary checks, the two
sharing the chunks one evaluation takes there, so a side that waits or
ends leaves its places to the other: on 2026-12-06 a train's run waited
417.2 s for its base before a tree of 693.7 s. The base's chunks go
first from when its names are asked, as every other run with that base
waits on its lock, and once one of them fails the tree begins no more. A
clean tree that holds
its base's tree has the base first, as it then evaluates nothing. Each run
adds a line to `~/.local/state/changed-checks/runs.jsonl` saying what each
side's evaluation took, chunk by chunk, what it named, what its build
took, and what the two sides held and how long the tree waited for its
base where they went side by side, so these
times are read from the runs rather than measured once. The line holds
how the base was got too, as `rung`: `kept` here already, `came` from
another machine after a wait, `carried` from the record of a head of
main it came after, or evaluated `whole`, with the seconds that took,
any wait before it apart, and of a carry the head, how many files back
it stood and how many of the base's checks were left to evaluate. The
run says the same on a line of its own as the base is got. A build that
never began, because what answers to `nix` on the machine ended 75
having run nothing, is no build's end: the run ends 69 saying so, fails
no check and keeps no pass, and its line holds `unbegun`, the checks
asked for and the seconds waited, where `built` would be. It never ends
75 for that, which a run's sender reads as a run nowhere took. A check
main quarantines whole blocks nothing so, as when it fails, and a run in
which a check failed or stopped evaluating stays failed. The line and the
run's closing words also say how many seconds old the tree's last commit
was when the run began, `aged`: for a gate at a committed head, the wait
from its last commit to the gate's work. The run begins once it has its
turn, so a wait for another run on the machine is in the age and not in
what the run took. Every kind of run says it, so a second run of one
head says a larger figure, a merge of main taken in begins it again, and
a tree sent to a builder with changes not committed says the age of the
commit made to send it, a few seconds. It is a figure to read, as true
as the commit's date and two clocks, and nothing decides by it.

Wherever nix-offload can send it, the whole run leaves the machine, since
each evaluation holds gigabytes and several cores beside the person's
work: on 2026-10-30 every session changing core evaluated its own, a
steady part of a load of 92 to 96. `nix-offload there --changed` sends
the tree to the lent builder, which runs the commit's own changed-checks
and builds what it names, or to the second lent builder when the first
doesn't answer, waiting for one to stand again while a lender runs, or
else, with none running, to the first machine in
`jitsusama.nix-offload.evaluators` that answers and takes the
repository's GitHub owner, which only evaluates, and what it names is
built as any `there` build is. The far side keeps
each base's derivations as a run here would. A `--base` goes with the
run as its merge base's commit, which the far side has from origin's
main. `--here` runs it on this machine, as does a base whose merge base
origin's main doesn't hold, a change to a tracked file not yet
committed, since the far side checks a commit, or nowhere taking it
while no lender runs. While one runs and nothing takes the run, it ends
saying so, rather than evaluating here. With none running and nowhere
taking it, a run without `--here` runs here only while CPU pressure over
a minute is under 15%, and otherwise fails saying to run it again; the
net tries its round again two minutes later. On 2026-11-07, with no
builder answering, the net's evaluations and a session's ran here at up
to 6.3 GB each, and held CPU pressure near 70% with Joel at the machine.
The net's runs pass `--first`, which `nix-offload there` marks so a builder
lets them into a free turn or one of two it keeps for them, ahead of
sessions' runs waiting: on 2026-11-08 the net's comparison waited an hour
behind sessions' gates and tested nothing. Only the net's own unit,
`merge-net.service`, may ask; anyone else's `--first` is said and dropped.

A check that passed at a commit isn't built again there, wherever it would
go: each builder nix-offload lends starts with an empty store, so a check
built again on the next was paid in full (716 s, then 790 s, for one on
2026-11-03). nix-offload keeps each check `there` built that passed, and
each `there --changed` run that passed with what it named, by commit, in
`/var/lib/nix-offload-passed/<commit>`. A keeper of its own, run as a
system account through a socket only the person's account reaches, alone
writes there: it adds whole lines and forgets one commit's record when
asked, so no session can remove or rewrite what passed, as one stray `rm`
did to every gate's record on 2026-11-11. A record untouched for 30 days
ages out. Where no keeper is installed, the records stay in
`nix-offload/passed/<commit>` under XDG's state folder. The same run again
at that commit says what it named and builds nothing, and one asking for
more tells the far side's changed-checks which checks passed, as
`CHANGED_CHECKS_PASSED`. `run-subtests --there` with the same words at that
commit runs nothing and copies the pictures from where the last run put
them, while they're still there. A failure, any other build whose output is
wanted back (`--apply`, `--out`, `--print-out-paths`) and anything but a
check are never kept. `nix-offload passed forget <commit>` has it all built
again.

A run that builds Intel Linux's checks itself leaves some unbuilt for a
change to mycelium's crate: those `tools/merge-net/left-to-the-gate.txt`
names at the change's merge base, which build the crate again to run the
tests its writers' gate runs at the head. It leaves them where the tree is
its commit and the change moves a path under `mycelium/`, none of them a
`Cargo.toml`, `Cargo.lock`, `build.rs`, toolchain file, `.cargo`
folder, Nix file or file of `mycelium/nix/`, and adds or removes no line
holding `cfg(`, `cfg!(` or `cfg_attr(` in the crate's Rust other than
`#[cfg(test)]` alone. A path the change moves outside `mycelium/` keeps one
of them built only where it reaches what that check's evaluation read, by
the record kept of each check's reads at the head of main nearest the
change's base, judged over all that moved since that head: a page or a list
no test reads keeps none, and a crate the tests build with, an input of the
lock's they read, or no record to judge by, keeps it built
(`tools/changed-checks/src/left/reach.rs`). The gate's run is a dev build,
so what only an optimised or a static build shows is found on what merged.
A change that moves nothing compiled under the crate's folder, as a page, a
note or a list does, is let off the library's tests at that gate
(`mycelium/scripts/writers-gate-left.sh`), so the checks left for it first
run on what merged, and a red there is one revert by its writer.
It says
which it left in a line opening `changed-checks: left to the writers' gate:`,
names each as `left` where it names what moved, and keeps their names in its
line of `runs.jsonl`; nix-offload keeps no pass of a check so named. Any
other change has them built, with why said. `merge-net ready` holds such a
change to its gate's pass (`docs/net.md`), and the checks are built on what
merged (`tools/changed-checks/src/left.rs`).

Where such a run must build them, it builds the tests in a debug build
alone: each check `tools/merge-net/left-to-the-merge.txt` names first on a
line at the change's merge base, the optimised tests and the static ones, is
left to the main that holds the merge, and the line's second name, its twin,
is built. Not for a change that can part one build of the tests from
another: one that moves a `Cargo.toml`, a `Cargo.lock`, `flake.lock`, a
`build.rs`, a toolchain file, a `.cargo` folder, a Nix file under
`mycelium/` or a line of conditional compilation in the crate's Rust, or
the list itself, has each of them built, as has a tree that is no commit and
a check whose twin the run leaves to the writers' gate. The run says each
check it left so in the line it says one left to the net by, and why where
it builds one all the same. The net builds such a check at the main that
moved it, which is where a fault only an optimised or a static build of the
tests shows is found at each main, and is the merge's writer's to take
back. The set mycelium's keeper lays builds it too, at the newest main that
moved the crate, which may hold several merges
(`tools/changed-checks/src/left/merge.rs`).

A run that builds and no VM test, as a gate before a merge, begins its
build once the ordinary checks are evaluated and compared, and ends when
its longest chain of builds does. The checks whose builds are long,
which `tools/changed-checks/built-first.txt` names with what each took,
are evaluated first where the change reaches them, and those of them
that moved begin building at once, while the rest evaluate; what the
rest moved is built by a second build, and the two are judged and noted
as one. It says which it began so in a line opening `changed-checks:
builds`. On 2026-12-16 a gate that moved mycelium's crate began its
build 315 s in, and the lint, the type-check for a Mac and the package
it then waited 300 to 370 s for had been evaluated minutes before. The
list names, too, the longest of the checks every change moves: the
formatting check and the shellcheck rule, 133 s each at the median on
2026-12-17, two rules that read every source, and `commands-agree`,
which waits on every command's package. A gate began those only once
its ordinary checks were evaluated, a median 219 s into 21 gates of
one machine that day, so none ended sooner than about 135 s after;
listed, a run began them 50 s in. Only a run that has its base
before it evaluates its tree builds so, since a check is built only
where it moved from the base; the list judges nothing, and a tree
without it builds as before
(`tools/changed-checks/src/ahead.rs`).

A run that builds leaves unbuilt, whatever the change moves, each check
`tools/merge-net/left-to-the-net.txt` names first on a line at the change's
merge base, and builds the line's second name, its twin, in its place where
the change moved it. The first such check is the launcher's cases on niri
over the mycelium a machine takes,
`an-agents-return-does-its-harmless-act-on-niri-as-shipped`: a gate gives
those cases a dev build of the same source, which is ready minutes sooner.
The run says each it left in a line of what it prints, opening
`changed-checks: left to the net at main:`, names it as `left`, and
`merge-net ready` says the line again with its yes. A change that moves the
list has each check it names built in its own gate. A run that only names
leaves nothing, so the net builds the check at each main that moved it, which
is where a fault only the release build's optimising shows in those cases is
found, minutes after the merge (`tools/changed-checks/src/left/net.rs`).

A build with `--apply` that runs here, as `run-subtests --there` does where
no builder is lent, reads a git tree's folder as git tracks it, as `nix build
FOLDER#x` does. So a flake's folder or a file git doesn't track isn't read:
`git add` it, or ask for the folder as `path:FOLDER`, whose copy holds all of
it and whose pass is never kept. A folder asked for with a query of its own
(`FOLDER?rev=...`) is read as written and keeps no pass either, since it may
name another commit than the tree's. A run of checks or subtests that keeps no
pass for either reason is built again each time, so it says why when it passes.

A build here reads the tree's files as they stand when Nix starts, while its
pass is kept at the commit the run began at. So a tree whose tracked files
move while it builds here keeps no pass, and the run says so. A pass is kept
for a tree at its commit: commit what changed or put it back, then run it
again. A lent builder is sent the commit, whatever the tree does meanwhile.

`--keep-going` lets every check finish when one fails, so the run names all
the failures rather than the first. Determinate Nix needs it besides: when a
check fails while others are still building, it cancels them and then aborts
on an assertion (`buildResults.size() == toBuild.size()`) before naming the
check that failed. A change to the boot path reruns the install test; a change
to a theme reruns the programs that read it and the desktop test.

To try a change on a real machine, build it from its repository with core
pointed at the checkout, and switch to it once it builds:

```sh
nixos-rebuild build --flake .#<machine> --override-input core path:$HOME/src/core.nix
```

Nothing else runs them: there's no CI ([0012][7]). A machine repository can
pin a branch's commit as soon as it's pushed, and pull requests merge with a
merge commit, so that commit stays on main.

## The Net Under Main

A change merges once the checks `changed-checks` builds pass and
`merge-net ready` says it may, and the VM tests it moved that needn't stand
before the merge run after it, by the net that follows main. What stands
before a merge, how `ready` judges a head, what the net runs for each merge
and how a round times, trails and settles its tests are in the net's own
page, [net.md][9]: a change to the net then moves no page every other
change moves too.

## The Pyramid

From the bottom up, each tier costs more than the one below and has to show
something it can't.

What each check proves is written in [`check-descriptions/`][8], a file named
for it, and carried in its `meta.description`, so the list is one query away:

```sh
nix eval --json .#checks.x86_64-linux --apply 'builtins.mapAttrs (_: check: check.meta.description)'
```

At every tier, a failing assertion says what was wrong. Where the language
shows what each side held, as Rust's `assert_eq!` and a Python comparison
under pytest do, nothing is added; where it can't, as with Rust's `assert!`
and a Python `assert` of anything but a comparison, the assertion carries a
message saying what was expected. `every-assert-says-what-was-wrong` holds
it, and those before the rule wait, counted by file, in
`tests/rules/every-assert-says-what-was-wrong-waiting/`, where a count
only falls.

### Promises

Read from evaluated machines, without building them. They catch an option
that changed meaning, a role that brings what it shouldn't, or a setting that
quietly stopped holding.

### The Desktop's Logic

Run in Qt's own JavaScript engine, the one the desktop runs it in, over cases
written beside the shell in `modules/quickshell/tests/`.

### Examples

Whole machines that use core only through its outputs, as a machine
repository does. Between them they import every role and the Dell's
hardware, so a module that sets an option that doesn't exist, or relies on
one nothing brings, fails here; the Surface's hardware is evaluated by its
own checks.

### Programs

The real program reads the files an account gets, because a program that
can't use its configuration usually falls back to its own without a word.
The kernel checks build only its configuration: the patched source, run
through Kconfig, which drops a setting whose dependencies aren't met. [The
kernel guide][2] says what that catches.

### macOS's Own Tools

A darwin build puts stdenv's GNU coreutils, findutils, sed and grep first on
its PATH, so a check of a script a Mac runs tests GNU's tools in place of
macOS's, and a flag or a locale only GNU's take passes there and fails on
the Mac. A check of what a Mac runs uses `macosTools`, under `onMacos`: it
runs the script with macOS's folders alone on its PATH, so a tool macOS
lacks isn't found, under the UTF-8 locale a Mac's terminal runs, with
nixpkgs' bash rather than macOS's bash 3.2.

It builds outside the build sandbox, since the sandbox hides those folders.
A Mac whose sandbox is false or relaxed builds it; on one whose sandbox is
true the build fails, rather than run with GNU's tools. Outside the sandbox
the script sees the Mac's files and network, so a check writes only to
`$TMPDIR` and `$out`. Nothing of macOS is in its hash, so a pass stands for
the macOS that built it until the check changes or is built with
`--rebuild`. `a-mac-check-runs-macos-own-tools` holds the helper to it:
there, a tool only GNU has isn't found, and macOS's tr refuses a byte that
isn't UTF-8 unless `LC_ALL=C` is set.

### The Desktop on niri

The account's desktop files and its real niri configuration, run on a real
niri nested in a headless sway drawn in software, inside the build sandbox
(`tests/lib/nested-niri.sh`), in seconds rather than a machine's minutes. It
proves what the desktop does on niri that needs no system service: a surface
landing as niri's layer, what a bind's command does. It asserts through the
desktop's reports and `niri msg`, never pixels. `the-notices-land-on-niri` is
the first. Since nothing types there, Joel is away as soon as the desktop's
idle time passes, which `the-notices-wait-while-joel-is-away` uses. What
another of the account's programs keeps in a file, the check writes there
itself, as `the-notices-wait-out-a-call` says a call is on.

The launcher is typed into there: wtype's keys reach the surface holding the
keyboard, the launcher's, so a case that only types and reads the launcher
runs on the account's whole shell, through pytest, with
`modules/quickshell/tests/launcher_on_niri.py` keeping the desktop test's
helpers' names. `the-launcher-answers-whats-typed-on-niri` is the first, in
seconds where the same cases took minutes in
`vm-desktop-launcher-finds-by-name`.

A terminal is typed into there too. `portal-takes-keys-in-kitty-on-niri`
opens the portal in the account's kitty, with its own configuration, and
types with wtype, Shift+Escape with Shift held as a keyboard sends it, and
turns the pointer's wheel over it with wlrctl, so what kitty makes of that
chord and of the wheel and what it passes on from the program inside it
are held as Joel meets them, where the portal's own tests type
through a pseudo-terminal. It asserts through niri's windows, the desktop's
clipboard and the text kitty says its screen holds, and waits on that text
before each next key. Its output is the screen after each step, a picture
each, kept for a person to look at; no step is held to what one shows.

Two things a nested niri can't do, so they stay in a machine. Nested, niri has one
output that never goes, so screens coming and going need a VM. And keys
typed there with wtype never reached niri's binds, so a check runs what a
bind runs rather than pressing it. A case needing the machine's battery,
lights, services or other programs needs a VM too. Little there ends Joel being
away: sway's cursor moved and a virtual pointer through `wlrctl` both left
niri idle, and a key typed with wtype on niri's own display is a program's to
niri, which wakes no idle seat for it (`programs-wake-no-idle-seat.patch`).
A key typed on sway's display reaches niri as its own keyboard's and does
wake it, which is how a case presses a key that must count as his
(`Shell.press_as_him`, as the margin cat's cases wake the cat); what else
coming back takes still needs a VM.

### Timing the Launcher

Every launcher change quotes its openings' presented time, from the ask to
the frame niri presents, the same way on both sides. The lab is the `lab` of
`the-launcher-opens-on-what-it-kept-on-niri`, which no gate runs
(`modules/quickshell/tests/launcher-lab-on-niri.py`). After one untimed opening, which pays a
fresh niri's first blur as his never does, it opens home and every chord's
place in turn from shut, once home is kept, round after round, and prints each
opening's presented time, whether it was kept, and the rows it made, then
each place's median and p90. Each place's line splits that time at the
shell's swap of its frame: the shell's part, from the ask to the swap, and
niri's, from the swap to the presented frame. The test niri draws on the
processor, and once held about half its frames some 150 ms past the swap.
On a loaded builder home's own part stayed at 6 to 9 ms while niri's ran 30
to 160, moving 40 ms or more between runs with nothing changed
(2026-11-11). So a change that moves only niri's part didn't move the
launcher, and a change to the launcher is read in the shell's part.

A side is one run, its round count and a tag naming the run, so each run
builds anew:

```sh
nix-offload there -L --apply 'd: d.overrideAttrs { LAB_ROUNDS = "10"; LAB_RUN = "after-1"; }' \
  . checks.x86_64-linux.the-launcher-opens-on-what-it-kept-on-niri.lab
```

`LAB_PLACES` narrows it to some places. The builder's load moves these
figures more than most changes do: one run on main gave a median 56 ms for
Windows on a quiet builder and 126 ms on one waiting on its processors 59%
of the time (2026-11-11). So the sides run one at a time, never at once,
alternating, before, after, before, after, two runs a side, 20 openings a
place. A pair is compared only when both ran on the same builder, as each
run's `building on` line names it. The lab gives the change between sides;
what Joel feels is read from his machine's journal, `launcher: opening
presented N ms from the chord`, after the switch that carries it.

A step into a place is timed beside them by `test_each_step_is_timed`, run
alone with `PYTEST_ADDOPTS = "-k each_step"`: it opens home, types each
place's name and steps in with Return, round after round, and prints each
step's presented time with its own line from the shell, which splits the
step's showing into the rows new to the list and their laying out.
`LAB_STEPS` names the places, by the names home lists them by, and
`LAB_WINDOWS` how many windows are open. Over 40 windows, laying out the
new rows was most of a step's showing: 10 to 49 ms into Windows' 39 rows
and 37 to 93 ms into Emoji's 1914 (2026-11-11). `LAB_PROGRAMS` installs
that many programs before the shell starts, none unless given, since the
lab's Programs otherwise makes 3 rows new to Joel's 21. Given 21, its step
made 24 rows new, laid them out in 3 to 5 ms and was presented in a median
38 ms, p90 67. Without #4615's telling rows their place before laying them
out, as Joel's shell ran on 13 and 14 November, it laid them out in 3 to 7
ms where his took 5 to 13 for 21 (2026-11-15), so the count of rows alone
isn't what his step spends.

A place's updates are timed by `test_each_places_changes_are_timed`, run
alone with `PYTEST_ADDOPTS = "-k changes_are_timed"`: it steps into each of
`LAB_WATCHED` (Machine unless given) round after round, holds it open
`LAB_WATCHING` seconds (20 unless given) while its daemon changes it, and
prints the line the shell says as it closes: how many changes were
presented, in what time from their line, and a median of each part, before
the shell heard it, in the shell, and from its frame's start. So a change
to a row's update path quotes that line before and after without a switch.
Machine's spent 2 ms before the shell, 5 to 7 in it and 5 to 27 from its
frame's start over eight rounds (2026-11-11).

Changes under typed words are timed by the keys lab given `LAB_CHANGES`:
each round it opens a window holding the first of `LAB_WORDS` in its
title, opens home, types the word, has the window take that many new
titles while the word is shown, and prints the shell's line for the
changes in Windows as it closes. Each is a refresh of what's typed, which
Joel's journal put at 17 to 35 ms in the shell before #4851 kept a row
found alike as it was. After it, 8 titles under "meet" spent a median 6
or 7 ms in the shell and 4 or 5 waiting on the pace, over four rounds
(2026-11-15). A full match over his 423 choices is 3 to 7 ms of a first
letter, so looking through fewer of them can save no more than that.

A drawer is timed by `test_each_drawer_is_timed`, run alone with
`PYTEST_ADDOPTS = "-k each_drawer"`: it steps into Machine and into
`LAB_DRAWN` (Memory unless given), walks its rows down and up by letter,
round after round, and prints each drawer's presented time from its key and
how it came, then the median and p90, how many were never said, and how many
keys showed another row's drawer first. So a change to how a drawer reaches
the shell, as one served apart from its row does, quotes it on both sides.
`LAB_DRAWN_IN` names the place stepped into instead of Machine, and an empty
`LAB_DRAWN` walks that place's own rows: Programs' with `LAB_PROGRAMS = "21"`
times each program's drawer, as Joel's downs onto Slack and mpv waited on.
`LAB_DRAWN_WINDOWS` opens that many windows before the walk, none unless
given, titled Drawn N and then `LAB_TITLED`, which holds no apostrophe, so
Desktop's Windows names as many, as long, as Joel's Runs do. Each line splits
its time as the shell said it. A drawer slow enough for the shell to say it
in the journal, past `FELT_MS` in `launcher/Trials.js`, has a
`lab-drawer-took` line before its own, saying what its making spent, as the
shell split it. Over 76 drawers, 58 came in
the key's own frame in a median 14 ms: 6 until its frame began, 1 to its swap
and 6 after it. The 18 that came the frame after took a median 32, 18 ms of it
after the swap, niri's part. Another run on another builder presented a median 40,
all the frame after (2026-11-15).

Going into a drawer is timed by `test_going_into_a_drawer_is_timed`, run
alone with `PYTEST_ADDOPTS = "-k going_into"`: it steps into `LAB_INTO_IN`
(Desktop unless given), down to `LAB_INTO` (Emoji unless given), then goes
in by Ctrl+W l and out by Ctrl+W h, round after round. It prints each going
in's presented time from the key, the shell's share to its swap and how many
lines its frame laid, then the median and p90. `LAB_DRAWN_WINDOWS` opens
windows first, as for the drawer walk. With 80 open, going into Emoji's
1,914 names, in 1,833 lines laid whole first, took a median 558 ms and a p90
624, 536 of it the shell's to its swap. Laying only its 37 lines that show, the rest after
the frame, took a median 81 and a p90 99, 11 of it the shell's (2026-11-19).

A key typed just after going in is timed by
`test_a_key_after_going_into_a_drawer_is_timed`, run alone with
`PYTEST_ADDOPTS = "-k key_after"`: it types j in the chord's own `wtype`,
`LAB_INTO_AFTER` ms after it (0 to 480 unless given, a round each), and
prints j's time to its frame from going in, less that wait, and the shell's
own share, from hearing j to its swap. With 80 windows and the rest of Emoji's
run laid whole in one go, j took a median 827 ms and a p90 1,050. Laid a part
a turn off the screen and shown in one frame, with only the parts near the
view drawn, it took a median 89 and 128 ms in two runs of 16 (`LAB_ROUNDS`),
the shell's share a median 18 and a p90 95 (2026-11-19). The rest is the wait
before the shell hears j and niri drawing 80 windows in software after its
swap, both swinging with the builder's load. A j typed with the
chord waits on the going-in frame itself, 87 to 137 ms there even with nothing
laid past what shows. While the margin cat moves, its frames keep niri drawing
too. Each frame the shell is asked for while the rest is laid costs a key
behind it niri's next, so nothing the launcher's report reads moves with each
part.

A key is timed by `modules/quickshell/tests/launcher-keys-lab-on-niri.py`, the
`keys-lab` beside it. It opens home round after round and types each of
`LAB_WORDS` (Joel's `meet` and `om` unless given) a letter at
a time, each once the one before is shown, and prints each key's line as the
shell says it, then each part's median by key. The line splits a search's
time before searching by what it set, and its rows by matching, ordering,
making and spots, with how many choices were looked at, so the part a key
spends on more than its letters is named. Its sides run as the openings'
do. Its caret is Joel's, where the other launcher checks hold it steady,
since what the caret draws while he types is part of what a key waits for.
While it faded from each key on, the shell drew every frame and a key
waited for niri's frame callback: a median 21 ms for its frame in the lab,
36 to its frame in all, and 7.5 against 2 for Joel's keys. Resting lit for
a fade after each key, it waited 1, 16 to 18 in all (2026-11-17). A run given
`LAB_PROFILE = "1"; QS_GIVEN = "--debug 3768";` holds Qt's
profiler on the shell and prints the bindings, handlers and functions that
took the most of their own time in the launcher's searches and in each of
their parts, before, lists, rows and answers, as the key's line splits them.
The profiler is asked for its trace while the shell still runs, since a
shell stopped as it records sends none. Given `LAB_STEP`, a place by name,
it steps into it from home after each round's words, and given
`LAB_PROGRAMS`, installs that many programs first, as the lab does; a
step's showing is profiled apart as `search-step`, from when it lives its
rows on, and said by whole time too, so what calls the dear functions is
named. Into Programs with 21, about half its showing was the selection
asked whether its acts lie on its row, each time making its whole step
(2026-11-15). `LAB_NAMED`, desktop ids and names such as
`google-chrome=Google Chrome`, installs those programs too, each with two
actions, so a page a provider keys by its id is there, and
`LAB_STEP_KEY = "tab"` steps in as Joel goes into a program's page, where
Return would start it: Chrome's page stepped in at 11 to 20 ms with its
three rows (2026-11-16). A named program joins home's rows for the words
typed, so those keys' medians aren't comparable with a run without it.
Given `LAB_BACK` too, it steps back out of that place with - each round
and prints that step's line; without `LAB_STEP` it refuses to run.
`LAB_CHORD`, a place's name as its chord asks
for it, such as `windows`, opens that place from shut each round and steps
out of it to home with nothing typed, as Super+Tab then - does. Each
round prints the opening's own line as `lab-into`, what its thread ran,
waited and slept of its working among it, and the step out as
`lab-chord`. `LAB_CHORD = "home"` opens home by the shell's toggle and
closes it, as Super does. Each of those openings opens on what home kept,
since the lab waits for home to be kept before its first, so
`LAB_WHOLE = "first"` restarts the shell for each round's opening of
home, after its words, so that opening is whole until home is first kept.
One that opened kept fails the run, and the first word is then typed
untimed again, so the next round's keys run on a warmed shell, as
without it. `LAB_WHOLE = "kept"` restarts the shell the same way but
opens home only once the shell has warmed, kept it and rested, as the
first opening after a switch does, and asks the shell nothing more
until that opening has said when it was usable; with
`LAB_HEARD = "opening usable|the first since the shell started"` each
round prints that first opening's two lines. One that wasn't kept and
the first fails the run. Either refuses to run without
`LAB_CHORD = "home"`. Profiled,
each opening's `toggled()` call is split where `openWorkDone` returned,
as `whole-first-working`, `whole-working` or `kept-working` and the
matching `-settling`, so what settling spends is named by place. Only the
whole halves name it: a kept opening turns `opening` before its work is
done, so what hears that counts as working, and `kept-settling` holds
little more than what follows the call. The wait its line names before
the shell heard its frame swapped is `-unheard`, but only where the trace
holds the line's text, which these traces didn't, and the lab's openings
waited 0 ms there anyway (2026-11-28). `LAB_TRACES` prints each trace
too, packed as `lab-trace` lines before any is read, so it can be read
again once the run is gone; it refuses to run without `LAB_PROFILE`. A
trace that won't parse is said as `lab-profile unread` with why, and the
rest are still read. Each search's time before it gathers is numbered on
across the traces, so `before#<n>` is one search. The profiler records no
scene-graph frames, which nothing read. The trace reader's arithmetic is
checked off any niri by `the-keys-lab-reads-its-traces`, and the lab
refuses to profile once a function of the launcher's it reads by name is
gone.
`LAB_WINDOWS` opens that many windows first, so Windows holds some. Those
windows join home's rows too, so the typed keys' medians change with them.
Out of Windows over 10, holding fell from 7.5 to 5 ms once the foot was
fitted once a step (2026-11-18). `LAB_AGENTS` lays that many live
sessions and serves them through the realm's node and the agents daemon,
as Joel's are served, so `LAB_STEP = "Agents"` lays agent rows. With 9,
the step took 18 to 42 ms where Joel's took 59 to 171, and its 9 rows 7 to
20 ms where his took 10 to 37; most of a row was its words laid out
afresh, since a step reuses rows home held (2026-11-20).
`LAB_STEP_BY = "arrow"` reaches the place by arrows from home with
nothing typed, as Joel reaches Agents, whose rows home makes only once a
letter or a step wants them; typed, they're made before the step. With
`LAB_AGENTS`, one session moves before each step, as his do between his
looks. By arrow, each step into Agents then made its rows again before
its frame, "act moved in agents: its own rows", and waited 5 to 9 ms for
it where typed it waited 1; his waited 16 to 25 (2026-11-20). Since a
step no longer makes again the rows it just read, each says "agents said
only what its step read" and waits 1 to 5 ms (2026-11-20).
`LAB_ROWS`, kinds and the rows each made in one of Joel's openings, such as
`applications=14,code=11`, lays as many of each where its daemon reads
it before the shell starts: programs for `applications`, counting the
lab's own 3, and checkouts under the home's `src` for `code`. Each round
with `LAB_CHORD = "home"` then prints as `lab-rows` how many each kind
made from the ask until its line was read, so a kind whose daemon answers
after the frame counts there but not in the line. Joel's openings of
2026-11-27 made 69 rows and settled 100 ms after their work, where the
lab's 19 settled 7 to 31. Of his kinds, `networks` and `machines` can't be
laid, since the links are the build's own and no other node joins a
realm, and `capture`, `swayimg` and `gimp` make their rows as the shell
starts, so a whole first opening makes none of them: with 7 screenshots
laid, Capture made 9 before the ask and none in it (2026-11-28). Each is
refused with its reason, and so is a malformed entry, a kind named twice,
a count below the lab's own, or `applications` beside `LAB_PROGRAMS`.
Whole and first, `applications=14,code=11` made its 14 programs by the
frame and its 11 checkouts after it, the daemon's first read of them
answering late (2026-11-28).
`LAB_COSTLIEST` says how many of the
costliest bindings, handlers and functions each part lists.
Given `LAB_WITHIN`, names of Launcher.qml's own functions split by spaces
or commas, such as `keep pick`, each call of them is profiled apart as
`within-<name>`, the call and what it ran, by own and whole time, so the
function's whole time there says what its calls took. Only what runs
within the call counts, not what it sets off later. A name that's no
function of Launcher.qml's, `LAB_WITHIN` without `LAB_PROFILE`, or
`LAB_PROFILE` with no `--debug 3768` in `QS_GIVEN`, fails the run at once,
since a shell not open to the profiler's port never lets it connect, and
a function never called is said to be. Inside `keep`, the 8 rows "c"
reused cost about 1 ms each at the least, spread over the row's bindings,
Qt laying out its name again the largest (2026-11-17).
The profiler stretches what it times, so a cut's figures
come from runs without it. The home it types into
holds this niri's few windows and programs, where Joel's holds about a
thousand rows, so its rows part runs smaller than his. The lab's shell says
its reports, which Joel's doesn't, and two are said on a key, about 3 ms
of each key's time that his don't spend (2026-11-11): the change between
sides holds, but a key's whole time is the lab's, not his. The builders'
load moves a side's times by as much as twice between runs, so only sides
that ran on one builder, one after the other, are compared.

### Virtual Machines

Each boots a machine under QEMU, which takes minutes, so each covers what only
a running system shows.

While changing what one covers, run only the tests the change touches.
A test's driver builds in seconds once its machines are built; `run-subtests`,
in the dev shell, builds it and runs the tests whose names hold the words
given, with only the fixtures they ask for, in under half a minute for one
desktop test, boot included:

```sh
run-subtests vm-desktop-launcher-moves-windows                   # list its tests
run-subtests vm-desktop-launcher-moves-windows "opens kitty"     # run those named
run-subtests -I vm-desktop-launcher-moves-windows "opens kitty"  # then a Python prompt
run-subtests -K vm-desktop-launcher-moves-windows "opens kitty"  # keep the disks for next time
run-subtests --there vm-desktop-launcher-moves-windows "opens kitty"  # all of it on the builder
```

With `--there`, nix-offload builds the flake's
`legacyPackages.<system>.subtests` for the check and words where the VM
can run, so neither the machines nor the VM are made here, and copies the
pictures back. That build runs `run-subtests --driver` on the check's own
driver. With no builder to take it, nix-offload builds it here; one that
can't take it at all leaves run-subtests to run the driver here.

Each test asks for what it needs, a window or a notice, as a fixture, so it
runs alone. Each run has its own short runtime folder, since the
driver keeps its network switch's socket and the machines' state under
`XDG_RUNTIME_DIR`, so two runs at once don't collide; the folder has to be
short, as a socket's path can't pass 108 bytes. Outside a Nix build that
folder is on a disk, `run.` and eight letters in `~/.cache/run-subtests`
(`XDG_CACHE_HOME`'s), never in the person's own runtime folder: that one is
memory, and a machine's disks are 3 to 10 GB each. Where the cache folder
is too long or itself memory it is `/var/tmp/run-subtests-<uid>`, and
where that is memory too nothing runs (exit 73). A run that begins there
removes each folder a run left that ended without removing its own, as one
killed does, told by a lock on the folder that no live run or driver
holds, on this machine alone; says what each check's
machines kept with `-K` take and when they were last written, and removes
those nothing has written for seven days (each in `vm.` and a digest of
the check's name, so it is as short as a run's, with the name in its file
`check`, and held by one run at a time: a second exits 69); and boots
no machine with under 30 GB free on that disk (exit 75), though it still
lists. Inside a build, as `--there` makes, the folder is the build's own.
The pictures land in the
folder it prints. A break is watched failing this way too, never by
copying the tree and running the whole test.

A VM test proves wiring: that the real parts connect, a unit starting with
its config, a message reaching its receiver, the desktop drawing on niri. One
path through each connection is enough; the many cases of a behaviour, such
as a search's ranking or a guard's thresholds, go in the tiers below, where
they run in milliseconds.

Its tests are Python in a file of their own, `<name>-vm-test.py` beside
its `.nix` in its area of `tests/vm/`, or in the folder of the desktop's
split test: test functions that pytest runs inside the
driver, through `tests/lib/vm_pytest.py`. The test's Nix calls
`tests/lib/pytest-vm-test.nix`
in place of `runNixOSTest`, naming its machines and `tests = ./<name>-vm-test.py`,
and the helper gives it the rest: the shared Python, the line that hands the
file to pytest, and no driver type check, since ruff and mypy read the file
as strictly as any other Python when `nix fmt` runs them, against the
driver's own types. `tests/vm/devices/lid.nix` and
`tests/vm/devices/lid-vm-test.py` are a small pair to copy.
The driver's machines are fixtures (`machine`, `machines`, `driver`), and
each state a test starts from, booted or with the network let down, is a
fixture of its own, made once a run however many tests ask for it. What
the tests need from Nix is one JSON file, the helper's `values`, or a
function of the test's nodes giving it, which a test reads parsed through
the `values` fixture, as `tests/vm/keys/signing.nix` does. Fixtures several
files share go in a module of the driver's Python, given through the helper's
`extraPythonPackages` and named in its `plugins`, which pytest takes as
plugins, so each file asks for them by name and never declares or imports
them, as `tests/desktop/desktop.nix` does. Each
test is one of the driver's subtests in the log, named by its docstring's
first line, so a test runs alone, after only what it asks for. A program
the test runs on the machine is a file beside it too, never a script in a
Nix string, so a linter reads it.
`run-subtests` knows such a test by its `vm_pytest.run` and runs its script
whole, telling pytest to pick the tests whose function names hold the words
(a word's spaces read as underscores); with no words, pytest lists the tests
and nothing boots. A script without that call, which the driver would run top
to bottom, has no tests to pick, so `run-subtests` refuses it; every VM test
is written for pytest. Any `PYTEST_ADDOPTS` of your own still holds:

```sh
run-subtests vm-network-revives-units           # list its tests
run-subtests vm-network-revives-units reload    # run those named, and what they need
PYTEST_ADDOPTS=-x run-subtests vm-commits-are-signed terminal
```

A selection that picks no test fails the run, so a mistyped name can't pass
for a proof. A failed assert says what each side held, and the run ends by
listing the tests and fixtures that took a second or more. Durations given
to the driver are `datetime.timedelta`s, since NixOS 26.11 warns of bare
numbers, and pytest shows those warnings at the end of the run.

A test waits on what shows the state it needs: a unit's readiness, a line
in the journal, a file, the compositor's event stream. A fixed sleep only
guesses how long a loaded machine takes, and fails or wastes time when it's
wrong. Showing that something didn't happen takes an event too: wait until
what would have made it happen is done, such as systemd's job queue
emptying, and then look. `every-fixed-wait-says-why` holds it: a sleep in
a test polls, inside a loop that looks again, or says what passes while it
waits, in a comment on its line or just above, or by sleeping for a named
constant such as `UNHEARD`. Those before the rule wait, counted by file, in
`tests/rules/every-fixed-wait-says-why-waiting/`, and a count only falls.

A bound on how long a step took, "asked, it ended within two seconds",
states what an idle host takes, and a builder running sixteen builds makes
every step take several times as long. So a timed step allows for the
host's pace: how many tasks were ready to run each minute, per processor,
from one up to a most. In Rust, start it with `test_pace::Timed::start()`
and judge it with `within` against the idle bound, which `said` puts in a
failed assert's message (modules/test-pace/); in Python, multiply the bound
by `vm_helpers.pace(vm_helpers.busyness())`, as `vm_helpers.paced` does for
the driver's waits. A bound that tells right behaviour from wrong by time
alone, such as one that ends at once where the wrong one waits out a fixed
five seconds' grace, must not stretch past that wrong time: in Rust, start
it with `Timed::start().short_of(wrong)`, counting from when the wrong
path's clock starts, and say in a comment what the wrong time is; in
Python, take the `min` of the paced bound and the wrong time less a
margin. `every-timed-step-allows-for-load` holds the pace, though not the
cap, which only the test's author can judge, and the bounds at idle
before the rule wait, counted by file, in
`tests/rules/every-timed-step-allows-for-load-waiting/`.

A test that can't run, for want of a filesystem, a device or a tool, fails
rather than returning early, since a skip nobody sees passes a gate that
proved nothing; it runs where it can, such as in a VM. An `#[ignore]` says
what runs it instead, as `#[ignore = "needs OpenSSH, which ... gives"]`
does. `every-test-runs-or-fails` holds it, and the skips before the rule
wait, counted by file, in
`tests/rules/every-test-runs-or-fails-waiting/`.

A function, fake or fixture two tests need lives once, in the test
library both import (`tests/lib/` for VM tests' Python), since a copy
drifts from the first the next time one is fixed.
`every-test-function-lives-once` finds a function's body of two lines or
more in a second test file, whatever its name there, reading a Rust file's
`#[cfg(test)]` module as test code too, and the copies before the rule
wait, counted by file, in
`tests/rules/every-test-function-lives-once-waiting/`.

A Cargo.lock names every dependency its crates' manifests take, since Nix
builds a crate offline but not locked: a lock left behind its manifest
passes there, rewritten in the sandbox, while each cargo run beside it
rewrites it in the working tree. `every-lock-agrees-with-its-manifests`
holds each lock to the manifests it reaches by path, as cargo locks them:
an optional dependency of a crate outside the workspace may be locked or
not, since it follows features the rule doesn't read.

`nix fmt` hands mypy only the scripts that changed, and mypy finds a
module only beside a script it's given or on its path, so a script that
imports from another folder passes beside that folder's scripts and
fails the first time it changes alone. `every-script-finds-what-it-imports`
hands the mypy core's treefmt runs each folder's scripts alone, and fails
a folder whose scripts fail then: what they import from elsewhere goes on
`jitsusama.mypy.paths`.

A ruff rule switched off for some files only waves the next finding
through once nothing there breaks it. `every-ruff-exception-hides-a-finding`
runs ruff over core with each per-file exception in ruff.toml taken off in
turn, and fails one whose code raises nothing more without it, keeping one
of two that hide the same finding. It reads core's tree alone, though
repositories built on core lint with the same config.

The install test builds a disk image with disko and boots it with a software
TPM, then follows [the install guide][3] step by step: the keys are made and
enrolled, the disk is bound to the TPM and a PIN, the passphrase is wiped,
and the TPM refuses once a measured PCR changes. On the way it checks that
enrolling without checksums refuses the option ROM of QEMU's network card,
which the firmware runs, and that no NvPCR is set up at boot or measured at
login. It lives in [`tests/vm/guide/secure-boot.nix`][4].

### What Changed on Screen

Each area of the desktop test has a gallery, `vm-desktop-<area>.gallery`,
the same test shooting every state it puts the desktop in, each once
the screen holds still, and keeping the pictures in its result. The area
itself takes none, since proving a change needs none and each shot
waits for the screen to hold still; a subtest that measures the screen uses
`settled_screen`, which the gallery keeps as a picture too. Still is the
picture staying the same for two spans, each stretched with how busy the
host is, since a busy host draws a fade slower than any fixed wait
(`vm_helpers.settled`). A shot that never stands still is taken, then fails
saying where the picture last changed and whether the shell, by its own
count of frames, drew meanwhile. No check
compares them with stored ones: a stored picture would fail on every change
meant, and two runs of the same code don't draw every picture the same, as a
clock or a notice's age moves on. Instead, a change to how anything looks is
compared with main, and every picture it changed is looked at:

```sh
area=checks.x86_64-linux.vm-desktop-launcher-answers.gallery  # each area the change touches
main=$(nix build --no-link --print-out-paths "github:Jitsusama/core.nix#$area")
here=$(nix build --no-link --print-out-paths ".#$area")
nix develop -c shots-changed "$main" "$here" changed
```

`shots-changed` names each picture that changed, most first, by how many
pixels, and draws it in `changed/` before, after and their difference, cut
to where it changed. A picture that should have changed and isn't named
matters as much as one named that shouldn't have. The pictures that move by
themselves are named in [`tools/shots-changed/shots-that-move.txt`][5],
each with what moves in it, and listed apart. One joins that list only once two runs of
unchanged code show it moving, for a cause the test can't hold still; a
picture caught before its state was drawn is a fault in the test instead.

## Earning a Check

- A new check goes in the lowest tier that can show what it covers. Most
  belong with the promises.
- It goes in the `checks.nix` of the folder whose promise it holds, which
  takes the helpers it uses by name. A folder's first check makes the file,
  which the root `checks.nix` then lists, alphabetically; a name two files
  give stops the evaluation. A change that moves that file by lines of its
  list alone has a gate evaluate the folder's checks and those that may use
  any folder's, not every check; with anything else moved in it, all.
- What it proves goes in `check-descriptions/<name>.nix`, a file of its own;
  `every-check-says-what-it-proves` fails without it.
- A check above the promises says what the tiers below it miss.
- What a running system shows goes in an existing virtual machine where it
  fits. A new one has to cover something none of them can; its name starts
  with `vm-`, and it goes in its area's `checks.nix` under `tests/vm/`, or
  the root `checks.nix`'s `vmTestsOn` for a test in no area yet. Both take
  `pkgs` from `vmHostPkgs`, which starts virtiofsd through without-syncfs
  so a guest's sync never commits the host's whole filesystem. One defined
  anywhere else misses that silently.
- A VM test past about two minutes, or twenty subtests, splits by area, each
  part carrying only the stand-ins its area needs, so a change reruns only
  the part it touches. Each subtest sets up what it needs and leaves nothing
  behind, so it can run alone. `every-vm-test-keeps-to-the-pyramid` fails on
  one past twenty subtests; those past it already are listed, with their
  counts, which may only fall, in `tests/repository/checks.nix`.
- One machine carried through a story whose every step needs the ones
  before it stays whole, since each part of a split would replay the story
  to reach its first step and finish no sooner. The guide's install is one:
  its reinstall needs the first install's keys, sealed TPM and account, so
  `vm-guide-installs` keeps its subtests as the story's checkpoints, listed
  with the rest, its count held as theirs is.
- A check that only repeats another one's signal goes.
- A new module is evaluated by the examples once a role or another module
  imports it. One that nothing imports goes into an example.

## Checking a Machine Repository Against a Change

The machine repositories evaluate their machines in their own checks. To see
what a change here does to one, compare the derivations it produces before
and after:

```sh
nix eval --raw --override-input core path:$HOME/src/core.nix \
  .#darwinConfigurations.<machine>.config.system.build.toplevel.drvPath
nix run nixpkgs#nix-diff -- before.drv after.drv
```

A refactor should leave the path unchanged. Anything else shows up in the
diff, file by file. A list in a different order is still a change, and needs
explaining before it lands.

## Trusting a New Check

Before relying on a new check, break what it covers and watch it fail. Undo
the break from a saved copy of the file, not from git, so that a staged break
isn't restored by accident.

[1]: ../checks.nix
[2]: kernel.md
[3]: installing.md
[4]: ../tests/vm/guide/secure-boot.nix
[5]: ../tools/shots-changed/shots-that-move.txt
[6]: ../AGENTS.md#commands
[7]: decisions/0012-no-ci.md
[8]: ../check-descriptions/README.md
[9]: net.md
