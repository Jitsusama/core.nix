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
on. A gate whose base no
builder keeps yet, `nix-offload there
--changed`, checks the change replayed onto the newest main one keeps,
where main moved nothing beside it between the two, and runs it again on
its own base when that fails. So a change meant to fail, a test's red run,
pays for two runs. It evaluates a chunk
of checks for every 4 cores and 6 GiB free, from 2 to 8 at once, since one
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
times are read from the runs rather than measured once.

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

A change merges once the checks `changed-checks` builds pass, VM tests
aside, and the subtests that reach what it touched, in each VM test that
owns one of its files, pass with `run-subtests --there`: about ten minutes.
`merge-net needs` names those VM tests, of the ones that moved from main: a
test owns the files `checks.nix` imports for it and the paths they name
beside them, and the folder of each module or role it imports by name, or
only the roles' when it imports one, since it then tests the machine the
role makes. On 10 November a change to the slices module's disk targets
named no VM test, and the slices test failed on main alone. A Rust file
whose change touches only comments and blank lines is left out, since no
test can do otherwise for it.
A change `merge-net needs` says touches something a revert would come too
late for runs the VM tests it names, whole, first: boot, the initrd, the
kernel, the disk and LUKS, the TPM, secure boot, the install, the stick and
its guide, the greeter or lock, `flake.lock` or nix-offload
(`tools/merge-net/must-run.txt`). A change to the desktop's shell, its
launcher and notices among it, to a page of another module the test
steps into or the `.js` beside it, or to a file that sets the slices'
weights, runs `vm-desktop-keeps-pace` first too: a revert mends a slow
launcher, but a person feels it at the next switch, an hour before the
net says so. It's a test of timing, and nothing in the tool keeps other
runs from its machine, so whoever gates the change runs it with nothing
beside it. Its machine asks its builder to keep its memory on NUMA node 0
first (`tests/desktop/desktop.nix` says why), so a builder that keeps node
0 from its builds can't start it: the run ends in half a minute with the
driver's connection reset and no subtest run. Of the VM tests an area
names, it names only the ones whose derivation moved from main, since the
rest would give main's result. A
`flake.lock` change that moves only inputs `tools/merge-net/lock-after.txt`
names, mycelium alone today, leaves the lock's area untouched, since no
unit before sign-in waits on them; its VM tests run after on the net,
unless it moves a machine's initrd, which still runs the boot tests first,
or `changed-checks` can't say what it moved, which runs every VM test. An
area whose path is `lock:` and an input's name lists the few tests that
input's lock still runs first: a mycelium lock runs
`vm-desktop-moves-keep-their-window`, since on 4 December one redrew the
window a person types in as a session moved, and the net said so only
after the merge. A
broken node can still hold off sleep, and refuse a reboot or poweroff the
account asks for until it is stopped, but can't stop a machine booting,
unlocking or signing in, and a revert's switch needs no reboot. The list is
read from the change's merge base, so a change asked against main from a
clean tree can't widen it for itself, and `merge-net needs` says why a
lock it keeps runs first. A
change to nix-offload, which moves none, sends one VM test's subtests
through itself with `run-subtests --there` instead. `merge-net ready COMMIT`,
asked before a head merges, refuses one at which no `changed-checks` run
that built what it named passed, from nix-offload's record of what passed
at each commit. Asked of a head origin's main already holds, it says so and
ends 1, nothing being left to merge, before it asks whether it is main's own.
A yes is said, printed and kept only where origin's main, read again, still
stands where the head was weighed against it: where it moved, the head is
weighed again at the main that is, three times at most, and then told to ask
again (`tools/merge-net/src/ready/stands.rs`).
A head behind origin's main merges as it stands where
main has moved none of its files since. Where main has moved one, or one
in a crate the change's crates read or are read by, `ready` builds again,
at what the head lands as, each check the earlier pass's run named, VM
tests apart: one main's moves don't reach builds nothing, and nothing is
taken in. A weighing that passes is kept with the checks it built, and for a
day it is a pass made at its main: at a later main that has since moved
nothing that reaches the change, as any pass is judged, nor a nix file, a
lock or a file no crate holds but Markdown, those checks aren't built again,
only the ones that
judge the whole tree and any the weighing didn't build
(`tools/merge-net/src/ready/weighed.rs`). A head whose pass went stale takes
main in and is gated again
instead, and is told why, where the machine
doesn't build its own checks (`nix-offload/builds-itself`) or kept no
pass of its own, where a gate goes in the tree asked from or a run
`ready` started at the head goes on or didn't pass, where `needs`
wasn't heard or named a VM test that nix didn't answer for, or one
the merge builds otherwise than the head does whose pass at the head
doesn't stand, where
main has moved a `Cargo.toml` or `Cargo.lock` since the pass, where the
change took a path away, which a file main moved may name, or where the
run named a check nix can't be handed. Where a nix file is among those
main moved that left the pass stale, `ready` asks nix for the names of
the checks at the commit that passed and at what the head lands as, and
builds each the merge has that the pass lacked too, wherever main made
it, VM tests apart. A check main first made to read the change's files
under the name it had isn't built, nor, where main moved no such nix
file, one it added or renamed outside the crates the change shares with
main, and the net runs it
after the merge, as it does for a head whose files main left alone. A
head that holds main is asked
for a pass there of each VM test `needs` named, as any head is, and what
the earlier pass named is built all the same. So is a head behind main
where nix gives each such test, at what the head lands as, the very
derivation it has at the head: nothing main moved reaches it, so its pass
at the head stands. Where main's moves do reach one, it runs again at a
head that holds main, but for `vm-desktop-keeps-pace`, the one test
`tools/merge-net/must-run.txt` says a revert mends. For a head whose pass
main's moves left stale, that test's pass at the head stands while the
head is no more than ninety minutes behind main, counted from the first
merge main made that the head lacks: a test of 26 minutes can't pass at
the main of the minute while main moves every few, so the net runs it
after the merge and holds a merge it fails at. How far behind the head is
gets read once, when `ready` first weighs it, and that answer holds for
ninety minutes of the weighings and asks that follow, so the time `ready`
itself takes, weighing again as main moves, never runs a writer's ninety
out. Past either ninety, or
where git doesn't say when that merge was made, it too runs again at a
head that holds main. A VM test
main has since made read the change is not
among those `needs` named there, and the net runs it after the merge, as
for a head that named none. It
refuses one, too, that `merge-net needs` wasn't asked of by a merge-net
whose list of areas names for its files what main's does. The list is
built into the program, so each `needs` keeps which list answered, and
`ready` holds that list against main's: a head behind a change to the
list merges as it stands when the newer list names nothing more for its
files, and an answer from a build older than the list speaks for nothing
the list added, whatever base the head sits on. The list at the head's
base is held to main's the same way, file by file, since an area that
arrives with a VM test of its own names a test a head from before it
doesn't hold, and no `needs` there can name it. So a head whose files
main's list has named more for since takes main in and is gated again,
as does a lock change whose base holds another `lock-after.txt` than
main's; for the rest, asking with a merge-net built from main and
running what it names is enough. That asking `ready` does itself, before
it refuses for it or weighs a stale pass at the merge: where no line
kept names what the head runs, another merge-net's, patterns or none, it
asks `needs` of the head, the commit checked out at a clean tree, and
reads what was kept again. That `needs` is told `ready` asks
(`MERGE_NET_ASKED_BY_READY`), so it answers in seconds from what a
passed run kept or ends saying it can't, and never evaluates the tree;
it is stopped at a minute all the same. Stopped, or unable to answer,
the refusal stands as it was, with why said first. What `needs` then
names still holds the merge until each has passed at the head. A step
no pass is held against (a VM test sent through a changed nix-offload)
is kept in the line with who asked, and `ready` refuses a line it asked
for that names one, however often it is asked, until `needs` is run
there outside `ready`, by its writer or a script that reads its answer,
with the merge-net the refusal names: that keeps a line saying the step
was read, which a later ask by `ready` doesn't undo. A `needs` an older
merge-net asks of main's as it hands `ready` on is told `ready` asks
too. `ready`
refuses before any of this, but
for saying that main holds a head already, when
the merge-net asked isn't the one main builds: the program knows each
source file it was built from, as git names it, and says which main
holds otherwise, so a lane landing its own change can't be answered by
rules main has left. An older merge-net builds main's with nix itself,
asks it `needs` where the commit asked of is the one checked out, and
hands it the ask, ending on its yes or no; where nix can't build it, or the
merge-net handed the ask is older too, it refuses and gives the `nix
build` that builds main's, and the one handed the ask says last to ask again.
It then builds the checks `tools/merge-net/at-the-merge.txt` names
at what the head lands as, the head itself where it holds main and else
the commit merging it into main makes, and refuses a head they fail at:
each judges the whole tree, so two changes that touch no file of each
other's can fail one together, as two did the held count of repeated
lines on 7 December. They are built on the asking machine, in seconds
where its store holds code-health as the tree builds it and in minutes
where it doesn't, the build stopped at fifteen minutes, or at nine
seconds for each check it builds where that is longer, up to an hour, however
many nix build it at once; a machine that
isn't x86_64-linux
weighs nothing and says so, and a check the merge no longer has is
passed over, which lets a change rename or drop one; the check
`every-check-weighed-at-the-merge-exists` holds each name on the list
to a check the flake has, so a rename can't leave one unweighed, and is
on the list itself. Where a builder fails, at the merge or at main, the same
checks are built once more there, under the limit anew, and where each passes
then, what failed did so by chance, which is said for the test's owner; where
they don't, what the first build said is said beside the second's
(`tools/merge-net/src/ready/merged/again.rs`).
Where they fail, ready builds them at main too, though
only after a build that ended by itself: one stopped at its limit, ended
by a signal or never begun says which on the refusal's last line, that
nothing is known of the checks, and to ask again. A signal nix handles
itself, as an interrupt, ends it with a failure of its own, which reads as
a build that ended by itself. A check main fails as well is main's own
red, which holds no head: each is built alone at main to find which fail
there, a failure read as a check's only where nix says a builder failed, and
a head merges where the rest pass at what it lands as and each of main's red
fails there as it does at main, by the end of its log, with main's red named
and quoted beside its yes (`tools/merge-net/src/ready/merged/red.rs`). Such
a head isn't weighed for those checks: a fault of its own that leaves the end
of their log as it was shows only once main is mended. A head that changes
what main's red says adds to it or mends part of it, and waits for main's
mend. A main whose build didn't end by itself, that nix failed at for a
reason of its own, or that fails them together and none alone, is said as
unknown, never as failing. What a build said is quoted with each control character made a
space, so an escape a check's log carries reaches no terminal as one;
other marks, and lines that read as merge-net's own, pass as they are.
Two heads
asked of at the same main still pass each other, and the net after the
merge is what sees those. Last, it
refuses a head until each VM test `needs` named for it
has a pass kept at the commit being merged: one kept at an earlier
commit of the same change ran another tree, and doesn't count. A test
named to run whole is passed by
its whole check alone, built at a clean tree with `nix-offload there --here`;
one named for the subtests that reach the change is passed by that too,
or by subtests of it sent with `run-subtests --there` and at least one
word, since a run with none only lists them. Only a `needs` this same
merge-net answered, at a clean tree against origin's main, keeps names a
pass is held against: after any other, `ready` says to ask again. A
pass made on another machine counts once that machine's lines for the
commit, from nix-offload's record of what passed, are copied into
`passed-elsewhere/COMMIT` under the net's state folder, since a timing
test runs alone on a quiet machine. The gate's own run counts the same
way: a machine that merges reads another's changed-checks run from the
lines brought there, and `needs`, asked on the machine that merges,
reads what that run named, so a gate needn't wait its turn on the one
machine that merges. A brought run counts only when it built this
system's checks, or names no system. One made at an earlier commit of
the change is brought under that commit's name, never the head's, and
speaks for a rebased head as one made here does, where this clone
holds that commit. A test main's quarantine list names
whole is said and not held; one it names subtests of is held as any
other. Built alone it keeps no whole pass while those fail;
`changed-checks --build` at the clean tree builds it whole, excuses a
failure in those alone as the net does, and keeps its pass. That run
builds every VM test the change moved and keeps a pass only when all of
it passes; one nix-offload replayed onto a main a lent builder keeps is
kept under the replay's commit, which `ready` doesn't read.
Neither record is signed: they keep a lane from forgetting a test, not
from lying about one. When no
review round read the head, it says so and lets it merge on its green
gate all the same, the round running beside it. A finding marked
critical holds the head all the same: each critical finding the machine
that merges keeps for the head's pull request, through every push of it,
or for a change a round was asked of the head for, stands until
`review_draft decide` settles it there, mended or answered. The pull
request is the one the head heads, before the one the tree's branch is.
Where it is a draft, the ask marks it ready for review as it says its yes,
and says so, since an ask to merge is its writer's word that the change is
finished; a head refused for anything else stays the draft it was. A draft
whose own title or body says it isn't to merge is left one and held, so a
change marked that way isn't landed by an ask that didn't mean it, and so is
one GitHub shows at another head than the commit asked of. One that was
ready for review and turned back into a draft is left one too, whoever
asks: that is how a person stops a change, and an ask to merge doesn't undo
it. The draft is judged again as the yes is said, since its owner may have
pushed, marked it or turned it back while the head was weighed. An asker
that sets `MERGE_NET_LEAVES_DRAFTS`, as lock-follows does, has every draft
left one: it asks on a timer and is no writer
(`tools/merge-net/src/ready/draft.rs`).
The head is held too while which pull request it is can't be learnt, or
while the findings of a change that counts for it, or what was decided of
them, can't be read, since each may hide one nobody decided, and the
refusal names the file to mend; a rounds file that can't be read tells of
no change, so `ready` says so and it holds nothing.
For the round's reading of the head, it looks in the rounds
the harness keeps, and only when none of those read it, in those mirrored
from other machines into `review/runs-from` beside them, where a range
counts only when its base was given as a commit. Only when no round read
the head does it ask about a pin. A head whose only change is flake.lock moving mycelium,
whose own changes merge through our rounds, needs none when GitHub says
the newer commit is what a pull request into mycelium's own trunk merged
as, and that each of the at most 100 commits it brings came through such
a pull request. Its lock must also be what Nix makes of that commit, with
every other field and node as it was; Nix is asked with an empty fetcher
cache made for that ask, so each ask downloads the pinned repo. The
cache is a folder under `pin-caches` in merge-net's state folder, gone
when the ask ends; each ask first removes any there over an hour old,
which an ask that was killed leaves. Nix's answer must be about that
source alone: a head is turned down when the answer names another repo,
commit or host, any field beside the source, its hash and its time, or
was asked for more than the source, each of which an entry in the
machine's flake registry can cause, and the refusal names the field.
`ready` says so, and a lock-only
head turned down says why and waits for a round, since what it brings in
no session of ours wrote. So does any other unread head adding, in any
file, a line that sets a fetch's pin (`url`, `urls`, `rev`, `tag`,
`hash`, `sha256`, `sha512`, `checksum`, `integrity`, `resolved` or a
name ending in `Hash`), renames
read as a removal and an addition and every file as text; one touching a
flake.nix, a flake.lock or a Cargo.lock at any depth, whose pins need
no such line; one whose change git can't read; and
one changing merge-net's `pins.rs`, `same.rs` or `gits.rs`, which judge
this. It
passes, too, when the head
is a clean rebase of a commit one read, by the same patch id taken with
its context lines and whitespace, so a block moved within its file is
another change. A round over a range of commits stands for its head only
when the range starts on main, or its diff is the head's whole change
against main, as from a stacked parent since squashed into main, so one
over the newest commit alone doesn't. A stack round's witness counts too
when its diff from the witness below it in that round is the head's
change against main, as for an upper change rebased once the lower
landed; a squash or a reworded subject asks
for a round again. A rebase
needs no run of its own when that run passed at an earlier commit of the
same change, by git's patch id of a diff without context lines, so an
edit of main's beside the change leaves it the same, and main has since
moved none of its files. The id only finds that commit: its pass is
carried where the commit, brought onto the main the head was cut from,
makes the head's own tree, so an amend that moves its lines within a file,
which the id can't see, is run again. A head that changes no file, as a merge whose tree
is its merge base's, has no patch id: it passes by its own run, which builds
nothing, where merging it makes main's own tree and no commit it brings
holds what main lacks: one that merged a branch and kept none of it is
refused, since main would be said to hold that branch. A head that changes
a file, or sits on main with a run of its own, is not asked that. A file
either side moved that names a path the
other renamed or deleted counts as one of them, since a list naming a
script the branch renamed breaks main as surely as a shared edit. A JSON
file both changed at different keys counts as two files, as though split
by key: an array of objects each with its own `id`, or else its own
`test`, is read by it, a change of its order or of any other array's
length changes it whole, and the rebased head may differ from each side
only where the other changed it. The launcher's `words.json` is the one
this is for, which a quarter of main's merges change. The net's quarantine
list was one such file until each test got a file of its own.
When main moved some, `changed-checks` runs again at
the rebased head, never a single check chosen by hand, since which checks
read a file shows only in their derivations; Nix builds only what the
rebase moved and takes the rest from the builders. The one exception is a
list every change adds to, which main moves faster than a run takes: when
each shared file is one, the run at the head is that list's own check
(`every-check-says-what-it-proves` for a file of `check-descriptions/`, the check
a file of `tests/rules/<check>-waiting/` is named for) with
`nix-offload there . checks.x86_64-linux.<check>`, and the quarantine list
needs only to read as a list of tests, each held whole once or each of its
subtests once. Passing at more commits of the same change speaks no
louder: no run saw what main moved since, and on 2026-11-26 a change that
passed at two commits merged as it stood after main moved a file it
shared, and formatting went red on main. `ready` is a command its writer
runs alone, and its writer merges on its yes: nothing queues a head. A
head that shares files with what main moved has the checks its pass
named built again at the merge, by `ready` itself; where that can't be
done it takes main in, and on the head that makes `ready` starts the run
again itself. `ready` makes that merge too, in a tree at the head asked
of, on a branch of its own, asked from its top, with nothing uncommitted
or half merged and no run speaking for that head, and says the head it
made and the push left to its writer; any other tree is left as it is
and its writer told to take main in, and so is lock-follows' clone. Until
2026-12-07 such a change boarded a merge train, which merged every
change aboard on one run of the merged tree; it was a queue, and two
changes that break each other on main are now mended by whoever landed
second.
Each pass `ready` reads there costs a diff of what main moved since its
base, so it reads at most two of a change's passes that share files with
main's moves; a clean pass past those goes unread, which costs a run at
the head, and never lets a stale
pass merge. `ready` holds no head for another's gate: a writer
merges the minute its own checks pass at its head, and one whose pass a
merge then left stale has `ready` build again what that pass named, at
the merge.
Until 2026-12-07 two changes sharing a file merged in the order their
gates started: `ready` held the later one while the earlier gate ran and
for ten minutes after, and `ready --wait` waited that out. It was a queue
of heads, and it went with the train. A machine switches only
to merged main, and a bad switch is undone by switching back to the
generation before it.

The rest run after the merge, on the net: `merge-net watch`, which
`modules/merge-net` runs as a daemon, follows main and runs each check
a head changed since the last head it passed, on the builders, twelve at
once: the checks other than VM tests first, since they take seconds, then
the VM tests. A machine with less room sets `MERGE_NET_AT_ONCE` in the
service's environment to another count, from 3 to 24. The count is a
round's. The quick look beside it runs as many again. Each search for what
broke a test tries up to the count of merges a step, two runs to a merge,
and searches that start one after another each keep what they took. A few
runs more settle beside them, and up to four tests that run long go on
behind their rounds. So a machine sizing against a limit allows the most
the net may run at once, which is 24 at three, 44 at six and 92 at
twelve. The net reads the count as it starts and says it, with that
most, in its log, and `merge-net status` says the count after. A count the
net can't keep doesn't stop it: one under 3 runs three, which is more than
was said, since a count never means none (the `pause` file below stops a
net); one over 24 runs 24; what is no number runs three; and a count set
to nothing runs twelve. The log and status say which and why. A switch
leaves a running net be, so a changed count takes a restart of the unit,
which loses the runs under way; the round starts again. A branch
built before its rebase, or that built only some of
what it named, merges a red check main never ran; on 2026-11-08 four were
red on main by 11:00, and none was caught. A check that fails twice at one
commit is broken: the net finds which merge broke it the moment it does,
while the round's other tests run on, searching only the merges that changed the test's derivation,
since a derivation fails wherever it does, and running a searched merge's
two runs at once, and only the subtests that failed in both runs at the
head, as `run-subtests --there` builds them, where pytest named any, checks
that the merge changed the test and that the
test passed just before it, writes `~/.local/state/net/hold.json` so no machine
switches to it, unless the machine already runs it, when holding would keep
only fixes off it and the hold is kept apart and says so, and writes a finding
for its owner in `~/.local/state/net/findings`, naming the merge, the head the
round compared from, the head it fails at and every pull request merged between
them. The net
mends nothing: whoever merged the break fixes it forward or reverts it. Each
held test runs first at a new head that moved it, and beside each round at
main's newest head, and its hold clears the moment it passes, with a finding
that names the head it passed at and the head its break was told since. A
pass clears a hold only at a head not before the one its test last failed
at: the hold's `fails_at` once the test has failed again, and until then
the head it failed at when the hold was made. So a round taken up again at an older head
can't clear it past a later failure. A held test's failure that isn't
written to its hold as it is heard is owed to the hold: one heard while
another write of the hold is under way or as the net leaves, one whose own
write fails, and one git can't yet place against where the test last
failed. It is owed wherever it is heard: in the test's run before a round's
others, among them as each ends, by the quick look, or in its run at main's
newest head. What is owed is kept in
`~/.local/state/net/unwritten.json`, so a net replaced meanwhile still owes
it, and is written at the hold's next write. While git can't say whether a
failure owed comes before where the test last failed, it stays owed and holds
back every clear by a pass, for at most a day. Given up, it has the test run
at main's head as last fetched, and the log says why where no run can be
handed or the run settles nothing; the hold then stands as any does, until
its test passes in a later round or a round whose head isn't main's newest
hands its run again. Each failure owed is said in
the net's log as it is written, dropped or given up, and a held test's run
at main's newest head that ends with no pass or failure says why once for
a head: handed again at the same head while its hold's record stays as it
was, it says no more until the log says the test's run begins again or that
its hold isn't asked of again, or the net is started again. A run no builder
took still says so each time it is sent; only the line that ends it is said
once.
A hold clears too once
main lists its test as quarantined or no longer has it, since no head would
ever pass it. The clear's own write first writes what is owed that git can
place. A failure left owed after that doesn't hold the clear back; one
written does, as it does a pass, so a round taken up again at a head from
before it leaves the hold for a round at a later head. Two
breaks can stand at once: each keeps a hold of its own in the one file, the
later under the earlier's `behind`, and one that lets switches through never
stands before one that stops them. A Mac's comparison that fails twice at a merge is told the same
way and holds nothing, as no later head can say it passes. The net compares a Mac's checks only at
a merge whose gate marked a comparison skipped, and a gate on a Linux room asks none: a round whose
unmarked merges moved files a Mac's checks read by name says so in the net's log and keeps
`mac-unweighed.json` in the net's state, which names the head a Mac's checks have stood unweighed
since. The net can't tell a gate that compared them on a Mac of its own, and it goes by name
alone, so a package's sources, which a gate with a Mac counts too, aren't said. Nothing clears
the file: remove it once a Mac has built its checks at a head, and the next such round starts it
again. A test that
failed before that merge too, or
that didn't exist before it, as when a split moves a failing case under a
new name, is a finding for its owner, and nothing is held. So is one
that fails after a merge that didn't change it, since something outside the
code broke it. So is one that passes at main's newest head, since a fix
forward has landed: the net asks beside the search's first step, stops the
search if it was, and asks again before it holds, running nothing at a head
that builds the test unchanged.
One that
fails and then passes at a commit is flaky, which is a defect in the test:
it goes on `tools/merge-net/quarantine/<test>.json` with its owner, and the net
holds nothing for it until the owner makes it steady and takes it off.
A failure that fails one of its two runs at main's newest head isn't fixed
forward but flaky there, so it is listed at that head the same way.
Before a merge, `changed-checks`, `run-subtests` and `merge-net needs` read
that list from origin's main, so a branch can't quarantine its own failure:
a quarantined test still runs, but its failure is said and blocks nothing.
The net reads the list at its round's head and at main's newest head, so a
test listed while a round runs is searched for and held no more.
The net lists a test by the subtests that failed, under `subtests`, and an
entry naming them excuses only a run whose failed subtests are all among
them: a failure in another of its subtests is searched for and held
like any other. An entry naming none excuses the whole test. A test has an
entry for each listing, each with its own owner, reason and commit: a new
break in a listed test goes in an entry of its own, owned by the merge
that broke it, so each owner is told of and takes off only its own
subtests, leaving the others'. A test's entries are read together, a whole
one excusing everything. `run-subtests --there`,
`nix-offload there --changed` and `changed-checks` judge them the same
way, from the failed tests their build's log names, so a failure whose log
names none still blocks under entries naming subtests, and each says the
owner of every subtest a failure it excuses was in.
A run the net stops, past two hours on a builder or silent there for
thirty minutes, is a stall, not a failure (the wait for a builder counts
for neither): one stalling twice at a commit is a finding, and no
merge is blamed for it. A search its stalls leave unsettled holds no switch:
its test is kept in `~/.local/state/net/unsettled.json` and runs first at the
next head, as a held test does, since only a test's own output earns a hold.
A run that ran nothing is no failure either: one no builder took, one whose
builder couldn't fetch the commit's own source, or one the nix store on the
net's machine wouldn't take a connection from is tried again two minutes on,
fifteen times a round in all, then left for the next round, and the net's
journal says when it was the store. Only what the run itself wrote to its log
is read for that, and a line saying a build failed outranks it. A quarantine
whose own checks no builder took, or that the store shut any build of out, says
so in its finding, and its test is listed the next time it is found flaky. A
store that drops a connection mid-build says other
words and fails as before.
A round that fails before its tests run, as one does where main's checks
can't be compared or main can't be fetched, blames no merge: it is said in the
net's journal and tried again two minutes on. Two or more such rounds in a
row, or rounds whose tests no builder took, are a finding of kind `unwatched`
for the net itself once a quarter hour has gone by since the first began,
since no round watches main while they last. It is written once for those
rounds, and again if rounds stop ending again after one that ended. The rounds
are counted in `~/.local/state/net/unwatched.json`, which is there for as long
as they go on and so outlasts a net that restarts; a round a hold kept idle
neither ends the count nor adds to it.
A failure already found fixed forward at a head isn't searched again when a
restarted round hears it. A round ends with its tests: its searches, and the
PRs that list its flaky tests, settle beside the rounds after it, each kept in
`~/.local/state/net/settling` until done, so a restarted net takes them up
again. A test that runs fifteen minutes or more runs behind its round the
same way: the round ends on its other tests and says which go on behind it,
and what such a test comes to is settled as the round's own are, a failure by
a search and a flake by a list handed on in its place.
How long a test runs is the middle of its newest five passes whose runs built
something, the longer middle where they are four. A run of a test that passed
at its commit already, or whose build a store held, builds nothing and takes
seconds: nix says in a run's log what it builds, so such a pass is kept as one
that built nothing, is said in the net's log, and is left out; a pass of
fifteen minutes or more is counted whatever its log says. The middle forgets a
pass or two slowed by busy builders. Until a test has three passes known to
have built, it is read as every test was before 8 December: by its passes not
known to have built nothing, leaving out any that took under a third of the
longest of its newest fifty. A round begins its tests longest first by the same
figure.
Up to four such tests run at once, over the count a round runs at, and a round
leaves no more than have a place there, the longest first of those new to it.
A test with a run already behind a round keeps its place, and a further long
test runs in its round, which says so: it is judged sooner there than it would
be waiting for a place.
A search with no room asks there, not in the round, whether main's
newest head fixed its test. A switch leaves the net running, since stopping
it mid-round loses every run in flight; once its new build is installed, it
starts no more runs and ends when those under way have, and the new build
takes up the round's head from the runs recorded, and what was settling.
A round keeps one head for its VM tests, an hour or two, so beside it a quick
look every five minutes runs the other checks main's newest head moved since
the last head it looked at, and searches for and tells a merge that breaks
one as a round does; it keeps that head in `~/.local/state/net/quick.json`.
Each round removes the runs' logs in `~/.local/state/net/logs` over three days
old, and the oldest past 3 GiB, leaving `net.log`, any log under a day old and
those of the heads the net still holds, so the folder no longer grows by
gigabytes a day.
The net starts nothing while a hold on the whole machine stands, or while
`~/.local/state/net/pause` is there, and `merge-net status` says where it
is.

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
idle time passes, which `the-notices-wait-while-joel-is-away` uses.

The launcher is typed into there: wtype's keys reach the surface holding the
keyboard, the launcher's, so a case that only types and reads the launcher
runs on the account's whole shell, through pytest, with
`modules/quickshell/tests/launcher_on_niri.py` keeping the desktop test's
helpers' names. `the-launcher-answers-whats-typed-on-niri` is the first, in
seconds where the same cases took minutes in
`vm-desktop-launcher-finds-by-name`.

A terminal is typed into there too. `portal-takes-keys-in-kitty-on-niri`
opens the portal in the account's kitty, with its own configuration, and
types with wtype, Shift+Escape with Shift held as a keyboard sends it, so
what kitty makes of that chord and what it passes on from the program
inside it are held as Joel meets them, where the portal's own tests type
through a pseudo-terminal. It asserts through niri's windows, the desktop's
clipboard and the text kitty says its screen holds, and waits on that text
before each next key. Its output is the screen after each step, a picture
each, kept for a person to look at; no step is held to what one shows.

Two things a nested niri can't do, so they stay in a machine. Nested, niri has one
output that never goes, so screens coming and going need a VM. And keys
typed there with wtype never reached niri's binds, so a check runs what a
bind runs rather than pressing it. A case needing the machine's battery,
lights, services or other programs needs a VM too. Nor does anything there end Joel being
away: sway's cursor moved and a virtual pointer through `wlrctl` both left
niri idle, so coming back needs a VM.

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
without it. It refuses to run without `LAB_CHORD = "home"`. Profiled,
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
short, as a socket's path can't pass 108 bytes. The pictures land in the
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
  give stops the evaluation.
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
